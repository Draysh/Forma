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
        "name": format!("{g:?}"), "rows": rows, "frames": frames, "inset": inset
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

fn main() {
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
    let families: Vec<_> = Glyph::FAMILIES
        .iter()
        .map(|(family, marks)| {
            let icons: Vec<_> = marks.iter().copied().map(icon).collect();
            serde_json::json!({"family":family, "icons":icons, "stepMs":Glyph::STEP_MS})
        })
        .collect();
    fs::write(
        "site/icons.js",
        format!(
            "export default {}\n",
            serde_json::to_string(&families).unwrap()
        ),
    )
    .unwrap();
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
        s.set_liquid(true);
        show(&mut s);
        s.resize_viewport(1120., 720., 0.75);
        s.render(3.);
        s.image.save_png(format!("site/covers/{name}.png")).unwrap();
    }
}
