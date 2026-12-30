//! Shared editing, selection and presentation for single-line fields and form controls.
use crate::{tokens, Layer};
use unicode_segmentation::UnicodeSegmentation;
mod moonrise;

#[derive(Clone, Debug)]
struct Preedit {
    text: String,
    selection: Option<(usize, usize)>,
}

// The host speaks in Unicode scalar indices. A caret may only stop at an
// extended grapheme boundary, including emoji sequences and combining marks.
fn boundaries(text: &str) -> impl Iterator<Item = usize> + '_ {
    let mut i = 0;
    std::iter::once(0).chain(text.graphemes(true).map(move |g| {
        i += g.chars().count();
        i
    }))
}
fn snap(text: &str, pos: usize) -> usize {
    boundaries(text)
        .find(|b| *b >= pos)
        .unwrap_or_else(|| text.chars().count())
}

use crate::{mix, rect, Canvas, Controls, FontStyle::*, Glyph, Id, Ink, Rect, Role, Spring};

#[derive(Clone, Debug)]
pub struct TextField {
    pub(crate) value: String,
    anchor: usize,
    pub(crate) caret: usize,
    limit: usize,
    preedit: Option<Preedit>,
    ime_x: Option<f32>,
    // Caret boundaries in local logical pixels, updated with each layout.
    pub(crate) stops: Vec<f32>,
}

impl TextField {
    pub fn new(value: &str, limit: usize) -> Self {
        let mut field = Self {
            value: String::new(),
            anchor: 0,
            caret: 0,
            limit,
            preedit: None,
            ime_x: None,
            stops: Vec::new(),
        };
        field.replace(value);
        field
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn selection(&self) -> (usize, usize) {
        (self.anchor.min(self.caret), self.anchor.max(self.caret))
    }
    /// Preserve the fixed end when mirroring a backward selection to a host.
    pub fn anchor_and_caret(&self) -> (usize, usize) {
        (self.anchor, self.caret)
    }
    pub fn select(&mut self, anchor: usize, caret: usize) {
        self.cancel_preedit();
        self.anchor = snap(&self.value, anchor);
        self.caret = snap(&self.value, caret);
    }
    /// Logical x positions by committed scalar boundary after the last layout.
    pub fn caret_stops(&self) -> &[f32] {
        &self.stops
    }
    /// Insertion point relative to the field's left edge after the last layout.
    pub fn caret_x(&self) -> f32 {
        self.ime_x
            .or_else(|| self.stops.get(self.caret).copied())
            .unwrap_or_default()
    }
    /// Temporary IME text. Cursor offsets are UTF-8 bytes within the marked
    /// string, as supplied by winit. The committed value and selection stay put.
    pub fn preedit(&mut self, text: &str, cursor_bytes: Option<(usize, usize)>) {
        if text.is_empty() {
            self.cancel_preedit();
            return;
        }
        let offset = |n: usize| text.get(..n).map(|p| snap(text, p.chars().count()));
        self.preedit = Some(Preedit {
            text: text.to_owned(),
            selection: cursor_bytes.and_then(|(a, b)| Some((offset(a)?, offset(b)?))),
        });
    }
    pub fn commit(&mut self, text: &str) {
        self.replace(text)
    }
    pub fn cancel_preedit(&mut self) {
        self.preedit = None;
        self.ime_x = None;
    }
    pub fn is_composing(&self) -> bool {
        self.preedit.is_some()
    }
    pub fn select_at(&mut self, x: f32, extend: bool) {
        let i = boundaries(&self.value)
            .take_while(|i| *i < self.stops.len())
            .min_by(|a, b| {
                (self.stops[*a] - x)
                    .abs()
                    .total_cmp(&(self.stops[*b] - x).abs())
            })
            .unwrap_or(0);
        self.select(if extend { self.anchor } else { i }, i);
    }
    pub fn jump(&mut self, direction: i32, extend: bool) {
        let (a, b) = self.selection();
        let pos = if !extend && a != b && direction.unsigned_abs() == 1 {
            if direction < 0 {
                a
            } else {
                b
            }
        } else if direction == -1 {
            boundaries(&self.value)
                .take_while(|i| *i < self.caret)
                .last()
                .unwrap_or(0)
        } else {
            self.caret.saturating_add_signed(direction as isize)
        };
        self.select(if extend { self.anchor } else { pos }, pos);
    }
    pub fn delete(&mut self, back: bool) {
        if self.anchor == self.caret {
            self.jump(if back { -1 } else { 1 }, true)
        }
        self.replace("");
    }
    fn byte(&self, n: usize) -> usize {
        self.value
            .char_indices()
            .nth(n)
            .map_or(self.value.len(), |(i, _)| i)
    }
    pub fn selected(&self) -> &str {
        let (a, b) = self.selection();
        &self.value[self.byte(a)..self.byte(b)]
    }
    pub fn replace(&mut self, input: &str) {
        self.cancel_preedit();
        let (a, b) = self.selection();
        let room = self.limit - (self.value.chars().count() - (b - a));
        // Read one scalar past the limit to detect a grapheme that straddles it.
        let clean: String = input
            .chars()
            .filter(|c| !c.is_control() && !matches!(c, '\u{2028}' | '\u{2029}'))
            .take(room.saturating_add(1))
            .collect();
        let mut count = 0;
        let mut bytes = 0;
        for g in clean.graphemes(true) {
            let n = g.chars().count();
            if count + n > room {
                break;
            }
            count += n;
            bytes += g.len();
        }
        self.value
            .replace_range(self.byte(a)..self.byte(b), &clean[..bytes]);
        self.caret = snap(&self.value, a + count);
        self.anchor = self.caret;
    }
}

#[derive(Clone, Copy)]
pub struct Item<'a> {
    pub label: &'a str,
    pub glyph: Glyph,
}
impl<'a> Item<'a> {
    pub const fn new(label: &'a str, glyph: Glyph) -> Self {
        Self { label, glyph }
    }
}

