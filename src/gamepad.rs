//! A gamepad for culling from the sofa (CER-93): what its buttons ask for ([`Buttons`], pure) and
//! the thread that reads it ([`Reader`], through `gilrs`). Fixed mapping, by the buttons' place,
//! one thing a button; only browsing is on the triggers and the left stick. What an [`Act`] does
//! where is the app's side (`app/gamepad.rs`).
//!
//! The thread blocks until something happens and wakes the window only for what Cerno knows: a
//! stick that drifts, or a gamepad in use by another program, redraws nothing.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui;

/// How long the thread waits for a button before it looks whether Cerno still runs.
const WAIT: Duration = Duration::from_millis(500);

/// A held direction goes on after this long, then in this rhythm – like a held arrow key.
const REPEAT_AFTER: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(60);

/// The left stick counts as a direction from this far out, until it is back within the second.
const STICK_ON: f32 = 0.6;
const STICK_OFF: f32 = 0.4;

/// Nearer to its middle the right stick does nothing.
const STICK_REST: f32 = 0.2;

/// The buttons Cerno knows, by their place on the gamepad (south is `A` / `✕`), and the left
/// stick's four directions, which count as buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The D-pad.
    Left,
    Right,
    Up,
    Down,
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    /// *Menu* / *Options*.
    Start,
    /// *Back* on the Xbox 360, *View* / *Share* on others.
    Select,
    StickLeft,
    StickRight,
    StickUp,
    StickDown,
}

/// What a button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Left,
    Right,
    Up,
    Down,
    /// 2 to 5: one star is the keyboard's and the mouse's.
    Stars(u8),
    Reject,
    Pin,
    /// Further in: 100 %, the grid's photo; in a menu it chooses.
    Enter,
    /// Out again, like `Esc`.
    Back,
    Compare,
    Grid,
    Undo,
    /// The quick menu.
    Menu,
}

/// What a button does.
fn act(button: Button) -> Act {
    match button {
        Button::LeftTrigger | Button::StickLeft => Act::Left,
        Button::RightTrigger | Button::StickRight => Act::Right,
        Button::StickUp => Act::Up,
        Button::StickDown => Act::Down,
        Button::Right => Act::Stars(2),
        Button::Down => Act::Stars(3),
        Button::Left => Act::Stars(4),
        Button::Up => Act::Stars(5),
        Button::South => Act::Enter,
        Button::East => Act::Back,
        Button::West => Act::Reject,
        Button::North => Act::Pin,
        Button::LeftShoulder => Act::Compare,
        Button::RightShoulder => Act::Grid,
        Button::Select => Act::Undo,
        Button::Start => Act::Menu,
    }
}

/// The left stick as a button: the direction it points to now, `held` the one it pointed to.
/// Between two directions the stronger one counts; around the threshold nothing flickers.
fn stick_button(x: f32, y: f32, held: Option<Button>) -> Option<Button> {
    let towards = |button| match button {
        Button::StickLeft => -x,
        Button::StickRight => x,
        Button::StickUp => y,
        _ => -y,
    };
    if held.is_some_and(|button| towards(button) > STICK_OFF) {
        return held;
    }
    let button = match (x.abs() >= y.abs(), x > 0.0, y > 0.0) {
        (true, true, _) => Button::StickRight,
        (true, false, _) => Button::StickLeft,
        (false, _, true) => Button::StickUp,
        (false, _, false) => Button::StickDown,
    };
    (towards(button) > STICK_ON).then_some(button)
}

/// The right stick's direction, 0 to 1 long: nothing near the middle, then slowly more.
fn look(x: f32, y: f32) -> [f32; 2] {
    let far = x.hypot(y);
    if far <= STICK_REST {
        return [0.0, 0.0];
    }
    let strength = ((far - STICK_REST) / (1.0 - STICK_REST)).min(1.0).powi(2);
    [x / far * strength, y / far * strength]
}

