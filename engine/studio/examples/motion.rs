//! Pipe release frames into FFmpeg. All changes go through the public input handlers.
use forma_studio::{id::*, Studio};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    scene.show_keyboard(true);
    scene.resize(560., 2.);
    scene.render(0.);
    let mut out = io::stdout().lock();
    for frame in 0..540 {
        for (start, hold, i) in [
            (25, 11, 0),
            (44, 12, 1),
            (57, 12, 2),
            (67, 18, 3),
            (139, 18, 1),
            (157, 13, 2),
            (234, 16, 0),
            (241, 24, 1),
            (300, 14, 2),
            (379, 13, 3),
            (392, 9, 2),
            (401, 10, 1),
            (413, 13, 0),
            (476, 14, 1),
        ] {
            if frame == start {
                scene.key(KEY + i, true);
            }
            if frame == start + hold {
                scene.key(KEY + i, false);
            }
        }
        for (start, id) in [
            (105, PRESET + 2),
            (281, LIGHTS),
            (332, LIGHTS),
            (353, PRESET),
            (449, RESET),
        ] {
            if frame == start {
                scene.key(id, true)
            }
            if frame == start + 7 {
                scene.key(id, false)
            }
        }
        if (194..=221).contains(&frame) {
            let t = (frame - 194) as f32 / 27.;
            let track = scene.ui.hit(TRAVEL).unwrap().rect;
            let unit = 0.75 + 0.25 * t * t * (3. - 2. * t);
            let phase = match frame {
                194 => 1,
                221 => 2,
                _ => 0,
            };
            scene.pointer(phase, track.x + 13. + (track.w - 26.) * unit, track.cy());
        }
        if frame == 222 {
            scene.pointer(0, 0., 0.);
        }
        scene.render(1. / 60.);
        out.write_all(scene.image.data())?;
    }
    Ok(())
}
