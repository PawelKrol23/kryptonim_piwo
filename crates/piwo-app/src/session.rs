//! Editor session state, `LevelMap` lifecycle (`PIWO12`), saving and opening `LevelMap` files
//! (`PIWO13`), editing with the Active Tool (`PIWO23`, `PIWO24`, `PIWO28`), mask source control
//! (`PIWO17`), and mask `Preprocessing` settings (`PIWO05`).

mod free_space;
pub use free_space::FreeSpaceAnalysis;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    AnalysisResult, BinaryMask, MaskFilter, MaskPolarity, PreprocessingComparison,
};
use piwo_domain::{
    DEFAULT_MAP_NAME, Dimensions, DomainError, LayerId, LayerKind, LevelMap, MAX_DIMENSION,
    MapChanged, PlacedElement, Selection, TerrainElement, Tool,
};

use crate::analysis::{BuiltinThinning, analyze_level_map};
use crate::error::AppError;
use crate::mask_conversion::{MaskConversionSource, convert_level_map_to_mask};
use crate::preprocessing::{PreprocessingExample, compare_mask_preprocessing};

/// `TerrainType` identifier used for cells of `PreprocessingExample` maps.
const EXAMPLE_TERRAIN_TYPE: &str = "rock";

/// Stateful application facade managing the currently open `LevelMap` document, the Active
/// Tool, `BinaryMask` conversion and `Preprocessing` settings, and latest `AnalysisResult`.
#[derive(Debug, Default)]
pub struct EditorSession {
    current_map: Option<LevelMap>,
    active_tool: Tool,
    mask_source: MaskConversionSource,
    preprocessing: Vec<MaskFilter>,
    preprocessing_comparison: Option<(Vec<MaskFilter>, PreprocessingComparison)>,
    last_analysis: Option<AnalysisResult>,
    free_space: free_space::FreeSpaceState,
    current_file: Option<PathBuf>,
}

impl EditorSession {
    /// Creates an `EditorSession` with no open document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a read-only reference to the currently open `LevelMap`, if any.
    #[must_use]
    pub const fn current_map(&self) -> Option<&LevelMap> {
        self.current_map.as_ref()
    }

    /// File the open `LevelMap` was last saved to or opened from; `None` for a document that
    /// was never saved.
    #[must_use]
    pub fn current_file(&self) -> Option<&Path> {
        self.current_file.as_deref()
    }

    /// Saves the open `LevelMap` to `path` (`PIWO13`) and remembers it as the document file.
    ///
    /// Saving does not change the map or its `version`.
    pub fn save_current_map(&mut self, path: &Path) -> Result<(), AppError> {
        let map = self.current_map.as_ref().ok_or(AppError::NoOpenDocument)?;
        piwo_io::save_level_map(map, path)?;
        self.current_file = Some(path.to_path_buf());
        Ok(())
    }

    /// Opens the `LevelMap` stored in `path` (`PIWO13`).
    ///
    /// The file is parsed and validated into a new map first. Only after success does it
    /// replace the open document; a missing, corrupt or unsupported file leaves the current
    /// document, its file and its analysis untouched.
    pub fn open_map_file(&mut self, path: &Path) -> Result<MapChanged, AppError> {
        let map = piwo_io::load_level_map(path)?;
        let event = MapChanged {
            map_id: map.id(),
            version: map.version(),
        };
        self.replace_document(map);
        self.current_file = Some(path.to_path_buf());
        Ok(event)
    }

    /// Makes `map` the open document with a fresh mask source and no analysis or file.
    fn replace_document(&mut self, map: LevelMap) {
        self.free_space.cancel_pending();
        let polarity = self.mask_source.polarity;
        self.mask_source = MaskConversionSource::for_map(&map, polarity);
        self.last_analysis = None;
        self.current_file = None;
        self.current_map = Some(map);
    }

    /// Returns the active `MaskConversionSource` configuration.
    #[must_use]
    pub const fn mask_source(&self) -> &MaskConversionSource {
        &self.mask_source
    }

