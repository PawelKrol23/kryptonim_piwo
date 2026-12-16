//! `LevelMap` aggregate root and `MapChanged` domain event.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::dimensions::Dimensions;
use crate::element::PlacedElement;
use crate::error::DomainError;
use crate::layer::{Layer, LayerId, LayerKind};

/// Default name assigned to a newly created `LevelMap`.
pub const DEFAULT_MAP_NAME: &str = "Nowa mapa";

/// Default name assigned to the initial terrain `Layer` of a new `LevelMap`.
pub const DEFAULT_TERRAIN_LAYER_NAME: &str = "Teren 1";

/// Domain event emitted whenever a committed edit modifies a `LevelMap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapChanged {
    pub map_id: Uuid,
    pub version: u64,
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
    /// Creates an empty `LevelMap` with default metadata and a single visible terrain `Layer`.
    #[must_use]
    pub fn new(dimensions: Dimensions) -> Self {
        // DEFAULT_MAP_NAME and DEFAULT_TERRAIN_LAYER_NAME are guaranteed non-empty constants.
        let terrain_layer = Layer::new_empty(
            DEFAULT_TERRAIN_LAYER_NAME,
            LayerKind::Terrain,
            0,
            dimensions,
        )
        .unwrap_or_else(|_| unreachable!("default terrain layer name is non-empty"));

        let active_layer_id = terrain_layer.id();
        Self {
            id: Uuid::new_v4(),
            name: DEFAULT_MAP_NAME.to_owned(),
            dimensions,
            layers: vec![terrain_layer],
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
    pub fn set_cell(
        &mut self,
        layer_id: LayerId,
        x: u32,
        y: u32,
        element: Option<PlacedElement>,
    ) -> Result<MapChanged, DomainError> {
        let layer = self
            .layers
            .iter_mut()
            .find(|layer| layer.id() == layer_id)
            .ok_or(DomainError::LayerNotFound(layer_id))?;

        layer.set_element(x, y, element)?;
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
    use crate::element::{GameplayObject, ObjectType, TerrainElement};

    #[test]
    fn new_level_map_is_empty_and_has_default_terrain_layer() {
        let dims = Dimensions::new(24, 16).unwrap();
        let map = LevelMap::new(dims);

        assert_eq!(map.dimensions(), dims);
        assert_eq!(map.version(), 0);
        assert!(map.is_empty());
        assert_eq!(map.layers().len(), 1);

        let terrain_layer = &map.layers()[0];
        assert_eq!(terrain_layer.kind(), LayerKind::Terrain);
        assert_eq!(terrain_layer.order(), 0);
        assert!(terrain_layer.is_visible());
        assert!(terrain_layer.is_empty());
        assert_eq!(terrain_layer.grid().dimensions(), dims);
        assert_eq!(map.active_layer_id(), terrain_layer.id());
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
}
