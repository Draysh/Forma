//! Compact tracks. The 13px end insets match Controls::pointer and the
//! standard slider, so a detent, the grip and its hit target share one axis.
use crate::{mix, rect, Canvas, Controls, Id, Layer, Rect, Role};

#[derive(Clone, Copy)]
pub enum ScaleTrack<'a> {
    /// Number of selectable values, including the two ends.
    Steps(usize),
    Ratio,
    Gradient,
    /// One stop per normalized sample.
    Histogram(&'a [f32]),
    Ruler,
}

mod column;
mod histogram;
mod pearls;
mod silk;

/// Alternative presentations for the same discrete histogram input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HistogramStyle {
    Classic,
    Column,
    /// A smooth area through the samples. Selection stays snapped to a bin.
    #[default]
    Silk,
    Pearls,
}
use crate::controls::Ribbon;
impl Controls {
    /// Steps and histograms return a zero-based index. Other scales return 0–100.
    pub fn scale_slider(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        track: ScaleTrack,
        value: usize,
    ) {
        use ScaleTrack::*;
        let n = match track {
            Steps(n) => n,
            Histogram(values) => values.len(),
            _ => 101,
        };
        if r.w <= 26. || n < 2 {
            return;
        }
        let value = value.min(n - 1);
        let max = (n - 1) as f32;
        // Honor full plot bounds. Existing short histogram slots also own
        // the bar area above the axis, just as they did before Ribbon.
        let mut hit = r;
        if self.moonrise() && matches!(track, Histogram(_)) && r.h < 72. {
            hit.y = r.bottom() - 72.;
            hit.h = r.bottom() - hit.y;
        }
        self.register(
            id,
            hit,
            label,
            Role::Slider {
                min: 0.,
                max,
                value: value as f32,
            },
        );
        let t = self.theme;
        let (left, w, y) = (r.x + 13., r.w - 26., r.cy());
        let target = value as f32 / max;
        let f = if matches!(track, Steps(_)) {
            self.detent(id, target)
        } else {
            target
        };
        match track {
            Steps(_) => self.describe(id, format!("{} of {n}", value + 1)),
            Ratio => self.describe(id, format!("{value} to {}", 100 - value)),
            Gradient => self.describe(id, format!("{value}% tint")),
            Ruler => self.describe(id, format!("{value} px")),
            Histogram(samples) => self.describe(
                id,
                format!("Bin {} of {n}, {:.0}%", value + 1, samples[value] * 100.),
            ),
        }
        if self.moonrise() {
            let style = match track {
                Steps(n) => Ribbon::Stops(n),
                Ratio => Ribbon::Ratio,
                Gradient => Ribbon::Gradient,
                Ruler => Ribbon::Ruler,
                Histogram(samples) => {
                    self.moonrise_focus(id, hit.inset(2.), 10.);
                    let area = rect(left, hit.y, w, hit.h);
                    match self.histogram_style {
                        HistogramStyle::Classic => {
                            self.moonrise_histogram(p, id, area, samples, value)
                        }
                        HistogramStyle::Column => column::paint(self, p, id, area, samples, value),
                        HistogramStyle::Silk => silk::paint(self, p, id, area, samples, value),
                        HistogramStyle::Pearls => pearls::paint(self, p, id, area, samples, value),
                    }
                    return;
                }
            };
            self.ribbon_track(p, id, rect(left, r.y, w, r.h), f, style);
            return;
        }
        let x = left + w * f;
        let hover = self.hover_amount(id);
        let press = self.stroke(id, self.feel.release);
        let lift = if self.reduced {
            0.
        } else {
            hover - press * 1.6
        };
        let quiet = mix(t.rail, t.secondary, 0.42);
        let active = t.accent;
        match track {
            Steps(_) => {
                let a = 1.5;
                p.round(rect(left, y - a, w, 2. * a), a, quiet);
                if x > left {
                    p.round(rect(left, y - a, x - left, 2. * a), a, active)
                }
                for i in 0..n {
                    let u = left + w * i as f32 / max;
                    let h = 7.;
                    p.round(
                        rect(u - a, y - h, 2. * a, 2. * h),
                        a,
                        if i <= value { active } else { t.secondary },
                    );
                }
            }
            Ratio => {
                p.round(rect(left - 5., y - 5., w + 10., 10.), 5., quiet);
                if x > left {
                    p.round(rect(left - 5., y - 5., x - left + 10., 10.), 5., t.accent)
                }
                p.dot(left + w, y, 2.5, t.paper);
            }
            Gradient => {
                let low = mix(t.well, t.secondary, 0.18);
                let a = 7.;
                for i in 0..100 {
                    let u = left + w * i as f32 / 100.;
                    p.round(
                        rect(u, y - a, w / 100. + 0.5, 2. * a),
                        0.,
                        mix(low, t.accent, i as f32 / 99.),
                    )
                }
                for (u, color) in [(left, low), (left + w, t.accent)] {
                    p.dot(u, y, a, color)
                }
                p.dot(x, y, 12. + lift, t.paper);
                p.dot(x, y, 10. + lift, t.ink);
                p.dot(x, y, 7. + lift, mix(low, t.accent, f));
                return;
            }
            Histogram(samples) => {
                let bar = (w / max * 0.68).min(16.);
                for (i, s) in samples.iter().enumerate() {
                    let u = left + w * i as f32 / max;
                    let h = s.clamp(0., 1.) * 33. + 3.;
                    p.round(
                        rect(u - bar / 2., y - 14. - h, bar, h),
                        2.,
                        if i == value { t.accent } else { quiet },
                    )
                }
                p.round(rect(left, y - 1., w, 2.), 1., quiet);
            }
            Ruler => {
                let count = 50;
                for i in 0..=count {
                    let u = left + w * i as f32 / count as f32;
                    let h = if i % 5 == 0 { 22. } else { 8. };
                    p.round(
                        rect(u - 1., y - h / 2., 2., h),
                        1.,
                        if u <= x { active } else { quiet },
                    );
                }
            }
        }
        let grip = rect(x - 6., y - 12. - lift, 12., 24. + 2. * lift);
        p.round(grip.inset(-2.), 5., t.paper);
        p.surface(grip, 3., t.ink, t, Layer::Solid);
    }
}