fn tick(p: &mut Canvas, x: f32, y: f32, amount: f32, ink: Ink) {
    let a = (amount / 0.34).min(1.);
    let b = ((amount - 0.34) / 0.66).clamp(0., 1.);
    if a > 0. {
        p.line(&[(x - 5., y), (x - 5. + 3.6 * a, y + 3.6 * a)], 2.3, ink);
    }
    if b > 0. {
        p.line(
            &[(x - 1.4, y + 3.6), (x - 1.4 + 7. * b, y + 3.6 - 7.5 * b)],
            2.3,
            ink,
        );
    }
}

enum InputStyle {
    Standard { count: bool },
    Inline,
}

impl Controls {
    fn field_face(&mut self, p: &mut Canvas, id: Id, r: Rect, active: bool) -> f32 {
        let t = self.theme;
        let over = self.hover_amount(id);
        let focus = self
            .animate(id, 2, if active { 1. } else { 0. }, self.feel.glide)
            .clamp(0., 1.);
        if self.moonrise() {
            let mut face = mix(t.paper, t.ink, 0.065 + 0.035 * over);
            let corner = 10.;
            if self.couture() {
                face = mix(face, t.accent, 0.055 * focus);
            }
            p.round(r, t.design.radius(corner), face);
            if matches!(self.hit(id).map(|h| &h.role), Some(Role::Text)) {
                if active {
                    let edge = tokens::readable(t.accent, face, tokens::CONTROL_CONTRAST);
                    let width = 1.5 + 0.5 * focus;
                    p.ring(
                        r.inset(width * 0.5),
                        (t.design.radius(corner) - width * 0.5).max(0.),
                        width,
                        edge,
                    );
                }
            } else {
                self.moonrise_focus(id, r, corner);
            }
            return focus;
        }
        let base = if t.dark() { t.well } else { t.face };
        p.surface(
            r,
            t.design.radius(13.),
            mix(mix(base, t.ink, over * 0.027), t.accent, focus * 0.055),
            t,
            Layer::Field,
        );
        let edge = mix(base, t.edge, if t.dark() { 0.23 } else { 0.65 });
        if !t.glass || focus > 0.01 {
            p.ring(
                r.inset(0.75),
                t.design.radius(13.) - 0.75,
                1. + focus * 0.5,
                mix(mix(edge, t.secondary, over * 0.26), t.accent, focus),
            );
        }
        focus
    }
    /// The host supplies text events. All visible glyphs, selection and cursor geometry are shared.
    pub fn text_input(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        prompt: Item<'_>,
        field: &mut TextField,
        count: bool,
    ) {
        self.input(p, id, r, prompt, field, InputStyle::Standard { count });
    }
    /// An input embedded in a larger surface. The host supplies the resting
    /// background. Hover and focus reveal the normal field treatment.
    pub fn inline_input(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        prompt: Item<'_>,
        field: &mut TextField,
    ) {
        self.input(p, id, r, prompt, field, InputStyle::Inline);
    }
    fn input(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        prompt: Item<'_>,
        field: &mut TextField,
        style: InputStyle,
    ) {
        self.register(id, r, prompt.label, Role::Text);
        let t = self.theme;
        let focused = self.focus == Some(id);
        let active = if matches!(style, InputStyle::Inline) && !focused && self.hover != Some(id) {
            self.animate(id, 2, 0., self.feel.glide);
            0.
        } else {
            self.field_face(p, id, r, focused)
        };
        let compact = r.h <= 36.;
        let size = if compact {
            t.design.size(14.)
        } else {
            t.design.body()
        };
        let n = field.value.chars().count();
        let (x, pulse) = if self.moonrise() {
            let left = r.x + if compact { 12. } else { 16. };
            // Reserve the same column for the placeholder, text and IME.
            // Inline and very narrow edits keep the host's whole text area.
            let room = match style {
                InputStyle::Inline => false,
                InputStyle::Standard { count: true } => r.w >= 200.,
                InputStyle::Standard { count: false } => r.w >= 144.,
            };
            if room && matches!(prompt.glyph, Glyph::Search | Glyph::Hash | Glyph::Pencil) {
                let focused_ink = if self.couture() {
                    tokens::readable(
                        t.accent,
                        mix(t.paper, t.ink, 0.12),
                        tokens::CONTROL_CONTRAST,
                    )
                } else {
                    t.ink
                };
                let ink = mix(t.secondary, focused_ink, active);
                p.moonrise_glyph(prompt.glyph, left + 10., r.cy(), 18., ink);
                (left + 32., 0.)
            } else {
                (left, 0.)
            }
        } else {
            let lag = self.animate(id, 3, n as f32, Spring::new(700., 38.));
            let pulse = (n as f32 - lag).abs().min(1.) * active;
            let jump = if self.playful() {
                active * (1. - active) * 4.
            } else {
                0.
            };
            self.animated_glyph(
                p,
                id,
                prompt.glyph,
                r.x + if compact { 19. } else { 25. },
                r.cy() - jump * 3. - pulse * 1.5,
                18.,
                mix(t.secondary, t.accent, active),
            );
            (r.x + if compact { 36. } else { 48. }, pulse)
        };
        let end = if matches!(style, InputStyle::Standard { count: true }) {
            let s = format!("{n}/{}", field.limit);
            let start = r.right() - 16. - p.width(&s, 14., Body);
            p.text(
                &s,
                start,
                r.cy() - pulse * 2.,
                14.,
                Body,
                if n == field.limit {
                    t.accent
                } else {
                    mix(t.secondary, t.accent, pulse)
                },
            );
            start - 12.
        } else {
            r.right() - 16.
        };
        if !focused {
            field.cancel_preedit();
        }
        let (a, b) = field.selection();
        let mut selection = Some(field.anchor_and_caret());
        let mut marked = None;
        let display;
        let text = if let Some(pre) = field.preedit.as_ref() {
            let mut value = field.value.clone();
            value.replace_range(field.byte(a)..field.byte(b), &pre.text);
            selection = pre.selection.map(|(i, j)| (a + i, a + j));
            marked = Some((a, a + pre.text.chars().count()));
            display = value;
            display.as_str()
        } else {
            field.value()
        };
        let empty = text.is_empty();
        let line = p.edit_line(text, size);
        let stops: Vec<f32> = line.stops().collect();
        let cursor = selection.or(marked).unwrap().1;
        let width = (end - x).max(0.);
        let offset = (stops[cursor] - width).max(0.);
        let origin = x - offset;
        let local = |v: f32| origin + v - r.x;
        field.stops.clear();
        // Keep pointer hits in the committed string's coordinate system.
        for i in 0..=n {
            let visible = match marked {
                Some((_, last)) if i >= b => last + i - b,
                Some(_) if i > a => a,
                _ => i,
            };
            field.stops.push(local(stops[visible]));
        }
        field.ime_x = marked.map(|_| local(stops[cursor]));
        let span = |a: f32, b: f32, y: f32, h: f32| {
            let left = (origin + a.min(b)).max(x);
            let right = (origin + a.max(b)).min(end);
            rect(left, y, right - left, h)
        };
        if focused {
            if let Some((a, b)) = selection {
                for (u, v) in line.ranges(a, b) {
                    p.round(
                        span(u, v, r.cy() - 12., 24.),
                        3.,
                        mix(t.well, t.accent, 0.44),
                    );
                }
            }
            if let Some((a, b)) = marked {
                for (u, v) in line.ranges(a, b) {
                    p.round(span(u, v, r.cy() + 11., 1.5), 0.7, t.accent);
                }
            }
        }
        if empty && self.moonrise() {
            let prompt = p.edit_line(prompt.label, size);
            p.draw_run(&prompt, x, r.cy(), size, t.secondary, x..end);
        } else if empty {
            p.text(prompt.label, x, r.cy(), size, Body, t.secondary);
        } else {
            p.draw_run(&line, origin, r.cy(), size, t.ink, x..end);
        }
        if focused && selection.is_some_and(|(a, b)| a == b) {
            let height = size + 3. + pulse * 4.;
            p.round(
                rect(
                    origin + stops[cursor] - 0.8,
                    r.cy() - height * 0.5,
                    1.8,
                    height,
                ),
                0.9,
                t.accent,
            );
        }
    }

