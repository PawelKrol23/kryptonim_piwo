#![forbid(unsafe_code)]
use piwo_app::{
    EditorSession, FeaturePointCategory, MaskPolarity, TerrainType, Tool,
    count_connected_components_8, count_enclosed_holes_4, mask_from_ascii,
};
use std::sync::mpsc;
use std::time::Duration;

// '#' denotes free space. Surround the selection with additional free cells.
fn analyze(ascii: &str) -> EditorSession {
    let mask = mask_from_ascii(ascii).unwrap();
    let mut session = EditorSession::new();
    let (w, h) = (mask.width(), mask.height());
    session
        .create_new_map(i64::from(w) + 4, i64::from(h) + 5)
        .unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    for y in 0..h {
        for x in 0..w {
            if mask.get(x, y).unwrap() == 0 {
                session
                    .apply_active_tool(i64::from(x) + 2, i64::from(y) + 3)
                    .unwrap();
            }
        }
    }
    session
        .set_mask_selection(2, 3, w.into(), h.into())
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let job = session
        .start_free_space_analysis(move || tx.send(()).unwrap())
        .unwrap();
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    session.poll_free_space_analysis(&job).unwrap().unwrap();
    assert!(session.is_last_analysis_current());
    let result = session.last_analysis().unwrap();
    assert_eq!(result.settings.polarity, MaskPolarity::FreeSpace);
    assert_eq!((result.skeleton.width(), result.skeleton.height()), (w, h));
    session
}

#[test]
fn empty_and_full_free_space() {
    let empty = analyze("....\n....\n....\n....");
    assert_eq!(empty.last_analysis().unwrap().skeleton.pixel_count(), 0);
    let full = analyze("####\n####\n####\n####");
    let skeleton = &full.last_analysis().unwrap().skeleton;
    assert_eq!(count_connected_components_8(skeleton.mask()), 1);
    assert!(skeleton.pixel_count() < 16);
}

#[test]
fn cropped_corridor_marks_both_edges_in_document_coordinates() {
    let mut editor = analyze(".....\n#####\n.....");
    let result = editor.last_analysis().unwrap();
    for point in [(2, 4), (6, 4)] {
        assert!(
            result
                .feature_points
                .iter()
                .any(|p| p.at_boundary && p.document_coords(result.transform) == point)
        );
    }
    editor.clear_mask_selection();
    assert!(!editor.is_last_analysis_current());
}

#[test]
fn branch_and_loop_survive() {
    let editor = analyze("..#..\n..#..\n#####\n.....\n.....");
    assert!(
        editor
            .last_analysis()
            .unwrap()
            .feature_points
            .iter()
            .any(|p| p.category == FeaturePointCategory::Bifurcation)
    );
    let ring = analyze("#####\n#...#\n#...#\n#...#\n#####");
    assert_eq!(
        count_enclosed_holes_4(ring.last_analysis().unwrap().skeleton.mask()),
        1
    );
}

#[test]
fn changed_selection_rejects_pending_result() {
    let mut session = EditorSession::new();
    session.create_new_map(6, 6).unwrap();
    let (tx, rx) = mpsc::channel();
    let job = session
        .start_free_space_analysis(move || tx.send(()).unwrap())
        .unwrap();
    session.set_mask_selection(1, 1, 3, 3).unwrap();
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(session.poll_free_space_analysis(&job).unwrap().is_err());
    assert!(session.last_analysis().is_none());
}

fn completed_job(session: &mut EditorSession) -> piwo_app::FreeSpaceAnalysis {
    let (tx, rx) = mpsc::channel();
    let job = session
        .start_free_space_analysis(move || tx.send(()).unwrap())
        .unwrap();
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    job
}

#[test]
fn older_result_cannot_replace_the_latest_for_identical_settings() {
    let mut session = EditorSession::new();
    session.create_new_map(5, 5).unwrap();
    let old = completed_job(&mut session);
    let latest = completed_job(&mut session);
    session.poll_free_space_analysis(&latest).unwrap().unwrap();
    assert!(session.poll_free_space_analysis(&old).unwrap().is_err());
    assert!(session.is_last_analysis_current());
}

#[test]
fn reopening_then_editing_can_reuse_a_version_but_not_its_result() {
    let mut session = EditorSession::new();
    session.create_new_map(5, 5).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("map.json");
    session.save_current_map(&file).unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    session.apply_active_tool(0, 0).unwrap();
    let old = completed_job(&mut session);
    let version = session.current_map().unwrap().version();
    session.open_map_file(&file).unwrap();
    session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
    session.apply_active_tool(2, 2).unwrap();
    assert_eq!(version, session.current_map().unwrap().version());
    assert!(session.poll_free_space_analysis(&old).unwrap().is_err());
    assert!(session.last_analysis().is_none());
}

#[test]
fn newer_synchronous_analysis_supersedes_background_work() {
    let mut session = EditorSession::new();
    session.create_new_map(5, 5).unwrap();
    let old = completed_job(&mut session);
    session.run_current_analysis().unwrap();
    assert!(session.poll_free_space_analysis(&old).unwrap().is_err());
    assert!(session.is_last_analysis_current());
}
