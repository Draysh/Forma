//! Portable color roles for a control tree. All colors are opaque sRGB.
//! Supply the actual composited background when drawing over artwork.
//! If it varies across the label, put the label on a known opaque surface.
use crate::{contrast, Ink, Theme};

/// Name, dark theme selection and light theme selection.
pub const ACCENTS: [(&str, Ink, Ink); 8] = [
    ("Crimson", 0xff1744, 0xce0036),
    ("Ice", 0x22bfff, 0x006cb0),
    ("Mint", 0x00e597, 0x007452),
    ("Lime", 0xbcf424, 0x536e00),
    ("Peach", 0xff812e, 0xb44200),
    ("Rose", 0xff4595, 0xc30060),
    ("Neutral", 0xf4f4f4, 0x24242a),
    ("Iris", 0x9683ff, 0x6141d6),
];

pub const TEXT_CONTRAST: f32 = 4.5;
pub const CONTROL_CONTRAST: f32 = 3.;
/// Stroke width and distance from the hit rectangle to its centerline, in logical pixels.
pub const FOCUS_WIDTH: f32 = 1.7;
pub const FOCUS_OFFSET: f32 = 3.;

/// Preserve an explicit host choice when it meets the target. Otherwise
/// return the more legible of black and white. For targets greater than
/// 4.5, check the resulting contrast as some backgrounds cannot meet them.
pub fn readable(preferred: Ink, background: Ink, minimum: f32) -> Ink {
    if contrast(preferred, background) >= minimum {
        preferred
    } else if contrast(0, background) >= contrast(0xffffff, background) {
        0
    } else {
        0xffffff
    }
}

/// Resolved foreground inks. Keep the original theme, including the
/// selected accent, for fills. Resolve again whenever a host changes a fill.
///
/// ```
/// use forma_engine::{contrast, tokens::Palette, Theme};
/// let theme = Theme { paper: 0xffecd6, ..Theme::default() };
/// let palette = Palette::from(theme);
/// assert!(contrast(palette.background_ink, theme.paper) >= 4.5);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Palette {
    /// Primary text over Theme::paper.
    pub background_ink: Ink,
    /// Primary text over Theme::face.
    pub surface_ink: Ink,
    /// Primary text over Theme::well.
    pub well_ink: Ink,
    /// Text over a fill of Theme::accent.
    pub primary_ink: Ink,
    /// Secondary text over Theme::paper.
    pub secondary: Ink,
    /// Text in the accent color over Theme::paper.
    pub accent_text: Ink,
    /// Focus ring against Theme::paper.
    pub focus: Ink,
    /// Essential control outline against Theme::paper.
    pub boundary: Ink,
}

impl From<Theme> for Palette {
    fn from(theme: Theme) -> Self {
        Self::with_accent_ink(theme, theme.paper)
    }
}

impl Palette {
    /// Override the preferred text color on the accent fill. Override
    /// individual backgrounds, text, or accents through the supplied theme.
    pub fn with_accent_ink(theme: Theme, accent_ink: Ink) -> Self {
        Self {
            background_ink: readable(theme.ink, theme.paper, TEXT_CONTRAST),
            surface_ink: readable(theme.ink, theme.face, TEXT_CONTRAST),
            well_ink: readable(theme.ink, theme.well, TEXT_CONTRAST),
            primary_ink: readable(accent_ink, theme.accent, TEXT_CONTRAST),
            secondary: readable(theme.secondary, theme.paper, TEXT_CONTRAST),
            accent_text: readable(theme.accent, theme.paper, TEXT_CONTRAST),
            focus: readable(theme.accent, theme.paper, CONTROL_CONTRAST),
            boundary: readable(theme.secondary, theme.paper, CONTROL_CONTRAST),
        }
    }
}
