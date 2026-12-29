//! Confirmation card for the downloads, for the two actions that cannot be undone (resetting
//! For you, deleting the models) and for the first start's question about the update check.
//! Enter confirms, Esc cancels. It replaces the system message boxes, which appeared light in
//! the dark window and blocked it.

use eframe::egui::{Context, FontId, Id, Key, Label, Modifiers, Rect, RichText};

use crate::i18n;
use crate::theme::{self, text, tokens};
use crate::ui::modal;

pub struct Confirm<'a> {
    pub title: &'a str,
    pub text: String,
    pub confirm: &'a str,
    /// The other button: *Cancel*, or *No* where the card asks a question.
    pub cancel: &'a str,
    /// The confirm button in the error colour (the action deletes something).
    pub danger: bool,
}

/// `Some(true)` confirmed, `Some(false)` cancelled, `None` while it waits. Enter counts from
/// the card's second frame on: a card that opens by itself (the index found damage) must not
/// take an Enter meant for whatever was open before it.
pub fn show(ctx: &Context, window: Rect, confirm: &Confirm<'_>) -> Option<bool> {
    let (enter, escape) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::NONE, Key::Enter),
            i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    let seen_id = Id::unique("confirm-seen");
    let pass = ctx.cumulative_pass_nr();
    let seen = ctx
        .data(|d| d.get_temp::<u64>(seen_id))
        .is_some_and(|last| last + 1 >= pass);
    ctx.data_mut(|d| d.insert_temp(seen_id, pass));
    let enter = enter && seen;
    let modal = modal::show(ctx, window, Id::unique("confirm"), 460.0, |ui| {
        ui.label(
            RichText::new(confirm.title)
                .font(theme::strong(text::VALUE))
                .color(tokens::TEXT),
        );
        ui.add_space(12.0);
        ui.add(
            Label::new(
                RichText::new(i18n::keep_together(&confirm.text))
                    .font(FontId::proportional(text::BODY))
                    .color(tokens::TEXT),
            )
            .wrap(),
        );
        ui.add_space(24.0);
        let mut answer = None;
        modal::buttons(ui, |ui| {
            let yes = if confirm.danger {
                theme::danger_button(confirm.confirm)
            } else {
                theme::primary_button(confirm.confirm)
            };
            if ui.add(yes).clicked() {
                answer = Some(true);
            }
            if ui
                .add(theme::secondary_button(confirm.cancel).min_width(100.0))
                .clicked()
            {
                answer = Some(false);
            }
        });
        answer
    });
    if enter {
        return Some(true);
    }
    if escape || modal.outside {
        return Some(false);
    }
    modal.inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, RawInput, pos2, vec2};

    fn answer(key: Key) -> Option<bool> {
        let ctx = crate::theme::test_context();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0));
        let confirm = Confirm {
            title: "Delete?",
            text: "Gone for good.".into(),
            confirm: "Delete",
            cancel: "Cancel",
            danger: true,
        };
        let frame = |events: Vec<Event>| {
            let mut result = None;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(window),
                    events,
                    ..Default::default()
                },
                |ui| result = show(ui.ctx(), window, &confirm),
            );
            output.textures_delta.clear();
            result
        };
        let press = Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        if key == Key::Enter {
            assert_eq!(
                frame(vec![press.clone()]),
                None,
                "not in the card's first frame"
            );
        } else {
            frame(Vec::new());
        }
        frame(vec![press])
    }

    #[test]
    fn enter_confirms_and_escape_cancels() {
        assert_eq!(answer(Key::Enter), Some(true));
        assert_eq!(answer(Key::Escape), Some(false));
        assert_eq!(answer(Key::A), None);
    }

    /// A card is as high as what it says, not as the window: the buttons are its last line.
    #[test]
    fn the_card_ends_below_its_buttons() {
        let ctx = crate::theme::test_context();
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0));
        let confirm = Confirm {
            title: "Delete?",
            text: "Gone for good.".into(),
            confirm: "Delete",
            cancel: "Cancel",
            danger: true,
        };
        for _ in 0..4 {
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(window),
                    ..Default::default()
                },
                |ui| {
                    show(ui.ctx(), window, &confirm);
                },
            );
            output.textures_delta.clear();
        }
        let height = ctx
            .data(|d| d.get_temp::<f32>(Id::unique("confirm").with("height")))
            .expect("measured");
        assert!((60.0..160.0).contains(&height), "{height}");
    }
}
