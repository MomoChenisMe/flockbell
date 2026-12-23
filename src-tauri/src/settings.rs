//! What the user chose, kept in one JSON file in the app's folder.
use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub sound: bool,
    /// Sources not shown.
    pub hidden: BTreeSet<String>,
    /// Sources ever seen, so their documents are read at the next start.
    pub known: BTreeSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { sound: true, hidden: BTreeSet::new(), known: BTreeSet::new() }
    }
}

pub fn load(file: &Path) -> Settings {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(file: &Path, settings: &Settings) {
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(file.parent().expect("the settings have a folder"))?;
        let half = file.with_extension("new");
        std::fs::write(&half, serde_json::to_vec_pretty(settings)?)?;
        std::fs::rename(half, file)
    };
    if let Err(e) = write() {
        eprintln!("flockbell: the settings were not saved: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_missing_or_broken_is_the_default() {
        let dir = std::env::temp_dir().join(format!("flockbell-settings-{}", std::process::id()));
        let file = dir.join("settings.json");
        assert_eq!(load(&file), Settings::default());
        let changed = Settings { sound: false, ..Default::default() };
        save(&file, &changed);
        assert_eq!(load(&file), changed);
        std::fs::write(&file, "{\"sound\":false}").unwrap();
        assert_eq!(load(&file), changed);
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(load(&file), Settings::default());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
