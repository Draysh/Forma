//! Reusable desktop application controls. All coordinates are logical pixels.
use crate::{mix, rect, Canvas, Controls, FontStyle::Label, Id, Item, Layer, Rect, Role, Spring};

/// Bounded snapshot history. Pass the same group while typing or dragging,
/// then end_group at the next gesture boundary. None is a discrete change.
pub struct History<T> {
    current: T,
    past: std::collections::VecDeque<T>,
    future: Vec<T>,
    limit: usize,
    group: Option<Id>,
}
impl<T: PartialEq> History<T> {
    pub fn new(current: T, limit: usize) -> Self {
        Self {
            current,
            past: Default::default(),
            future: Vec::new(),
            limit,
            group: None,
        }
    }
    pub fn value(&self) -> &T {
        &self.current
    }
    pub fn set(&mut self, next: T, group: Option<Id>) {
        if next == self.current {
            return;
        }
        let old = std::mem::replace(&mut self.current, next);
        if self.limit > 0 && (group.is_none() || group != self.group) {
            if self.past.len() == self.limit {
                self.past.pop_front();
            }
            self.past.push_back(old);
        }
        self.future.clear();
        self.group = group;
    }
    pub fn end_group(&mut self) {
        self.group = None;
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        self.end_group();
        let Some(prev) = self.past.pop_back() else {
            return false;
        };
        self.future.push(std::mem::replace(&mut self.current, prev));
        true
    }
    pub fn redo(&mut self) -> bool {
        self.end_group();
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past
            .push_back(std::mem::replace(&mut self.current, next));
        true
    }
}

