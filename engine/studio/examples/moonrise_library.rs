//! Render the Moonrise catalog via the shared Studio pointer and field APIs.
use forma_engine::{Action, Role};
use forma_studio::{library, Studio};
use std::io::{self, Write};
#[path = "support/cursor.rs"]
mod cursor;
fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    if std::env::args().any(|a| a == "--collection" || a == "--couture") {
        scene.show_couture_library(0)
    } else {
        scene.show_moonrise_library(0)
    }
    if std::env::args().any(|a| a == "--collection") {
        return collection(&mut scene);
    }
    if std::env::args().any(|a| a == "--selection") {
        return nocturne(&mut scene, true);
    }
    if std::env::args().any(|a| a == "--nocturne") {
        return nocturne(&mut scene, false);
    }
    if std::env::args().any(|a| a == "--vogue") {
        return vogue(&mut scene);
    }
    if std::env::args().any(|a| a == "--ranges") {
        return ranges(&mut scene);
    }
    if std::env::args().any(|a| a == "--details") {
        return details(&mut scene, false);
    }
    if std::env::args().any(|a| a == "--revisions") {
        return details(&mut scene, true);
    }
    if std::env::args().any(|a| a == "--video") {
        return tour(&mut scene);
    }
    for (width, height) in [(1280, 800), (390, 844), (300, 680), (950, 800)] {
        scene.resize_viewport(width as f32, height as f32, 1.);
        for i in 0..library::COUNT {
            scene.show_library(i);
            scene.render(2.);
            scene
                .image
                .save_png(format!("catalog-{i}-{width}.png"))
                .unwrap();
        }
        scene.apply(Action::Activate(library::BROWSE));
        scene.render(2.);
        scene.image.save_png(format!("index-{width}.png")).unwrap();
        scene.show_keyboard(true);
        scene.render(2.);
        scene
            .image
            .save_png(format!("keyboard-{width}.png"))
            .unwrap();
        scene.show_components();
        scene.render(2.);
        scene.image.save_png(format!("editor-{width}.png")).unwrap();
    }
    Ok(())
}
struct Tour<'a> {
    scene: &'a mut Studio,
    point: (f32, f32),
    crop: Option<(usize, usize)>,
    output: io::StdoutLock<'a>,
}
impl Tour<'_> {
    fn chapter(&mut self, section: usize, x: f32, y: f32) -> io::Result<()> {
        if section == library::COUNT {
            self.scene.show_components()
        } else {
            self.scene.show_library(section)
        }
        self.scene.render(0.);
        self.point = (x, y);
        self.hold(23)
    }
    fn motion(&mut self, to: (f32, f32), frames: u32, phase: u8) -> io::Result<()> {
        let (x, y) = self.point;
        for i in 1..=frames {
            let t = i as f32 / frames as f32;
            let u = t * t * t * (10. + t * (-15. + 6. * t));
            let (a, b) = (x + (to.0 - x) * u, y + (to.1 - y) * u);
            let scene = &mut self.scene;
            scene.pointer(if i == 1 { phase } else { 0 }, a, b);
            scene.render(1. / 60.);

            cursor::cursor(scene, a, b);
            let stride = scene.image.width() as usize * 4;
            if let Some((x, y)) = self.crop {
                for j in y..y + 600 {
                    let start = j * stride + x * 4;
                    self.output
                        .write_all(&scene.image.data()[start..start + 960 * 4])?;
                }
            } else {
                assert_eq!(scene.image.width(), 1600);
                let start = if scene.keyboard { 154 * stride } else { 0 };
                self.output
                    .write_all(&scene.image.data()[start..start + 1000 * stride])?;
            }
        }
        self.point = to;
        Ok(())
    }
    fn hold(&mut self, n: u32) -> io::Result<()> {
        self.motion(self.point, n, 0)
    }
    fn aim(&mut self, id: u32, x: f32, n: u32) -> io::Result<()> {
        let hit = self
            .scene
            .ui
            .hit(id)
            .unwrap_or_else(|| panic!("Missing target {id}"));
        let r = hit.rect;
        let pad =
            if matches!(hit.role, Role::Slider { .. }) && self.scene.ui.slider_step(id).is_none() {
                13.
            } else {
                0.
            };
        // Pick up the image divider and the histogram bars directly.
        let y = match id {
            3200 => r.bottom() - 52.,
            8100 => r.bottom() - 84.,
            _ => r.cy(),
        };
        self.motion((r.x + pad + x * (r.w - 2. * pad), y), n, 0)
    }
    fn click(&mut self, id: u32) -> io::Result<()> {
        self.aim(id, if id == 1500 { 0.94 } else { 0.5 }, 29)?;
        self.motion(self.point, 9, 1)?;
        self.motion(self.point, 23, 2)
    }
    fn drag(&mut self, id: u32, stops: &[f32]) -> io::Result<()> {
        self.aim(id, stops[0], 26)?;
        self.motion(self.point, 12, 1)?;
        for &x in &stops[1..] {
            self.aim(id, x, 42)?;
        }
        self.motion(self.point, 24, 2)
    }
}
fn tour(scene: &mut Studio) -> io::Result<()> {
    scene.resize_viewport(1280., 800., 1.25);
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: None,
        output: io::stdout().lock(),
    };
    f.chapter(0, 513., 466.)?;
    f.hold(27)?;
    f.click(1002)?;
    f.click(1101)?;
    f.click(1500)?;
    f.click(1500)?;
    f.click(library::NEXT)?;
    f.click(1700)?;
    f.click(1900)?;
    f.click(2001)?;
    f.hold(56)?;
    f.chapter(2, 184., 451.)?;
    f.click(2590)?;
    for n in 1..=6 {
        f.scene
            .components
            .field(2590)
            .unwrap()
            .replace(&"142857"[n - 1..n]);
        f.hold(9)?;
    }
    f.click(2700)?;
    f.chapter(3, 399., 478.)?;
    f.drag(2800, &[0.64, 0.2, 0.86])?;
    f.drag(3200, &[0.6, 0.91, 0.34])?;
    f.chapter(4, 649., 487.)?;
    f.click(3507)?;
    f.click(3518)?;
    f.click(3607)?;
    f.hold(26)?;
    f.click(3600)?;
    f.chapter(5, 230., 480.)?;
    f.click(4002)?;
    f.click(4302)?;
    f.click(4503)?;
    f.chapter(6, 425., 469.)?;
    f.click(4600)?;
    f.hold(23)?;
    f.click(4601)?;
    f.chapter(7, 323., 488.)?;
    f.click(5200)?;
    f.hold(19)?;
    f.click(5201)?;
    f.chapter(8, 393., 407.)?;
    f.click(5901)?;
    f.click(6000)?;
    f.chapter(9, 340., 486.)?;
    f.click(6401)?;
    f.click(6501)?;
    f.click(6601)?;
    f.chapter(10, 467., 480.)?;
    f.click(7100)?;
    f.click(7100)?;
    f.chapter(11, 551., 512.)?;
    f.click(8000)?;
    f.drag(8100, &[0.64, 0.18, 0.85])?;
    f.chapter(12, 1015., 490.)?;
    f.click(8403)?;
    f.click(8700)?;
    f.click(8602)?;
    // A native-resolution close-up of the key travel, glass and release.
    f.scene.show_keyboard(true);
    f.scene.resize_viewport(1600. / 2.3, 708., 2.3);
    f.point = (264., 302.);
    f.hold(22)?;
    f.click(22)?;
    f.click(12)?;
    f.click(21)?;
    f.drag(41, &[0.14, 0.82])?;
    f.click(23)?;
    f.scene.resize_viewport(1280., 800., 1.25);
    f.chapter(13, 335., 464.)?;
    f.click(8800)?;
    f.click(8900)?;
    f.chapter(14, 821., 458.)?;
    f.click(9600)?;
    f.click(9500)?;
    f.hold(44)?;
    f.chapter(15, 1070., 491.)?;
    f.click(10500)?;
    f.drag(10100, &[0.64, 0.19, 0.88])?;
    f.chapter(16, 609., 473.)?;
    f.click(10700)?;
    f.click(11000)?;
    f.chapter(library::COUNT, 496., 444.)?;
    f.click(200)?;
    f.drag(210, &[0.68, 0.25, 0.86])?;
    f.click(205)?;
    f.click(221)?;
    f.click(209)?;
    f.motion((710., 713.), 28, 0)?;
    f.hold(68)
}

