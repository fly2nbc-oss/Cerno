//! The photo show: photos and videos to music, cut on its bars. The music sets the length;
//! `beats` finds its bars, `plan` lays the photos on them, `draw` says where each picture is
//! at a moment, `paint` paints it – in the window, or for `export` into a file.

pub mod beats;
pub mod builtin;
pub mod draw;
pub mod export;
pub mod library;
pub mod music;
pub mod paint;
pub mod plan;
pub mod stage;

/// How the pictures follow each other.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    /// Long cross-fades, slowly closer.
    Still,
    /// Each photo goes into the dark, the next one comes out of it.
    Fade,
    /// Hard cuts on the bar, portraits side by side.
    #[default]
    Clear,
    /// The photos pass by as a band.
    Glide,
    /// On the bar each photo pushes the last one off the stage.
    Push,
    /// Two or three photos build up together.
    Layers,
    /// Prints with a white edge, one laid on the other.
    Album,
    /// Cuts on the beats.
    Pulse,
}

impl Style {
    pub const ALL: [Style; 8] = [
        Style::Still,
        Style::Fade,
        Style::Clear,
        Style::Glide,
        Style::Push,
        Style::Layers,
        Style::Album,
        Style::Pulse,
    ];

    /// As the settings keep it.
    pub fn id(self) -> &'static str {
        match self {
            Style::Still => "still",
            Style::Fade => "fade",
            Style::Clear => "clear",
            Style::Glide => "glide",
            Style::Push => "push",
            Style::Layers => "layers",
            Style::Album => "album",
            Style::Pulse => "pulse",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.id() == id)
    }
}

/// The computer stays awake while it lives; it belongs to the thread that made it.
pub struct Awake;

impl Awake {
    /// … and the display stays on.
    pub fn showing() -> Self {
        Self::set(true)
    }

    #[cfg_attr(not(feature = "video"), allow(dead_code))]
    pub fn working() -> Self {
        Self::set(false)
    }

    fn set(display: bool) -> Self {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::*;
            let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
            if display {
                flags |= ES_DISPLAY_REQUIRED;
            }
            // SAFETY: only sets this thread's flags, taken back in `drop` on the same thread.
            unsafe {
                SetThreadExecutionState(flags);
            }
        }
        #[cfg(not(windows))]
        let _ = display;
        Self
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::*;
            // SAFETY: as in `set`.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}
