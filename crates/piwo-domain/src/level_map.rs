//! `LevelMap` aggregate root and `MapChanged` domain event.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::catalog::{ObjectType, TerrainType};
use crate::dimensions::Dimensions;
use crate::element::{GameplayObject, PlacedElement, TerrainElement};
use crate::error::DomainError;
use crate::flood_fill::{FillKey, connected_region};
use crate::layer::{Layer, LayerContent, LayerId, LayerKind};

/// Default name assigned to a newly created `LevelMap`.
pub const DEFAULT_MAP_NAME: &str = "Nowa mapa";

/// Default name assigned to the initial terrain `Layer` of a new `LevelMap`.
pub const DEFAULT_TERRAIN_LAYER_NAME: &str = "Teren 1";

/// Default name assigned to the initial gameplay-object `Layer` of a new `LevelMap`.
pub const DEFAULT_OBJECT_LAYER_NAME: &str = "Obiekty 1";

/// Domain event emitted whenever a committed edit modifies a `LevelMap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapChanged {
    pub map_id: Uuid,
    pub version: u64,
}

/// Stored content of a whole `LevelMap`, e.g. read from a file, rebuilt with
/// [`LevelMap::restore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelMapContent {
    pub id: Uuid,
    pub name: String,
    pub dimensions: Dimensions,
    pub version: u64,
    pub active_layer_id: LayerId,
    /// Layers in stacking order, as returned by [`LevelMap::layers`].
    pub layers: Vec<LayerContent>,
}

/// Aggregate root describing a 2D grid level document: `Dimensions`, ordered `Layer`
/// collection, `PlacedElement` layout, and document metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelMap {
    id: Uuid,
    name: String,
    dimensions: Dimensions,
    layers: Vec<Layer>,
    active_layer_id: LayerId,
    version: u64,
}

impl LevelMap {
    /// Creates an empty `LevelMap` with default metadata, an active visible terrain `Layer`
    /// and a visible gameplay-object `Layer` above it (contract 1).
    #[must_use]
    pub fn new(dimensions: Dimensions) -> Self {
        // The default layer names are guaranteed non-empty constants.
        let terrain_layer = Layer::new_empty(
            DEFAULT_TERRAIN_LAYER_NAME,
            LayerKind::Terrain,
            0,
            dimensions,
        )
        .unwrap_or_else(|_| unreachable!("default terrain layer name is non-empty"));
        let object_layer = Layer::new_empty(
            DEFAULT_OBJECT_LAYER_NAME,
            LayerKind::GameplayObject,
            1,
            dimensions,
        )
        .unwrap_or_else(|_| unreachable!("default object layer name is non-empty"));

        let active_layer_id = terrain_layer.id();
        Self {
            id: Uuid::new_v4(),
            name: DEFAULT_MAP_NAME.to_owned(),
            dimensions,
            layers: vec![terrain_layer, object_layer],
            active_layer_id,
            version: 0,
        }
    }