/// The buttons held on every gamepad, and the direction that repeats.
#[derive(Debug, Default)]
pub struct Buttons {
    /// Per gamepad, one bit per [`Button`].
    held: BTreeMap<usize, u32>,
    /// The direction held last, on which gamepad, and when it goes on.
    repeat: Option<(usize, Button, Instant)>,
}

fn bit(button: Button) -> u32 {
    1 << button as u16
}

impl Buttons {
    /// A button went down.
    pub fn press(&mut self, pad: usize, button: Button, now: Instant) -> Option<Act> {
        let held = self.held.entry(pad).or_default();
        // Down already: a held button acts once.
        if *held & bit(button) != 0 {
            return None;
        }
        *held |= bit(button);
        let act = act(button);
        self.repeat = matches!(act, Act::Left | Act::Right | Act::Up | Act::Down).then_some((
            pad,
            button,
            now + REPEAT_AFTER,
        ));
        Some(act)
    }

    pub fn release(&mut self, pad: usize, button: Button) {
        if let Some(held) = self.held.get_mut(&pad) {
            *held &= !bit(button);
        }
        if self
            .repeat
            .is_some_and(|(of, which, _)| of == pad && which == button)
        {
            self.repeat = None;
        }
    }

    /// The held direction once more, when it is due – one step a call, never several to catch
    /// up after a slow frame.
    pub fn repeated(&mut self, now: Instant) -> Option<Act> {
        let (_, button, due) = self.repeat.as_mut()?;
        if now < *due {
            return None;
        }
        *due = now + REPEAT_EVERY;
        Some(act(*button))
    }

    /// The press just taken counts for nothing: its direction doesn't go on either.
    pub fn hush(&mut self) {
        self.repeat = None;
    }

    /// How long until the held direction goes on.
    pub fn next_repeat(&self, now: Instant) -> Option<Duration> {
        self.repeat
            .map(|(_, _, due)| due.saturating_duration_since(now))
    }

    /// The gamepad is gone: nothing of it is held.
    pub fn forget(&mut self, pad: usize) {
        self.held.remove(&pad);
        if self.repeat.is_some_and(|(of, _, _)| of == pad) {
            self.repeat = None;
        }
    }

    /// Nothing is held any more (the window lost the focus).
    pub fn clear(&mut self) {
        self.held.clear();
        self.repeat = None;
    }
}

/// What the thread tells the window, with the number `gilrs` gave the gamepad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Connected(usize),
    Disconnected(usize),
    /// A button went down (`pressed`) or up, when.
    Button {
        pad: usize,
        button: Button,
        pressed: bool,
        at: Instant,
    },
    /// The right stick, to the right and up, each −1 to 1; both 0 once it is let go.
    Look {
        pad: usize,
        towards: [f32; 2],
    },
}

#[derive(Debug)]
struct Shared {
    stop: AtomicBool,
    /// Cerno's window has the keyboard focus: only then buttons are passed on.
    focused: AtomicBool,
}

/// The thread's other end. Dropped, the thread ends on its own; nothing waits for it.
#[derive(Debug)]
pub struct Reader {
    events: Receiver<Event>,
    shared: Arc<Shared>,
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

impl Reader {
    /// Starts the thread; `gilrs` starts on it, so the window waits for nothing.
    pub fn start(ctx: &egui::Context) -> Option<Self> {
        let (tx, reader) = Self::channel();
        let (shared, ctx) = (Arc::clone(&reader.shared), ctx.clone());
        let spawned = std::thread::Builder::new()
            .name("cerno-gamepad".into())
            .spawn(move || {
                device::read(&tx, &shared, &ctx);
                // The window learns that no gamepad is there any more.
                drop(tx);
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => Some(reader),
            Err(err) => {
                log::warn!("gamepad: {err}");
                None
            }
        }
    }

    /// A reader without a thread: what is sent arrives (the tests' gamepad).
    pub fn channel() -> (Sender<Event>, Self) {
        let (tx, events) = mpsc::channel();
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            focused: AtomicBool::new(false),
        });
        (tx, Self { events, shared })
    }