// One fixed camera per shot. Both builds receive the same input IDs,
// easing and frame counts. Every close-up is rendered at capture density.
fn details(scene: &mut Studio, revisions: bool) -> io::Result<()> {
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: None,
        output: io::stdout().lock(),
    };
    for (group, cell, first, second) in [
        (0, None, library::BROWSE, library::NAV + 3),
        (0, None, 1002, 1101),
        (0, Some(3), 1301, 1304),
        (0, Some(0), 1000, 1002),
        (3, Some(0), 2800, 0),
        (3, Some(4), 3200, 0),
        (4, Some(3), 3702, 3702),
        (5, Some(5), 4503, 4500),
        (9, Some(2), 6601, 6600),
        (11, Some(5), 8100, 0),
        (12, Some(1), 8300, 0),
        (12, Some(4), 8602, 8600),
        (14, Some(5), 9900, 9900),
        (library::COUNT, None, 200, 210),
        (library::COUNT, None, 205, 221),
    ] {
        if revisions {
            if !matches!(
                first,
                library::BROWSE | 1301 | 1000 | 2800 | 3200 | 8100 | 200 | 205
            ) {
                continue;
            }
        } else if matches!(first, library::BROWSE | 2800) {
            continue;
        }
        let (w, h, density, left, top) = match (group, cell) {
            (4, _) => (1280., 866., 1.6, 642., 482.),
            (_, Some(n)) => (
                1280.,
                800.,
                2.4,
                36. + 404. * (n % 3) as f32,
                222. + 218. * (n / 3) as f32,
            ),
            (_, None) => (1280., 800., 0.75, 0., 0.),
        };
        f.scene.resize_viewport(w, h, density);
        f.crop = Some((
            (left * density).round() as usize,
            (top * density).round() as usize,
        ));
        // The full tour opens on Bounce before the segment close-up.
        // Match that starting selection when filming only the revisions.
        if revisions && first == 1000 {
            f.scene.show_library(0);
            f.scene.apply(Action::Activate(1002));
            f.scene.render(1.);
        }
        f.chapter(group, left + 820. / density, top + 456. / density)?;
        if matches!(first, 2800 | 3200 | 8100) {
            f.drag(first, &[if first == 3200 { 0.6 } else { 0.64 }, 0.12, 0.87])?;
            f.hold(23)?;
        } else if second == 210 {
            f.click(first)?;
            f.drag(second, &[0.68, 0.21])?;
            f.hold(4)?;
        } else {
            f.click(first)?;
            if second != 0 {
                f.click(second)?;
            }
            f.hold(if second == 0 { 108 } else { 47 })?;
        }
    }
    Ok(())
}