    /// Ordered mask `Preprocessing` steps applied before `Thinning`; empty when disabled.
    #[must_use]
    pub fn preprocessing(&self) -> &[MaskFilter] {
        &self.preprocessing
    }

    /// Replaces the mask `Preprocessing` steps; an empty list disables filtering (`PIWO05`).
    ///
    /// The open `LevelMap` is not modified. A previous `AnalysisResult` computed with other
    /// steps stops being current.
    pub fn set_preprocessing(&mut self, steps: Vec<MaskFilter>) {
        self.preprocessing = steps;
    }

    /// Creates a new empty `LevelMap` with the default name and positive signed dimensions.
    ///
    /// If validation fails, the currently open `LevelMap` remains completely unchanged.
    pub fn create_new_map(&mut self, width: i64, height: i64) -> Result<MapChanged, AppError> {
        self.create_new_map_named(DEFAULT_MAP_NAME, width, height)
    }

    /// Creates a new empty `LevelMap` with an explicit name and positive signed dimensions.
    ///
    /// Validation happens before replacing `current_map`, ensuring existing work is never lost
    /// when invalid inputs are supplied.
    pub fn create_new_map_named(
        &mut self,
        name: &str,
        width: i64,
        height: i64,
    ) -> Result<MapChanged, AppError> {
        let dimensions = Dimensions::try_from_signed(width, height)?;
        let new_map = LevelMap::with_name(name.trim(), dimensions)?;
        let event = MapChanged {
            map_id: new_map.id(),
            version: new_map.version(),
        };
        self.replace_document(new_map);
        Ok(event)
    }

    /// Replaces the open document with a new `LevelMap` containing `example` terrain on its
    /// default terrain layer (`PIWO05`).
    ///
    /// The map is fully built before it replaces the current document.
    pub fn open_preprocessing_example(
        &mut self,
        example: PreprocessingExample,
    ) -> Result<MapChanged, AppError> {
        let rows: Vec<&str> = example
            .terrain_ascii()
            .lines()
            .map(str::trim)
            .filter(|row| !row.is_empty())
            .collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        let dimensions = Dimensions::try_from_signed(
            i64::try_from(width).unwrap_or(i64::MAX),
            i64::try_from(rows.len()).unwrap_or(i64::MAX),
        )?;
        let mut map = LevelMap::with_name(example.label(), dimensions)?;
        let terrain_layer = map.active_layer().id();
        for (y, row) in (0u32..).zip(&rows) {
            for (x, ch) in (0u32..).zip(row.chars()) {
                if ch == '#' {
                    map.set_cell(
                        terrain_layer,
                        x,
                        y,
                        Some(PlacedElement::Terrain(TerrainElement::new(
                            EXAMPLE_TERRAIN_TYPE,
                        ))),
                    )?;
                }
            }
        }

        let event = MapChanged {
            map_id: map.id(),
            version: map.version(),
        };
        self.replace_document(map);
        Ok(event)
    }

    /// Parses raw text fields for name, width, and height and creates a new empty `LevelMap`.
    ///
    /// Rejects non-numeric, empty, zero, negative, or oversized inputs without modifying
    /// the currently open document.
    pub fn create_new_map_from_text(
        &mut self,
        name: &str,
        width_text: &str,
        height_text: &str,
    ) -> Result<MapChanged, AppError> {
        let width = parse_dimension_input(width_text)?;
        let height = parse_dimension_input(height_text)?;
        self.create_new_map_named(name, width, height)
    }

