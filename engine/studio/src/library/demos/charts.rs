use super::*;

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
        let (caption, summary, data): (&str, &str, &[f32]) = match kind {
            Plot::Line|Plot::Bars=>("16 days    ·    24 → 88 builds","Daily builds rose from 24 to 88 over 16 days. Lowest 24, highest 88.",&SAMPLE),
            Plot::Scatter=>("16 runs    ·    24–88 ms","Run number by latency in milliseconds. Run 16 was slowest at 88 ms.",&SAMPLE),
            Plot::Bubbles=>("Size shows next run’s latency in ms","Run number by latency. Run 16 peaked at 88 ms. Size shows the next run in a repeating sequence.",&SAMPLE),
            Plot::Heatmap=>("Low → high    ·    Fri 14:00 peak","Monday to Sunday, 06:00 to 19:00. Friday at 14:00 was busiest with 100 requests.",&WEEK),
            Plot::Dots=>("Friday    ·    100 requests at 14:00","Hourly requests on Friday from 06:00 to 19:00. Highest at 14:00 with 100 requests.",&WEEK[56..70]),
            Plot::Radar|Plot::Rings=>("","Scores out of 100. Speed 95, clarity 76, reach 58, trust 83.",&[0.95,0.76,0.58,0.83]),
            Plot::Funnel|Plot::Split=>("","100 visits. Browse only 52%, signup 31%, purchase 17%.",&[0.52,0.31,0.17]),
            Plot::Candles=>("16 sessions  ·  24–88 points","Index at close across 16 sessions. Lowest 24, highest 88. Filled candles rise, hollow candles fall.",&SAMPLE),
            _=>("16 sessions  ·  24–88 points","Closing index by session. Lowest 24 points, highest 88 points.",&SAMPLE),
        };
        let a = if ui.playful() { hop(self.pulse) } else { 0. };
        let ink = Theme {
            accent: mix(t.accent, t.ink, 0.25 * a),
            ..t
        };
        let mut area = rect(r.x, r.y + 23., r.w, 40.);
        if matches!(self.kind, Radial | Parts) {
            let rows: &[&str] = if self.kind == Radial {
                &["Speed", "Clarity", "Reach", "Trust"]
            } else {
                &["Browse", "Signup", "Purchase"]
            };
            let legend = r.w.min(320.) * 0.49;
            area = rect(r.x, r.y, r.w - legend - 16., 70.);
            if kind == Plot::Split {
                area = rect(area.x, area.cy() - 9., area.w, 18.)
            }
            for (i, (name, n)) in rows.iter().zip(data).enumerate() {
                let y = r.y + 70. * (i as f32 + 0.5) / rows.len() as f32;
                p.text(name, r.right() - legend, y, 14., Body, t.secondary);
                let value = format!(
                    "{:.0}{}",
                    n * 100.,
                    if self.kind == Parts { "%" } else { "" }
                );
                p.text(
                    &value,
                    r.right() - p.width(&value, 14., Label),
                    y,
                    14.,
                    Label,
                    t.ink,
                );
            }
        } else {
            fit(p, rect(r.x, r.y - 4., r.w, 20.), caption, 14., t.ink)
        }
        p.plot(area.inset(2. * a), kind, data, ink);
        ui.choices(p, id, rect(r.x, r.y + 74., r.w, 36.), &names, v, Tab);
        for key in [id, id + 1] {
            ui.describe(key, summary)
        }
    }
}
