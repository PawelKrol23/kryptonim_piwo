//! `MapLibrary` use cases (`PIWO08`): browse saved `LevelMap` files, sort and group them, and
//! open one while recording the time of the last successful open.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, TimeZone, Utc};
use piwo_domain::MapChanged;
use piwo_io::{MapLibraryEntry, MapLibraryIndex};

use crate::error::AppError;
use crate::session::EditorSession;

/// File name of the `MapLibrary` index inside the application data directory.
pub const MAP_LIBRARY_FILE_NAME: &str = "map_library.json";

/// Label of the group holding maps that were never opened.
pub const NEVER_OPENED_GROUP_LABEL: &str = "Nigdy nieotwierane";

/// Field the `MapLibrary` rows are sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySortKey {
    /// Map name, case-insensitive; ties are broken by file path.
    #[default]
    Name,
    /// Time of the last successful open; never-opened maps always come last.
    LastOpened,
}

/// Sort order of the `MapLibrary` rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibrarySort {
    pub key: LibrarySortKey,
    pub ascending: bool,
}

impl Default for LibrarySort {
    fn default() -> Self {
        Self {
            key: LibrarySortKey::Name,
            ascending: true,
        }
    }
}

/// How the `MapLibrary` rows are grouped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryGrouping {
    /// One flat list.
    #[default]
    None,
    /// One group per map name.
    Name,
    /// One group per calendar date of the last successful open.
    OpenDate,
}

/// Group of `MapLibrary` rows with its label; rows keep the chosen sort order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryGroup<'a> {
    pub label: String,
    pub entries: Vec<&'a MapLibraryEntry>,
}

/// Outcome of [`MapLibrary::open_map`]: the map was opened; `index_error` reports a failure
/// to persist the new last-open time, which is still kept in memory.
#[derive(Debug)]
pub struct LibraryOpen {
    pub event: MapChanged,
    pub index_error: Option<AppError>,
}

/// Text of a last-open time in the local time zone, e.g. `2026-12-18 14:05:09`; `nigdy` for a
/// map that was never opened.
#[must_use]
pub fn format_last_opened(last_opened: Option<DateTime<Utc>>) -> String {
    last_opened.map_or_else(
        || "nigdy".to_owned(),
        |time| {
            time.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        },
    )
}

/// Saved `LevelMap` files with their names and last-open times, persisted in an index file.
#[derive(Debug, Clone)]
pub struct MapLibrary {
    index_path: PathBuf,
    index: MapLibraryIndex,
}

impl MapLibrary {
    /// Default index location in the user's application data directory; `None` when the
    /// platform provides no such directory.
    #[must_use]
    pub fn default_index_path() -> Option<PathBuf> {
        directories::ProjectDirs::from("pl", "Piwkodziarze", "PIWO")
            .map(|dirs| dirs.data_dir().join(MAP_LIBRARY_FILE_NAME))
    }

    /// Loads the library stored in `index_path`; a missing file gives an empty library.
    pub fn load(index_path: impl Into<PathBuf>) -> Result<Self, AppError> {
        let index_path = index_path.into();
        let index = MapLibraryIndex::load(&index_path)?;
        Ok(Self { index_path, index })
    }

    /// File the library is persisted in.
    #[must_use]
    pub fn index_path(&self) -> &Path {
        &self.index_path
    }

    /// All entries in insertion order.
    #[must_use]
    pub fn entries(&self) -> &[MapLibraryEntry] {
        self.index.entries()
    }

    /// Entry stored for the map file `path`, if any.
    #[must_use]
    pub fn entry(&self, path: &Path) -> Option<&MapLibraryEntry> {
        self.index.entry(path)
    }

    /// Adds or renames the entry of a map just saved to `path`; its open time is kept.
    pub fn record_saved(&mut self, path: &Path, name: &str) -> Result<(), AppError> {
        self.index.record_saved(path, name);
        self.persist()
    }

