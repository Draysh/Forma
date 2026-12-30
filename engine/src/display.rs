//! Compact displays accept host-owned values. Chart samples are normalized to 0..1.
use crate::Layer;
use crate::{mix, rect, Canvas, FontStyle::*, Ink, Rect, Theme};
use std::f32::consts::TAU;

mod moonrise;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plot {
    Line,
    Bars,
    Dots,
    Histogram,
    Wave,
    Scatter,
    Bubbles,
    Candles,
    Heatmap,
    Grid,
    Funnel,
    Split,
    Radar,
    Rings,
}
impl Canvas<'_> {
    /// Draw 32 equal segments from a normalized level. Callers own the scale and labels.
    pub fn level_meter(&mut self, r: Rect, level: f32, t: Theme) {
        let gap = (r.w / 72.).min(3.);
        for i in 0..32 {
            let b = r.column(i, 32, gap);
            self.round(
                b,
                2.,
                if (i as f32) < 32. * level {
                    t.accent
                } else {
                    mix(t.rail, t.secondary, 0.32)
                },
            );
        }
    }
    pub fn badge(&mut self, r: Rect, text: &str, color: Ink, t: Theme) {
        self.surface(
            r,
            t.design.radius(r.h / 2.),
            mix(t.paper, color, 0.15),
            t,
            Layer::Button,
        );
        self.center(text, r, t.design.size(14.), Label, color);
    }
    pub fn avatar(&mut self, x: f32, y: f32, radius: f32, initials: &str, t: Theme) {
        self.dot(x, y, radius + 2., t.paper);
        self.dot(x, y, radius, mix(t.well, t.accent, 0.25));
        self.center(
            initials,
            rect(x - radius, y - radius, 2. * radius, 2. * radius),
            radius * 0.78,
            Label,
            t.ink,
        );
    }
    pub fn progress(&mut self, r: Rect, amount: f32, t: Theme) {
        self.round(r, r.h / 2., t.well);
        self.round(
            rect(r.x, r.y, r.w * amount.clamp(0., 1.), r.h),
            r.h / 2.,
            t.accent,
        );
    }
    pub fn arc(&mut self, r: Rect, start: f32, turns: f32, width: f32, color: Ink) {
        if turns.abs() < 0.0001 {
            return;
        }
        let n = (96. * turns.abs()).ceil() as usize;
        let points: Vec<_> = (0..=n)
            .map(|i| {
                let a = TAU * (start + turns * i as f32 / n as f32);
                (r.cx() + r.w * 0.5 * a.cos(), r.cy() + r.h * 0.5 * a.sin())
            })
            .collect();
        self.line(&points, width, color)
    }
    pub fn progress_ring(&mut self, r: Rect, value: f32, width: f32, t: Theme) {
        self.arc(r, -0.25, 1., width, t.well);
        self.arc(r, -0.25, value.clamp(0., 1.), width, t.accent)
    }
    pub fn spinner(&mut self, r: Rect, phase: f32, t: Theme) {
        for i in 0..12 {
            let a = TAU * i as f32 / 12.;
            let f = (i as f32 / 12. - phase).rem_euclid(1.);
            self.pixel(
                r.cx() + r.w * 0.4 * a.cos(),
                r.cy() + r.h * 0.4 * a.sin(),
                r.w * 0.125,
                mix(t.rail, t.accent, f),
            )
        }
    }
    pub fn skeleton(&mut self, r: Rect, rows: usize, phase: f32, t: Theme) {
        for j in 0..rows {
            let h = r.h / rows as f32;
            let x = j as f32 * 0.16 - phase;
            let w = if j + 1 == rows { 0.58 } else { 1. };
            self.round(
                rect(r.x, r.y + j as f32 * h, r.w * w, h * 0.57),
                6.,
                mix(
                    t.well,
                    t.secondary,
                    if j == 0 { 0.32 } else { 0.16 } + 0.09 * (x * TAU).cos(),
                ),
            );
        }
    }
    pub fn plot(&mut self, r: Rect, kind: Plot, values: &[f32], t: Theme) {
        self.draw_plot(r, kind, values, t, false)
    }
    /// Match legend swatches to the outermost ring or first segment at index zero.
    pub fn moonrise_series(index: usize, t: Theme) -> Ink {
        let accent = crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST);
        match index % 4 {
            0 => accent,
            1 if crate::contrast(accent, t.ink) < 1.5 => mix(t.paper, t.ink, 0.75),
            1 => t.ink,
            2 => mix(t.paper, t.ink, if t.dark() { 0.71 } else { 0.76 }),
            _ => mix(t.paper, t.ink, if t.dark() { 0.46 } else { 0.54 }),
        }
    }

    // One closed contour keeps the wash below the measured line, without
    // introducing new extrema between points. Radar closes at its first axis.
    fn plot_wash(&mut self, r: Rect, points: &[(f32, f32)], radar: bool, paper: Ink, accent: Ink) {
        use tiny_skia::{
            FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Point, SpreadMode,
            Transform,
        };
        if points.len() < 2 {
            return;
        }
        let mut path = PathBuilder::new();
        path.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            path.line_to(x, y);
        }
        if !radar {
            path.line_to(points.last().unwrap().0, r.bottom());
            path.line_to(points[0].0, r.bottom());
        }
        path.close();
        let Some(path) = path.finish() else { return };
        let Some(shader) = LinearGradient::new(
            Point::from_xy(r.cx(), r.y),
            Point::from_xy(r.cx(), r.bottom()),
            vec![
                GradientStop::new(0., crate::rgb(mix(paper, accent, 0.36))),
                GradientStop::new(
                    1.,
                    crate::rgb(mix(paper, accent, if radar { 0.09 } else { 0. })),
                ),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        self.pixels.fill_path(
            &path,
            &Paint {
                shader,
                ..Paint::default()
            },
            FillRule::Winding,
            Transform::from_scale(self.scale, self.scale),
            None,
        );
    }

    /// Higher-contrast marks for Moonrise. A bubble's position and area
    /// encode the same observation, including the last sample.
    pub fn moonrise_plot(&mut self, r: Rect, kind: Plot, values: &[f32], t: Theme) {
        self.draw_plot(r, kind, values, t, true)
    }
    fn draw_plot(&mut self, r: Rect, kind: Plot, values: &[f32], t: Theme, moonrise: bool) {
        use Plot::*;
        if values.is_empty() || r.w < 1. || r.h < 1. {
            return;
        }
        let n = values.len();
        let accent = if moonrise {
            Self::moonrise_series(0, t)
        } else {
            t.accent
        };
        let mark = if moonrise {
            (r.h.min(r.w) * 0.5).min(3.75)
        } else {
            0.
        };
        let peak = if kind == Histogram && moonrise {
            values.iter().copied().fold(0., f32::max).clamp(0., 1.)
        } else {
            0.
        };
        let last = |i| {
            if i == n - 1 {
                accent
            } else {
                mix(t.paper, t.ink, 0.78)
            }
        };
        let cols = if kind == Heatmap { n.div_ceil(7) } else { n };
        let col = r.w / cols as f32;
        let tint = |v: f32| mix(t.well, t.accent, 0.15 + v * 0.85);
        let mut points = vec![];
        let mut pos = r.x;
        let total = values
            .iter()
            .map(|v| v.clamp(0., 1.))
            .sum::<f32>()
            .max(f32::EPSILON);
        for (i, &sample) in values.iter().enumerate() {
            if i >= cols {
                break;
            }
            let v = sample.clamp(0., 1.);
            let h = v * r.h;
            let x = r.x + (i as f32 + 0.5) * col;
            let y = r.bottom() - h;
            match kind {
                Line => points.push((
                    r.x + mark + i as f32 * (r.w - 2. * mark) / (n - 1).max(1) as f32,
                    y + mark * (2. * v - 1.),
                )),
                Bars | Histogram | Wave => {
                    let w = col
                        * if kind == Histogram {
                            0.9
                        } else if moonrise && kind == Bars {
                            0.52
                        } else {
                            0.66
                        };
                    let top = if kind == Wave { r.cy() - h / 2. } else { y };
                    self.round(
                        rect(x - w / 2., top, w, h),
                        if moonrise && kind == Bars {
                            (w * 0.18).min(2.)
                        } else if kind == Histogram {
                            1.
                        } else {
                            w.min(10.) / 2.
                        },
                        if moonrise && kind != Wave {
                            if kind == Histogram {
                                if v > 0. && v >= peak {
                                    accent
                                } else {
                                    mix(t.paper, t.ink, 0.78)
                                }
                            } else {
                                last(i)
                            }
                        } else {
                            tint(v)
                        },
                    );
                }
                Scatter | Bubbles if moonrise => {
                    // Both plot types share the same inset and positions.
                    // Even the largest bubble stays within the chart.
                    let inset = (r.h * 0.5).min(col * 0.46).min(8.5);
                    let radius = if kind == Bubbles {
                        inset * v.sqrt().max(0.35)
                    } else {
                        inset.min(3.)
                    };
                    let cy = y + inset * (2. * v - 1.);
                    self.dot(x, cy, radius, last(i));
                    if kind == Bubbles && i + 1 < n && radius >= 3.5 {
                        self.dot(x, cy, radius - 1.6, mix(t.paper, t.ink, 0.085));
                    }
                }
                Scatter | Bubbles => self.dot(
                    x,
                    y,
                    if kind == Scatter {
                        3.
                    } else {
                        3. + values[(i + 1) % n].clamp(0., 1.) * 7.
                    },
                    tint(v),
                ),
                Dots | Grid | Heatmap => {
                    let dots = moonrise && kind == Dots;
                    let rows = match kind {
                        Dots if moonrise => 5,
                        Dots => 10,
                        _ => 7,
                    };
                    let pitch = (r.h / rows as f32).min(col);
                    let d = (pitch * if dots { 0.84 } else { 0.71 }).max(1.);
                    let width = if kind == Heatmap {
                        (col * 0.85).max(1.)
                    } else {
                        d
                    };
                    for j in 0..rows {
                        let k = if kind == Heatmap {
                            let index = j * cols + i;
                            if moonrise && index >= n {
                                continue;
                            }
                            values[index % n].clamp(0., 1.)
                        } else if (j as f32 + 0.5) <= v * rows as f32 {
                            v
                        } else {
                            -1.
                        };
                        self.round(
                            rect(
                                x - width / 2.,
                                if moonrise && kind == Heatmap {
                                    r.y + (j as f32 + 0.5) * r.h / rows as f32 - d / 2.
                                } else {
                                    r.bottom() - (j as f32 + 0.5) * r.h / rows as f32 - d / 2.
                                },
                                width,
                                d,
                            ),
                            if kind == Dots { d / 2. } else { 1. },
                            if k < 0. {
                                if dots {
                                    mix(t.paper, t.ink, 0.13)
                                } else {
                                    t.well
                                }
                            } else if dots {
                                if j + 1 == rows || (j as f32 + 1.5) > v * rows as f32 {
                                    t.ink
                                } else {
                                    accent
                                }
                            } else if moonrise && kind == Heatmap {
                                // The same ivory that caps a column in the detail view
                                // marks full intensity here.
                                if k <= 0.8 {
                                    mix(t.well, accent, k / 0.8)
                                } else {
                                    mix(accent, t.ink, (k - 0.8) * 5.)
                                }
                            } else {
                                tint(k)
                            },
                        );
                    }
                }
                Funnel => {
                    let dy = r.h / n as f32;
                    let gap = if moonrise { (dy * 0.25).min(4.) } else { 3. };
                    self.round(
                        rect(
                            r.cx() - v * r.w / 2.,
                            r.y + i as f32 * dy,
                            v * r.w,
                            dy - gap,
                        ),
                        if moonrise { 2. } else { 4. },
                        if moonrise {
                            Self::moonrise_series(i, t)
                        } else {
                            tint(v)
                        },
                    );
                }
                Split => {
                    let w = r.w * v / total;
                    if moonrise {
                        let gap = (w * 0.12).min(2.);
                        self.round(
                            rect(pos + gap / 2., r.y, w - gap, r.h),
                            1.5,
                            Self::moonrise_series(i, t),
                        );
                    } else {
                        self.round(rect(pos, r.y, w - 2., r.h), 4., tint(v));
                    }
                    pos += w;
                }
                Radar => {
                    let a = TAU * (i as f32 / n as f32 - 0.25);
                    let radius = r.h.min(r.w) / 2. - mark;
                    let point =
                        |v: f32| (r.cx() + radius * v * a.cos(), r.cy() + radius * v * a.sin());
                    self.line(&[point(0.), point(1.)], 1.5, t.rail);
                    points.push(point(v))
                }
                Rings => {
                    let size = r.h.min(r.w);
                    let step = size / (2. * n as f32 + 1.);
                    if moonrise {
                        let b = rect(r.cx() - size * 0.5, r.cy() - size * 0.5, size, size)
                            .inset(i as f32 * step + step * 0.5);
                        self.arc(b, -0.25, 1., step * 0.62, mix(t.paper, t.ink, 0.105));
                        self.arc(b, -0.25, v, step * 0.62, Self::moonrise_series(i, t));
                        continue;
                    }
                    self.progress_ring(
                        rect(r.cx() - size * 0.5, r.cy() - size * 0.5, size, size)
                            .inset(i as f32 * step + step * 0.5),
                        v,
                        step * 0.72,
                        Theme {
                            accent: tint(1. - i as f32 / n as f32),
                            ..t
                        },
                    );
                }
                Candles => {
                    let open = values[i.saturating_sub(1)].clamp(0., 1.);
                    let y0 = r.bottom() - open * r.h;
                    let ink = if open > v {
                        if moonrise {
                            t.ink
                        } else {
                            t.secondary
                        }
                    } else {
                        accent
                    };
                    self.line(
                        &[
                            (x, (y0.min(y) - 7.).max(r.y)),
                            (x, (y0.max(y) + 7.).min(r.bottom())),
                        ],
                        1.4,
                        ink,
                    );
                    let body = if moonrise {
                        // Give hollow marks room for the inset. Preserve
                        // the midpoint of short sessions at both edges.
                        let h = (y0 - y).abs().max(5.).min(r.h);
                        let top = ((y0 + y - h) * 0.5).clamp(r.y, (r.bottom() - h).max(r.y));
                        let width = (col * 0.52).min(8.);
                        rect(x - width * 0.5, top, width, h)
                    } else {
                        rect(
                            x - col * 0.29,
                            y0.min(y),
                            col * 0.58,
                            (y0 - y).abs().max(2.),
                        )
                    };
                    self.round(body, 1., ink);
                    if open > v && body.h > 3.5 && body.w > 3.5 {
                        self.round(body.inset(1.5), 0., t.paper);
                    }
                }
            }
        }
        if let Some(&first) = points.first() {
            if moonrise {
                self.plot_wash(r, &points, kind == Radar, t.paper, accent);
            }
            if kind == Radar {
                points.push(first)
            }
            self.line(&points, if moonrise { 2. } else { 2.4 }, accent);
            for (i, &(x, y)) in points.iter().enumerate() {
                if kind == Radar || i == n - 1 {
                    if moonrise {
                        self.dot(x, y, mark, t.paper);
                        self.dot(x, y, mark * 0.75, t.ink);
                    } else {
                        self.dot(x, y, 3.8, t.accent)
                    }
                }
            }
        }
    }
}
impl Canvas<'_> {
    /// Dim a modal backdrop without changing the controls beneath it.
    pub fn scrim(&mut self, color: Ink, opacity: f32) {
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(
            (color >> 16) as u8,
            (color >> 8) as u8,
            color as u8,
            (opacity.clamp(0., 1.) * 255.) as u8,
        );
        let bounds = tiny_skia::Rect::from_xywh(
            0.,
            0.,
            self.pixels.width() as f32,
            self.pixels.height() as f32,
        )
        .unwrap();
        self.pixels
            .fill_rect(bounds, &paint, tiny_skia::Transform::identity(), None)
    }
    /// Compare the original with a monochrome rendering on the right.
    pub fn tint_right(&mut self, r: Rect, cut: f32, t: Theme) {
        let x = (cut.max(r.x) * self.scale).round().max(0.) as usize;
        let base = t.paper.to_be_bytes();
        let accent = t.accent.to_be_bytes();
        let channel = (1..4).max_by_key(|&i| accent[i].abs_diff(base[i])).unwrap();
        let contrast = accent[channel] as f32 - base[channel] as f32;
        if contrast == 0. {
            return;
        }
        let width = self.pixels.width() as usize;
        let right = ((r.right() * self.scale).round() as usize).min(width);
        let top = (r.y * self.scale).round() as usize;
        let bottom = (r.bottom() * self.scale).round() as usize;
        if x >= right {
            return;
        }
        for row in self
            .pixels
            .data_mut()
            .chunks_exact_mut(width * 4)
            .take(bottom)
            .skip(top)
        {
            for pixel in row[x * 4..right * 4].chunks_exact_mut(4) {
                let a = (pixel[channel - 1] as f32 - base[channel] as f32) / contrast;
                let ink = mix(t.paper, t.ink, a);
                pixel[..3].copy_from_slice(&ink.to_be_bytes()[1..])
            }
        }
    }
}

#[test]
fn moonrise_week_starts_at_the_top_and_leaves_missing_hours_blank() {
    let fonts = crate::Fonts::default();
    let t = Theme::default();
    let mut image = crate::Surface::new(40, 70).unwrap();
    image.fill(crate::rgb(t.paper));
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &fonts,
    };
    // Two samples per row, four rows of observations. Padding with the
    // earliest observations would invent data in the last three rows.
    p.moonrise_plot(
        rect(0., 0., 40., 70.),
        Plot::Heatmap,
        &[1., 0.1, 0.2, 0.4, 0.25, 0.5, 0.2, 0.3],
        t,
    );
    let at = |x: usize, y: usize| {
        let start = (40 * y + x) * 4;
        &image.data()[start..start + 3]
    };
    assert_eq!(at(10, 5), &t.ink.to_be_bytes()[1..]);
    assert_ne!(at(30, 35), &t.paper.to_be_bytes()[1..]);
    assert_eq!(at(10, 45), &t.paper.to_be_bytes()[1..]);
    assert_eq!(at(30, 65), &t.paper.to_be_bytes()[1..]);
}
