//! *Settings ▸ Data ▸ Index ▸ Check and compact* from the app's side: the work runs on a thread
//! (`db::maintenance`), the row says what it does meanwhile, the outcome comes as a notice –
//! or, when the check found damage, as the card that offers the repair.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;

use crate::db::{Db, maintenance};
use crate::i18n;
use crate::ui::models::IndexRow;
use crate::ui::settings::Section;

use super::CernoApp;
use super::layer::Layer;
use super::menu::ConfirmAction;
use super::notice::Notice;

/// What the work is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Checking,
    Repairing,
}

/// How it ended.
#[derive(Debug)]
enum Outcome {
    /// Sound, copied, compacted: the size before and after.
    Compacted {
        before: u64,
        after: u64,
    },
    /// The check found problems: nothing was changed.
    Damaged(Vec<String>),
    /// Rebuilt; the tables that lost rows.
    Repaired(Vec<maintenance::Lost>),
    Failed(String),
}

#[derive(Default)]
pub(super) struct IndexCare {
    job: Option<(Step, Receiver<Outcome>)>,
    /// The work is through, its outcome waits for an open card to close.
    ready: Option<Outcome>,
    /// How many problems the last check found – for the repair card.
    pub(super) damage: usize,
}

impl CernoApp {
    /// The row in the settings' *Data*.
    pub(super) fn index_row(&self) -> IndexRow {
        let t = i18n::t();
        IndexRow {
            size: self.db.file().map(maintenance::size),
            busy: self.index_care.job.as_ref().map(|(step, _)| match step {
                Step::Checking => t.index_checking,
                Step::Repairing => t.index_repairing,
            }),
        }
    }

    /// Whether the index is being rebuilt: every change waits (`Blocked::Repairing`).
    pub(super) fn index_repairing(&self) -> bool {
        matches!(self.index_care.job, Some((Step::Repairing, _)))
    }

    /// *Check and compact*: check, and only when sound keep a copy and compact.
    pub(super) fn check_index(&mut self) {
        let Some(path) = self.db.file().map(ToOwned::to_owned) else {
            return;
        };
        if self.index_care.job.is_some() {
            return;
        }
        self.start(Step::Checking, move || {
            let problems = maintenance::check(&path)?;
            if !problems.is_empty() {
                return Ok(Outcome::Damaged(problems));
            }
            let before = maintenance::size(&path);
            maintenance::back_up(&path)?;
            maintenance::compact(&path)?;
            Ok(Outcome::Compacted {
                before,
                after: maintenance::size(&path),
            })
        });
    }

    /// *Repair* (asked for on the card): a copy first, then a new file from what can be read
    /// in the old one's place – the damaged one stays beside it.
    pub(super) fn repair_index(&mut self) {
        let Some(path) = self.db.file().map(ToOwned::to_owned) else {
            return;
        };
        if self.index_care.job.is_some() {
            return;
        }
        let db: Arc<Db> = Arc::clone(&self.db);
        self.start(Step::Repairing, move || {
            maintenance::back_up(&path)?;
            let rebuilt = path.with_file_name("cerno-rebuilt.db");
            // What the app writes while the rebuild reads is caught at the swap (CER-92).
            let mark = db.changes();
            let lost = maintenance::rebuild(&path, &rebuilt)?;
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let damaged = maintenance::damaged_name(&path, now);
            let again = db.replace_file(&rebuilt, &damaged, mark, || {
                maintenance::rebuild(&path, &rebuilt)
            })?;
            Ok(Outcome::Repaired(again.unwrap_or(lost)))
        });
    }

    fn start(
        &mut self,
        step: Step,
        work: impl FnOnce() -> anyhow::Result<Outcome> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("index-care".into())
            .spawn(move || {
                let outcome = work().unwrap_or_else(|err| Outcome::Failed(format!("{err:#}")));
                let _ = tx.send(outcome);
            });
        match spawned {
            Ok(_) => self.index_care.job = Some((step, rx)),
            Err(err) => {
                self.notice = Some(Notice::error((i18n::t().index_failed)(&err.to_string())));
            }
        }
    }