/// 960 × 600 RGBA at 60 fps. Magnify the real catalog cells using the
/// renderer's density setting so the fine contour stays sharp in close-up.
fn ranges(scene: &mut Studio) -> io::Result<()> {
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: Some((0, 0)),
        output: io::stdout().lock(),
    };
    f.scene.resize_viewport(1280., 800., 0.75);
    f.chapter(3, 1060., 692.)?;
    f.motion((384., 404.), 46, 0)?;

    for (id, left, top, start) in [(2800, 36., 222., 0.64), (3200, 440., 440., 0.60)] {
        let density = 2.4_f32;
        f.scene.resize_viewport(1280., 800., density);
        f.crop = Some((
            (left * density).round() as usize,
            (top * density).round() as usize,
        ));
        f.chapter(3, left + 348., top + 182.)?;
        f.drag(id, &[start, 0.12, 0.91, 0.56])?;
        f.motion((left + 355., top + 206.), 25, 0)?;
    }
    f.scene.resize_viewport(1280., 800., 0.75);
    f.crop = Some((0, 0));
    f.chapter(library::COUNT, 900., 610.)?;
    f.click(200)?;
    f.drag(210, &[0.68, 0.15, 0.9])?;

    f.scene.show_moonrise();
    f.scene.resize_viewport(1280., 800., 0.9);
    f.crop = Some((96, 60));
    f.scene.render(1.);
    f.point = (900., 600.);
    f.hold(20)?;
    f.drag(forma_studio::moonrise::SIZE, &[2. / 3., 0.08, 0.98, 0.5])?;
    f.motion((908., 585.), 32, 0)?;
    f.hold(28)
}

