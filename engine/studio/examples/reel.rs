use forma_engine::Action::{Activate, Set};
use forma_studio::{reel::*, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_reel();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for (w, h) in [
        (1280, 800),
        (390, 844),
        (300, 660),
        (820, 600),
        (900, 600),
        (639, 1309),
        (1440, 900),
    ] {
        s.resize_viewport(w as f32, h as f32, 1.);
        s.render(2.);
        s.image.save_png(format!("proof/reel-{w}.png")).unwrap();
    }
    s.resize_viewport(390., 844., 1.);
    s.apply(Activate(GRID));
    s.render(2.);
    s.image.save_png("proof/reel-clips.png").unwrap();
    s.apply(Activate(GRID));
    s.resize_viewport(1120., 720., 1.25);
    s.apply(Set(IN, 38.));
    s.apply(Set(OUT, 255.));
    s.apply(Activate(SPLIT));
    s.apply(Activate(MORE));
    s.apply(Set(SHIFT, 14.));
    s.apply(Activate(MUTE + 1));
    s.render(2.);
    s.image.save_png("proof/reel-edits.png").unwrap();
    s.apply(Activate(forma_studio::id::THEME));
    s.render(2.);
    s.image.save_png("proof/reel-light.png").unwrap();
}
fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(2.);
    let mut audio = Vec::new();
    let mut at = 0;
    let mut playing = false;
    for frame in 0..960 {
        for (n, id) in [
            (12, PLAY),
            (195, PLAY),
            (380, SPLIT),
            (436, CUT),
            (483, UNDO),
            (536, MORE),
            (672, MUTE),
            (719, CHANNELS),
            (773, CLIP + 3),
            (812, PLAY),
        ] {
            if (n..=n + 9).contains(&frame) {
                let r = s.ui.hit(id).unwrap().rect;
                s.pointer(
                    if frame == n + 3 {
                        1
                    } else if frame == n + 9 {
                        2
                    } else {
                        0
                    },
                    r.cx(),
                    r.cy(),
                )
            }
            if frame == n + 12 {
                s.pointer(0, 0., 0.)
            }
        }
        for (n, id, from, to) in [
            (225, IN, 0., 0.17),
            (290, SEEK, 0.21, 0.57),
            (590, SHIFT, 0., 0.21),
        ] {
            if (n..=n + 52).contains(&frame) {
                let r = s.ui.hit(SEEK).unwrap().rect;
                let block = s.ui.hit(id).unwrap().rect;
                let v = (frame - n) as f32 / 52.;
                let a = from + (to - from) * v * v * (3. - 2. * v);
                let x = if id == SHIFT {
                    block.cx() + r.w * a
                } else {
                    r.x + r.w * a
                };
                s.pointer(
                    if n == frame {
                        1
                    } else if n + 52 == frame {
                        2
                    } else {
                        0
                    },
                    x,
                    block.cy(),
                )
            }
        }
        let n = RATE as usize / 60;
        if s.reel.transport.playing {
            if !playing {
                at = s.reel.position()
            }
            let pcm = s.reel.pcm();
            for v in &pcm[at..at + n] {
                audio.extend(v.to_le_bytes())
            }
            at += n
        } else {
            audio.resize(audio.len() + n * 4, 0)
        }
        playing = s.reel.transport.playing;
        s.render(1. / 60.);
        out.write_all(s.image.data())?;
    }
    if let Some(file) = std::env::var_os("REEL_AUDIO") {
        std::fs::write(file, audio)?
    }
    Ok(())
}