    /// Adds a new empty `Layer` to the open document. If it is a `LayerKind::Terrain` layer,
    /// selects it for `BinaryMask` conversion by default.
    pub fn add_layer(
        &mut self,
        name: impl Into<String>,
        kind: LayerKind,
    ) -> Result<(LayerId, MapChanged), AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        let (layer_id, event) = map.add_layer(name, kind)?;
        if kind == LayerKind::Terrain {
            self.mask_source.selected_layers.insert(layer_id);
        }
        Ok((layer_id, event))
    }

    /// Places or clears an element on the specified `Layer` of the open `LevelMap`.
    pub fn set_cell(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<MapChanged, AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        Ok(map.set_cell(layer_id, x, y, element)?)
    }

    /// Places or clears an element on the active layer of the open `LevelMap`.
    pub fn set_cell_on_active_layer(
        &mut self,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<MapChanged, AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        let event = map.set_cell_on_active_layer(x, y, element)?;
        Ok(event)
    }

    /// Currently selected `Tool` (Active Tool), applied to the active `Layer`.
    #[must_use]
    pub const fn active_tool(&self) -> Tool {
        self.active_tool
    }

    /// Selects the Active Tool. Only later edits use it; existing elements stay unchanged.
    pub fn set_active_tool(&mut self, tool: Tool) {
        self.active_tool = tool;
    }

    /// Visibility is independent of the active layer and the mask source.
    pub fn set_layer_visibility(
        &mut self,
        id: LayerId,
        visible: bool,
    ) -> Result<Option<MapChanged>, AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        Ok(map.set_layer_visibility(id, visible)?)
    }

    /// Switches the active `Layer` of the open document without changing its `version`.
    pub fn set_active_layer(&mut self, layer_id: LayerId) -> Result<(), AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        Ok(map.set_active_layer(layer_id)?)
    }

    /// Applies the Active Tool to cell `(x, y)` of the active `Layer` (`PIWO23`, `PIWO24`,
    /// `PIWO28`).
    ///
    /// Coordinates are signed so that a click outside the document is rejected with
    /// `AppError::CellOutOfBounds` and changes nothing. `Ok(None)` means the edit had no effect
    /// and `version` stays the same.
    pub fn apply_active_tool(&mut self, x: i64, y: i64) -> Result<Option<MapChanged>, AppError> {
        let map = self.current_map.as_mut().ok_or(AppError::NoOpenDocument)?;
        let dims = map.dimensions();
        let (Ok(cell_x), Ok(cell_y)) = (u32::try_from(x), u32::try_from(y)) else {
            return Err(AppError::CellOutOfBounds {
                x,
                y,
                width: dims.width(),
                height: dims.height(),
            });
        };
        let layer_id = map.active_layer_id();
        Ok(self.active_tool.apply(map, layer_id, cell_x, cell_y)?)
    }

    /// Changes `MaskPolarity` (`Terrain` vs `FreeSpace`) for `BinaryMask` conversion.
    pub fn set_mask_polarity(&mut self, polarity: MaskPolarity) {
        self.mask_source.polarity = polarity;
    }

    /// Includes or excludes `layer_id` from `BinaryMask` conversion.
    pub fn set_layer_selected_for_mask(
        &mut self,
        layer_id: LayerId,
        selected: bool,
    ) -> Result<(), AppError> {
        let map = self.current_map.as_ref().ok_or(AppError::NoOpenDocument)?;
        if map.layer(layer_id).is_none() {
            return Err(DomainError::LayerNotFound(layer_id).into());
        }
        if selected {
            self.mask_source.selected_layers.insert(layer_id);
        } else {
            self.mask_source.selected_layers.remove(&layer_id);
        }
        Ok(())
    }

    /// Clears any rectangular sub-region `Selection`, reverting mask conversion to full map bounds.
    pub fn clear_mask_selection(&mut self) {
        self.mask_source.selection = None;
    }

    /// Sets a validated rectangular `Selection` for `BinaryMask` conversion.
    pub fn set_mask_selection(
        &mut self,
        x: i64,
        y: i64,
        width: i64,
        height: i64,
    ) -> Result<Selection, AppError> {
        let map = self.current_map.as_ref().ok_or(AppError::NoOpenDocument)?;
        let selection = Selection::try_from_signed(x, y, width, height, map.dimensions())?;
        self.mask_source.selection = Some(selection);
        Ok(selection)
    }

    /// Parses raw text inputs for `(x, y, width, height)` and sets `mask_source.selection`.
    ///
    /// Invalid values leave the previous `Selection` and open `LevelMap` untouched.
    pub fn set_mask_selection_from_text(
        &mut self,
        x_text: &str,
        y_text: &str,
        width_text: &str,
        height_text: &str,
    ) -> Result<Selection, AppError> {
        let x = parse_selection_int(x_text)?;
        let y = parse_selection_int(y_text)?;
        let width = parse_selection_int(width_text)?;
        let height = parse_selection_int(height_text)?;
        self.set_mask_selection(x, y, width, height)
    }

    /// Converts the currently open `LevelMap` into a `BinaryMask` using `self.mask_source`.
    pub fn current_binary_mask(&self) -> Result<BinaryMask, AppError> {
        let map = self.current_map.as_ref().ok_or(AppError::NoOpenDocument)?;
        convert_level_map_to_mask(map, &self.mask_source)
    }

    /// Returns the most recent `AnalysisResult`, if analysis has been executed.
    #[must_use]
    pub const fn last_analysis(&self) -> Option<&AnalysisResult> {
        self.last_analysis.as_ref()
    }

    /// Returns `true` if `last_analysis` exists and matches the open map's ID, version,
    /// current `MaskPolarity`, and current `Preprocessing` steps.
    #[must_use]
    pub fn is_last_analysis_current(&self) -> bool {
        let (Some(map), Some(res)) = (&self.current_map, &self.last_analysis) else {
            return false;
        };
        res.source_id == map.id().to_string()
            && res.source_version == map.version()
            && res.settings.polarity == self.mask_source.polarity
            && res.settings.preprocessing_steps == self.preprocessing
            && (res.settings.polarity != MaskPolarity::FreeSpace
                || self.free_space.source.as_ref() == Some(&self.mask_source))
    }

    /// Compares the current `BinaryMask` before and after the current `Preprocessing` steps
    /// (`PIWO05`).
    ///
    /// The comparison is cached and recomputed only when the mask or the steps changed.
    pub fn refresh_preprocessing_comparison(
        &mut self,
    ) -> Result<&PreprocessingComparison, AppError> {
        let mask = self.current_binary_mask()?;
        let entry = match self.preprocessing_comparison.take() {
            Some((steps, comparison))
                if steps == self.preprocessing && comparison.before == mask =>
            {
                (steps, comparison)
            }
            _ => {
                let comparison = compare_mask_preprocessing(
                    &mask,
                    &self.preprocessing,
                    &AtomicBool::new(false),
                )?;
                (self.preprocessing.clone(), comparison)
            }
        };
        Ok(&self.preprocessing_comparison.insert(entry).1)
    }

    /// Last comparison computed by [`EditorSession::refresh_preprocessing_comparison`], if it
    /// still matches the current `Preprocessing` steps.
    #[must_use]
    pub fn preprocessing_comparison(&self) -> Option<&PreprocessingComparison> {
        self.preprocessing_comparison
            .as_ref()
            .filter(|(steps, _)| *steps == self.preprocessing)
            .map(|(_, comparison)| comparison)
    }

    /// Runs `Preprocessing`, `GuoHallThinning` and `CrossingNumber` classification on the
    /// current `mask_source` (`PIWO06` when `MaskPolarity::Terrain`, `PIWO02` when
    /// `MaskPolarity::FreeSpace`).
    pub fn run_current_analysis(&mut self) -> Result<&AnalysisResult, AppError> {
        let map = self.current_map.as_ref().ok_or(AppError::NoOpenDocument)?;
        let cancel = AtomicBool::new(false);
        let result = analyze_level_map(
            map,
            &self.mask_source,
            BuiltinThinning::GuoHall,
            &self.preprocessing,
            &cancel,
        )?;
        self.free_space.cancel_pending();
        if self.mask_source.polarity == MaskPolarity::FreeSpace {
            self.free_space.source = Some(self.mask_source.clone());
        }
        self.last_analysis = Some(result);
        Ok(self
            .last_analysis
            .as_ref()
            .unwrap_or_else(|| unreachable!("analysis result was just stored")))
    }

    /// Forces `MaskPolarity::Terrain` on `mask_source` and computes occupied-terrain
    /// `Skeleton` and `FeaturePoint` results (`PIWO06`).
    pub fn run_occupied_terrain_analysis(&mut self) -> Result<&AnalysisResult, AppError> {
        self.mask_source.polarity = MaskPolarity::Terrain;
        self.run_current_analysis()
    }
}