    pub fn checkbox(&mut self, p: &mut Canvas, id: Id, r: Rect, label: &str, on: bool) {
        self.register(id, r, label, Role::Checkbox(on));
        let t = self.theme;
        let over = self.hover_amount(id);
        let (x, y) = (r.x + 12., r.cy());
        let edge = mix(t.edge, t.secondary, 0.54 + over * 0.4);
        if self.moonrise() {
            let square = rect(x - 11., y - 11., 22., 22.);
            if self.couture() {
                self.moonrise_focus(id, square, 2.);
                let down = self.stroke(id, Spring::new(1024., 64.)).clamp(0., 1.);
                let square = if self.reduced {
                    square
                } else {
                    square.inset(1.5 * down)
                };
                let amount = self
                    .animate(id, 2, on as u8 as f32, Spring::new(2025., 90.))
                    .clamp(0., 1.);
                let flash = 4. * amount * (1. - amount);
                let fill = mix(mix(t.paper, t.ink, over * 0.06), t.ink, amount);
                p.round(square, 2., mix(fill, t.accent, flash));
                p.ring(square.inset(0.75), 1.25, 1.5, mix(edge, t.ink, amount));
                if amount > 0.1 {
                    p.field_tick(x, y, amount, t.paper);
                }
                p.text(label, r.x + 38., y, t.design.body(), Body, t.ink);
                return;
            }
            self.moonrise_focus(id, square, 4.);
            let radius = t.design.radius(4.);
            let amount = self
                .animate(id, 2, on as u8 as f32, Spring::new(2025., 90.))
                .clamp(0., 1.);
            let fill = mix(mix(t.paper, t.ink, over * 0.05), t.accent, amount);
            let border = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
            p.round(square, radius, fill);
            p.ring(
                square.inset(0.75),
                radius - 0.75,
                1.5,
                mix(edge, border, amount),
            );
            if amount > 0.07 {
                p.field_tick(
                    x,
                    y,
                    amount,
                    tokens::readable(0xffffff, t.accent, tokens::CONTROL_CONTRAST),
                );
            }
            p.text(label, r.x + 38., y, t.design.body(), Body, t.ink);
            return;
        }
        let down = self.stroke(id, self.feel.release);
        let progress = self
            .animate(id, 2, if on { 1. } else { 0. }, Spring::new(600., 36.))
            .clamp(0., 1.);
        let pop = 4. * progress * (1. - progress);
        let size = if self.reduced {
            22.
        } else {
            22. + over * 0.7 - down * 3. + pop * 1.6
        };
        let box_r = rect(x - size / 2., y - size / 2., size, size);
        p.moving_surface(
            box_r,
            t.design.radius(6.),
            mix(mix(t.well, t.ink, over * 0.05), t.accent, progress),
            t,
            Layer::Solid,
            pop > 0. || (down != 0. && down != 1.) || (over != 0. && over != 1.),
        );
        p.ring(
            box_r.inset(0.8),
            t.design.radius(6.) - 0.8,
            1.6,
            mix(edge, t.accent, progress),
        );
        if self.playful() {
            p.glass_catch(box_r, t.design.radius(6.), t, progress);
        }
        let mark = t.on_accent();
        let amount = self.animate(id, 3, progress, self.feel.latch);
        // Follow the rising stroke with a small lift, then land flush.
        let lift = if self.playful() && on {
            1.5 * (1. - ((amount - 0.8) / 0.2).abs()).max(0.)
        } else {
            0.
        };
        if amount > 0.07 {
            // Hide the round cap below one pixel of travel.
            tick(p, x, y - lift, amount, mark);
        }
        p.text(
            label,
            r.x + 38.,
            y,
            t.design.body(),
            Body,
            mix(t.ink, t.accent, over * 0.2),
        );
    }

