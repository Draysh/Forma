//! Platform-independent controls, animation and drawing for Forma.
mod motion;
mod paint;
pub use motion::*;
pub use paint::*;
mod controls;
pub use controls::*;

/// RGBA surface for consumers that do not need a separate renderer dependency.
pub use tiny_skia::Pixmap as Surface;

mod material;
pub use material::Finish;

mod icons;
mod pixel;
pub use pixel::Glyph;

mod fields;
pub use fields::*;

mod kitten;
pub use kitten::Kitten;

mod collection;
pub use collection::{ChoiceStyle, Month, YearMonth};
mod display;
pub use display::*;
mod data;
mod glass;
pub use glass::Layer;

mod volume;
pub use volume::Volume;

mod countdown;
pub use countdown::Countdown;

mod time;
pub use time::time_change;

mod commands;
pub use commands::{Command, CommandMenu};

mod color;
pub use color::{contrast, ColorPicker};

mod appearance;
pub use appearance::{Appearance, Material};

mod layout;
pub use layout::{Align, Density, Track};
mod application;
pub use application::{ControlState, Draft, Overlays, ScrollArea, Shortcut, Tooltip};

mod desktop;
pub use desktop::{History, Hotkey, IntegerField, SplitPane, Toast};

/// Shared clip selection, frame editing, controls and PCM mixing.
pub mod media;

mod design;
pub use design::{Corners, Design, Optics, StatusColors, TypeSize};
