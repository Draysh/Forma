//! Generate the site index and example covers from the release renderer.
use forma_engine::Glyph;
use forma_studio::{library::website_index, Studio};
use std::fs;

fn icon(g: Glyph) -> serde_json::Value {
    let detail = g.detail_frame(0);
    let rows = detail
        .as_ref()
        .map_or_else(|| g.grid(), |grid| grid.as_slice());
    let frames: Vec<_> = (1..Glyph::MOTION_STEPS)
        .map(|t| g.detail_frame(t).unwrap_or_else(|| g.motion_frame(t)))
        .collect();
    let inset = if detail.is_some() {
        0
    } else {
        Glyph::FRAME_INSET
    };
    let mut icon = serde_json::json!({
        "id": g.id().unwrap(),
        "name": g.rust_name().unwrap(),
        "direction": "fixed",
        "viewBox": g.view_box(),
        "bounds": g.ink_bounds().expect("named icon has visible ink"),
        "baseline": g.baseline(),
        "rows": rows, "frames": frames, "inset": inset
    });
    if let Some((fill, stroke, width)) = g.vector_paths() {
        let poses: Vec<_> = (1..Glyph::MOTION_STEPS)
            .map(|step| g.vector_pose(step))
            .collect();
        icon["vector"] = serde_json::json!({
            "fill": fill, "stroke": stroke, "width": width, "poses": poses
        });
    }
    icon
}

fn write_icons() {
    let families: Vec<_> = Glyph::FAMILIES
        .iter()
        .map(|(family, marks)| {
            let icons: Vec<_> = marks.iter().copied().map(icon).collect();
            serde_json::json!({"family":family, "icons":icons, "stepMs":Glyph::STEP_MS})
        })
        .collect();
    let reading_order: Vec<_> = Glyph::READING_ORDER
        .iter()
        .map(|&(action, ltr, rtl)| {
            serde_json::json!({"action":action, "ltr":ltr.id().unwrap(), "rtl":rtl.id().unwrap()})
        })
        .collect();
    let manifest = serde_json::json!({
        "schema": 1,
        "missing": Glyph::MISSING.id().unwrap(),
        "readingOrder": reading_order,
        "families": families
    });
    let json = serde_json::to_string(&manifest).unwrap();
    fs::write("site/icons.json", &json).unwrap();
    fs::write(
        "site/icons.js",
        format!(
            "export const inventory = {json}\nexport default inventory.families\n{}",
            include_str!("icons.mjs")
        ),
    )
    .unwrap();
}

fn main() {
    fs::create_dir_all("site").unwrap();
    write_icons();
    if std::env::args().nth(1).as_deref() == Some("--icons-only") {
        return;
    }
    let groups = website_index();
    let count: usize = groups
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["items"].as_array().unwrap().len())
        .sum();
    println!("{count} live examples");
    fs::create_dir_all("site/covers").unwrap();
    fs::write("site/catalog.json", serde_json::to_string(&groups).unwrap()).unwrap();
    for (name, show) in [
        ("reel", Studio::show_reel as fn(&mut Studio)),
        ("cutroom", Studio::show_player),
        ("clips", |s| {
            s.show_player();
            s.apply(forma_engine::Action::Activate(
                forma_studio::reel::cutroom::GALLERY,
            ));
        }),
        ("system", Studio::show_system),
        ("postcards", Studio::show_postcards),
        ("nightfall", Studio::show_nightfall),
        ("focus", Studio::show_focus),
        ("accent", Studio::show_accent),
        ("theme", Studio::show_designer),
        ("quiet", Studio::show_quiet),
        ("components", Studio::show_components),
        ("materials", Studio::show_materials),
        ("keyboard", |s| s.show_keyboard(true)),
        ("controls", |s| s.show_comparison(true)),
    ] {
        let mut s = Studio::default();
        if matches!(name, "components" | "keyboard") {
            s.show_couture_library(0);
        }
        s.set_liquid(true);
        show(&mut s);
        s.resize_viewport(1120., 720., 0.75);
        s.render(3.);
        s.image.save_png(format!("site/covers/{name}.png")).unwrap();
    }
}