    /// Draw triggers in layout order. Draw the floating menu last, above its neighbors.
    pub fn dropdown(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        item: Item<'_>,
        open: bool,
    ) {
        self.register(
            id,
            r,
            &format!("{label}, {}", item.label),
            Role::Dropdown(open),
        );
        let t = self.theme;
        let f = self.field_face(p, id, r, open);
        if self.moonrise() {
            let size = t.design.body();
            let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
            let x = p.field_mark(item.glyph, r, r.cy(), mix(t.ink, accent, f));
            p.field_value(item.label, (x, r.cy()), r.right() - 43., size, t.ink);
        } else {
            let press = self.stroke(id, self.feel.release);
            let hop = if !self.playful() {
                0.
            } else {
                f * (1. - f) * 14.
            };
            self.animated_glyph(
                p,
                id,
                item.glyph,
                r.x + 25.,
                r.cy() - hop + press * 1.5,
                18.,
                t.accent,
            );
            p.text(item.label, r.x + 48., r.cy(), t.design.body(), Body, t.ink);
        }
        let (x, y) = (r.right() - 24., r.cy());
        let h = (1. - 2. * f) * 2.6;
        p.line(
            &[(x - 5.5, y - h), (x, y + h), (x + 5.5, y - h)],
            1.9,
            mix(t.secondary, t.accent, f),
        );
    }