fn parse_dimension_input(raw: &str) -> Result<i64, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidDimensionFormat);
    }

    match trimmed.parse::<i64>() {
        Ok(value) => Ok(value),
        Err(_) => {
            let digits = trimmed
                .strip_prefix('+')
                .or_else(|| trimmed.strip_prefix('-'))
                .unwrap_or(trimmed);
            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
                if trimmed.starts_with('-') {
                    Ok(i64::MIN)
                } else {
                    Err(AppError::DimensionsTooLarge { max: MAX_DIMENSION })
                }
            } else {
                Err(AppError::InvalidDimensionFormat)
            }
        }
    }
}

fn parse_selection_int(raw: &str) -> Result<i64, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidSelectionFormat);
    }
    trimmed
        .parse::<i64>()
        .map_err(|_| AppError::InvalidSelectionFormat)
}

#[cfg(test)]
mod tests {
    use piwo_domain::{LayerKind, ObjectType, PlacedElement, TerrainElement, TerrainType};

    use super::*;

    #[test]
    fn creates_empty_document_with_default_terrain_layer() {
        let mut session = EditorSession::new();
        assert!(session.current_map().is_none());

        let event = session
            .create_new_map_from_text("Lochy", "32", "20")
            .unwrap();
        let map = session.current_map().unwrap();

        assert_eq!(event.map_id, map.id());
        assert_eq!(event.version, 0);
        assert_eq!(map.name(), "Lochy");
        assert_eq!(map.dimensions().width(), 32);
        assert_eq!(map.dimensions().height(), 20);
        assert!(map.is_empty());
        assert_eq!(map.layers().len(), 2);
        assert_eq!(map.layers()[0].kind(), LayerKind::Terrain);
        assert_eq!(map.layers()[1].kind(), LayerKind::GameplayObject);
        assert_eq!(
            session.mask_source().selected_layers,
            std::collections::BTreeSet::from([map.layers()[0].id()])
        );
    }