    /// Creates an empty `LevelMap` with an explicit document name and a default terrain `Layer`.
    pub fn with_name(name: impl Into<String>, dimensions: Dimensions) -> Result<Self, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }

        let mut map = Self::new(dimensions);
        map.name = name;
        Ok(map)
    }

    /// Rebuilds a `LevelMap` from stored content, keeping its identifier, name, `version`,
    /// layers and active layer.
    ///
    /// The whole content is validated before the map is returned: a non-empty name, at least
    /// one `Layer`, unique `LayerId`s, an existing active layer, elements inside `Dimensions`
    /// and on a `Layer` of the matching kind, at most one element per `Cell`, and at most one
    /// `Start`, `Exit` and `Key` on distinct cells (contract 10). A marker standing on terrain
    /// is accepted, because a later terrain edit may legally produce it (contract 10).
    pub fn restore(content: LevelMapContent) -> Result<Self, DomainError> {
        if content.name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        if content.layers.is_empty() {
            return Err(DomainError::NoLayers);
        }

        let mut layers: Vec<Layer> = Vec::with_capacity(content.layers.len());
        for layer_content in content.layers {
            if layers.iter().any(|layer| layer.id() == layer_content.id) {
                return Err(DomainError::DuplicateLayerId(layer_content.id));
            }
            layers.push(Layer::restore(layer_content, content.dimensions)?);
        }

        let map = Self {
            id: content.id,
            name: content.name,
            dimensions: content.dimensions,
            layers,
            active_layer_id: content.active_layer_id,
            version: content.version,
        };
        if map.layer(map.active_layer_id).is_none() {
            return Err(DomainError::LayerNotFound(map.active_layer_id));
        }
        map.check_restored_markers()?;
        Ok(map)
    }

    /// Unique document identifier (`Uuid`).
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// Human-readable document name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Positive grid `Dimensions` bounding all layers.
    #[must_use]
    pub const fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    /// Ordered slice of `Layer` instances in this document.
    #[must_use]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Identifier of the currently active `Layer`.
    #[must_use]
    pub const fn active_layer_id(&self) -> LayerId {
        self.active_layer_id
    }

    /// Reference to the currently active `Layer`.
    #[must_use]
    pub fn active_layer(&self) -> &Layer {
        self.layer(self.active_layer_id).unwrap_or(&self.layers[0])
    }

    /// Finds a `Layer` by its `LayerId`.
    #[must_use]
    pub fn layer(&self, layer_id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id() == layer_id)
    }

    /// Monotonically increasing content version (`0` for a freshly created document).
    #[must_use]
    pub const fn version(&self) -> u64 {
        self.version
    }

    /// Returns `true` when all layers in the document have no placed elements.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.layers.iter().all(Layer::is_empty)
    }

    /// Renames the document, incrementing `version` and emitting `MapChanged`.
    pub fn rename(&mut self, name: impl Into<String>) -> Result<MapChanged, DomainError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyName);
        }
        self.name = name;
        Ok(self.bump_version())
    }

    /// Sets layer visibility without altering cell occupancy; bumps `version` only when changed.
    pub fn set_layer_visibility(
        &mut self,
        layer_id: LayerId,
        visible: bool,
    ) -> Result<Option<MapChanged>, DomainError> {
        let layer = self
            .layers
            .iter_mut()
            .find(|layer| layer.id() == layer_id)
            .ok_or(DomainError::LayerNotFound(layer_id))?;

        if layer.is_visible() == visible {
            return Ok(None);
        }

        layer.set_visible(visible);
        Ok(Some(self.bump_version()))
    }

    /// Atomically adds a new empty `Layer` to the document, incrementing `version`.
    pub fn add_layer(
        &mut self,
        name: impl Into<String>,
        kind: LayerKind,
    ) -> Result<(LayerId, MapChanged), DomainError> {
        let next_order = u32::try_from(self.layers.len()).unwrap_or(u32::MAX);
        let layer = Layer::new_empty(name, kind, next_order, self.dimensions)?;
        let id = layer.id();
        self.layers.push(layer);
        let event = self.bump_version();
        Ok((id, event))
    }

    /// Switches the active `Layer` to `layer_id` if present in the document.
    pub fn set_active_layer(&mut self, layer_id: LayerId) -> Result<(), DomainError> {
        if self.layer(layer_id).is_none() {
            return Err(DomainError::LayerNotFound(layer_id));
        }
        self.active_layer_id = layer_id;
        Ok(())
    }

    /// Atomically places or clears a `PlacedElement` on the specified `Layer` at `(x, y)`.
    ///
    /// Writing a `Start`, `Exit` or `Key` follows the marker rules of contract 10, the same
    /// as [`LevelMap::place_object`].
    pub fn set_cell(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<MapChanged, DomainError> {
        let index = self.layer_index(layer_id)?;
        if let Some(PlacedElement::GameplayObject(object)) = &element
            && object.object_type.is_marker()
            && self.layers[index].kind() == LayerKind::GameplayObject
        {
            self.check_marker_write(layer_id, x, y, object.object_type)?;
        }

        self.layers[index].set_element(x, y, element)?;
        self.layers[index].update_terrain_variants(x, y);
        Ok(self.bump_version())
    }

    /// Atomically places or clears a `PlacedElement` on the active `Layer` at `(x, y)`.
    pub fn set_cell_on_active_layer(
        &mut self,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<MapChanged, DomainError> {
        let active_id = self.active_layer_id;
        self.set_cell(active_id, x, y, element)
    }

    /// Terrain Brush: places a `TerrainElement` of `terrain_type` at `(x, y)` on a terrain
    /// `Layer`.
    ///
    /// Returns `Ok(None)` without bumping `version` when the cell already holds exactly that
    /// element.
    pub fn place_terrain(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        terrain_type: TerrainType,
    ) -> Result<Option<MapChanged>, DomainError> {
        let index = self.checked_layer(layer_id, LayerKind::Terrain, x, y)?;
        let mut terrain = TerrainElement::of(terrain_type);
        terrain.variant = self.layers[index].terrain_variant(x, y);
        let element = PlacedElement::Terrain(terrain);
        if self.layers[index].element_at(x, y) == Some(&element) {
            return Ok(None);
        }
        self.layers[index].set_element(x, y, Some(element))?;
        self.layers[index].update_terrain_variants(x, y);
        Ok(Some(self.bump_version()))
    }

    /// Eraser: removes the element at `(x, y)` from `layer_id` only; other layers are not
    /// touched.
    ///
    /// Erasing an empty cell returns `Ok(None)` and changes nothing.
    pub fn erase(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
    ) -> Result<Option<MapChanged>, DomainError> {
        let index = self.layer_index(layer_id)?;
        self.dimensions.row_major_index(x, y)?;
        if self.layers[index].element_at(x, y).is_none() {
            return Ok(None);
        }
        self.layers[index].set_element(x, y, None)?;
        self.layers[index].update_terrain_variants(x, y);
        Ok(Some(self.bump_version()))
    }

    /// Flood Fill (`PIWO04`): replaces the four-connected `Region` of `layer_id` that contains
    /// `(x, y)` and matches its original contents with `terrain_type`.
    ///
    /// Only cells of the given terrain `Layer` change; other layers are untouched. Contents
    /// match when both cells are empty or hold terrain of the same `TerrainType` (the
    /// graphical variant is ignored). The start cell and the layer kind are validated before
    /// any change. Filling a region that already holds `terrain_type` returns `Ok(None)`
    /// without bumping `version`; otherwise the whole region changes in one `version` step.
    pub fn flood_fill(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        terrain_type: TerrainType,
    ) -> Result<Option<MapChanged>, DomainError> {
        let index = self.checked_layer(layer_id, LayerKind::Terrain, x, y)?;
        let replacement = FillKey::Terrain(terrain_type.id());
        if FillKey::of(self.layers[index].element_at(x, y)) == replacement {
            return Ok(None);
        }

        let region = connected_region(&self.layers[index], x, y);
        let layer = &mut self.layers[index];
        for &(cx, cy) in &region {
            layer.set_element(
                cx,
                cy,
                Some(PlacedElement::Terrain(TerrainElement::of(terrain_type))),
            )?;
        }
        for &(cx, cy) in &region {
            layer.update_terrain_variants(cx, cy);
        }
        Ok(Some(self.bump_version()))
    }

    /// Object Brush: places a `GameplayObject` of `object_type` at `(x, y)` on a
    /// gameplay-object `Layer`.
    ///
    /// `Start`, `Exit` and `Key` follow contract 10: at most one of each, inside
    /// `Dimensions`, on free terrain and not on another gameplay object. An enemy needs only
    /// a free cell on this layer. Placing the same object again on the same cell returns
    /// `Ok(None)`.
    pub fn place_object(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        object_type: ObjectType,
    ) -> Result<Option<MapChanged>, DomainError> {
        let index = self.checked_layer(layer_id, LayerKind::GameplayObject, x, y)?;
        let element = PlacedElement::GameplayObject(GameplayObject::new(object_type));
        match self.layers[index].element_at(x, y) {
            Some(existing) if *existing == element => return Ok(None),
            Some(_) => return Err(DomainError::CellOccupied { x, y }),
            None => {}
        }
        if object_type.is_marker() {
            if self.marker_location(object_type).is_some() {
                return Err(DomainError::DuplicateMarker(object_type));
            }
            self.check_marker_target(x, y)?;
        }
        self.layers[index].set_element(x, y, Some(element))?;
        Ok(Some(self.bump_version()))
    }

    /// Moves a placed marker to `(x, y)` under the same rules as placing it.
    ///
    /// Moving a marker onto its current cell returns `Ok(None)`.
    pub fn move_marker(
        &mut self,
        object_type: ObjectType,
        x: u32,
        y: u32,
    ) -> Result<Option<MapChanged>, DomainError> {
        if !object_type.is_marker() {
            return Err(DomainError::NotAMarker(object_type));
        }
        let (layer_id, from_x, from_y) = self
            .marker_location(object_type)
            .ok_or(DomainError::MarkerNotPlaced(object_type))?;
        self.dimensions.row_major_index(x, y)?;
        if (from_x, from_y) == (x, y) {
            return Ok(None);
        }
        self.check_marker_target(x, y)?;
        let index = self.layer_index(layer_id)?;
        let element = PlacedElement::GameplayObject(GameplayObject::new(object_type));
        self.layers[index].set_element(from_x, from_y, None)?;
        self.layers[index].set_element(x, y, Some(element))?;
        Ok(Some(self.bump_version()))
    }

    /// Cell of a marker (`Start`, `Exit`, `Key`), if it is placed.
    #[must_use]
    pub fn marker(&self, object_type: ObjectType) -> Option<(u32, u32)> {
        self.marker_location(object_type).map(|(_, x, y)| (x, y))
    }

    /// Whether `(x, y)` holds terrain on at least one terrain `Layer` (contract 1).
    ///
    /// A `GameplayObject` never counts; positions outside `Dimensions` are not occupied.
    #[must_use]
    pub fn is_terrain_occupied(&self, x: u32, y: u32) -> bool {
        self.layers
            .iter()
            .filter(|layer| layer.kind() == LayerKind::Terrain)
            .any(|layer| layer.element_at(x, y).is_some())
    }

    fn marker_location(&self, object_type: ObjectType) -> Option<(LayerId, u32, u32)> {
        self.layers
            .iter()
            .filter(|layer| layer.kind() == LayerKind::GameplayObject)
            .find_map(|layer| {
                layer.elements().find_map(|(x, y, element)| match element {
                    PlacedElement::GameplayObject(object) if object.object_type == object_type => {
                        Some((layer.id(), x, y))
                    }
                    PlacedElement::GameplayObject(_) | PlacedElement::Terrain(_) => None,
                })
            })
    }

    /// Validates a marker target cell (contract 10): inside `Dimensions`, free terrain and no
    /// gameplay object on any gameplay-object `Layer`.
    fn check_marker_target(&self, x: u32, y: u32) -> Result<(), DomainError> {
        self.dimensions.row_major_index(x, y)?;
        if self.is_terrain_occupied(x, y) {
            return Err(DomainError::OccupiedByTerrain { x, y });
        }
        let collides = self
            .layers
            .iter()
            .filter(|layer| layer.kind() == LayerKind::GameplayObject)
            .any(|layer| layer.element_at(x, y).is_some());
        if collides {
            return Err(DomainError::CellOccupied { x, y });
        }
        Ok(())
    }

    /// Contract 10 for [`LevelMap::set_cell`] writing marker `object_type` into `(x, y)` of
    /// `layer_id`; rewriting a marker onto its own cell is allowed.
    fn check_marker_write(
        &self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        object_type: ObjectType,
    ) -> Result<(), DomainError> {
        match self.marker_location(object_type) {
            Some(location) if location == (layer_id, x, y) => Ok(()),
            Some(_) => Err(DomainError::DuplicateMarker(object_type)),
            None => self.check_marker_target(x, y),
        }
    }

    /// Contract 10 for restored content: each marker appears at most once and no two markers
    /// share a `Cell`.
    fn check_restored_markers(&self) -> Result<(), DomainError> {
        let mut seen: Vec<(ObjectType, u32, u32)> = Vec::new();
        for layer in &self.layers {
            for (x, y, element) in layer.elements() {
                let object_type = match element {
                    PlacedElement::GameplayObject(object) if object.object_type.is_marker() => {
                        object.object_type
                    }
                    PlacedElement::GameplayObject(_) | PlacedElement::Terrain(_) => continue,
                };
                if seen.iter().any(|(seen_type, ..)| *seen_type == object_type) {
                    return Err(DomainError::DuplicateMarker(object_type));
                }
                if seen.iter().any(|(_, sx, sy)| (*sx, *sy) == (x, y)) {
                    return Err(DomainError::CellOccupied { x, y });
                }
                seen.push((object_type, x, y));
            }
        }
        Ok(())
    }

    fn layer_index(&self, layer_id: LayerId) -> Result<usize, DomainError> {
        self.layers
            .iter()
            .position(|layer| layer.id() == layer_id)
            .ok_or(DomainError::LayerNotFound(layer_id))
    }

    /// Index of `layer_id` after checking its `LayerKind` and that `(x, y)` lies inside
    /// `Dimensions`.
    fn checked_layer(
        &self,
        layer_id: LayerId,
        kind: LayerKind,
        x: u32,
        y: u32,
    ) -> Result<usize, DomainError> {
        let index = self.layer_index(layer_id)?;
        let layer_kind = self.layers[index].kind();
        if layer_kind != kind {
            return Err(DomainError::IncompatibleLayerKind {
                expected: layer_kind,
            });
        }
        self.dimensions.row_major_index(x, y)?;
        Ok(index)
    }

    fn bump_version(&mut self) -> MapChanged {
        self.version += 1;
        MapChanged {
            map_id: self.id,
            version: self.version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_level_map_is_empty_and_has_default_terrain_and_object_layers() {
        let dims = Dimensions::new(24, 16).unwrap();
        let map = LevelMap::new(dims);

        assert_eq!(map.dimensions(), dims);
        assert_eq!(map.version(), 0);
        assert!(map.is_empty());
        assert_eq!(map.layers().len(), 2);

        let terrain_layer = &map.layers()[0];
        assert_eq!(terrain_layer.kind(), LayerKind::Terrain);
        assert_eq!(terrain_layer.name(), DEFAULT_TERRAIN_LAYER_NAME);
        assert_eq!(terrain_layer.order(), 0);
        assert!(terrain_layer.is_visible());
        assert!(terrain_layer.is_empty());
        assert_eq!(terrain_layer.grid().dimensions(), dims);
        assert_eq!(map.active_layer_id(), terrain_layer.id());

        let object_layer = &map.layers()[1];
        assert_eq!(object_layer.kind(), LayerKind::GameplayObject);
        assert_eq!(object_layer.name(), DEFAULT_OBJECT_LAYER_NAME);
        assert_eq!(object_layer.order(), 1);
        assert!(object_layer.is_visible());
        assert!(object_layer.is_empty());
    }

    #[test]
    fn with_name_rejects_blank_name() {
        let dims = Dimensions::new(8, 8).unwrap();
        assert_eq!(
            LevelMap::with_name("   ", dims),
            Err(DomainError::EmptyName)
        );
    }

    #[test]
    fn setting_cell_validates_bounds_and_layer_kind_atomically() {
        let dims = Dimensions::new(4, 4).unwrap();
        let mut map = LevelMap::new(dims);

        // Out-of-bounds edit leaves map empty and version unchanged.
        let err = map
            .set_cell_on_active_layer(
                4,
                0,
                Some(PlacedElement::Terrain(TerrainElement::new("rock"))),
            )
            .unwrap_err();
        assert_eq!(
            err,
            DomainError::OutOfBounds {
                x: 4,
                y: 0,
                width: 4,
                height: 4,
            }
        );
        assert_eq!(map.version(), 0);
        assert!(map.is_empty());

        // Incompatible element category leaves map empty and version unchanged.
        let err = map
            .set_cell_on_active_layer(
                1,
                1,
                Some(PlacedElement::GameplayObject(GameplayObject::new(
                    ObjectType::Start,
                ))),
            )
            .unwrap_err();
        assert_eq!(
            err,
            DomainError::IncompatibleLayerKind {
                expected: LayerKind::Terrain,
            }
        );
        assert_eq!(map.version(), 0);
        assert!(map.is_empty());

        // Valid terrain placement succeeds and increments version.
        let event = map
            .set_cell_on_active_layer(
                2,
                3,
                Some(PlacedElement::Terrain(TerrainElement::new("rock"))),
            )
            .unwrap();
        assert_eq!(
            event,
            MapChanged {
                map_id: map.id(),
                version: 1,
            }
        );
        assert!(!map.is_empty());
        assert!(!map.active_layer().cell(2, 3).unwrap().is_empty());
    }

    fn map(width: u32, height: u32) -> LevelMap {
        LevelMap::new(Dimensions::new(width, height).unwrap())
    }

    fn terrain_layer(map: &LevelMap) -> LayerId {
        map.layers()[0].id()
    }

    fn object_layer(map: &LevelMap) -> LayerId {
        map.layers()[1].id()
    }

    fn terrain_at(map: &LevelMap, layer: LayerId, x: u32, y: u32) -> Option<TerrainType> {
        match map.layer(layer)?.element_at(x, y)? {
            PlacedElement::Terrain(terrain) => terrain.terrain_type(),
            PlacedElement::GameplayObject(_) => None,
        }
    }

    fn out_of_bounds(x: u32, y: u32, map: &LevelMap) -> DomainError {
        DomainError::OutOfBounds {
            x,
            y,
            width: map.dimensions().width(),
            height: map.dimensions().height(),
        }
    }

    // --- PIWO23: Terrain Brush ---

    #[test]
    fn terrain_brush_places_selected_type_in_valid_cell() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        let event = m.place_terrain(t, 1, 2, TerrainType::Soil).unwrap();
        assert_eq!(terrain_at(&m, t, 1, 2), Some(TerrainType::Soil));
        assert_eq!(
            event,
            Some(MapChanged {
                map_id: m.id(),
                version: 1
            })
        );
    }

    #[test]
    fn terrain_brush_outside_document_changes_nothing() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        let before = m.clone();
        for (x, y) in [(4, 0), (0, 4), (u32::MAX, 0)] {
            assert_eq!(
                m.place_terrain(t, x, y, TerrainType::Rock),
                Err(out_of_bounds(x, y, &before))
            );
        }
        assert_eq!(m, before);
    }

    #[test]
    fn terrain_brush_same_type_twice_is_noop_without_version_bump() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        m.place_terrain(t, 0, 0, TerrainType::Rock).unwrap();
        assert_eq!(m.place_terrain(t, 0, 0, TerrainType::Rock), Ok(None));
        assert_eq!(m.version(), 1);
    }

    #[test]
    fn terrain_brush_replaces_other_type_and_bumps_version() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        m.place_terrain(t, 0, 0, TerrainType::Rock).unwrap();
        m.place_terrain(t, 0, 0, TerrainType::Soil).unwrap();
        assert_eq!(terrain_at(&m, t, 0, 0), Some(TerrainType::Soil));
        assert_eq!(m.version(), 2);
    }

    #[test]
    fn terrain_brush_rejects_object_layer_and_unknown_layer() {
        let mut m = map(4, 4);
        let o = object_layer(&m);
        let unknown = LayerId::new();
        assert_eq!(
            m.place_terrain(o, 0, 0, TerrainType::Rock),
            Err(DomainError::IncompatibleLayerKind {
                expected: LayerKind::GameplayObject
            })
        );
        assert_eq!(
            m.place_terrain(unknown, 0, 0, TerrainType::Rock),
            Err(DomainError::LayerNotFound(unknown))
        );
        assert_eq!(m.version(), 0);
    }

    // --- PIWO24: Eraser ---

    #[test]
    fn eraser_removes_only_the_given_cell() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        m.place_terrain(t, 1, 1, TerrainType::Rock).unwrap();
        m.place_terrain(t, 2, 1, TerrainType::Rock).unwrap();
        assert!(m.erase(t, 1, 1).unwrap().is_some());
        assert_eq!(terrain_at(&m, t, 1, 1), None);
        assert_eq!(terrain_at(&m, t, 2, 1), Some(TerrainType::Rock));
    }

    #[test]
    fn eraser_does_not_touch_other_layers_at_same_position() {
        let mut m = map(4, 4);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        m.place_object(o, 1, 1, ObjectType::Enemy).unwrap();
        m.place_terrain(t, 1, 1, TerrainType::Rock).unwrap();
        m.erase(t, 1, 1).unwrap();
        assert!(m.layer(o).unwrap().element_at(1, 1).is_some());
    }

    #[test]
    fn erasing_empty_cell_is_safe_noop() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        let before = m.clone();
        assert_eq!(m.erase(t, 2, 2), Ok(None));
        assert_eq!(m, before);
    }

    #[test]
    fn eraser_outside_bounds_is_an_error_without_change() {
        let mut m = map(4, 4);
        let t = terrain_layer(&m);
        let before = m.clone();
        assert_eq!(m.erase(t, 9, 9), Err(out_of_bounds(9, 9, &before)));
        assert_eq!(m, before);
    }

    // --- PIWO28: Object Brush and contract 10 ---

    #[test]
    fn markers_and_enemies_can_be_placed_on_object_layer() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        m.place_object(o, 0, 0, ObjectType::Start).unwrap();
        m.place_object(o, 4, 4, ObjectType::Exit).unwrap();
        m.place_object(o, 2, 2, ObjectType::Key).unwrap();
        m.place_object(o, 1, 3, ObjectType::Enemy).unwrap();
        m.place_object(o, 3, 1, ObjectType::Enemy).unwrap();
        assert_eq!(m.marker(ObjectType::Start), Some((0, 0)));
        assert_eq!(m.marker(ObjectType::Exit), Some((4, 4)));
        assert_eq!(m.marker(ObjectType::Key), Some((2, 2)));
        assert_eq!(m.version(), 5);
    }

    #[test]
    fn second_marker_of_same_type_is_rejected() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        m.place_object(o, 0, 0, ObjectType::Start).unwrap();
        let before = m.clone();
        assert_eq!(
            m.place_object(o, 1, 1, ObjectType::Start),
            Err(DomainError::DuplicateMarker(ObjectType::Start))
        );
        assert_eq!(m, before);
    }

    #[test]
    fn second_marker_is_rejected_on_another_object_layer() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        let (extra, _) = m.add_layer("Obiekty 2", LayerKind::GameplayObject).unwrap();
        m.place_object(o, 0, 0, ObjectType::Exit).unwrap();
        assert_eq!(
            m.place_object(extra, 3, 3, ObjectType::Exit),
            Err(DomainError::DuplicateMarker(ObjectType::Exit))
        );
    }

    #[test]
    fn marker_on_terrain_is_rejected_on_any_terrain_layer() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        let (extra, _) = m.add_layer("Teren 2", LayerKind::Terrain).unwrap();
        m.place_terrain(extra, 1, 1, TerrainType::Rock).unwrap();
        assert_eq!(
            m.place_object(o, 1, 1, ObjectType::Exit),
            Err(DomainError::OccupiedByTerrain { x: 1, y: 1 })
        );
        assert_eq!(m.marker(ObjectType::Exit), None);
    }

    #[test]
    fn marker_outside_bounds_is_rejected() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        assert_eq!(
            m.place_object(o, 5, 0, ObjectType::Start),
            Err(out_of_bounds(5, 0, &m))
        );
    }

    #[test]
    fn marker_on_another_marker_or_enemy_is_rejected() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        m.place_object(o, 1, 1, ObjectType::Start).unwrap();
        m.place_object(o, 2, 2, ObjectType::Enemy).unwrap();
        assert_eq!(
            m.place_object(o, 1, 1, ObjectType::Exit),
            Err(DomainError::CellOccupied { x: 1, y: 1 })
        );
        assert_eq!(
            m.place_object(o, 2, 2, ObjectType::Key),
            Err(DomainError::CellOccupied { x: 2, y: 2 })
        );
    }

    #[test]
    fn object_brush_rejects_terrain_layer() {
        let mut m = map(5, 5);
        let t = terrain_layer(&m);
        assert_eq!(
            m.place_object(t, 0, 0, ObjectType::Start),
            Err(DomainError::IncompatibleLayerKind {
                expected: LayerKind::Terrain
            })
        );
    }

    #[test]
    fn placing_same_object_again_is_noop() {
        let mut m = map(5, 5);
        let o = object_layer(&m);
        m.place_object(o, 1, 1, ObjectType::Start).unwrap();
        assert_eq!(m.place_object(o, 1, 1, ObjectType::Start), Ok(None));
        assert_eq!(m.version(), 1);
    }

    #[test]
    fn move_marker_moves_and_validates_target() {
        let mut m = map(5, 5);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        m.place_object(o, 0, 0, ObjectType::Start).unwrap();
        m.place_object(o, 3, 3, ObjectType::Exit).unwrap();
        m.place_terrain(t, 2, 0, TerrainType::Rock).unwrap();

        assert!(m.move_marker(ObjectType::Start, 1, 0).unwrap().is_some());
        assert_eq!(m.marker(ObjectType::Start), Some((1, 0)));
        assert_eq!(m.layer(o).unwrap().element_at(0, 0), None);

        assert_eq!(
            m.move_marker(ObjectType::Start, 2, 0),
            Err(DomainError::OccupiedByTerrain { x: 2, y: 0 })
        );
        assert_eq!(
            m.move_marker(ObjectType::Start, 3, 3),
            Err(DomainError::CellOccupied { x: 3, y: 3 })
        );
        assert_eq!(
            m.move_marker(ObjectType::Start, 5, 0),
            Err(out_of_bounds(5, 0, &m))
        );
        assert_eq!(m.marker(ObjectType::Start), Some((1, 0)));
        assert_eq!(m.move_marker(ObjectType::Start, 1, 0), Ok(None));
    }

    #[test]
    fn move_marker_errors_for_enemy_and_missing_marker() {
        let mut m = map(5, 5);
        assert_eq!(
            m.move_marker(ObjectType::Enemy, 0, 0),
            Err(DomainError::NotAMarker(ObjectType::Enemy))
        );
        assert_eq!(
            m.move_marker(ObjectType::Key, 0, 0),
            Err(DomainError::MarkerNotPlaced(ObjectType::Key))
        );
    }

    #[test]
    fn set_cell_enforces_marker_rules() {
        let mut m = map(5, 5);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        let start = Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Start,
        )));
        m.set_cell(
            t,
            2,
            2,
            Some(PlacedElement::Terrain(TerrainElement::new("wall"))),
        )
        .unwrap();
        m.set_cell(o, 0, 0, start.clone()).unwrap();
        // Rewriting the marker onto its own cell is allowed.
        m.set_cell(o, 0, 0, start.clone()).unwrap();
        let before = m.clone();

        assert_eq!(
            m.set_cell(o, 1, 1, start.clone()),
            Err(DomainError::DuplicateMarker(ObjectType::Start))
        );
        let exit = Some(PlacedElement::GameplayObject(GameplayObject::new(
            ObjectType::Exit,
        )));
        assert_eq!(
            m.set_cell(o, 2, 2, exit.clone()),
            Err(DomainError::OccupiedByTerrain { x: 2, y: 2 })
        );
        assert_eq!(
            m.set_cell(o, 0, 0, exit),
            Err(DomainError::CellOccupied { x: 0, y: 0 })
        );
        assert_eq!(m, before);
    }

    #[test]
    fn gameplay_objects_do_not_change_terrain_occupancy() {
        let mut m = map(5, 5);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        m.place_object(o, 1, 1, ObjectType::Start).unwrap();
        m.place_object(o, 2, 2, ObjectType::Enemy).unwrap();
        for y in 0..5 {
            for x in 0..5 {
                assert!(!m.is_terrain_occupied(x, y));
            }
        }
        m.place_terrain(t, 3, 3, TerrainType::Rock).unwrap();
        assert!(m.is_terrain_occupied(3, 3));
    }

    // --- PIWO13: restoring stored content ---

    fn content_of(map: &LevelMap) -> LevelMapContent {
        LevelMapContent {
            id: map.id(),
            name: map.name().to_owned(),
            dimensions: map.dimensions(),
            version: map.version(),
            active_layer_id: map.active_layer_id(),
            layers: map
                .layers()
                .iter()
                .map(|layer| LayerContent {
                    id: layer.id(),
                    name: layer.name().to_owned(),
                    kind: layer.kind(),
                    order: layer.order(),
                    visible: layer.is_visible(),
                    elements: layer
                        .elements()
                        .map(|(x, y, element)| (x, y, element.clone()))
                        .collect(),
                })
                .collect(),
        }
    }

    fn edited_map() -> LevelMap {
        let mut m = map(6, 5);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        let (extra, _) = m.add_layer("Teren 2", LayerKind::Terrain).unwrap();
        m.place_terrain(t, 0, 0, TerrainType::Rock).unwrap();
        m.set_cell(
            extra,
            5,
            4,
            Some(PlacedElement::Terrain(TerrainElement {
                terrain_type_id: "soil".to_owned(),
                variant: 7,
            })),
        )
        .unwrap();
        m.place_object(o, 1, 1, ObjectType::Start).unwrap();
        m.place_object(o, 4, 1, ObjectType::Exit).unwrap();
        m.place_object(o, 2, 3, ObjectType::Key).unwrap();
        m.place_object(o, 3, 3, ObjectType::Enemy).unwrap();
        m.set_layer_visibility(extra, false).unwrap();
        m.set_active_layer(o).unwrap();
        m.rename("Jaskinia").unwrap();
        m
    }

    #[test]
    fn restore_rebuilds_an_identical_map() {
        let original = edited_map();
        let restored = LevelMap::restore(content_of(&original)).unwrap();
        assert_eq!(restored, original);
        assert_eq!(restored.marker(ObjectType::Key), Some((2, 3)));
        assert!(!restored.layers()[2].is_visible());
    }

    #[test]
    fn restore_keeps_dimensions_of_an_empty_map() {
        let original = map(17, 3);
        let restored = LevelMap::restore(content_of(&original)).unwrap();
        assert_eq!(restored.dimensions(), original.dimensions());
        assert!(restored.is_empty());
    }

    #[test]
    fn restore_rejects_element_outside_dimensions() {
        let mut content = content_of(&map(4, 4));
        content.layers[0].elements.push((
            4,
            1,
            PlacedElement::Terrain(TerrainElement::of(TerrainType::Rock)),
        ));
        assert_eq!(
            LevelMap::restore(content),
            Err(DomainError::OutOfBounds {
                x: 4,
                y: 1,
                width: 4,
                height: 4
            })
        );
    }

    #[test]
    fn restore_rejects_element_on_layer_of_other_kind() {
        let mut content = content_of(&map(4, 4));
        content.layers[1].elements.push((
            0,
            0,
            PlacedElement::Terrain(TerrainElement::of(TerrainType::Rock)),
        ));
        assert_eq!(
            LevelMap::restore(content),
            Err(DomainError::IncompatibleLayerKind {
                expected: LayerKind::GameplayObject
            })
        );
    }

    #[test]
    fn restore_rejects_cell_listed_twice() {
        let mut content = content_of(&map(4, 4));
        let rock = PlacedElement::Terrain(TerrainElement::of(TerrainType::Rock));
        content.layers[0].elements.push((2, 2, rock.clone()));
        content.layers[0].elements.push((2, 2, rock));
        assert_eq!(
            LevelMap::restore(content),
            Err(DomainError::DuplicateCell { x: 2, y: 2 })
        );
    }

    #[test]
    fn restore_rejects_broken_layer_list() {
        let base = content_of(&map(4, 4));

        let mut no_layers = base.clone();
        no_layers.layers.clear();
        assert_eq!(LevelMap::restore(no_layers), Err(DomainError::NoLayers));

        let mut duplicate_id = base.clone();
        duplicate_id.layers[1].id = duplicate_id.layers[0].id;
        assert_eq!(
            LevelMap::restore(duplicate_id),
            Err(DomainError::DuplicateLayerId(base.layers[0].id))
        );

        let mut missing_active = base.clone();
        let unknown = LayerId::new();
        missing_active.active_layer_id = unknown;
        assert_eq!(
            LevelMap::restore(missing_active),
            Err(DomainError::LayerNotFound(unknown))
        );

        let mut blank_name = base.clone();
        blank_name.name = " ".to_owned();
        assert_eq!(LevelMap::restore(blank_name), Err(DomainError::EmptyName));

        let mut blank_layer_name = base;
        blank_layer_name.layers[0].name = String::new();
        assert_eq!(
            LevelMap::restore(blank_layer_name),
            Err(DomainError::EmptyName)
        );
    }

    #[test]
    fn restore_enforces_contract_10_on_markers() {
        let start = PlacedElement::GameplayObject(GameplayObject::new(ObjectType::Start));
        let exit = PlacedElement::GameplayObject(GameplayObject::new(ObjectType::Exit));
        let mut base = content_of(&map(4, 4));
        base.layers.push(LayerContent {
            id: LayerId::new(),
            name: "Obiekty 2".to_owned(),
            kind: LayerKind::GameplayObject,
            order: 2,
            visible: true,
            elements: Vec::new(),
        });

        let mut two_starts = base.clone();
        two_starts.layers[1].elements.push((0, 0, start.clone()));
        two_starts.layers[2].elements.push((3, 3, start.clone()));
        assert_eq!(
            LevelMap::restore(two_starts),
            Err(DomainError::DuplicateMarker(ObjectType::Start))
        );

        let mut shared_cell = base;
        shared_cell.layers[1].elements.push((1, 2, start));
        shared_cell.layers[2].elements.push((1, 2, exit));
        assert_eq!(
            LevelMap::restore(shared_cell),
            Err(DomainError::CellOccupied { x: 1, y: 2 })
        );
    }

    #[test]
    fn restore_accepts_marker_later_covered_by_terrain() {
        let mut m = map(4, 4);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        m.place_object(o, 1, 1, ObjectType::Exit).unwrap();
        m.place_terrain(t, 1, 1, TerrainType::Rock).unwrap();
        assert_eq!(LevelMap::restore(content_of(&m)), Ok(m));
    }

    #[test]
    fn terrain_edit_over_marker_is_allowed_and_keeps_marker() {
        // Contract 10: a later terrain edit may invalidate a marker; analysis reports it.
        let mut m = map(5, 5);
        let (t, o) = (terrain_layer(&m), object_layer(&m));
        m.place_object(o, 1, 1, ObjectType::Start).unwrap();
        assert!(m.place_terrain(t, 1, 1, TerrainType::Rock).is_ok());
        assert_eq!(m.marker(ObjectType::Start), Some((1, 1)));
    }
}
