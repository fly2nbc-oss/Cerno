//! A gamepad for culling from the sofa (CER-93): what its buttons ask for ([`Buttons`], pure) and
//! the thread that reads it ([`Reader`], through `gilrs`). Fixed mapping, by the buttons' place;
//! the sticks do nothing. What an [`Act`] does where is the app's side (`app/gamepad.rs`).
//!
//! The thread blocks until something happens and wakes the window only for a button Cerno knows:
//! a stick that drifts, or a gamepad in use by another program, redraws nothing.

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

/// The buttons Cerno knows, by their place on the gamepad (south is `A` / `✕`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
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
    /// The trigger below the left shoulder button: held, it only ever deletes.
    LeftTrigger,
    /// *Menu* / *Options*.
    Start,
    /// *View* / *Share*.
    Select,
}

/// What a button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Left,
    Right,
    Up,
    Down,
    /// 5, 3 or 1.
    Stars(u8),
    Reject,
    Zoom,
    Compare,
    Undo,
    Back,
    /// The left trigger held, then the button that rejects.
    Delete,
}

/// What a button does pressed alone; the trigger does nothing.
fn alone(button: Button) -> Option<Act> {
    Some(match button {
        Button::Left => Act::Left,
        Button::Right => Act::Right,
        Button::Up => Act::Up,
        Button::Down => Act::Down,
        // The higher the button, the better the photo; the one on the right throws it out.
        Button::North => Act::Stars(5),
        Button::West => Act::Stars(3),
        Button::South => Act::Stars(1),
        Button::East => Act::Reject,
        Button::LeftShoulder => Act::Compare,
        Button::RightShoulder => Act::Zoom,
        Button::Start => Act::Undo,
        Button::Select => Act::Back,
        Button::LeftTrigger => return None,
    })
}

/// The buttons held on every gamepad, and the direction that repeats.
#[derive(Debug, Default)]
pub struct Buttons {
    /// Per gamepad, one bit per [`Button`]: a trigger on one doesn't change another's buttons.
    held: BTreeMap<usize, u16>,
    /// The direction held last, on which gamepad, and when it goes on.
    repeat: Option<(usize, Button, Instant)>,
}

fn bit(button: Button) -> u16 {
    1 << button as u16
}

impl Buttons {
    /// A button went down. A press while the trigger is held never does what the button does
    /// alone: it deletes, or nothing.
    pub fn press(&mut self, pad: usize, button: Button, now: Instant) -> Option<Act> {
        let held = self.held.entry(pad).or_default();
        // Down already: a held button acts once.
        if *held & bit(button) != 0 {
            return None;
        }
        *held |= bit(button);
        self.repeat = None;
        if *held & bit(Button::LeftTrigger) != 0 {
            return (button == Button::East).then_some(Act::Delete);
        }
        if matches!(
            button,
            Button::Left | Button::Right | Button::Up | Button::Down
        ) {
            self.repeat = Some((pad, button, now + REPEAT_AFTER));
        }
        alone(button)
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
        alone(*button)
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    use gilrs::{EventType, GamepadId, Gilrs, GilrsBuilder, MappingSource};

    pub(super) fn read(tx: &Sender<Event>, shared: &Shared, ctx: &egui::Context) {
        let stopped = || shared.stop.load(Ordering::Relaxed);
        while !stopped() {
            if !wait_for_a_controller(&stopped) {
                return;
            }
            // Without force feedback, which would run a thread of its own. The default filters
            // turn a D-pad reported as axes into buttons; half-pressed counts for the trigger, so
            // a trigger not quite down doesn't leave the other button acting alone.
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
                // Sticks and how far a trigger is down: nothing to redraw for.
                _ => true,
            };
            if !sent {
                return false;
            }
        }
        false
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
            assert_eq!(named(gilrs::Button::RightTrigger2), None);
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
            (Button::Left, Some(Act::Left)),
            (Button::Right, Some(Act::Right)),
            (Button::Up, Some(Act::Up)),
            (Button::Down, Some(Act::Down)),
            (Button::North, Some(Act::Stars(5))),
            (Button::West, Some(Act::Stars(3))),
            (Button::South, Some(Act::Stars(1))),
            (Button::East, Some(Act::Reject)),
            (Button::LeftShoulder, Some(Act::Compare)),
            (Button::RightShoulder, Some(Act::Zoom)),
            (Button::Start, Some(Act::Undo)),
            (Button::Select, Some(Act::Back)),
            (Button::LeftTrigger, None),
        ] {
            let mut buttons = Buttons::default();
            assert_eq!(buttons.press(PAD, button, now), act, "{button:?}");
            assert_eq!(buttons.press(PAD, button, now), None, "held: once");
            buttons.release(PAD, button);
            assert_eq!(buttons.press(PAD, button, now), act, "again");
        }
    }

    /// Deleting needs the trigger first; while it is held no button acts alone.
    #[test]
    fn only_the_trigger_and_then_the_reject_button_delete() {
        let now = Instant::now();
        let mut buttons = Buttons::default();
        buttons.press(PAD, Button::LeftTrigger, now);
        assert_eq!(buttons.press(PAD, Button::East, now), Some(Act::Delete));
        assert_eq!(buttons.press(PAD, Button::East, now), None, "held: once");
        for button in [
            Button::North,
            Button::West,
            Button::South,
            Button::Right,
            Button::Start,
            Button::Select,
            Button::LeftShoulder,
            Button::RightShoulder,
        ] {
            assert_eq!(buttons.press(PAD, button, now), None, "{button:?}");
        }
        assert_eq!(buttons.next_repeat(now), None);

        // The other way round it is a rejection, and stays one.
        let mut buttons = Buttons::default();
        assert_eq!(buttons.press(PAD, Button::East, now), Some(Act::Reject));
        assert_eq!(buttons.press(PAD, Button::LeftTrigger, now), None);
        // The trigger let go: the button acts alone again.
        buttons.release(PAD, Button::East);
        buttons.release(PAD, Button::LeftTrigger);
        assert_eq!(buttons.press(PAD, Button::East, now), Some(Act::Reject));
    }

    #[test]
    fn one_gamepads_trigger_is_not_anothers() {
        let now = Instant::now();
        let mut buttons = Buttons::default();
        buttons.press(0, Button::LeftTrigger, now);
        assert_eq!(buttons.press(1, Button::East, now), Some(Act::Reject));
        buttons.forget(0);
        assert_eq!(buttons.press(0, Button::East, now), Some(Act::Reject));
    }

    #[test]
    fn a_held_direction_repeats_and_nothing_else_does() {
        let start = Instant::now();
        let mut buttons = Buttons::default();
        assert_eq!(buttons.press(PAD, Button::Right, start), Some(Act::Right));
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
            (|b: &mut Buttons| b.release(PAD, Button::Left)) as fn(&mut Buttons),
            |b| b.forget(PAD),
            Buttons::clear,
        ] {
            buttons.clear();
            buttons.press(PAD, Button::Left, late);
            assert!(buttons.next_repeat(late).is_some());
            end(&mut buttons);
            assert_eq!(buttons.repeated(late + REPEAT_AFTER), None);
        }
        // A release of a button never seen going down is nothing.
        buttons.release(7, Button::Left);
    }
}