    pub fn dropdown_menu(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        items: &[Item<'_>],
        selected: usize,
        open: bool,
    ) {
        let t = self.theme;
        let spring = if self.moonrise() {
            // Critically damped, within 1% at 170 ms.
            Spring::new(1600., 80.)
        } else {
            Spring::new(975., 52.)
        };
        let f = self
            .animate(first, 5, if open { 1. } else { 0. }, spring)
            .clamp(0., 1.);
        if f <= 0.01 && !(open && self.moonrise()) {
            return;
        }
        let row_height = 48.;
        let h = items.len() as f32 * row_height + 16.;
        let space_below = p.pixels.height() as f32 / p.scale - r.bottom();
        let above = r.y > h + 8. && space_below < r.y;
        let top = if above { r.y - h - 8. } else { r.bottom() + 8. };
        let face = rect(r.x, top, r.w, h);
        let base = if t.dark() {
            mix(t.well, t.face, 0.26)
        } else {
            t.face
        };
        // Grow from the trigger's near edge. The final hit boxes stay
        // fixed so a quick second tap can select a row during the reveal.
        let panel = if self.moonrise() {
            let height = h - 12. * (1. - f);
            let y = if above {
                face.bottom() - height
            } else {
                face.y
            };
            rect(r.x, y, r.w, height)
        } else {
            face.shift(0., if above { 1. } else { -1. } * (1. - f) * 9.)
        };
        p.reveal_popup(panel, f, |p| {
            if !t.glass && !self.moonrise() {
                p.round(
                    panel.shift(0., 4.),
                    15.,
                    mix(t.paper, 0, if t.dark() { 0.5 } else { 0.08 }),
                );
            }
            if self.moonrise() {
                p.round(panel, t.design.radius(10.), base);
            } else {
                p.surface(panel, 15., base, t, Layer::Popup);
            }
            if !t.glass && !self.moonrise() {
                p.ring(panel.inset(0.5), 14.5, 1., mix(base, t.secondary, 0.22));
            }
            for (i, item) in items.iter().enumerate() {
                let id = first + i as u32;
                let row = rect(
                    face.x + 8.,
                    face.y + 8. + row_height * i as f32,
                    face.w - 16.,
                    row_height,
                );
                if open {
                    self.register(id, row, item.label, Role::Choice(i == selected));
                    self.moonrise_focus(id, row.inset(3.), 10.);
                }
                let hover = self.hover_amount(id);
                if self.moonrise() {
                    let fill = mix(base, t.ink, 0.075 * hover);
                    if hover > 0.01 {
                        p.round(row.inset(1.), t.design.radius(6.), fill);
                    }
                    let size = t.design.label();
                    let accent = tokens::readable(t.accent, fill, tokens::CONTROL_CONTRAST);
                    let ink = if selected == i {
                        accent
                    } else {
                        mix(t.secondary, t.ink, hover)
                    };
                    let x = p.field_mark(item.glyph, face, row.cy(), ink);
                    p.field_value(item.label, (x, row.cy()), row.right() - 36., size, t.ink);
                    if selected == i {
                        p.field_tick(row.right() - 16., row.cy(), 1., accent);
                    }
                    continue;
                }
                let k = (f * (1. + i as f32 * 0.23) - i as f32 * 0.23).clamp(0., 1.);
                let settle = if self.reduced { 0. } else { 4. * k * (1. - k) };
                let row = row.shift(0., panel.y - top + 5. * (1. - k));
                let bg = mix(
                    base,
                    t.ink,
                    k * (hover * 0.065 + if selected == i { 0.055 } else { 0. }),
                );
                if !t.glass || hover > 0.1 || selected == i {
                    p.surface(row, 9., bg, t, Layer::Button);
                }
                self.animated_glyph(
                    p,
                    id,
                    item.glyph,
                    row.x + 19. + 2. * settle,
                    row.cy() - 3. * settle,
                    18.,
                    mix(bg, t.accent, k),
                );
                p.text(
                    item.label,
                    row.x + 42.,
                    row.cy(),
                    t.design.label(),
                    Body,
                    mix(bg, t.ink, k),
                );
                if selected == i {
                    tick(
                        p,
                        row.right() - 19.,
                        row.cy(),
                        ((k - 0.25) / 0.75).max(0.),
                        t.accent,
                    );
                }
            }
        });
    }
}

impl Canvas<'_> {
    // Keep the text baseline and clipping consistent between fields and menus.
    fn field_value(&mut self, label: &str, (x, y): (f32, f32), end: f32, size: f32, ink: Ink) {
        let text = self.edit_line(label, size);
        self.draw_run(&text, x, y, size, ink, x..end);
    }
}