    #[test]
    fn terrain_brush_changes_only_new_elements() {
        let mut session = EditorSession::new();
        session.create_new_map(4, 4).unwrap();
        session.set_active_tool(Tool::TerrainBrush(TerrainType::Rock));
        session.apply_active_tool(0, 0).unwrap();
        session.set_active_tool(Tool::TerrainBrush(TerrainType::Soil));
        session.apply_active_tool(1, 0).unwrap();

        let map = session.current_map().unwrap();
        let kinds: Vec<_> = map
            .active_layer()
            .elements()
            .map(|(x, y, element)| match element {
                PlacedElement::Terrain(terrain) => (x, y, terrain.terrain_type()),
                PlacedElement::GameplayObject(_) => unreachable!("terrain layer"),
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                (0, 0, Some(TerrainType::Rock)),
                (1, 0, Some(TerrainType::Soil))
            ]
        );
        assert_eq!(map.version(), 2);
    }

    #[test]
    fn every_catalogue_terrain_type_can_be_placed_without_changing_earlier_cells() {
        let mut session = EditorSession::new();
        session.create_new_map(8, 1).unwrap();
        for (x, terrain_type) in (0i64..).zip(TerrainType::ALL) {
            session.set_active_tool(Tool::TerrainBrush(terrain_type));
            session.apply_active_tool(x, 0).unwrap();
        }

        let map = session.current_map().unwrap();
        let placed: Vec<_> = map
            .active_layer()
            .elements()
            .filter_map(|(_, _, element)| match element {
                PlacedElement::Terrain(terrain) => terrain.terrain_type(),
                PlacedElement::GameplayObject(_) => None,
            })
            .collect();
        assert_eq!(placed, TerrainType::ALL.to_vec());
    }

