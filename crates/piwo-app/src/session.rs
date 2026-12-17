//! Editor session state, `LevelMap` lifecycle (`PIWO12`), mask source control (`PIWO17`),
//! and mask `Preprocessing` settings (`PIWO05`).

use std::sync::atomic::AtomicBool;

use piwo_analysis::{
    AnalysisResult, BinaryMask, MaskFilter, MaskPolarity, PreprocessingComparison,
};
use piwo_domain::{
    DEFAULT_MAP_NAME, Dimensions, DomainError, LayerId, LayerKind, LevelMap, MAX_DIMENSION,
    MapChanged, PlacedElement, Selection, TerrainElement,
};

use crate::analysis::{BuiltinThinning, analyze_level_map};
use crate::error::AppError;
use crate::mask_conversion::{MaskConversionSource, convert_level_map_to_mask};
use crate::preprocessing::{PreprocessingExample, compare_mask_preprocessing};

/// `TerrainType` identifier used for cells of `PreprocessingExample` maps.
const EXAMPLE_TERRAIN_TYPE: &str = "rock";

/// Stateful application facade managing the currently open `LevelMap` document,
/// `BinaryMask` conversion and `Preprocessing` settings, and latest `AnalysisResult`.
#[derive(Debug, Default)]
pub struct EditorSession {
    current_map: Option<LevelMap>,
    mask_source: MaskConversionSource,
    preprocessing: Vec<MaskFilter>,
    preprocessing_comparison: Option<(Vec<MaskFilter>, PreprocessingComparison)>,
    last_analysis: Option<AnalysisResult>,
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
        let polarity = self.mask_source.polarity;
        self.mask_source = MaskConversionSource::for_map(&new_map, polarity);
        self.last_analysis = None;
        self.current_map = Some(new_map);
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
        let polarity = self.mask_source.polarity;
        self.mask_source = MaskConversionSource::for_map(&map, polarity);
        self.last_analysis = None;
        self.current_map = Some(map);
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
    use piwo_domain::{LayerKind, PlacedElement, TerrainElement};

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
        assert_eq!(map.layers().len(), 1);
        assert_eq!(map.layers()[0].kind(), LayerKind::Terrain);
        assert!(
            session
                .mask_source()
                .selected_layers
                .contains(&map.layers()[0].id())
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