impl Controls {
    /// A labelled action or an icon-only toggle with a stable accessible name.
    pub fn action_button(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        item: Item<'_>,
        primary: bool,
        selected: Option<bool>,
    ) {
        let t = self.theme;
        if let Some(on) = selected.filter(|_| self.moonrise()) {
            self.register(id, r, item.label, Role::Choice(on));
            self.moonrise_focus(id, r.inset(3.), 8.);
            let over = self.hover_amount(id);
            let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
            let ink = if on {
                mix(accent, t.ink, over * 0.25)
            } else {
                mix(t.secondary, t.ink, over)
            };
            let press = self.stroke(id, Spring::new(2025., 90.));
            let size = if self.reduced { 20. } else { 20. - 2. * press };
            let glyph = match item.glyph {
                Glyph::Heart | Glyph::HeartOutline if on => Glyph::Heart,
                Glyph::Heart | Glyph::HeartOutline => Glyph::HeartOutline,
                other => other,
            };
            p.moonrise_glyph(glyph, r.cx(), r.cy(), size, ink);
            return;
        }
        if self.couture() && primary && r.w >= 100. && r.h >= 36. {
            self.register(id, r, item.label, Role::Button);
            self.moonrise_focus(id, r, 0.);
            let press = self.stroke(id, Spring::new(1024., 64.)).clamp(0., 1.);
            let area = if self.reduced {
                r
            } else {
                r.inset(press * 1.5)
            };
            let over = self.hover_amount(id);
            let done = matches!(item.glyph, Glyph::Done);
            let age = self.change_age(id, done as u8 as f32);
            p.round(area, 0., t.ink);
            if done && self.playful() && age < crate::MotionTokens::WAVE {
                let sweep = (age / crate::MotionTokens::WAVE).powf(0.65);
                let start = (sweep * 1.9 - 0.9).max(0.);
                let end = (sweep * 1.9).min(1.);
                let mut fill = t.accent;
                for i in 1..=16 {
                    if crate::contrast(fill, t.paper) >= tokens::TEXT_CONTRAST {
                        break;
                    }
                    fill = mix(t.accent, t.ink, i as f32 / 16.);
                }
                p.round(
                    rect(
                        area.x + area.w * start,
                        area.y,
                        area.w * (end - start),
                        area.h,
                    ),
                    0.,
                    fill,
                );
            }
            let pad = (area.h * 0.28).min(18.);
            let x = area.x + pad;
            let h = (area.h * 0.46).min(26.);
            let end = area.right() - pad - 26.;
            if p.couture_width(item.label, h) * 0.75 <= end - x {
                p.couture_text(
                    rect(x, area.cy() - h * 0.5, end - x, h),
                    item.label,
                    t.paper,
                );
            } else {
                p.field_value(item.label, (x, area.cy()), end, t.design.label(), t.paper);
            }
            let drift = if self.playful() { over * 2. } else { 0. };
            p.moonrise_glyph(
                item.glyph,
                area.right() - pad - 9. + drift,
                area.cy(),
                18.,
                t.paper,
            );
            return;
        }
        let face = self.keycap(p, id, r, item.label, primary, self.feel.release);
        let text = selected.is_none();
        if let Some(on) = selected {
            self.hits.last_mut().unwrap().role = Role::Choice(on);
        }
        let v = self
            .animate(
                id,
                2,
                if selected == Some(true) { 1. } else { 0. },
                Spring::new(560., 33.),
            )
            .clamp(0., 1.);
        let pop = if self.playful() {
            v * (1. - v) * 4.
        } else {
            0.
        };
        let color = if primary && self.moonrise() {
            t.paper
        } else if primary {
            t.on_accent()
        } else {
            mix(t.ink, t.accent, v)
        };
        let size = t.design.size(if r.h <= 36. {
            13.
        } else if r.w < 125. {
            15.
        } else {
            16.
        });
        let icon = 18.;
        let x = if text {
            face.cx() - (p.width(item.label, size, Label) + 10.) / 2.
        } else {
            face.cx()
        };
        let y = face.cy();
        self.animated_glyph(p, id, item.glyph, x, y - pop * 3., icon, color);
        if text {
            p.text(item.label, x + icon * 0.5 + 10., y, size, Label, color);
        }
    }
}