/// Matching cameras and gestures across revisions. Output is 960 × 600
/// RGBA at 60 fps. All state changes go through the shared Studio views.
fn vogue(scene: &mut Studio) -> io::Result<()> {
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: None,
        output: io::stdout().lock(),
    };
    f.scene.resize_viewport(1280., 800., 0.75);
    f.crop = Some((0, 0));
    f.chapter(0, 980., 683.)?;
    f.hold(48)?;
    for (group, cell, a, b) in [
        (1, 0, 1600, 1601),
        (0, 5, 1500, 1501),
        (0, 0, 1002, 1000),
        (0, 1, 1101, 1102),
        (2, 0, 2290, 0),
        (3, 4, 3200, 0),
        (5, 0, 4002, 4000),
        (12, 4, 8602, 8600),
        (7, 3, 5500, 0),
        (12, 1, 8300, 0),
        (library::COUNT, 0, 205, 221),
    ] {
        let (left, top, density) = if group == library::COUNT {
            (109., 365., 1.84)
        } else {
            (
                36. + 404. * (cell % 3) as f32,
                222. + 218. * (cell / 3) as f32,
                2.4_f32,
            )
        };
        f.scene.resize_viewport(1280., 800., density);
        f.crop = Some((
            (left * density).round() as usize,
            (top * density).round() as usize,
        ));
        f.chapter(group, left + 812. / density, top + 456. / density)?;
        if a == 1600 {
            f.aim(a, 0.68, 29)?;
            f.motion(f.point, 9, 1)?;
            f.motion(f.point, 1, 2)?;
            // Acknowledge the copy request without touching the host clipboard.
            let copied = f.scene.copy.take().is_some();
            f.scene.copied(copied);
            f.hold(22)?;
        } else {
            f.click(a)?;
        }
        if a == 1500 {
            f.click(a)?;
        }
        if a == 2290 {
            f.scene.components.field(a).unwrap().select(0, usize::MAX);
            for c in "Nocturne".chars() {
                f.scene.components.field(a).unwrap().replace(&c.to_string());
                f.hold(7)?;
            }
        } else if b != 0 {
            f.click(b)?;
            if b == 1501 {
                f.click(b)?;
            }
        } else {
            f.hold(71)?;
        }
        f.motion((left + 835. / density, top + 500. / density), 21, 0)?;
    }
    f.scene.resize_viewport(1280., 800., 0.75);
    f.crop = Some((0, 0));
    f.chapter(library::COUNT, 950., 650.)?;
    f.click(200)?;
    f.click(209)?;
    f.hold(42)
}

