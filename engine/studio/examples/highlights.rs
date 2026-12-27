//! Reproducible tour using pointer input on real Liquid controls.
use forma_studio::{components::*, id, library, mixer, Studio};
use std::io::{self, Write};
fn tap(s: &mut Studio, id: u32, frame: i32, at: i32) {
    if !(at..=at + 9).contains(&frame) {
        return;
    }
    let b =
        s.ui.hit(id)
            .unwrap_or_else(|| panic!("missing {id} at {frame}"))
            .rect;
    let phase = match frame - at {
        4 => 1,
        9 => 2,
        _ => 0,
    };
    s.pointer(phase, b.cx(), b.cy());
}
fn draw(s: &mut Studio, dst: &mut [u8], x: usize) {
    s.render(1. / 60.);
    let w = s.image.width() as usize * 4;
    let top = (984 - s.image.height() as usize) / 2;
    for (out, row) in dst
        .chunks_exact_mut(1280 * 4)
        .skip(top)
        .zip(s.image.data().chunks_exact(w))
    {
        out[x * 4..x * 4 + w].copy_from_slice(row);
    }
}
fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    let mut side = Studio::default();
    let mut frame = [8, 8, 9, 255].repeat(1280 * 984);
    let mut out = io::stdout().lock();
    scene.set_liquid(true);
    scene.show_library(0);
    scene.resize(1280., 1.);
    for n in 0..1080 {
        match n {
            240 => scene.show_library(12),
            532 => scene.show_components(),
            820 => {
                scene.show_keyboard(true);
                scene.resize(512., 1.25);
                side.set_liquid(true);
                side.show_volume(100);
                side.resize(512., 1.25);
            }
            _ => {}
        }
        for (at, id) in [
            (15, 1002),
            (44, 1101),
            (76, 1202),
            (102, 1300),
            (132, 1304),
            (168, 1400),
            (196, 1500),
            (221, 1501),
            (254, 8200),
            (278, 8300),
            (302, 8400),
            (318, 8401),
            (334, 8402),
            (350, 8403),
            (366, 8404),
            (407, 8502),
            (428, 8601),
            (444, 8602),
            (464, library::REFERENCE),
            (542, START),
            (568, LOVE),
            (608, SHAPE),
            (646, OPTIONS + 1),
            (674, CHECK + 2),
            (742, PET),
            (794, CHECK),
            (836, id::KEY),
            (851, id::KEY + 1),
            (866, id::KEY + 2),
            (881, id::KEY + 3),
            (907, id::PRESET + 2),
            (1032, id::PRESET),
        ] {
            tap(&mut scene, id, n, at)
        }
        if n == 740 {
            scene.pointer(0, 0., 0.);
        }
        if n >= 532 {
            for pixel in frame.chunks_exact_mut(4) {
                pixel.copy_from_slice(&[8, 8, 9, 255])
            }
        }
        draw(&mut scene, &mut frame, 0);
        if n >= 820 {
            if (904..=965).contains(&n) {
                let b = side.ui.hit(mixer::LEVEL).unwrap().rect;
                let x = b.cx() + b.w * 0.39 * ((n - 904) as f32 * 0.091).cos();
                side.pointer(
                    if n == 904 {
                        1
                    } else if n == 965 {
                        2
                    } else {
                        0
                    },
                    x,
                    b.cy(),
                );
            }
            tap(&mut side, mixer::LEVEL + 1, n, 972);
            tap(&mut side, mixer::LEVEL + 1, n, 1020);
            draw(&mut side, &mut frame, 640);
        }
        out.write_all(&frame)?;
    }
    Ok(())
}