#[test]
fn moonrise_scales_settle_without_changing_their_range() {
    use crate::{rgb, Action, Fonts, Surface};
    let fonts = Fonts::default();
    let mut image = Surface::new(280, 100).unwrap();
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.theme.glass = true;
    ui.theme.liquid = true;
    let bounds = rect(10., 46., 260., 44.);
    for (i, (track, max)) in [
        (ScaleTrack::Steps(7), 6),
        (ScaleTrack::Ratio, 100),
        (ScaleTrack::Gradient, 100),
        (ScaleTrack::Histogram(&[0.4, 0.7, 0.6]), 2),
        (ScaleTrack::Ruler, 100),
    ]
    .into_iter()
    .enumerate()
    {
        let id = i as Id;
        let mut draw = |ui: &mut Controls, dt| {
            image.fill(rgb(ui.theme.paper));
            let mut canvas = Canvas {
                pixels: &mut image,
                fonts: &fonts,
                scale: 1.,
            };
            ui.begin(dt);
            ui.scale_slider(&mut canvas, id, bounds, "Test", track, max / 2);
            ui.finish(&mut canvas);
            image.data().to_vec()
        };
        let rest = draw(&mut ui, 1.);
        assert_eq!(
            ui.pointer(1, bounds.cx(), bounds.cy()),
            Some(Action::Set(id, (max / 2) as f32))
        );
        // Isolate the material from the keyboard ring.
        ui.focus = None;
        assert_ne!(draw(&mut ui, 0.1), rest);
        assert_eq!(
            ui.pointer(2, bounds.right(), bounds.cy()),
            Some(Action::Set(id, max as f32))
        );
        assert_eq!(draw(&mut ui, 1.), rest);
        assert!(!ui.moving);
    }
}

#[test]
fn histogram_styles_share_capture_and_respect_reduced_motion() {
    use crate::{Action, Fonts, Surface};
    let mut surface = Surface::new(360, 144).unwrap();
    let mut p = Canvas {
        fonts: &Fonts::default(),
        scale: 1.,
        pixels: &mut surface,
    };
    assert_eq!(Controls::default().histogram_style, HistogramStyle::Silk);
    for style in [
        HistogramStyle::Classic,
        HistogramStyle::Column,
        HistogramStyle::Silk,
        HistogramStyle::Pearls,
    ] {
        let mut ui = Controls::default();
        ui.set_couture(true);
        ui.histogram_style = style;
        ui.reduced = true;
        for i in 0..16 {
            ui.begin(0.);
            ui.scale_slider(
                &mut p,
                1,
                rect(10., 10., 326., 120.),
                "Bin",
                ScaleTrack::Histogram(&[0.5; 16]),
                i,
            );
            ui.finish(&mut p);
            assert!(!ui.moving);
            let x = 23. + 20. * i as f32;
            assert_eq!(ui.pointer(1, x, 34.), Some(Action::Set(1, i as f32)));
            ui.pointer(2, x, 34.);
        }
    }
}