/// Width of a leading pane. A collapsed rail preserves the expanded width.
pub struct SplitPane {
    width: f32,
    min: f32,
    max: f32,
    rail: f32,
    drag: Option<f32>,
    pub collapsed: bool,
}
impl SplitPane {
    pub fn new(width: f32, min: f32, max: f32, rail: f32) -> Self {
        Self {
            width: width.clamp(min, max),
            min,
            max,
            rail,
            drag: None,
            collapsed: false,
        }
    }
    pub fn width(&self) -> f32 {
        if self.collapsed {
            self.rail
        } else {
            self.width
        }
    }
    /// Ease only the collapse transition. Resizing follows the pointer directly.
    pub fn animated_width(&self, ui: &mut Controls, id: Id) -> f32 {
        let v = ui
            .animate(
                id,
                10,
                if self.collapsed { 1. } else { 0. },
                Spring::new(480., 43.),
            )
            .clamp(0., 1.);
        self.width + (self.rail - self.width) * v
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn cancel(&mut self) {
        self.drag = None
    }
    pub fn resize(&mut self, width: f32) {
        self.width = width.clamp(self.min, self.max);
    }
    /// Route pointer phases here before Controls::pointer. The handle also
    /// exposes Role::Slider for keyboard and assistive step actions.
    pub fn pointer(&mut self, ui: &mut Controls, id: Id, phase: u8, x: f32, y: f32) -> bool {
        if phase == 1
            && !self.collapsed
            && ui
                .hit(id)
                .is_some_and(|h| h.state.enabled() && h.rect.contains(x, y))
        {
            ui.cancel_pointer();
            ui.focus = Some(id);
            self.drag = Some(x - self.width);
        }
        let Some(dx) = self.drag else { return false };
        if phase != 3 {
            self.resize(x - dx)
        }
        if phase >= 2 {
            self.drag = None
        }
        true
    }
    pub fn handle(&self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, label: &str) {
        if self.collapsed {
            return;
        }
        ui.register(
            id,
            r,
            label,
            Role::Slider {
                min: self.min,
                max: self.max,
                value: self.width,
            },
        );
        let h = ui
            .hover_amount(id)
            .max(if self.drag.is_some() { 1. } else { 0. });
        p.round(
            rect(r.cx() - 2., r.cy() - 17. - 6. * h, 4., 34. + 12. * h),
            2.,
            mix(ui.theme.rail, ui.theme.accent, h),
        );
    }
}
impl Controls {
    /// Compact toolbar action with a spoken label and normal button semantics.
    pub fn icon_button(&mut self, p: &mut Canvas, id: Id, r: Rect, item: Item<'_>) {
        self.action_button(p, id, r, item, false, Some(false));
        self.hits.last_mut().unwrap().role = Role::Button;
    }
    /// Labelled navigation row, switching to an icon rail below 100px.
    pub fn navigation(&mut self, p: &mut Canvas, id: Id, r: Rect, item: Item<'_>, selected: bool) {
        self.register(id, r, item.label, Role::Choice(selected));
        let t = self.theme;
        let v = self
            .animate(
                id,
                8,
                if selected { 1. } else { 0. },
                Spring::new(520., 36.),
            )
            .clamp(0., 1.);
        let h = self.hover_amount(id);
        if v + h > 0.001 {
            p.round(
                r,
                t.design.radius(14.),
                mix(
                    mix(t.well, t.face, h * 0.65),
                    mix(t.face, t.accent, 0.12),
                    v,
                ),
            );
        }
        let narrow = r.w < 100.;
        let lift = if !self.playful() {
            0.
        } else {
            v * (1. - v) * 12.
        };
        p.glyph(
            item.glyph,
            if narrow { r.cx() } else { r.x + 24. },
            r.cy() - lift,
            18.,
            mix(t.secondary, t.accent, v),
        );
        if !narrow {
            p.text(
                item.label,
                r.x + 47.,
                r.cy(),
                t.design.label(),
                Label,
                mix(t.secondary, t.ink, v.max(h)),
            );
        }
    }
    /// A removable tag. The caller can wrap the next tag using the returned bounds.
    pub fn tag_chip(&mut self, p: &mut Canvas, id: Id, x: f32, y: f32, label: &str) -> Rect {
        let r = rect(x, y, p.width(label, 15., Label) + 47., 35.);
        self.register(id, r, &format!("Remove {label}"), Role::Button);
        let t = self.theme;
        let h = self.hover_amount(id);
        p.round(r, 17.5, mix(t.face, t.accent, 0.07 + 0.12 * h));
        p.text(label, x + 14., r.cy(), 15., Label, t.ink);
        for d in [-4., 4.] {
            p.line(
                &[(r.right() - 21., r.cy() - d), (r.right() - 13., r.cy() + d)],
                1.6,
                mix(t.secondary, t.ink, h),
            );
        }
        r
    }
}

/// One transient notice with an optional action. Timed from the host frame clock.
#[derive(Default)]
pub struct Toast {
    message: String,
    age: f32,
    action: Option<(Id, String)>,
}
impl Toast {
    pub fn show(&mut self, message: &str, action: Option<(Id, &str)>) {
        self.message = message.into();
        self.age = 0.;
        self.action = action.map(|(i, s)| (i, s.into()))
    }
    pub fn clear(&mut self) {
        self.message.clear()
    }
    pub fn paint(&mut self, ui: &mut Controls, p: &mut Canvas, view: Rect, dt: f32) {
        if self.message.is_empty() {
            return;
        }
        self.age += dt;
        if self.age >= 3.6 {
            self.clear();
            return;
        }
        ui.moving = true;
        let t = ui.theme;
        let extra = self
            .action
            .as_ref()
            .map_or(0., |(_, label)| p.width(label, 15., Label) + 24.);
        let width = (p.width(&self.message, 15., Label) + 40. + extra).min(view.w);
        let offset = if ui.reduced {
            0.
        } else {
            14. * (1. - (self.age * 4.8).min(1.)).powi(3)
        };
        let r = rect(
            view.cx() - width / 2.,
            view.bottom() - 60. + offset,
            width,
            46.,
        );
        p.surface(r, 20., t.face, t, Layer::Popup);
        p.text(&self.message, r.x + 20., r.cy(), 15., Label, t.ink);
        if let Some((id, label)) = &self.action {
            let action = rect(r.right() - extra - 9., r.y, extra, r.h);
            ui.register(*id, action, label, Role::Button);
            p.center(
                label,
                action,
                15.,
                Label,
                mix(t.accent, t.ink, ui.hover_amount(*id)),
            );
        }
    }
}

/// Numeric editor that preserves invalid drafts. The host can route arrow keys
/// to step while focused. Use value() to gate commits.
pub struct IntegerField {
    pub text: crate::TextField,
    range: std::ops::RangeInclusive<u32>,
}
impl IntegerField {
    pub fn new(value: u32, range: std::ops::RangeInclusive<u32>) -> Self {
        assert!(!range.is_empty());
        Self {
            text: crate::TextField::new(&value.to_string(), 10),
            range,
        }
    }
    pub fn value(&self) -> Option<u32> {
        let s = self.text.value();
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok().filter(|n| self.range.contains(n))
    }
    pub fn step(&mut self, by: i32) {
        let n = self.value().map_or(*self.range.start(), |n| {
            n.saturating_add_signed(by)
                .clamp(*self.range.start(), *self.range.end())
        });
        self.text = crate::TextField::new(&n.to_string(), 10);
        self.text.select(0, usize::MAX)
    }
    pub fn show(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, prompt: Item<'_>) {
        let state = if self.value().is_some() {
            crate::ControlState::Ready
        } else {
            crate::ControlState::Invalid
        };
        ui.with_state(state, |ui| {
            ui.text_input(p, id, r, prompt, &mut self.text, false)
        })
    }
}

/// A keyboard binding distinguishes keypad digits from the main row.
/// Pass the platform's key location when recording or matching a binding.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey {
    pub key: char,
    pub shift: bool,
    pub primary: bool,
    pub keypad: bool,
}
impl Hotkey {
    pub fn capture(
        key: char,
        shift: bool,
        primary: bool,
        keypad: bool,
        reserved: &[Self],
    ) -> Option<Self> {
        let binding = Self {
            key: key.to_ascii_uppercase(),
            shift,
            primary,
            keypad,
        };
        (key.is_ascii_alphanumeric()
            && (!keypad || key.is_ascii_digit())
            && !reserved.contains(&binding))
        .then_some(binding)
    }
    pub fn label(self) -> String {
        format!(
            "{}{}{}{}",
            if self.primary { "Ctrl + " } else { "" },
            if self.shift { "Shift + " } else { "" },
            if self.keypad { "Num " } else { "" },
            self.key
        )
    }
}
impl Controls {
    /// A vertical popup with one action per row. Give the first item an ID
    /// and reserve the following IDs for the rest. Isolate input with Overlays.
    pub fn action_menu(&mut self, p: &mut Canvas, first: Id, r: Rect, items: &[Item<'_>]) {
        if items.is_empty() {
            return;
        }
        let t = self.theme;
        p.surface(r, 22., t.well, t, Layer::Popup);
        let pitch = (r.h - 20.) / items.len() as f32;
        for (i, &item) in items.iter().enumerate() {
            let row = rect(
                r.x + 10.,
                r.y + 12. + pitch * i as f32,
                r.w - 20.,
                pitch - 4.,
            );
            self.navigation(p, first + i as Id, row, item, false);
            self.hits.last_mut().unwrap().role = Role::Button;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_and_branches() {
        let mut h = History::new(0, 2);
        for i in 1..10 {
            h.set(i, Some(3))
        }
        h.end_group();
        h.set(10, Some(3));
        h.set(11, None);
        assert!(h.undo() && h.undo() && !h.undo());
        assert_eq!(*h.value(), 9);
        assert!(h.redo());
        h.set(22, None);
        assert!(!h.redo());
    }
}
