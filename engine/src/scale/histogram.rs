//! Only the selected bin changes emphasis. Its position and height follow
//! the data exactly, even when scrubbing across several bins per frame.
use super::*;
use crate::{tokens, Spring};

impl Controls {
    pub(super) fn moonrise_histogram(
        &mut self,
        p: &mut Canvas,
        id: Id,
        track: Rect,
        samples: &[f32],
        bin: usize,
    ) {
        let t = self.theme;
        let pitch = track.w / (samples.len() - 1) as f32;
        let width = (pitch * 0.59).min(12.);
        let baseline = track.bottom() - 22.;
        let height = (baseline - track.y - 4.).clamp(0., 68.);
        let press = self
            .animate(
                id,
                1,
                self.dragging(id) as u8 as f32,
                Spring::new(720., 48.),
            )
            .clamp(0., 1.);
        let pulse = if self.playful() {
            let time = (self.change_age(id, bin as f32) / 0.18).min(1.);
            (1. - time).powi(3)
        } else {
            0.
        };
        let quiet = mix(t.rail, t.secondary, if t.dark() { 0.61 } else { 0.73 });
        let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
        let selected = mix(accent, t.ink, 0.27 * pulse);
        let center = |i: usize| track.x + pitch * i as f32;
        p.round_bars(
            2.5,
            samples.iter().enumerate().filter_map(|(i, sample)| {
                let h = height * sample.clamp(0., 1.);
                if !h.is_finite() || h <= 0. {
                    return None;
                }
                let (w, ink) = if i == bin {
                    (width * (1.15 + 0.12 * press), selected)
                } else {
                    (width, quiet)
                };
                Some((rect(center(i) - w * 0.5, baseline - h, w, h), ink))
            }),
        );

        // A circular thumb remains visible with zero data or a neutral accent.
        // Lock it to the sample center. Only the contact size responds to drag.
        p.dot(
            center(bin),
            baseline + 9.,
            if self.couture() {
                5. + press * 2.
            } else {
                3. + press
            },
            t.ink,
        );
    }
}

#[test]
fn empty_bins_still_have_a_marker_and_no_invented_height() {
    use crate::{Fonts, Surface, Theme};
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.reduced = true;
    let fonts = Fonts::default();
    for (light, bin, x) in [(false, 0, 20), (true, 2, 180)] {
        let mut pixels = Surface::new(200, 110).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.,
            fonts: &fonts,
        };
        ui.theme = Theme::new(light, 0x777777);
        ui.begin(1. / 60.);
        ui.moonrise_histogram(
            &mut p,
            1,
            crate::rect(20., 6., 160., 94.),
            &[0., 1., 0.],
            bin,
        );
        let covered = |x, y| pixels.pixel(x, y).unwrap().alpha() > 0;
        assert!((0..78).all(|y| !covered(x, y)));
        assert_eq!((0..78).filter(|&y| covered(100, y)).count(), 68);
        assert!(covered(x, 87));
        assert!(!covered(200 - x, 87));
        assert!(!ui.moving);
    }
}

#[test]
fn rapid_bin_changes_keep_the_thumb_and_bar_centered() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let fonts = crate::Fonts::default();
    for bin in [0, 3, 1, 2, 0] {
        let mut pixels = crate::Surface::new(100, 110).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.,
            fonts: &fonts,
        };
        ui.begin(1. / 120.);
        ui.moonrise_histogram(&mut p, 1, rect(20., 6., 60., 94.), &[1.; 4], bin);

        let x = 20 + 20 * bin as u32;
        let covered = |x, y| pixels.pixel(x, y).unwrap().alpha() > 127;
        for offset in 0..10 {
            for y in 10..92 {
                // Fractional edges may receive different antialias coverage.
                let alpha = |x| pixels.pixel(x, y).unwrap().alpha();
                assert!(alpha(x - offset - 1).abs_diff(alpha(x + offset)) <= 64);
            }
        }
        // Every column has the same height, even during rapid retargeting.
        assert!((10..78).all(|y| covered(x, y)));
        assert_eq!((0..100).filter(|&x| covered(x, 87)).count(), 6);
        assert!(covered(x, 87));
    }
}
