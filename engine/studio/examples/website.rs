//! Generate the site index and example covers from the release renderer.
use forma_studio::{library::website_index, Studio};
use std::fs;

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
    for (name, show) in [
        ("reel", Studio::show_reel as fn(&mut Studio)),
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
