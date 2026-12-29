//! The photo show: photos and videos to music, cut on its bars. The music sets the length;
//! `beats` finds its bars, `plan` lays the photos on them, `draw` says where each picture is
//! at a moment.

pub mod beats;
pub mod builtin;
pub mod draw;
pub mod library;
pub mod music;
pub mod plan;
pub mod stage;

/// How the pictures follow each other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    /// Long cross-fades, slowly closer.
    Still,
    /// Hard cuts on the bar, portraits side by side.
    #[default]
    Clear,
    /// The photos pass by as a band.
    Glide,
    /// Two or three photos build up together.
    Layers,
    /// Cuts on the beats.
    Pulse,
}

impl Style {
    pub const ALL: [Style; 5] = [
        Style::Still,
        Style::Clear,
        Style::Glide,
        Style::Layers,
        Style::Pulse,
    ];

    /// As the settings keep it.
    pub fn id(self) -> &'static str {
        match self {
            Style::Still => "still",
            Style::Clear => "clear",
            Style::Glide => "glide",
            Style::Layers => "layers",
            Style::Pulse => "pulse",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.id() == id)
    }
}
