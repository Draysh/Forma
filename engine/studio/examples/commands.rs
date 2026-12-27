use forma_engine::Action;
use forma_studio::{commands::*, id, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_library(12);
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    s.toggle_commands();
    for w in [1280, 390, 300, 639] {
        s.resize_viewport(w as f32, if w == 639 { 1309. } else { 840. }, 1.);
        s.components.library.viewport = Some((0., if w == 639 { 1309. } else { 840. }));
        s.render(2.);
        s.image.save_png(format!("proof/commands-{w}.png")).unwrap();
    }
    s.resize_viewport(1120., 720., 1.);
    s.components.library.viewport = Some((0., 720.));
    s.command_step(1);
    s.render(2.);
    s.image.save_png("proof/commands-night.png").unwrap();
    s.cancel();
    s.apply(Action::Activate(id::THEME));
    s.toggle_commands();
    s.command_step(3);
    s.render(2.);
    s.image.save_png("proof/commands-light.png").unwrap();
    s.components.field(QUERY).unwrap().replace("time picker");
    s.render(2.);
    s.image.save_png("proof/commands-filter.png").unwrap();
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.components.library.viewport = Some((0., 720.));
    s.render(2.);
    for frame in 0..720 {
        match frame {
            22 | 450 => s.toggle_commands(),
            100 | 165 | 213 => s.command_step(1),
            355 | 600 => s.submit_field(QUERY),
            _ => {}
        }
        for (start, query) in [(269, "quiet"), (507, "focus")] {
            for (i, c) in query.chars().enumerate() {
                if frame == start + i * 7 {
                    s.components.field(QUERY).unwrap().replace(&c.to_string());
                }
            }
        }
        s.focus.sync(frame as f64 / 60.);
        s.render(1. / 60.);
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
