//! About Cerno, the settings' last section (`I`): version, licence, where to report a problem or
//! suggest an idea.

use eframe::egui::{FontId, Grid, Hyperlink, Label, RichText, Ui, vec2};

use crate::i18n;
use crate::theme::{self, text, tokens};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const COPYRIGHT: &str = concat!("© 2026 ", env!("CARGO_PKG_AUTHORS"));

/// About Cerno: what it is, version, copyright, licence and source; where to report a problem
/// or suggest an idea – a GitHub issue with version and system filled in, never a path or a
/// photo's name – and the third parties. The links only open the browser; Cerno sends nothing.
pub(super) fn about(ui: &mut Ui) {
    let t = i18n::t();
    let body = |text: &str, color| {
        RichText::new(i18n::keep_together(text))
            .font(FontId::proportional(text::BODY))
            .color(color)
    };
    let paragraph = |ui: &mut Ui, text: &str| ui.add(Label::new(body(text, tokens::TEXT)).wrap());
    let heading = |ui: &mut Ui, title: &str| {
        ui.add_space(14.0);
        ui.label(theme::overline(title));
    };
    ui.spacing_mut().item_spacing.y = 6.0;
    paragraph(ui, t.about_intro);
    ui.add_space(8.0);
    Grid::new("about-facts")
        .num_columns(2)
        .spacing(vec2(24.0, 6.0))
        .show(ui, |ui| {
            for (label, value) in [
                (t.about_version, VERSION),
                ("Copyright", COPYRIGHT),
                (t.about_license, env!("CARGO_PKG_LICENSE")),
            ] {
                ui.label(body(label, tokens::MUTED));
                ui.label(body(value, tokens::TEXT));
                ui.end_row();
            }
            ui.label(body(t.about_source, tokens::MUTED));
            ui.add(link(REPOSITORY.trim_start_matches("https://"), REPOSITORY));
            ui.end_row();
        });

    heading(ui, t.about_bugs);
    paragraph(ui, t.about_bugs_text);
    let report = issue_url("bug_report.yml", VERSION, &crate::system::name());
    ui.add(link(t.about_bug_link, &report));

    heading(ui, t.about_wishes);
    paragraph(ui, t.about_wishes_text);
    let wish = issue_url("feature_request.yml", VERSION, &crate::system::name());
    ui.add(link(t.about_wish_link, &wish));

    heading(ui, t.about_third_party);
    paragraph(ui, t.about_third_party_text);
    ui.add(link(t.about_third_party_link, &third_party_url(VERSION)));
}

/// A link that opens in the browser, in the accent colour (interaction) so it reads as one.
pub(super) fn link(label: &str, url: &str) -> Hyperlink {
    Hyperlink::from_label_and_url(
        RichText::new(label)
            .font(FontId::proportional(text::BODY))
            .color(tokens::ACCENT),
        url,
    )
    .open_in_new_tab(true)
}

/// A new GitHub issue from one of the repository's forms, with the version and the system
/// filled in (the forms' field ids).
fn issue_url(template: &str, version: &str, system: &str) -> String {
    format!(
        "{REPOSITORY}/issues/new?template={template}&version={}&os={}",
        encode(version),
        encode(system)
    )
}

/// The list of third parties as it was for this version.
fn third_party_url(version: &str) -> String {
    format!("{REPOSITORY}/blob/v{version}/THIRD_PARTY.md")
}

/// Percent-encodes everything but the unreserved characters of a URL.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The forms get the version and the system – nothing else, and encoded.
    #[test]
    fn a_report_carries_version_and_system() {
        assert_eq!(
            issue_url("bug_report.yml", "1.8.1", "Ubuntu 24.04.1 LTS (x86_64)"),
            "https://github.com/fly2nbc-oss/Cerno/issues/new?template=bug_report.yml\
             &version=1.8.1&os=Ubuntu%2024.04.1%20LTS%20%28x86_64%29"
        );
        assert_eq!(encode("Ä&b=c"), "%C3%84%26b%3Dc");
        assert_eq!(
            third_party_url("1.8.1"),
            "https://github.com/fly2nbc-oss/Cerno/blob/v1.8.1/THIRD_PARTY.md"
        );
        assert!(COPYRIGHT.ends_with("fly2nbc-oss"), "{COPYRIGHT}");
    }
}