    #[test]
    fn click_outside_document_is_error_and_does_not_change_map() {
        let mut session = EditorSession::new();
        session.create_new_map(4, 4).unwrap();
        let before = session.current_map().unwrap().clone();
        for (x, y) in [(10, 1), (1, 4), (-1, 0), (0, -1), (i64::MAX, i64::MIN)] {
            assert_eq!(
                session.apply_active_tool(x, y),
                Err(AppError::CellOutOfBounds {
                    x,
                    y,
                    width: 4,
                    height: 4
                })
            );
        }
        assert_eq!(session.current_map(), Some(&before));
    }

    #[test]
    fn object_brush_needs_object_layer_and_eraser_removes_marker() {
        let mut session = EditorSession::new();
        session.create_new_map(4, 4).unwrap();
        session.set_active_tool(Tool::ObjectBrush(ObjectType::Start));
        let err = session.apply_active_tool(0, 0).unwrap_err();
        assert_eq!(
            err,
            AppError::IncompatibleLayerKind {
                layer_kind: LayerKind::Terrain
            }
        );
        assert!(err.to_string().contains("terenu"));

        let object_layer = session.current_map().unwrap().layers()[1].id();
        session.set_active_layer(object_layer).unwrap();
        assert!(session.apply_active_tool(0, 0).unwrap().is_some());
        assert_eq!(
            session.apply_active_tool(0, 0),
            Ok(None),
            "same object twice is a no-op"
        );
        session.set_active_tool(Tool::Eraser);
        assert!(session.apply_active_tool(0, 0).unwrap().is_some());
        assert_eq!(
            session.current_map().unwrap().marker(ObjectType::Start),
            None
        );
    }

    #[test]
    fn marker_rules_produce_polish_messages() {
        let mut session = EditorSession::new();
        session.create_new_map(4, 4).unwrap();
        session.apply_active_tool(2, 2).unwrap();
        let object_layer = session.current_map().unwrap().layers()[1].id();
        session.set_active_layer(object_layer).unwrap();
        session.set_active_tool(Tool::ObjectBrush(ObjectType::Exit));

        let on_terrain = session.apply_active_tool(2, 2).unwrap_err();
        assert_eq!(on_terrain, AppError::OccupiedByTerrain { x: 2, y: 2 });
        assert_eq!(
            on_terrain.to_string(),
            "Komórka (2, 2) jest zajęta przez teren."
        );

        session.apply_active_tool(0, 0).unwrap();
        let duplicate = session.apply_active_tool(1, 1).unwrap_err();
        assert_eq!(duplicate, AppError::DuplicateMarker(ObjectType::Exit));
        assert!(duplicate.to_string().contains("Wyjście"));

        session.set_active_tool(Tool::ObjectBrush(ObjectType::Key));
        assert_eq!(
            session.apply_active_tool(0, 0),
            Err(AppError::CellOccupied { x: 0, y: 0 })
        );
    }

    #[test]
    fn editing_without_document_is_reported() {
        let mut session = EditorSession::new();
        assert_eq!(
            session.apply_active_tool(0, 0),
            Err(AppError::NoOpenDocument)
        );
        assert_eq!(
            session.set_active_layer(LayerId::new()),
            Err(AppError::NoOpenDocument)
        );
    }