#[test]
fn moonrise_menu_unfurls_without_moving_targets_and_closes_immediately_for_input() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let mut image = crate::Surface::new(280, 400).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &crate::Fonts::default(),
        scale: 1.,
    };
    let items = [Item::new("One", Glyph::Play), Item::new("Two", Glyph::Copy)];
    for y in [10., 340.] {
        let r = rect(10., y, 250., 48.);
        let mut draw = |ui: &mut Controls, open, dt| {
            ui.begin(dt);
            p.pixels.fill(crate::rgb(ui.theme.paper));
            ui.dropdown_menu(&mut p, 10, r, &items, 1, open);
            ui.finish(&mut p);
            p.pixels.data().to_vec()
        };
        ui.reduced = false;
        let closed = draw(&mut ui, false, 1.);
        let first = draw(&mut ui, true, 1. / 60.);
        let targets = [10, 11].map(|id| ui.hit(id).unwrap().rect);
        let full = draw(&mut ui, true, 1.);
        assert!(first != full && first != closed);
        for (id, target) in [10, 11].into_iter().zip(targets) {
            let r = ui.hit(id).unwrap().rect;
            assert_eq!(
                (r.x, r.y, r.w, r.h),
                (target.x, target.y, target.w, target.h)
            );
        }
        draw(&mut ui, false, 1. / 60.);
        assert!(ui.hit(10).is_none() && ui.hit(11).is_none());
        ui.reduced = true;
        assert!(draw(&mut ui, true, 0.) == full);
        assert!(draw(&mut ui, false, 0.) == closed);
    }
}

