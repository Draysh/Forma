use super::*;
use serde::{Deserialize, Serialize};
pub const INDEX: Id = 810;
pub const LEFT: Id = 811;
pub const RIGHT: Id = 812;
pub const RESTORE: Id = 813;
pub const MOVE: Id = 814;
pub const GRIP: Id = 820;
pub const TABS: [(Id, &str); 3] = [(FILES, "Clips"), (INDEX, "Files"), (MONITOR, "Preview")];

fn default_dock() -> Dock {
    Dock::new(
        [vec![FILES, INDEX], vec![MONITOR]],
        [GRIP, GRIP + 1],
        256.,
        (222., 398.),
    )
}

pub struct Panels {
    pub dock: Dock,
    pub mobile: Id,
    pub wide: bool,
}
impl Default for Panels {
    fn default() -> Self {
        Self {
            dock: default_dock(),
            mobile: FILES,
            wide: false,
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Stored {
    version: u8,
    tabs: [Vec<Id>; 2],
    selected: [Option<Id>; 2],
    widths: [f32; 2],
    collapsed: [bool; 2],
    table: bool,
}

impl Cutroom {
    pub fn snapshot(&self) -> String {
        let DockState {
            tabs,
            selected,
            widths,
            collapsed,
        } = self.panels.dock.state();
        serde_json::to_string(&Stored {
            version: 1,
            tabs,
            selected,
            widths,
            collapsed,
            table: self.files.table,
        })
        .unwrap()
    }
    pub fn restore(&mut self, bytes: &str) -> bool {
        if bytes.len() > 256 {
            return false;
        }
        let Ok(Stored {
            version: 1,
            tabs,
            selected,
            widths,
            collapsed,
            table,
        }) = serde_json::from_str(bytes)
        else {
            return false;
        };
        if !self.panels.dock.restore(DockState {
            tabs,
            selected,
            widths,
            collapsed,
        }) {
            return false;
        }
        self.files.table = table;
        true
    }
    pub fn dragging(&self) -> bool {
        self.transfer.is_some() || self.panels.dock.dragging() || self.files.list.dragging()
    }
    pub fn cancel(&mut self) {
        self.transfer = None;
        self.panels.dock.cancel();
        self.files.list.pointer(3, 0., 0.);
    }
    pub(crate) fn toolbar(&mut self, ui: &mut Controls, p: &mut Canvas, end: f32, y: f32) {
        let dock = &self.panels.dock;
        for (i, id, label, g) in [
            (0, LEFT, "Left panel", Glyph::Sidebar),
            (1, RIGHT, "Right panel", Glyph::SidebarRight),
            (2, RESTORE, "Reset workspace", Glyph::Reset),
        ] {
            let b = rect(end - 385. + i as f32 * 40., y - 18., 36., 36.);
            if i == 2 {
                media_action(ui, p, id, b, Item::new(label, g), None)
            } else {
                let enabled = dock.active(i).is_some();
                ui.with_state(view::state(enabled), |ui| {
                    media_action(ui, p, id, b, Item::new(label, g), Some(dock.open(i)))
                });
            }
        }
    }
    pub(super) fn panel_action(&mut self, ui: &mut Controls, id: Id) -> bool {
        let panes = &mut self.panels;
        match id {
            FILES | MONITOR | INDEX => {
                if ui.focus.is_some() {
                    ui.focus = Some(id)
                }
                if panes.wide {
                    panes.dock.select(id)
                } else {
                    panes.mobile = id
                }
            }
            LEFT | RIGHT => {
                if ui.focus.is_some() {
                    ui.focus = Some(id)
                }
                panes.dock.toggle((id - LEFT) as usize)
            }
            RESTORE => {
                panes.dock = default_dock();
                panes.mobile = FILES;
                self.files.table = false;
            }
            MOVE..=816 => {
                let tab = TABS[(id - MOVE) as usize].0;
                let dst = 1 - panes.dock.side(tab).unwrap();
                panes.dock.place(tab, dst, usize::MAX);
                ui.focus = Some(tab);
            }
            _ => return false,
        }
        true
    }
}