    /// Whether the window has the focus, for the thread.
    pub fn set_focused(&self, focused: bool) {
        self.shared.focused.store(focused, Ordering::Relaxed);
    }

    /// The next event; `Err` once the thread has ended.
    pub fn next(&self) -> Result<Option<Event>, ()> {
        match self.events.try_recv() {
            Ok(event) => Ok(Some(event)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(()),
        }
    }
}

/// The thread: `gilrs`.
mod device {
    use super::*;
    use gilrs::{Axis, EventType, GamepadId, Gilrs, GilrsBuilder, MappingSource};

    pub(super) fn read(tx: &Sender<Event>, shared: &Shared, ctx: &egui::Context) {
        let stopped = || shared.stop.load(Ordering::Relaxed);
        while !stopped() {
            if !wait_for_a_controller(&stopped) {
                return;
            }
            // Without force feedback, which would run a thread of its own. The default filters
            // turn a D-pad reported as axes into buttons; a trigger counts from halfway down.
            let mut gilrs = match GilrsBuilder::new()
                .with_force_feedback(false)
                .set_axis_to_btn(0.5, 0.4)
                .build()
            {
                Ok(gilrs) => gilrs,
                Err(err) => {
                    log::warn!("gamepad: {err}");
                    return;
                }
            };
            if !listen(&mut gilrs, tx, shared, ctx) {
                return;
            }
        }
    }

    /// Windows: `gilrs` asks for every controller 125 times a second as long as it lives, one
    /// connected or not. So it lives only while there is one; until then a look every two
    /// seconds. (Linux needs no such wait: there it blocks.)
    #[cfg(windows)]
    fn wait_for_a_controller(stopped: &impl Fn() -> bool) -> bool {
        const LOOK_EVERY: Duration = Duration::from_secs(2);
        // Windows fills its list only after it was asked for: the second look comes soon.
        let mut pause = Duration::from_millis(250);
        while !stopped() {
            match controllers() {
                Ok(0) => {}
                Ok(_) => return true,
                Err(err) => {
                    log::warn!("gamepad: {err}");
                    return false;
                }
            }
            std::thread::sleep(pause);
            pause = LOOK_EVERY;
        }
        false
    }

    #[cfg(not(windows))]
    fn wait_for_a_controller(stopped: &impl Fn() -> bool) -> bool {
        !stopped()
    }

    #[cfg(windows)]
    fn controllers() -> windows::core::Result<u32> {
        windows::Gaming::Input::RawGameController::RawGameControllers().and_then(|all| all.Size())
    }

    /// Every controller is gone: `gilrs` can end until one comes (Windows).
    fn none_left() -> bool {
        #[cfg(windows)]
        return matches!(controllers(), Ok(0));
        #[cfg(not(windows))]
        false
    }