// Same pointer script for both versions. Resolve the real targets after
// layout so the recording follows the task when controls move.
fn nocturne(scene: &mut Studio, selection: bool) -> io::Result<()> {
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: Some((0, 0)),
        output: io::stdout().lock(),
    };
    f.scene.resize_viewport(1280., 800., 0.75);
    f.chapter(library::COUNT, 980., 683.)?;
    f.hold(49)?;
    f.click(200)?;
    if selection {
        f.click(209)?;
        f.click(209)?;
    } else {
        f.click(205)?;
        f.click(221)?;
        f.drag(210, &[0.5, 0.82, 0.34])?;
    }
    f.hold(25)?;
    f.scene.resize_viewport(1280., 800., 2.4);
    let chapters: &[_] = if selection {
        &[
            (0, 5, 1501),
            (0, 0, 1002),
            (5, 0, 4002),
            (3, 4, 3200),
            (1, 0, 1600),
            (7, 3, 5500),
        ]
    } else {
        &[
            (0, 0, 1002),
            (1, 0, 1600),
            (0, 5, 1500),
            (7, 3, 5500),
            (12, 1, 8300),
        ]
    };
    for &(group, cell, id) in chapters {
        let left = 36. + 404. * (cell % 3) as f32;
        let top = 222. + 218. * (cell / 3) as f32;
        f.crop = Some(((left * 2.4).round() as usize, (top * 2.4).round() as usize));
        let away = (left + 342., top + 196.);
        f.chapter(group, away.0, away.1)?;
        match id {
            1501 => {
                for _ in 0..2 {
                    f.aim(id, 0.42, 22)?;
                    f.motion(f.point, 7, 1)?;
                    f.motion(f.point, 32, 2)?;
                    f.motion(away, 14, 0)?;
                }
            }
            3200 => f.drag(id, &[0.60, 0.12, 0.91, 0.56])?,
            4002 => {
                f.click(id)?;
                f.click(4000)?;
            }
            1600 => {
                f.aim(id, 0.72, 29)?;
                f.motion(f.point, 9, 1)?;
                f.motion(f.point, 1, 2)?;
                let copied = f.scene.copy.take().is_some();
                f.scene.copied(copied);
                f.hold(35)?;
                f.click(1601)?;
                f.hold(23)?;
            }
            1500 => {
                f.click(id)?;
                for _ in 0..2 {
                    f.hold(14)?;
                    f.motion(f.point, 8, 1)?;
                    f.motion(f.point, 35, 2)?;
                }
                f.click(1501)?;
            }
            1002 => {
                f.click(id)?;
                f.click(1000)?;
                f.click(1001)?;
            }
            _ => {
                f.click(id)?;
                f.motion(away, 22, 0)?;
                f.hold(174)?;
            }
        }
        f.motion(away, 24, 0)?;
    }
    Ok(())
}
fn collection(scene: &mut Studio) -> io::Result<()> {
    let mut f = Tour {
        scene,
        point: (0., 0.),
        crop: Some((0, 0)),
        output: io::stdout().lock(),
    };
    f.scene.resize_viewport(1280., 800., 0.75);
    f.chapter(library::COUNT, 980., 683.)?;
    f.hold(48)?;
    f.click(205)?;
    f.click(221)?;
    f.click(209)?;
    f.drag(210, &[0.68, 0.2, 0.83])?;
    f.hold(22)?;
    f.scene.resize_viewport(1280., 800., 2.4);
    for (group, cell, a, b) in [
        (0, 0, 1002, 1000),
        (0, 5, 1500, 1501),
        (0, 1, 1101, 1102),
        (0, 4, 1400, 1401),
        (2, 0, 2290, 0),
        (3, 0, 2800, 0),
        (3, 4, 3200, 0),
        (5, 0, 4002, 4000),
        (5, 2, 4201, 4201),
        (8, 2, 6000, 0),
        (12, 0, 8200, 8200),
        (7, 3, 5500, 0),
        (1, 0, 1600, 1601),
    ] {
        let left = 36. + 404. * (cell % 3) as f32;
        let top = 222. + 218. * (cell / 3) as f32;
        f.crop = Some(((left * 2.4).round() as usize, (top * 2.4).round() as usize));
        let away = (left + 342., top + 196.);
        f.chapter(group, away.0, away.1)?;
        match a {
            1600 => {
                f.aim(a, 0.72, 29)?;
                f.motion(f.point, 9, 1)?;
                f.motion(f.point, 1, 2)?;
                let copied = f.scene.copy.take().is_some();
                f.scene.copied(copied);
                f.hold(36)?;
                f.click(b)?;
            }
            2290 => {
                f.click(a)?;
                f.scene.components.field(a).unwrap().select(0, usize::MAX);
                for c in "Nocturne".chars() {
                    f.scene.components.field(a).unwrap().replace(&c.to_string());
                    f.hold(6)?;
                }
            }
            5500 => {
                f.click(a)?;
                f.motion(away, 20, 0)?;
                f.hold(177)?;
            }
            2800 | 3200 => f.drag(a, &[0.64, 0.18, 0.89, 0.58])?,
            _ => {
                f.click(a)?;
                if b != 0 {
                    f.click(b)?
                } else {
                    f.hold(55)?;
                }
            }
        }
        f.motion(away, 24, 0)?;
    }
    Ok(())
}