    /// Each frame: the outcome once the work is through.
    pub(super) fn poll_index_care(&mut self, ctx: &egui::Context) {
        if let Some((step, rx)) = &self.index_care.job {
            let outcome = match rx.try_recv() {
                Ok(outcome) => outcome,
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(200));
                    return;
                }
                Err(TryRecvError::Disconnected) => Outcome::Failed("the worker ended".into()),
            };
            // A new file is in place: what the app keeps of the index is read from it.
            if *step == Step::Repairing {
                self.reload_pins();
                self.load_camera_offsets();
            }
            self.index_care.job = None;
            self.index_care.ready = Some(outcome);
        }
        if self.index_care.ready.is_none() {
            return;
        }
        // Another card is open (a rename being typed, the marks not saved …): the outcome
        // waits for it, so the repair question never takes its place or its Enter.
        if !matches!(self.layer, Layer::None | Layer::Settings(_)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            return;
        }
        let Some(outcome) = self.index_care.ready.take() else {
            return;
        };
        let t = i18n::t();
        match outcome {
            Outcome::Compacted { before, after } => {
                log::info!("index: sound, compacted {before} → {after} bytes");
                self.notice = Some(Notice::hint((t.index_compacted)(
                    &i18n::size(before),
                    &i18n::size(after),
                )));
            }
            Outcome::Damaged(problems) => {
                log::warn!(
                    "index: {} problems: {}",
                    problems.len(),
                    problems.join("; ")
                );
                self.index_care.damage = problems.len();
                self.ask(ConfirmAction::RepairIndex, Some(Section::Data));
            }
            Outcome::Repaired(lost) if lost.is_empty() => {
                log::info!("index: rebuilt, nothing lost");
                self.notice = Some(Notice::hint(t.index_repaired));
            }
            Outcome::Repaired(lost) => {
                let tables = lost
                    .iter()
                    .map(|l| match l.rows {
                        Some(rows) => format!("{} ({rows})", l.table),
                        None => l.table.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                log::warn!("index: rebuilt, left behind: {tables}");
                self.notice = Some(Notice::error((t.index_repaired_lost)(&tables)));
            }
            Outcome::Failed(err) => {
                log::warn!("index maintenance: {err}");
                self.notice = Some(Notice::error((t.index_failed)(&err)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::harness::Harness;
    use eframe::egui::{Key, Modifiers};

    /// Damage found while a rename is being typed: the rename stays, an Enter in that frame is
    /// the rename's, and the repair question comes once the card is closed – where its first
    /// frame's Enter still repairs nothing.
    #[test]
    fn the_repair_question_waits_for_an_open_card() {
        let mut h = Harness::new(2);
        h.settle();
        h.press(Key::F2, Modifiers::NONE);
        assert_eq!(h.layer(), "rename");
        let (tx, rx) = mpsc::channel();
        h.app.index_care.job = Some((Step::Checking, rx));
        tx.send(Outcome::Damaged(vec!["page 3".into()])).unwrap();
        h.press(Key::Escape, Modifiers::NONE);
        assert_eq!(h.layer(), "none", "Esc closed the rename");
        h.frame(Vec::new());
        assert_eq!(h.layer(), "confirm", "the question once nothing is open");
        assert_eq!(h.app.index_care.damage, 1);

        // Damage found in the frame of an Enter: the question shows, the Enter doesn't count.
        let mut h = Harness::new(2);
        h.settle();
        let (tx, rx) = mpsc::channel();
        h.app.index_care.job = Some((Step::Checking, rx));
        tx.send(Outcome::Damaged(vec!["page 3".into()])).unwrap();
        h.press(Key::Enter, Modifiers::NONE);
        assert_eq!(h.layer(), "confirm", "not repaired by that Enter");
        assert!(h.app.index_care.job.is_none());
    }

    /// While the index is rebuilt a pin waits and says why – it would go into the old file;
    /// once the new file is in place the pins are read from it and `V` pins again (CER-92).
    #[test]
    fn nothing_is_pinned_while_the_index_is_repaired() {
        let mut h = Harness::new(2);
        h.settle();
        let first = h.app.view.paths[0].clone();
        let (tx, rx) = mpsc::channel();
        h.app.index_care.job = Some((Step::Repairing, rx));
        h.press(Key::V, Modifiers::NONE);
        assert!(!h.app.is_pinned(&first));
        assert!(h.app.db.pins().unwrap().is_empty());
        assert_eq!(
            h.app.notice.as_ref().map(|n| n.text.as_str()),
            Some(i18n::t().busy_repairing)
        );
        tx.send(Outcome::Repaired(Vec::new())).unwrap();
        h.frame(Vec::new());
        assert!(!h.app.index_repairing());
        h.press(Key::V, Modifiers::NONE);
        assert!(h.app.is_pinned(&first));
    }
}
