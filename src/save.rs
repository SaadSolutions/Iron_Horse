//! Saving and loading the game to a human-readable RON file.
//!
//! Only things that change while playing are saved (see [`SaveData`]);
//! static content such as dialogue and item definitions is reloaded from
//! the game's assets. If the shape of [`SaveData`] changes incompatibly,
//! bump [`SAVE_VERSION`] so old saves are rejected with a clear message.

use std::fmt;
use std::fs;
use std::path::Path;

use macroquad::math::Vec2;
use serde::{Deserialize, Serialize};

use crate::progress::Progress;

pub const SAVE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub player_position: Vec2,
    pub progress: Progress,
}

impl SaveData {
    pub fn new(player_position: Vec2, progress: Progress) -> Self {
        Self {
            version: SAVE_VERSION,
            player_position,
            progress,
        }
    }

    pub fn to_ron(&self) -> Result<String, SaveError> {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map_err(|error| SaveError::Format(error.to_string()))
    }

    pub fn from_ron(text: &str) -> Result<Self, SaveError> {
        let data: SaveData =
            ron::from_str(text).map_err(|error| SaveError::Format(error.to_string()))?;
        if data.version != SAVE_VERSION {
            return Err(SaveError::UnsupportedVersion(data.version));
        }
        Ok(data)
    }

    pub fn write_to(&self, path: &Path) -> Result<(), SaveError> {
        fs::write(path, self.to_ron()?).map_err(SaveError::Io)
    }

    pub fn read_from(path: &Path) -> Result<Self, SaveError> {
        let text = fs::read_to_string(path).map_err(SaveError::Io)?;
        Self::from_ron(&text)
    }
}

#[derive(Debug)]
pub enum SaveError {
    Io(std::io::Error),
    Format(String),
    UnsupportedVersion(u32),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Io(error) if error.kind() == std::io::ErrorKind::NotFound => {
                write!(f, "no save file found")
            }
            SaveError::Io(error) => write!(f, "{error}"),
            SaveError::Format(message) => write!(f, "save file is corrupted: {message}"),
            SaveError::UnsupportedVersion(version) => write!(
                f,
                "save file version {version} is not supported (expected {SAVE_VERSION})"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ItemId, PlacementId};
    use crate::progress::Effect;

    fn sample() -> SaveData {
        let mut progress = Progress::default();
        progress.collect(&PlacementId::from("apple_1"), &ItemId::from("apple"));
        progress.apply(&Effect::SetFlag("met_smith".into()));
        SaveData::new(Vec2::new(12.5, 40.0), progress)
    }

    #[test]
    fn round_trips_through_text() {
        let data = sample();
        let text = data.to_ron().unwrap();
        assert_eq!(SaveData::from_ron(&text).unwrap(), data);
    }

    #[test]
    fn round_trips_through_a_file() {
        let path = std::env::temp_dir().join(format!("iron_horse_test_{}.ron", std::process::id()));
        let data = sample();
        data.write_to(&path).unwrap();
        let loaded = SaveData::read_from(&path);
        fs::remove_file(&path).ok();
        assert_eq!(loaded.unwrap(), data);
    }

    #[test]
    fn rejects_other_versions() {
        let mut data = sample();
        data.version = SAVE_VERSION + 1;
        let text = data.to_ron().unwrap();
        assert!(matches!(
            SaveData::from_ron(&text),
            Err(SaveError::UnsupportedVersion(_))
        ));
    }
}
