//! Optional, versioned workspace preferences. No clip names or content.
use forma_studio::reel::cutroom::Cutroom;
use std::{fs, path::PathBuf};
pub struct Preferences {
    path: Option<PathBuf>,
    last: String,
}
impl Preferences {
    pub fn load(room: &mut Cutroom) -> Self {
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".config")));
        Self::at(room, dir.map(|d| d.join("forma/cutroom-v1.json")))
    }
    fn at(room: &mut Cutroom, path: Option<PathBuf>) -> Self {
        if let Some(file) = &path {
            if fs::metadata(file).is_ok_and(|m| m.len() <= 256) {
                if let Ok(bytes) = fs::read_to_string(file) {
                    room.restore(&bytes);
                }
            }
        }
        Self {
            path,
            last: room.snapshot(),
        }
    }
    pub fn sync(&mut self, room: &Cutroom) {
        if !room.visible || room.dragging() {
            return;
        }
        let Some(file) = &self.path else { return };
        let next = room.snapshot();
        if self.last == next {
            return;
        }
        self.last = next;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        let result = fs::create_dir_all(file.parent().unwrap())
            .and_then(|_| fs::write(&temp, &self.last))
            .and_then(|_| fs::rename(&temp, file));
        if let Err(e) = result {
            eprintln!("Could not save Cutroom layout: {e}")
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_layout_round_trip() {
        let path = std::env::temp_dir().join(format!("forma-layout-{}.json", std::process::id()));
        let mut a = Cutroom::default();
        a.visible = true;
        let mut prefs = Preferences::at(&mut a, Some(path.clone()));
        a.panels.dock.toggle(0);
        prefs.sync(&a);
        let mut b = Cutroom::default();
        Preferences::at(&mut b, Some(path.clone()));
        assert_eq!(b.snapshot(), a.snapshot());
        fs::remove_file(path).unwrap();
    }
}
