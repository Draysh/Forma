//! Export the same design defaults to offline JSON and standalone Qt Quick.
use forma_engine::{
    tokens::{Palette, ACCENTS, CONTROL_CONTRAST, FOCUS_OFFSET, FOCUS_WIDTH, TEXT_CONTRAST},
    Design, Ink, MotionTokens, Spring, Theme,
};
use serde_json::{json, Value};
use std::fs;

fn color(value: Ink) -> String {
    format!("#{value:06X}")
}

fn theme(light: bool) -> Value {
    let (_, dark, day) = ACCENTS[0];
    let t = Theme::new(light, if light { day } else { dark });
    let p = Palette::from(t);
    json!({
        "background": color(t.paper), "surface": color(t.face), "well": color(t.well),
        "foreground": color(t.ink), "muted": color(t.secondary),
        "accent": color(t.accent), "accentInk": color(t.paper),
        "backgroundInk": color(p.background_ink), "surfaceInk": color(p.surface_ink),
        "wellInk": color(p.well_ink), "primaryInk": color(p.primary_ink),
        "secondary": color(p.secondary), "accentText": color(p.accent_text),
        "focus": color(p.focus), "boundary": color(p.boundary),
    })
}

fn spring(s: Spring) -> Value {
    json!({"stiffness": s.stiffness, "damping": s.damping, "mass": 1})
}

fn catalog() -> Value {
    let design = Design::default();
    let metrics = design.compact();
    let accents = ACCENTS.map(
        |(name, dark, light)| json!({"name": name, "dark": color(dark), "light": color(light)}),
    );
    let ms = |seconds: f32| (seconds * 1000.).round() as u32;
    json!({
        "schema": 1,
        "themes": {"dark": theme(false), "light": theme(true)},
        "accents": accents,
        "contrast": {"text": TEXT_CONTRAST, "control": CONTROL_CONTRAST},
        "pairs": {
            "backgroundInk": ["background", "text"], "surfaceInk": ["surface", "text"],
            "wellInk": ["well", "text"], "primaryInk": ["accent", "text"],
            "secondary": ["background", "text"], "accentText": ["background", "text"],
            "focus": ["background", "control"], "boundary": ["background", "control"]
        },
        "focus": {"width": FOCUS_WIDTH, "offset": FOCUS_OFFSET, "radius": design.radius(11.)},
        "spacing": {"gap": design.gap(), "padding": design.padding(), "row": design.row(),
                    "iconGap": metrics.icon_gap, "popupInset": metrics.popup_inset},
        "type": {"family": "Outfit", "displayFamily": "Space Grotesk",
                 "caption": design.caption(), "label": design.label(),
                 "body": design.body(), "title": design.title()},
        "corners": {"control": metrics.control_radius, "item": metrics.item_radius,
                    "popup": metrics.popup_radius},
        "motion": {
            "iconDwellMs": ms(MotionTokens::ICON_DWELL),
            "iconRetriggerMs": ms(MotionTokens::ICON_RETRIGGER),
            "waveMs": ms(MotionTokens::WAVE),
            "sliderCrestMs": ms(MotionTokens::SLIDER_CREST),
            "glassReleaseMs": ms(MotionTokens::GLASS_RELEASE),
            "transportHopMs": ms(MotionTokens::TRANSPORT_HOP),
            "transportDelaysMs": MotionTokens::TRANSPORT_DELAYS.map(ms),
            "playPause": spring(MotionTokens::PLAY_PAUSE),
            "mediaPress": spring(MotionTokens::MEDIA_PRESS),
            "sliderPress": spring(MotionTokens::SLIDER_PRESS),
            "mute": spring(MotionTokens::MUTE)
        }
    })
}

fn main() -> std::io::Result<()> {
    let data = catalog();
    let qml = include_str!("tokens/FormaTokens.qml.in").replace("@catalog@", &data.to_string());
    fs::create_dir_all("site")?;
    fs::write("site/tokens.json", serde_json::to_string_pretty(&data)?)?;
    fs::write("site/FormaTokens.qml", qml)
}