#[test]
fn couture_copy_confirmation_respects_reduced_motion_and_keeps_hit_area() {
    let mut ui = Controls::default();
    ui.set_couture(true);
    let mut pixels = crate::Surface::new(280, 64).unwrap();
    let mut p = Canvas {
        pixels: &mut pixels,
        fonts: &crate::Fonts::default(),
        scale: 1.,
    };
    let r = rect(8., 8., 264., 48.);
    let copy = Item::new("Copy Moonrise", Glyph::Copy);
    let done = Item::new("Copied", Glyph::Done);
    let mut draw = |ui: &mut Controls, item: Item, dt| {
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.action_button(&mut p, 11, r, item, true, None);
        ui.finish(&mut p);
        let hit = ui.hit(11).unwrap();
        assert_eq!(hit.rect, r);
        assert_eq!(hit.label, item.label);
        p.pixels.data().to_vec()
    };
    let ready = draw(&mut ui, copy, 1.);
    let live = draw(&mut ui, done, 0.1);
    let settled = draw(&mut ui, done, 1.);
    assert!(live != settled && ready != settled);
    ui.reduced = true;
    assert!(ready == draw(&mut ui, copy, 0.));
    assert!(settled == draw(&mut ui, done, 0.));
    assert!(!ui.moving);
}
