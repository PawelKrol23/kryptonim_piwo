//! `PIWO08` acceptance examples: the `MapLibrary` records the last successful open, keeps
//! it across restarts and leaves it unchanged when opening fails.

use chrono::{DateTime, TimeZone, Utc};
use piwo_app::{EditorSession, LibraryGrouping, LibrarySort, MapLibrary, NEVER_OPENED_GROUP_LABEL};

fn at(hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 18, hour, 0, 0).unwrap()
}

#[test]
fn saved_map_is_never_opened_until_a_successful_open_which_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let index_path = dir.path().join("library").join("map_library.json");
    let map_path = dir.path().join("arena.json");

    let mut session = EditorSession::new();
    session.create_new_map_named("Arena", 8, 6).unwrap();
    session.save_current_map(&map_path).unwrap();
    let mut library = MapLibrary::load(&index_path).unwrap();
    library.record_saved(&map_path, "Arena").unwrap();

    let entry = library.entry(&map_path).unwrap();
    assert_eq!(entry.name, "Arena");
    assert_eq!(entry.last_opened, None);
    let groups = library.grouped(LibraryGrouping::OpenDate, LibrarySort::default(), &Utc);
    assert_eq!(groups[0].label, NEVER_OPENED_GROUP_LABEL);

    let mut other = EditorSession::new();
    library.open_map(&mut other, &map_path, at(10)).unwrap();
    assert_eq!(other.current_map().unwrap().name(), "Arena");
    assert_eq!(library.entry(&map_path).unwrap().last_opened, Some(at(10)));

    // A new application run reads the same timestamp from the index file.
    let restarted = MapLibrary::load(&index_path).unwrap();
    assert_eq!(
        restarted.entry(&map_path).unwrap().last_opened,
        Some(at(10))
    );
}

#[test]
fn failed_open_keeps_the_timestamp_the_index_file_and_the_open_document() {
    let dir = tempfile::tempdir().unwrap();
    let index_path = dir.path().join("map_library.json");
    let map_path = dir.path().join("cave.json");

    let mut session = EditorSession::new();
    session.create_new_map_named("Cave", 4, 4).unwrap();
    session.save_current_map(&map_path).unwrap();
    let mut library = MapLibrary::load(&index_path).unwrap();
    library.open_map(&mut session, &map_path, at(9)).unwrap();
    let index_before = std::fs::read_to_string(&index_path).unwrap();

    // The file is damaged after it was added to the library.
    std::fs::write(&map_path, "{ broken").unwrap();
    session.create_new_map_named("Draft", 3, 3).unwrap();
    assert!(library.open_map(&mut session, &map_path, at(11)).is_err());

    assert_eq!(library.entry(&map_path).unwrap().last_opened, Some(at(9)));
    assert_eq!(std::fs::read_to_string(&index_path).unwrap(), index_before);
    assert_eq!(session.current_map().unwrap().name(), "Draft");

    // A deleted file behaves the same way.
    std::fs::remove_file(&map_path).unwrap();
    assert!(library.open_map(&mut session, &map_path, at(12)).is_err());
    assert_eq!(library.entry(&map_path).unwrap().last_opened, Some(at(9)));
}

#[test]
fn saving_again_renames_the_entry_without_touching_its_open_time() {
    let dir = tempfile::tempdir().unwrap();
    let index_path = dir.path().join("map_library.json");
    let map_path = dir.path().join("level.json");

    let mut session = EditorSession::new();
    session.create_new_map_named("Level", 4, 4).unwrap();
    session.save_current_map(&map_path).unwrap();
    let mut library = MapLibrary::load(&index_path).unwrap();
    library.open_map(&mut session, &map_path, at(8)).unwrap();

    library.record_saved(&map_path, "Level v2").unwrap();
    let entry = library.entry(&map_path).unwrap();
    assert_eq!(entry.name, "Level v2");
    assert_eq!(entry.last_opened, Some(at(8)));
    assert_eq!(library.entries().len(), 1);
}
