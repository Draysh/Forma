use super::*;

// Ten-point intervals covering the 16 closes in SAMPLE, from 20 through 89.
fn closing_counts() -> [usize; 7] {
    let mut counts = [0; 7];
    for close in SAMPLE {
        counts[(close * 100.).round() as usize / 10 - 2] += 1;
    }
    counts
}

impl Example {
    pub(super) fn chart(&self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect) {
        let t = ui.theme;
        let v = self.value;
        let (names, kinds) = match self.kind {
            Trend => (["Line", "Bars"], [Plot::Line, Plot::Bars]),
            Cloud => (["Scatter", "Bubbles"], [Plot::Scatter, Plot::Bubbles]),
            Heat => (["Heatmap", "Dots"], [Plot::Heatmap, Plot::Dots]),
            Radial => (["Radar", "Rings"], [Plot::Radar, Plot::Rings]),
            Parts => (["Funnel", "Split"], [Plot::Funnel, Plot::Split]),
            _ => (["Candles", "Histogram"], [Plot::Candles, Plot::Histogram]),
        };
        let kind = kinds[v];
        // Keep the same underlying readings in both views. The heat map
        // shows a week, the dot view drills down into the busiest day.
        const WEEK: [f32; 98] = {
            let mut a = [0.; 98];
            let mut i = 0;
            while i < a.len() {
                a[i] = ((i * 37 + i * i * 13) % 82) as f32 / 100.;
                i += 1;
            }
            a[4 * 14 + 8] = 1.;
            a
        };
        let mut frequencies = [0.; 7];
        let mut distribution = String::new();
        if kind == Plot::Histogram && ui.couture() {
            let counts = closing_counts();
            let peak = counts.iter().max().copied().unwrap_or(1) as f32;
            frequencies = counts.map(|count| count as f32 / peak);
            distribution = "16 closes grouped by points.".into();
            for (i, count) in counts.iter().enumerate() {
                let min = 20 + i * 10;
                distribution.push_str(&format!(" {min}–{}: {count}.", min + 9));
            }
        }
        let (caption, summary, data): (&str, &str, &[f32]) = match kind {
            Plot::Line|Plot::Bars=>("16 days    ·    24 → 88 builds","Daily builds rose from 24 to 88 over 16 days. Lowest 24, highest 88.",&SAMPLE),
            Plot::Scatter=>("16 runs    ·    24–88 ms","Run number by latency in milliseconds. Run 16 was slowest at 88 ms.",&SAMPLE),
            Plot::Bubbles if ui.moonrise()=>("16 runs  ·  height and size in ms","Height and bubble size show the same run’s latency. Run 16 was slowest at 88 ms.",&SAMPLE),
            Plot::Bubbles=>("Size shows next run’s latency in ms","Run number by latency. Run 16 peaked at 88 ms. Size shows the next run in a repeating sequence.",&SAMPLE),
            Plot::Heatmap=>("Low → high    ·    Fri 14:00 peak","Monday to Sunday, 06:00 to 19:00. Friday at 14:00 was busiest with 100 requests.",&WEEK),
            Plot::Dots=>("Friday    ·    100 requests at 14:00","Hourly requests on Friday from 06:00 to 19:00. Highest at 14:00 with 100 requests.",&WEEK[56..70]),
            Plot::Radar|Plot::Rings=>("","Scores out of 100. Speed 95, clarity 76, reach 58, trust 83.",&[0.95,0.76,0.58,0.83]),
            Plot::Funnel|Plot::Split=>("","100 visits. Browse only 52%, signup 31%, purchase 17%.",&[0.52,0.31,0.17]),
            Plot::Candles if ui.moonrise()=>("Filled rises  ·  hollow falls","Index at close across 16 sessions. Lowest 24, highest 88. Filled candles rise, hollow candles fall.",&SAMPLE),
            Plot::Candles=>("16 sessions  ·  24–88 points","Index at close across 16 sessions. Lowest 24, highest 88. Filled candles rise, hollow candles fall.",&SAMPLE),
            Plot::Histogram if ui.couture()=>("",&distribution,&frequencies),
            _=>("16 sessions  ·  24–88 points","Closing index by session. Lowest 24 points, highest 88 points.",&SAMPLE),
        };
        let couture = ui.couture();
        let a = if ui.playful() && !couture {
            hop(self.pulse)
        } else {
            0.
        };
        let ink = Theme {
            accent: mix(t.accent, t.ink, 0.25 * a),
            ..t
        };
        let mut area = rect(r.x, r.y + 23., r.w, 40.);
        if matches!(self.kind, Radial | Parts) {
            let rows: &[&str] = if self.kind == Radial {
                &["Speed", "Clarity", "Reach", "Trust"]
            } else if ui.moonrise() {
                &["Browse only", "Signup", "Purchase"]
            } else {
                &["Browse", "Signup", "Purchase"]
            };
            let legend = if couture {
                // Reserve the same legend column in both views. The shortest
                // embedding must still fit the category, key and percentage.
                (r.w * 0.47).clamp(124., 170.).min(r.w * 0.65)
            } else {
                r.w.min(320.) * 0.49
            };
            area = rect(r.x, r.y, r.w - legend - 16., 70.);
            if kind == Plot::Split {
                area = rect(area.x, area.cy() - 9., area.w, 18.)
            }
            for (i, (name, n)) in rows.iter().zip(data).enumerate() {
                let y = r.y + 70. * (i as f32 + 0.5) / rows.len() as f32;
                let label = if ui.moonrise() && kind == Plot::Radar {
                    p.glyph(
                        [Glyph::Up, Glyph::Right, Glyph::Down, Glyph::Left][i],
                        r.right() - legend + 7.,
                        y,
                        12.,
                        t.secondary,
                    );
                    r.right() - legend + 20.
                } else if couture {
                    p.dot(
                        r.right() - legend + 7.,
                        y,
                        3.5,
                        Canvas::moonrise_series(i, t),
                    );
                    r.right() - legend + 20.
                } else {
                    r.right() - legend
                };
                let value = format!(
                    "{:.0}{}",
                    n * 100.,
                    if self.kind == Parts { "%" } else { "" }
                );
                let value_x = r.right() - p.width(&value, 14., Label);
                fit(
                    p,
                    rect(label, y - 8., (value_x - label - 5.).max(1.), 16.),
                    name,
                    14.,
                    t.secondary,
                );
                p.text(&value, value_x, y, 14., Label, t.ink);
            }
        } else if couture {
            // Keep the takeaway on a fixed right edge. The active tab below
            // gets the display face, so readings stay in the text family.
            let (context, reading) = match kind {
                Plot::Line | Plot::Bars => ("Builds · 16 days", "24 → 88"),
                Plot::Scatter => ("Latency · 16 runs", "24–88 ms"),
                Plot::Bubbles => ("Size = latency", "24–88 ms"),
                Plot::Heatmap => ("Peak requests", "Fri 14:00"),
                Plot::Dots => ("Friday requests", "100 at 14:00"),
                Plot::Candles => ("Filled rises", "Hollow falls"),
                _ => ("16 closes", "10-pt bins"),
            };
            let x = r.right() - p.width(reading, 15., Label);
            fit(
                p,
                rect(r.x, r.y - 4., (x - r.x - 8.).max(1.), 20.),
                context,
                14.,
                t.secondary,
            );
            p.text(reading, x, r.y + 6., 15., Label, t.ink);
            area = rect(r.x + 1., r.y + 23., r.w - 2., 44.);
        } else {
            fit(p, rect(r.x, r.y - 4., r.w, 20.), caption, 14., t.ink)
        }
        if couture && kind == Plot::Histogram {
            area.h = 30.;
            for i in 0..data.len() {
                let cell = rect(area.x, area.bottom() + 1., area.w, 16.).column(i, data.len(), 0.);
                p.center(&format!("{}", 20 + i * 10), cell, 12., Body, t.secondary);
            }
        }
        if couture {
            // A change of projection never scales a measurement. The new
            // geometry arrives immediately, with one short pass of light.
            let phase = if ui.reduced {
                1.
            } else {
                (self.pulse / 0.65).min(1.)
            };
            p.reveal_popup(area, 1. - 0.42 * (1. - phase * 4.).max(0.).powi(2), |p| {
                p.moonrise_plot(area, kind, data, t);
                if phase < 1.
                    && !matches!(
                        kind,
                        Plot::Heatmap | Plot::Split | Plot::Funnel | Plot::Rings
                    )
                {
                    glint(p, area, t, phase, v == 0);
                }
            });
        } else if ui.moonrise() {
            if matches!(kind, Plot::Dots | Plot::Candles | Plot::Histogram) {
                area.h = 48.;
            }
            p.moonrise_plot(area.inset(2. * a), kind, data, ink)
        } else {
            p.plot(area.inset(2. * a), kind, data, ink);
        }
        ui.choices(p, id, rect(r.x, r.y + 74., r.w, 36.), &names, v, Tab);
        for key in [id, id + 1] {
            ui.describe(key, summary)
        }
    }
}