    #[test]
    fn preprocessing_settings_apply_to_analysis_and_comparison() {
        use piwo_analysis::{MaskFilter, MaskFilterKind};

        let mut session = EditorSession::new();
        session.create_new_map(11, 5).unwrap();
        // 7x3 wall with one isolated noise cell at (10, 0)
        for x in 1..=7 {
            for y in 1..=3 {
                session
                    .set_cell_on_active_layer(
                        x,
                        y,
                        Some(PlacedElement::Terrain(TerrainElement::new("wall"))),
                    )
                    .unwrap();
            }
        }
        session
            .set_cell_on_active_layer(
                10,
                0,
                Some(PlacedElement::Terrain(TerrainElement::new("wall"))),
            )
            .unwrap();
        let version = session.current_map().unwrap().version();

        let unfiltered = session.run_current_analysis().unwrap();
        assert_eq!(unfiltered.settings.preprocessing_method, "none");
        assert!(
            unfiltered
                .feature_points
                .iter()
                .any(|fp| fp.category == piwo_analysis::FeaturePointCategory::Isolated)
        );

        let opening = MaskFilter::new(MaskFilterKind::Opening, 1).unwrap();
        session.set_preprocessing(vec![opening]);
        assert_eq!(session.preprocessing(), &[opening]);
        assert!(!session.is_last_analysis_current());
        assert_eq!(session.current_map().unwrap().version(), version);

        let comparison = session.refresh_preprocessing_comparison().unwrap();
        assert_eq!(comparison.removed_cells, 1);
        assert_eq!(comparison.added_cells, 0);
        assert_eq!(
            (comparison.components_before, comparison.components_after),
            (2, 1)
        );

        let filtered = session.run_current_analysis().unwrap();
        assert_eq!(filtered.settings.preprocessing_method, "mask-filters");
        assert_eq!(filtered.settings.preprocessing_steps, vec![opening]);
        assert_eq!(filtered.feature_points.len(), 2);
        assert!(session.is_last_analysis_current());

        session.set_preprocessing(Vec::new());
        assert!(!session.is_last_analysis_current());
    }

    #[test]
    fn opens_preprocessing_example_and_refreshes_cached_comparison() {
        use piwo_analysis::{MaskFilter, MaskFilterKind};

        let mut session = EditorSession::new();
        session.create_new_map(4, 4).unwrap();
        let event = session
            .open_preprocessing_example(PreprocessingExample::ThinConnection)
            .unwrap();
        let map = session.current_map().unwrap();
        assert_eq!(event.map_id, map.id());
        assert_eq!(map.name(), "Przykład: cienkie połączenie");
        assert_eq!(
            (map.dimensions().width(), map.dimensions().height()),
            (20, 9)
        );
        assert!(session.last_analysis().is_none());

        let disabled = session.refresh_preprocessing_comparison().unwrap();
        assert!(disabled.is_unchanged());

        session.set_preprocessing(vec![MaskFilter::new(MaskFilterKind::Opening, 1).unwrap()]);
        assert!(session.preprocessing_comparison().is_none());
        let filtered = session.refresh_preprocessing_comparison().unwrap();
        assert_eq!(filtered.removed_cells, 6);
        assert_eq!(
            (filtered.components_before, filtered.components_after),
            (1, 2)
        );
        assert!(session.preprocessing_comparison().is_some());

        // Editing the map invalidates the cached `before` mask.
        let layer = session.current_map().unwrap().active_layer().id();
        session.set_cell(layer, 9, 4, None).unwrap();
        let refreshed = session.refresh_preprocessing_comparison().unwrap();
        assert_eq!(refreshed.removed_cells, 5);
        assert_eq!(refreshed.components_before, 2);
    }

    #[test]
    fn invalid_dimensions_preserve_existing_work() {
        let mut session = EditorSession::new();
        session
            .create_new_map_named("Wersja robocza", 12, 10)
            .unwrap();
        session
            .set_cell_on_active_layer(
                3,
                4,
                Some(PlacedElement::Terrain(TerrainElement::new("stone"))),
            )
            .unwrap();

        let original_snapshot = session.current_map().unwrap().clone();

        assert_eq!(
            session.create_new_map_from_text("Inna", "0", "10"),
            Err(AppError::NonPositiveDimensions {
                width: 0,
                height: 10
            })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        assert_eq!(
            session.create_new_map_from_text("Inna", "15", "-8"),
            Err(AppError::NonPositiveDimensions {
                width: 15,
                height: -8
            })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        assert_eq!(
            session.create_new_map_from_text("Inna", "abc", "10"),
            Err(AppError::InvalidDimensionFormat)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        assert_eq!(
            session.create_new_map_from_text("Inna", "", "10"),
            Err(AppError::InvalidDimensionFormat)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        assert_eq!(
            session.create_new_map_from_text("Inna", "99999999999999999999999999", "10"),
            Err(AppError::DimensionsTooLarge { max: MAX_DIMENSION })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        assert_eq!(
            session.create_new_map_from_text("   ", "16", "16"),
            Err(AppError::EmptyName)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));
    }
}
