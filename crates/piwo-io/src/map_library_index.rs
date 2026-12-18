//! Persistent `MapLibrary` index (`PIWO08`): saved `LevelMap` files with their name and the
//! time of the last successful open.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Version of the `MapLibrary` index file format.
pub const MAP_LIBRARY_FORMAT_VERSION: u32 = 1;

/// One saved `LevelMap` known to the `MapLibrary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapLibraryEntry {
    /// File of the saved `LevelMap`; identifies the entry.
    pub path: PathBuf,
    /// `LevelMap` name as of the last save or successful open.
    pub name: String,
    /// Time of the last successful open; `None` for a map that was never opened.
    pub last_opened: Option<DateTime<Utc>>,
}

/// Errors of reading or writing the `MapLibrary` index file.
#[derive(Debug, Error)]
pub enum MapLibraryIndexError {
    /// The index file exists but could not be read.
    #[error("failed to read map library index '{path}': {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// The index file could not be written.
    #[error("failed to write map library index '{path}': {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// The index file is not a valid index document.
    #[error("map library index is corrupt: {0}")]
    Corrupt(String),

    /// The index file declares an unsupported format version.
    #[error("unsupported map library index version {found}, supported {supported}")]
    UnsupportedVersion { found: u32, supported: u32 },
}

#[derive(Serialize, Deserialize)]
struct IndexFile {
    format_version: u32,
    entries: Vec<MapLibraryEntry>,
}

/// Entries of the `MapLibrary`, at most one per file path, in insertion order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapLibraryIndex {
    entries: Vec<MapLibraryEntry>,
}

impl MapLibraryIndex {
    /// Empty index.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Reads the index stored in `path`; a missing file gives an empty index.
    pub fn load(path: &Path) -> Result<Self, MapLibraryIndexError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(source) => {
                return Err(MapLibraryIndexError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        };
        let file: IndexFile = serde_json::from_str(&text)
            .map_err(|err| MapLibraryIndexError::Corrupt(err.to_string()))?;
        if file.format_version != MAP_LIBRARY_FORMAT_VERSION {
            return Err(MapLibraryIndexError::UnsupportedVersion {
                found: file.format_version,
                supported: MAP_LIBRARY_FORMAT_VERSION,
            });
        }
        let mut index = Self::new();
        for entry in file.entries {
            index.upsert(entry);
        }
        Ok(index)
    }

    /// Writes the index to `path` through a temporary file, so a failed write keeps the
    /// previous index intact. Missing parent directories are created.
    pub fn save(&self, path: &Path) -> Result<(), MapLibraryIndexError> {
        let write_error = |source| MapLibraryIndexError::Write {
            path: path.to_path_buf(),
            source,
        };
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(write_error)?;
        }
        let file = IndexFile {
            format_version: MAP_LIBRARY_FORMAT_VERSION,
            entries: self.entries.clone(),
        };
        let json = serde_json::to_string_pretty(&file)
            .map_err(|err| write_error(std::io::Error::other(err)))?;
        let mut temp = path.as_os_str().to_owned();
        temp.push(".tmp");
        let temp = PathBuf::from(temp);
        if let Err(source) = std::fs::write(&temp, json) {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(source));
        }
        std::fs::rename(&temp, path).map_err(|source| {
            let _ = std::fs::remove_file(&temp);
            write_error(source)
        })
    }

    /// All entries in insertion order.
    #[must_use]
    pub fn entries(&self) -> &[MapLibraryEntry] {
        &self.entries
    }

    /// Entry stored for `path`, if any.
    #[must_use]
    pub fn entry(&self, path: &Path) -> Option<&MapLibraryEntry> {
        self.entries.iter().find(|entry| entry.path == path)
    }

    /// Records that a map named `name` was saved to `path`. A new entry has no open time;
    /// an existing entry keeps its open time and takes the new name.
    pub fn record_saved(&mut self, path: &Path, name: &str) {
        let last_opened = self.entry(path).and_then(|entry| entry.last_opened);
        self.upsert(MapLibraryEntry {
            path: path.to_path_buf(),
            name: name.to_owned(),
            last_opened,
        });
    }

    /// Records a successful open of the map named `name` from `path` at `opened_at`.
    pub fn record_opened(&mut self, path: &Path, name: &str, opened_at: DateTime<Utc>) {
        self.upsert(MapLibraryEntry {
            path: path.to_path_buf(),
            name: name.to_owned(),
            last_opened: Some(opened_at),
        });
    }

    /// Removes the entry for `path`; returns whether one existed. The map file is kept.
    pub fn remove(&mut self, path: &Path) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.path != path);
        self.entries.len() != before
    }

    fn upsert(&mut self, entry: MapLibraryEntry) {
        match self.entries.iter_mut().find(|e| e.path == entry.path) {
            Some(existing) => *existing = entry,
            None => self.entries.push(entry),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 18, hour, 0, 0).unwrap()
    }

    #[test]
    fn missing_index_file_is_an_empty_library() {
        let dir = tempfile::tempdir().unwrap();
        let index = MapLibraryIndex::load(&dir.path().join("library.json")).unwrap();
        assert!(index.entries().is_empty());
    }

    #[test]
    fn saving_keeps_open_time_and_opening_sets_it() {
        let mut index = MapLibraryIndex::new();
        let path = Path::new("maps/a.json");
        index.record_saved(path, "A");
        assert_eq!(index.entry(path).unwrap().last_opened, None);

        index.record_opened(path, "A", at(10));
        index.record_saved(path, "A2");
        let entry = index.entry(path).unwrap();
        assert_eq!(entry.name, "A2");
        assert_eq!(entry.last_opened, Some(at(10)));
        assert_eq!(index.entries().len(), 1);
    }

    #[test]
    fn index_round_trips_through_a_file_including_never_opened_entries() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nested").join("library.json");
        let mut index = MapLibraryIndex::new();
        index.record_saved(Path::new("a.json"), "A");
        index.record_opened(Path::new("b.json"), "B", at(9));
        index.save(&file).unwrap();

        assert_eq!(MapLibraryIndex::load(&file).unwrap(), index);
    }

    #[test]
    fn corrupt_or_unsupported_index_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("library.json");
        std::fs::write(&file, "{ not json").unwrap();
        assert!(matches!(
            MapLibraryIndex::load(&file),
            Err(MapLibraryIndexError::Corrupt(_))
        ));
        std::fs::write(&file, r#"{"format_version": 7, "entries": []}"#).unwrap();
        assert!(matches!(
            MapLibraryIndex::load(&file),
            Err(MapLibraryIndexError::UnsupportedVersion { found: 7, .. })
        ));
    }

    #[test]
    fn remove_drops_only_the_entry() {
        let mut index = MapLibraryIndex::new();
        index.record_saved(Path::new("a.json"), "A");
        assert!(index.remove(Path::new("a.json")));
        assert!(!index.remove(Path::new("a.json")));
        assert!(index.entries().is_empty());
    }
}