// The passing light only touches marks on the flat chart. Bound the work to
// its moving stripe, including at a clipped edge or fractional viewport scale.
fn glint(p: &mut Canvas, r: Rect, t: Theme, phase: f32, reverse: bool) {
    let fraction = 1. - (1. - phase).powi(2);
    let sweep = if reverse { 1. - fraction } else { fraction };
    let radius = r.w * 0.13;
    let mid = r.x - radius + sweep * (r.w + 2. * radius);
    let stride = p.pixels.width() as usize * 4;
    let top = (r.y * p.scale).floor() as usize;
    let bottom = ((r.bottom() * p.scale).ceil() as usize).min(p.pixels.height() as usize);
    let paper = t.paper.to_be_bytes();
    let ink = t.ink.to_be_bytes();
    let pixels = p.pixels.data_mut();
    for y in top..bottom {
        let center = mid + (r.cy() - (y as f32 + 0.5) / p.scale) * 0.3;
        let left = ((center - radius).max(r.x) * p.scale).floor() as usize;
        let right = (((center + radius).min(r.right()) * p.scale).ceil() as usize).min(stride / 4);
        for x in left..right {
            let at = y * stride + x * 4;
            let rgba = &mut pixels[at..at + 4];
            if rgba[3] != 255 || rgba[..3] == paper[1..] {
                continue;
            }
            let delta = (((x as f32 + 0.5) / p.scale - center) / radius).abs();
            // Preserve coverage at the antialiased edge of a one-pixel stroke.
            let coverage = rgba[..3]
                .iter()
                .zip(&paper[1..])
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap_or(0) as f32
                / 255.;
            let strength = 0.46 * coverage.powi(2) * (1. - delta).max(0.).powi(2);
            for (dst, src) in rgba[..3].iter_mut().zip(&ink[1..]) {
                *dst = (*dst as f32 + (*src as f32 - *dst as f32) * strength).round() as u8;
            }
        }
    }
}

#[test]
fn histogram_counts_each_close_once() {
    assert_eq!(closing_counts(), [1, 2, 4, 2, 4, 1, 2]);
    assert_eq!(closing_counts().iter().sum::<usize>(), SAMPLE.len());
}

#[test]
fn chart_glint_leaves_the_paper_untouched_at_a_clipped_edge() {
    let mut image = tiny_skia::Pixmap::new(108, 53).unwrap();
    let t = Theme::new(false, 0xcc2255);
    image.fill(forma_engine::rgb(t.paper));
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.25,
        fonts: &Fonts::default(),
    };
    p.round(rect(38., 0., 6., 52.), 0., t.accent);
    let initial = p.pixels.data().to_vec();
    let bounds = rect(-12., -7., 104., 64.);
    glint(&mut p, bounds, t, 0.3, false);
    assert_ne!(p.pixels.data(), initial);
    for (old, new) in initial.chunks_exact(4).zip(p.pixels.data().chunks_exact(4)) {
        if old[..3] == t.paper.to_be_bytes()[1..] {
            assert_eq!(old, new);
        }
    }
}