    /// Passes on what the gamepads do until Cerno ends (`false`) or none is left (`true`).
    fn listen(gilrs: &mut Gilrs, tx: &Sender<Event>, shared: &Shared, ctx: &egui::Context) -> bool {
        // The gamepads whose buttons Cerno can name; other controllers are left alone.
        let mut known: Vec<GamepadId> = Vec::new();
        let send = |event| {
            let sent = tx.send(event).is_ok();
            ctx.request_repaint();
            sent
        };
        // Where each gamepad's sticks are, and what they last counted as.
        let mut sticks: BTreeMap<usize, Sticks> = BTreeMap::new();
        // Those there from the start; one plugged in later says so.
        let there: Vec<GamepadId> = gilrs.gamepads().map(|(id, _)| id).collect();
        for id in there {
            if recognised(gilrs, id) {
                known.push(id);
                if !send(Event::Connected(id.into())) {
                    return false;
                }
            }
        }
        while !shared.stop.load(Ordering::Relaxed) {
            let waiting = Instant::now();
            let Some(gilrs::Event { id, event, .. }) = gilrs.next_event_blocking(Some(WAIT)) else {
                if none_left() {
                    // Gone without a word: the window must not think a button is still held.
                    return known
                        .into_iter()
                        .all(|id| send(Event::Disconnected(id.into())));
                }
                // An error comes back at once: never a loop without a pause.
                if waiting.elapsed() < WAIT / 2 {
                    std::thread::sleep(Duration::from_millis(10));
                }
                continue;
            };
            let sent = match event {
                EventType::Connected if !known.contains(&id) && recognised(gilrs, id) => {
                    known.push(id);
                    send(Event::Connected(id.into()))
                }
                EventType::Disconnected if known.contains(&id) => {
                    known.retain(|other| *other != id);
                    sticks.remove(&id.into());
                    send(Event::Disconnected(id.into()))
                }
                EventType::ButtonPressed(button, _) | EventType::ButtonReleased(button, _)
                    if known.contains(&id) && shared.focused.load(Ordering::Relaxed) =>
                {
                    match named(button) {
                        Some(button) => send(Event::Button {
                            pad: id.into(),
                            button,
                            pressed: matches!(event, EventType::ButtonPressed(..)),
                            at: Instant::now(),
                        }),
                        None => true,
                    }
                }
                // Followed without the focus too, but then nothing is said.
                EventType::AxisChanged(axis, value, _) if known.contains(&id) => {
                    let pad = id.into();
                    let events = sticks.entry(pad).or_default().moved(pad, axis, value);
                    !shared.focused.load(Ordering::Relaxed) || events.into_iter().all(&send)
                }
                // How far a trigger is down: nothing to redraw for.
                _ => true,
            };
            if !sent {
                return false;
            }
        }
        false
    }

    #[derive(Default)]
    struct Sticks {
        left: [f32; 2],
        right: [f32; 2],
        held: Option<Button>,
        look: [f32; 2],
    }

    impl Sticks {
        /// What a stick's move means; nothing for one that only trembles.
        fn moved(&mut self, pad: usize, axis: Axis, value: f32) -> Vec<Event> {
            match axis {
                Axis::LeftStickX => self.left[0] = value,
                Axis::LeftStickY => self.left[1] = value,
                Axis::RightStickX => self.right[0] = value,
                Axis::RightStickY => self.right[1] = value,
                _ => return Vec::new(),
            }
            let mut events = Vec::new();
            let held = stick_button(self.left[0], self.left[1], self.held);
            if held != self.held {
                let at = Instant::now();
                let event = |button, pressed| Event::Button {
                    pad,
                    button,
                    pressed,
                    at,
                };
                events.extend(self.held.map(|button| event(button, false)));
                events.extend(held.map(|button| event(button, true)));
                self.held = held;
            }
            let towards = look(self.right[0], self.right[1]);
            if towards != self.look {
                self.look = towards;
                events.push(Event::Look { pad, towards });
            }
            events
        }
    }

    /// Whether the places of the gamepad's buttons are known. Windows lists every game controller
    /// – a wheel, a keyboard's extra device: only its own kind of gamepad (no id of its own) and
    /// those in SDL's list are taken, so no unknown button marks a photo. Linux names the buttons
    /// itself, and one without a name does nothing.
    fn recognised(gilrs: &Gilrs, id: GamepadId) -> bool {
        let pad = gilrs.gamepad(id);
        let known = cfg!(not(windows))
            || pad.mapping_source() == MappingSource::SdlMappings
            || pad.uuid() == [0; 16];
        log::info!(
            "gamepad: {}{}",
            pad.name(),
            if known {
                ""
            } else {
                " – unknown buttons, left alone"
            }
        );
        known
    }