    /// Opens the map stored in `path` into `session`.
    ///
    /// The last-open time becomes `now` and is persisted only when the map was opened
    /// successfully. A missing or invalid file returns an error and leaves the entry, the
    /// index file and the open document unchanged.
    pub fn open_map(
        &mut self,
        session: &mut EditorSession,
        path: &Path,
        now: DateTime<Utc>,
    ) -> Result<LibraryOpen, AppError> {
        let event = session.open_map_file(path)?;
        let name = session
            .current_map()
            .map(|map| map.name().to_owned())
            .unwrap_or_default();
        self.index.record_opened(path, &name, now);
        Ok(LibraryOpen {
            event,
            index_error: self.persist().err(),
        })
    }

    /// [`MapLibrary::open_map`] at the current time.
    pub fn open_map_now(
        &mut self,
        session: &mut EditorSession,
        path: &Path,
    ) -> Result<LibraryOpen, AppError> {
        self.open_map(session, path, Utc::now())
    }

    /// Removes the entry of `path` from the library; the map file itself is kept.
    pub fn remove(&mut self, path: &Path) -> Result<bool, AppError> {
        let removed = self.index.remove(path);
        if removed {
            self.persist()?;
        }
        Ok(removed)
    }

    /// Entries in the given sort order.
    #[must_use]
    pub fn sorted(&self, sort: LibrarySort) -> Vec<&MapLibraryEntry> {
        let mut rows: Vec<&MapLibraryEntry> = self.index.entries().iter().collect();
        rows.sort_by(|a, b| {
            let by_name = || {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then_with(|| a.path.cmp(&b.path))
            };
            match sort.key {
                LibrarySortKey::Name if sort.ascending => by_name(),
                LibrarySortKey::Name => by_name().reverse(),
                LibrarySortKey::LastOpened => match (a.last_opened, b.last_opened) {
                    (Some(x), Some(y)) if sort.ascending => x.cmp(&y).then_with(by_name),
                    (Some(x), Some(y)) => y.cmp(&x).then_with(by_name),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => by_name(),
                },
            }
        });
        rows
    }

    /// Entries grouped by `grouping`, each group in the given sort order.
    ///
    /// Groups appear in the order of their first row in the sorted list. Never-opened maps
    /// always form a separate last group, labelled [`NEVER_OPENED_GROUP_LABEL`]. Open dates
    /// are calendar dates in `time_zone`, formatted `YYYY-MM-DD`.
    #[must_use]
    pub fn grouped<Tz: TimeZone>(
        &self,
        grouping: LibraryGrouping,
        sort: LibrarySort,
        time_zone: &Tz,
    ) -> Vec<LibraryGroup<'_>> {
        let rows = self.sorted(sort);
        if grouping == LibraryGrouping::None {
            return vec![LibraryGroup {
                label: String::new(),
                entries: rows,
            }];
        }

