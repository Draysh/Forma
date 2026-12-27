//! Portable design decisions for a window or a subtree of controls.
//! All sizes are logical pixels. Device scaling belongs to the host.
use crate::{Appearance, Controls, Density, Ink};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum TypeSize {
    Small,
    #[default]
    Regular,
    Large,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Corners {
    Crisp,
    /// Keep the native radius of each component and motion finish.
    #[default]
    Natural,
    Round,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Optics {
    Clear,
    #[default]
    Balanced,
    Frosted,
}

/// State colors remain legible independently of the brand accent.
/// Pair each with a word or icon when it carries meaning.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StatusColors {
    pub success: Ink,
    pub warning: Ink,
    pub danger: Ink,
    pub record: Ink,
}
impl StatusColors {
    pub const fn new(light: bool) -> Self {
        if light {
            Self {
                success: 0x116742,
                warning: 0x854900,
                danger: 0xb02522,
                record: 0xb31040,
            }
        } else {
            Self {
                success: 0x79e0b0,
                warning: 0xffca76,
                danger: 0xff9088,
                record: 0xff6986,
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Design {
    pub density: Density,
    pub text: TypeSize,
    pub corners: Corners,
    pub optics: Optics,
    /// Secondary gestures and celebrations. Host reduced motion always wins.
    pub playful: bool,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            density: Density::Standard,
            text: TypeSize::Regular,
            corners: Corners::Natural,
            optics: Optics::Balanced,
            playful: true,
        }
    }
}
impl Design {
    /// Apply to a controls instance before begin. No global mutable settings.
    pub fn apply(self, ui: &mut Controls, appearance: Appearance, light: bool) {
        appearance.apply(ui, light);
        ui.theme.design = self;
    }
    /// Scale a custom text size by one step, retaining a 12 px minimum.
    pub fn size(self, regular: f32) -> f32 {
        (regular
            + match self.text {
                TypeSize::Small => -1.,
                TypeSize::Regular => 0.,
                TypeSize::Large => 2.,
            })
        .max(12.)
    }
    pub fn caption(self) -> f32 {
        self.size(13.)
    }
    pub fn label(self) -> f32 {
        self.size(16.)
    }
    pub fn body(self) -> f32 {
        self.size(17.)
    }
    pub fn title(self) -> f32 {
        self.size(24.)
    }
    pub fn row(self) -> f32 {
        self.density.height()
    }
    pub fn gap(self) -> f32 {
        self.density.gap()
    }
    pub fn padding(self) -> f32 {
        self.gap() + 8.
    }
    /// Resolve once for a surface and reuse for its nested rings.
    pub fn radius(self, natural: f32) -> f32 {
        natural.max(0.)
            * match self.corners {
                Corners::Crisp => 0.52,
                Corners::Natural => 1.,
                Corners::Round => 1.65,
            }
    }
}
impl Controls {
    pub fn playful(&self) -> bool {
        self.theme.design.playful && !self.reduced
    }
}
