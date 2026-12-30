//! Native I/O for the standalone appearance study. Never overwrite Studio defaults.
use forma_studio::Studio;
use std::{fs, io, path::PathBuf};

fn profile_path() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".config")))
        .map(|dir| dir.join("forma/moonrise-v1.json"))
}

pub fn load(studio: &mut Studio) {
    if let Some(path) = profile_path() {
        if fs::metadata(&path).is_ok_and(|m| m.len() <= 8192) {
            if let Ok(data) = fs::read_to_string(path) {
                studio.components.moonrise.restore(&data);
            }
        }
    }
}

fn save(data: &str) -> io::Result<()> {
    let path = profile_path().ok_or_else(|| io::Error::other("no preferences directory"))?;
    if data.is_empty() {
        return match fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, data)?;
    fs::rename(temp, path)
}

pub fn sync(studio: &mut Studio) {
    if let Some(data) = studio.components.moonrise.save.take() {
        if let Err(e) = save(&data) {
            eprintln!("Could not save Moonrise preferences: {e}");
            studio.copied(false);
        }
    }
    if let Some(data) = studio.components.moonrise.export.take() {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("Moonrise.json")
            .add_filter("Moonrise appearance", &["json"])
            .save_file()
        {
            if let Err(e) = fs::write(path, data) {
                eprintln!("Could not export Moonrise profile: {e}");
                studio.copied(false);
            }
        } else {
            studio.copied(false);
        }
    }
}