        let mut groups: Vec<LibraryGroup<'_>> = Vec::new();
        let mut never_opened = Vec::new();
        for entry in rows {
            let Some(opened) = entry.last_opened else {
                never_opened.push(entry);
                continue;
            };
            let label = match grouping {
                LibraryGrouping::Name => entry.name.clone(),
                LibraryGrouping::OpenDate | LibraryGrouping::None => opened
                    .with_timezone(time_zone)
                    .date_naive()
                    .format("%Y-%m-%d")
                    .to_string(),
            };
            match groups.iter_mut().find(|group| group.label == label) {
                Some(group) => group.entries.push(entry),
                None => groups.push(LibraryGroup {
                    label,
                    entries: vec![entry],
                }),
            }
        }
        if !never_opened.is_empty() {
            groups.push(LibraryGroup {
                label: NEVER_OPENED_GROUP_LABEL.to_owned(),
                entries: never_opened,
            });
        }
        groups
    }

    /// [`MapLibrary::grouped`] with calendar dates in the local time zone.
    #[must_use]
    pub fn grouped_local(
        &self,
        grouping: LibraryGrouping,
        sort: LibrarySort,
    ) -> Vec<LibraryGroup<'_>> {
        self.grouped(grouping, sort, &Local)
    }

    fn persist(&self) -> Result<(), AppError> {
        self.index.save(&self.index_path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn at(day: u32, hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
    }

    fn library_with(entries: &[(&str, &str, Option<DateTime<Utc>>)]) -> MapLibrary {
        let mut index = MapLibraryIndex::new();
        for (path, name, opened) in entries {
            match opened {
                Some(time) => index.record_opened(Path::new(path), name, *time),
                None => index.record_saved(Path::new(path), name),
            }
        }
        MapLibrary {
            index_path: PathBuf::from("unused.json"),
            index,
        }
    }

    fn names(rows: &[&MapLibraryEntry]) -> Vec<String> {
        rows.iter().map(|entry| entry.name.clone()).collect()
    }

    #[test]
    fn sorts_by_name_case_insensitively_in_both_directions() {
        let library = library_with(&[
            ("c.json", "cave", None),
            ("a.json", "Arena", Some(at(1, 8))),
            ("b.json", "bridge", Some(at(2, 8))),
        ]);
        let ascending = LibrarySort::default();
        assert_eq!(
            names(&library.sorted(ascending)),
            ["Arena", "bridge", "cave"]
        );
        let descending = LibrarySort {
            ascending: false,
            ..ascending
        };
        assert_eq!(
            names(&library.sorted(descending)),
            ["cave", "bridge", "Arena"]
        );
    }

    #[test]
    fn sorts_by_last_open_with_never_opened_last() {
        let library = library_with(&[
            ("n.json", "never", None),
            ("old.json", "old", Some(at(1, 8))),
            ("new.json", "new", Some(at(3, 8))),
        ]);
        let newest_first = LibrarySort {
            key: LibrarySortKey::LastOpened,
            ascending: false,
        };
        assert_eq!(
            names(&library.sorted(newest_first)),
            ["new", "old", "never"]
        );
        let oldest_first = LibrarySort {
            ascending: true,
            ..newest_first
        };
        assert_eq!(
            names(&library.sorted(oldest_first)),
            ["old", "new", "never"]
        );
    }

    #[test]
    fn groups_by_open_date_with_a_separate_never_opened_group() {
        let library = library_with(&[
            ("a.json", "a", Some(at(18, 9))),
            ("b.json", "b", Some(at(17, 22))),
            ("c.json", "c", Some(at(18, 23))),
            ("d.json", "d", None),
        ]);
        let sort = LibrarySort::default();
        let groups = library.grouped(LibraryGrouping::OpenDate, sort, &Utc);
        let summary: Vec<_> = groups
            .iter()
            .map(|g| (g.label.as_str(), names(&g.entries)))
            .collect();
        assert_eq!(
            summary,
            [
                ("2026-12-18", vec!["a".to_owned(), "c".to_owned()]),
                ("2026-12-17", vec!["b".to_owned()]),
                (NEVER_OPENED_GROUP_LABEL, vec!["d".to_owned()]),
            ]
        );

        // 23:00 UTC is already the next calendar day in UTC+2.
        let plus_two = FixedOffset::east_opt(2 * 3600).unwrap();
        let groups = library.grouped(LibraryGrouping::OpenDate, sort, &plus_two);
        assert_eq!(groups[0].label, "2026-12-18");
        assert!(groups.iter().any(|g| g.label == "2026-12-19"));
    }

    #[test]
    fn groups_by_name_with_a_separate_never_opened_group() {
        let library = library_with(&[
            ("x/a.json", "Arena", Some(at(1, 8))),
            ("y/a.json", "Arena", Some(at(2, 8))),
            ("b.json", "Bridge", Some(at(3, 8))),
            ("c.json", "Arena", None),
        ]);
        let groups = library.grouped(LibraryGrouping::Name, LibrarySort::default(), &Utc);
        let summary: Vec<_> = groups
            .iter()
            .map(|g| (g.label.as_str(), g.entries.len()))
            .collect();
        assert_eq!(
            summary,
            [("Arena", 2), ("Bridge", 1), (NEVER_OPENED_GROUP_LABEL, 1)]
        );
    }
}