    /// `gilrs` calls the shoulder buttons `LeftTrigger` / `RightTrigger` and the triggers below
    /// them `…2`.
    fn named(button: gilrs::Button) -> Option<Button> {
        Some(match button {
            gilrs::Button::DPadLeft => Button::Left,
            gilrs::Button::DPadRight => Button::Right,
            gilrs::Button::DPadUp => Button::Up,
            gilrs::Button::DPadDown => Button::Down,
            gilrs::Button::South => Button::South,
            gilrs::Button::East => Button::East,
            gilrs::Button::West => Button::West,
            gilrs::Button::North => Button::North,
            gilrs::Button::LeftTrigger => Button::LeftShoulder,
            gilrs::Button::RightTrigger => Button::RightShoulder,
            gilrs::Button::LeftTrigger2 => Button::LeftTrigger,
            gilrs::Button::RightTrigger2 => Button::RightTrigger,
            gilrs::Button::Start => Button::Start,
            gilrs::Button::Select => Button::Select,
            _ => return None,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// `gilrs` really starts here, waits without spinning and ends at once; prints what is
        /// connected. `cargo test -- --ignored --nocapture gilrs`
        #[test]
        #[ignore = "asks the system for gamepads"]
        fn gilrs_starts_waits_and_ends() {
            let spent = std::thread::spawn(|| {
                #[cfg(windows)]
                println!("controllers: {:?}", controllers());
                let start = Instant::now();
                let mut gilrs = GilrsBuilder::new()
                    .with_force_feedback(false)
                    .build()
                    .expect("gilrs");
                let built = start.elapsed();
                for (id, pad) in gilrs.gamepads() {
                    println!("{id}: {} ({:?})", pad.name(), pad.uuid());
                }
                let start = Instant::now();
                let event = gilrs.next_event_blocking(Some(WAIT));
                let waited = start.elapsed();
                let start = Instant::now();
                drop(gilrs);
                (built, event.is_none().then_some(waited), start.elapsed())
            });
            let (built, waited, ended) = spent.join().expect("no panic");
            println!("built {built:?}, waited {waited:?}, ended {ended:?}");
            assert!(waited.is_none_or(|waited| waited >= WAIT - Duration::from_millis(50)));
            assert!(ended < Duration::from_millis(200));
        }

        /// A stick pushed over presses once and lets go once; trembling in the middle says nothing.
        #[test]
        fn a_stick_presses_its_direction() {
            let pressed = |events: Vec<Event>| -> Vec<(Button, bool)> {
                events
                    .into_iter()
                    .filter_map(|event| match event {
                        Event::Button {
                            button, pressed, ..
                        } => Some((button, pressed)),
                        _ => None,
                    })
                    .collect()
            };
            let mut sticks = Sticks::default();
            assert!(sticks.moved(0, Axis::LeftStickX, 0.1).is_empty());
            assert!(sticks.moved(0, Axis::RightStickY, -0.1).is_empty());
            let right = pressed(sticks.moved(0, Axis::LeftStickX, 0.9));
            assert_eq!(right, [(Button::StickRight, true)]);
            assert!(sticks.moved(0, Axis::LeftStickX, 0.5).is_empty());
            let over = pressed(sticks.moved(0, Axis::LeftStickX, -1.0));
            let wanted = [(Button::StickRight, false), (Button::StickLeft, true)];
            assert_eq!(over, wanted);
            let rest = pressed(sticks.moved(0, Axis::LeftStickX, 0.0));
            assert_eq!(rest, [(Button::StickLeft, false)]);
            let towards = [0.0, 1.0];
            let up = sticks.moved(0, Axis::RightStickY, 1.0);
            assert_eq!(up, [Event::Look { pad: 0, towards }]);
        }

        #[test]
        fn shoulders_and_triggers_are_not_mixed_up() {
            assert_eq!(
                named(gilrs::Button::LeftTrigger),
                Some(Button::LeftShoulder)
            );
            assert_eq!(
                named(gilrs::Button::LeftTrigger2),
                Some(Button::LeftTrigger)
            );
            assert_eq!(
                named(gilrs::Button::RightTrigger2),
                Some(Button::RightTrigger)
            );
            assert_eq!(named(gilrs::Button::Mode), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAD: usize = 0;

    #[test]
    fn every_button_does_one_thing() {
        let now = Instant::now();
        for (button, act) in [
            (Button::LeftTrigger, Act::Left),
            (Button::RightTrigger, Act::Right),
            (Button::StickLeft, Act::Left),
            (Button::StickRight, Act::Right),
            (Button::StickUp, Act::Up),
            (Button::StickDown, Act::Down),
            (Button::Right, Act::Stars(2)),
            (Button::Down, Act::Stars(3)),
            (Button::Left, Act::Stars(4)),
            (Button::Up, Act::Stars(5)),
            (Button::South, Act::Enter),
            (Button::East, Act::Back),
            (Button::West, Act::Reject),
            (Button::North, Act::Pin),
            (Button::LeftShoulder, Act::Compare),
            (Button::RightShoulder, Act::Grid),
            (Button::Select, Act::Undo),
            (Button::Start, Act::Menu),
        ] {
            let mut buttons = Buttons::default();
            // Whatever else is held: no button changes another.
            buttons.press(PAD, Button::LeftShoulder, now);
            buttons.release(PAD, Button::LeftShoulder);
            buttons.press(1, Button::LeftTrigger, now);
            assert_eq!(buttons.press(PAD, button, now), Some(act), "{button:?}");
            assert_eq!(buttons.press(PAD, button, now), None, "held: once");
            buttons.release(PAD, button);
            assert_eq!(buttons.press(PAD, button, now), Some(act), "again");
        }
    }

    #[test]
    fn the_left_stick_is_four_buttons() {
        assert_eq!(stick_button(0.5, 0.0, None), None);
        assert_eq!(stick_button(0.7, 0.3, None), Some(Button::StickRight));
        assert_eq!(stick_button(-0.7, 0.3, None), Some(Button::StickLeft));
        assert_eq!(stick_button(0.3, 0.8, None), Some(Button::StickUp));
        assert_eq!(stick_button(0.3, -0.8, None), Some(Button::StickDown));
        // It stays held a little below, and while the other axis overtakes it.
        let right = Some(Button::StickRight);
        assert_eq!(stick_button(0.5, 0.7, right), right);
        assert_eq!(stick_button(0.3, 0.0, right), None);
    }

    #[test]
    fn the_right_stick_rests_in_its_middle() {
        assert_eq!(look(0.1, -0.15), [0.0, 0.0]);
        assert_eq!(look(1.0, 0.0), [1.0, 0.0]);
        let [x, y] = look(-0.6, 0.0);
        assert!(x < 0.0 && x > -0.5 && y == 0.0, "slower when near: {x}");
    }

    #[test]
    fn a_held_direction_repeats_and_nothing_else_does() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        assert_eq!(
            buttons.press(PAD, Button::RightTrigger, start),
            Some(Act::Right)
        );
        assert_eq!(buttons.repeated(start), None);
        let due = start + REPEAT_AFTER;
        assert_eq!(buttons.next_repeat(start), Some(REPEAT_AFTER));
        assert_eq!(buttons.repeated(due), Some(Act::Right));
        assert_eq!(buttons.repeated(due), None, "not before the next beat");
        // A frame that took two seconds is one step, not thirty.
        let late = due + Duration::from_secs(2);
        assert_eq!(buttons.repeated(late), Some(Act::Right));
        assert_eq!(buttons.repeated(late), None);
        // Another button ends it, and so do letting go, unplugging and losing the focus.
        buttons.press(PAD, Button::North, late);
        assert_eq!(buttons.next_repeat(late), None);
        for end in [
            (|b: &mut Buttons| b.release(PAD, Button::LeftTrigger)) as fn(&mut Buttons),
            |b| b.forget(PAD),
            Buttons::clear,
        ] {
            buttons.clear();
            buttons.press(PAD, Button::LeftTrigger, late);
            assert!(buttons.next_repeat(late).is_some());
            end(&mut buttons);
            assert_eq!(buttons.repeated(late + REPEAT_AFTER), None);
        }
        // A release of a button never seen going down is nothing.
        buttons.release(7, Button::LeftTrigger);
    }
}
