//! After a run that ended badly (`crashlog::last_run`): a card at the next start that says so,
//! and the aesthetics models on the CPU when they ran on the graphics card then – for this run,
//! and for good after the second time (*Settings ▸ AI models ▸ AI rating on the processor*).
//! A run only killed (Task Manager, a shutdown) noted nothing and gets no card.

use std::sync::atomic::Ordering;

use crate::crashlog::LastRun;
use crate::db::Db;
use crate::i18n;

use super::CernoApp;
use super::menu::ConfirmAction;

/// The switch in *Settings ▸ AI models*.
pub(super) const ON_CPU: &str = "analysis_cpu";
/// Runs in a row that ended badly while the models ran on the card.
const GPU_CRASHES: &str = "gpu_crashes";
/// After this many, the models stay on the CPU.
const CRASHES_FOR_CPU: u32 = 2;
/// The card quotes this much of the last message.
const MESSAGE_MAX: usize = 240;

/// What the card says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// A crash, nothing of the models.
    Crash,
    /// The models ran on the card: this run keeps them on the CPU.
    GpuThisRun,
    /// … for the second time: they stay there.
    GpuAlways,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Crashed {
    pub kind: Kind,
    /// The last panic or native crash the run noted.
    pub message: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Crash {
    /// The switch: the models always on the CPU.
    pub on_cpu: bool,
    /// The card, until it can show.
    waiting: Option<Crashed>,
    /// The card open now.
    pub shown: Option<Crashed>,
}

/// The card for `last`, and how many bad ends with the models on the card there are now.
/// Without anything noted – no crash, no models on the card – no card.
pub(super) fn judge(last: &LastRun, gpu_crashes: u32, on_cpu: bool) -> Option<(Crashed, u32)> {
    let message = last.crash.as_ref().map(|m| shorten(m));
    if last.gpu && !on_cpu {
        let count = gpu_crashes + 1;
        let kind = if count >= CRASHES_FOR_CPU {
            Kind::GpuAlways
        } else {
            Kind::GpuThisRun
        };
        return Some((Crashed { kind, message }, count));
    }
    message.map(|message| {
        (
            Crashed {
                kind: Kind::Crash,
                message: Some(message),
            },
            gpu_crashes,
        )
    })
}

fn shorten(message: &str) -> String {
    match message.char_indices().nth(MESSAGE_MAX) {
        Some((at, _)) => format!("{} …", &message[..at]),
        None => message.to_owned(),
    }
}

impl Crash {
    /// The switch, and the card when the run before ended badly; sets where the models run in
    /// this one.
    pub(super) fn restore(db: &Db, last: Option<&LastRun>) -> Self {
        let mut on_cpu = db.setting(ON_CPU).as_deref() == Some("1");
        let before = db
            .setting(GPU_CRASHES)
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        let judged = last.and_then(|last| judge(last, before, on_cpu));
        if let Some((crashed, count)) = &judged {
            if *count != before {
                db.put_setting(GPU_CRASHES, &count.to_string());
            }
            if crashed.kind == Kind::GpuAlways {
                db.put_flag(ON_CPU, true);
                on_cpu = true;
            }
        }
        let this_run = on_cpu
            || judged
                .as_ref()
                .is_some_and(|(crashed, _)| crashed.kind == Kind::GpuThisRun);
        crate::gpu::ANALYSIS_ON_CPU.store(this_run, Ordering::Relaxed);
        Self {
            on_cpu,
            waiting: judged.map(|(crashed, _)| crashed),
            shown: None,
        }
    }

    /// The card's text.
    pub(super) fn text(crashed: &Crashed) -> String {
        let t = i18n::t();
        let mut text = match crashed.kind {
            Kind::Crash => t.crash_text,
            Kind::GpuThisRun => t.crash_gpu,
            Kind::GpuAlways => t.crash_gpu_always,
        }
        .to_owned();
        if let Some(message) = &crashed.message {
            text.push_str("\n\n");
            text.push_str(&(t.crash_last)(message));
        }
        text.push_str("\n\n");
        text.push_str(t.crash_where);
        text
    }
}

impl CernoApp {
    /// Each frame: the card once the window shows and nothing else is open.
    pub(super) fn ask_about_crash(&mut self) {
        if self.crash.waiting.is_none()
            || !self.startup.logged_first_frame
            || self.layer.is_open()
            || self.modal_open()
            || self.edits.session.is_some()
        {
            return;
        }
        self.crash.shown = self.crash.waiting.take();
        self.ask(ConfirmAction::Crashed, None);
    }

    /// The card's first button: this run's CPU kept for good, or the data folder.
    pub(super) fn answer_crash(&mut self, ctx: &eframe::egui::Context) {
        match self.crash.shown.take().map(|c| c.kind) {
            Some(Kind::GpuThisRun) => {
                self.crash.on_cpu = true;
                self.db.put_flag(ON_CPU, true);
            }
            _ => self.click(ctx, super::command::Command::OpenDataFolder),
        }
    }

    /// *Settings ▸ AI models ▸ AI rating on the processor*. Models already loaded keep their
    /// place until the next start.
    pub(super) fn toggle_analysis_cpu(&mut self) {
        self.crash.on_cpu = !self.crash.on_cpu;
        self.db.put_flag(ON_CPU, self.crash.on_cpu);
        if !self.crash.on_cpu {
            self.db.put_setting(GPU_CRASHES, "0");
        }
        crate::gpu::ANALYSIS_ON_CPU.store(self.crash.on_cpu, Ordering::Relaxed);
    }

    /// At a clean exit: the models ran on the card without a crash, so the count starts over.
    pub(super) fn crash_clean_exit(&self) {
        if crate::crashlog::gpu_noted() {
            self.db.put_setting(GPU_CRASHES, "0");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(gpu: bool, crash: Option<&str>) -> LastRun {
        LastRun {
            gpu,
            crash: crash.map(str::to_owned),
        }
    }

    #[test]
    fn a_run_only_killed_gets_no_card() {
        assert_eq!(judge(&last(false, None), 0, false), None);
    }

    #[test]
    fn a_crash_is_named_with_its_message() {
        let (card, count) = judge(&last(false, Some("boom")), 1, false).unwrap();
        assert_eq!(card.kind, Kind::Crash);
        assert_eq!(card.message.as_deref(), Some("boom"));
        assert_eq!(count, 1, "not the card's doing");
    }

    #[test]
    fn the_models_on_the_card_go_to_the_cpu_and_stay_there_the_second_time() {
        let (card, count) = judge(&last(true, None), 0, false).unwrap();
        assert_eq!((card.kind, count), (Kind::GpuThisRun, 1));
        let (card, count) = judge(&last(true, Some("x")), 1, false).unwrap();
        assert_eq!((card.kind, count), (Kind::GpuAlways, 2));
        // Already on the CPU: the card can't have been the cause.
        let (card, _) = judge(&last(true, Some("x")), 2, true).unwrap();
        assert_eq!(card.kind, Kind::Crash);
    }

    #[test]
    fn a_long_message_is_cut() {
        let long = "ä".repeat(MESSAGE_MAX + 10);
        let (card, _) = judge(&last(false, Some(&long)), 0, false).unwrap();
        let message = card.message.unwrap();
        assert!(message.ends_with(" …"));
        assert_eq!(message.chars().count(), MESSAGE_MAX + 2);
    }

    #[test]
    fn the_switch_and_the_count_are_kept() {
        let db = Db::open_in_memory().unwrap();
        let crash = Crash::restore(&db, Some(&last(true, None)));
        assert_eq!(crash.waiting.map(|c| c.kind), Some(Kind::GpuThisRun));
        assert!(!crash.on_cpu);
        let crash = Crash::restore(&db, Some(&last(true, None)));
        assert_eq!(crash.waiting.map(|c| c.kind), Some(Kind::GpuAlways));
        assert!(crash.on_cpu);
        assert_eq!(db.setting(ON_CPU).as_deref(), Some("1"));
        crate::gpu::ANALYSIS_ON_CPU.store(false, Ordering::Relaxed);
    }
}
