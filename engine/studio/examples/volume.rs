use forma_studio::Studio;
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    for (max, w) in [(255, 510), (100, 320)] {
        s.show_volume(max);
        s.resize(w as f32, 2.);
        s.render(2.);
        s.image.save_png(format!("proof/volume-{w}.png")).unwrap();
    }
}
