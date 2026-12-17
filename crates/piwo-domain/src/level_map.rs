//! **Level Map**: korzeń agregatu.

use thiserror::Error;
use uuid::Uuid;

use crate::catalog::{ObjectType, TerrainType};
use crate::dimensions::{Dimensions, Position};
use crate::events::MapChanged;
use crate::layer::{GameplayObject, Layer, LayerId, LayerKind, PlacedElement, TerrainElement};

/// Błąd edycji **Level Map**. Zwrócony błąd oznacza brak jakiejkolwiek zmiany.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EditError {
    #[error("pozycja ({x}, {y}) leży poza wymiarami mapy", x = .0.x, y = .0.y)]
    OutOfBounds(Position),
    #[error("nie ma warstwy o identyfikatorze {0}")]
    UnknownLayer(LayerId),
    #[error("warstwa {0} ma inny rodzaj niż umieszczany element")]
    WrongLayerKind(LayerId),
    #[error("komórka ({x}, {y}) jest zajęta przez teren", x = .0.x, y = .0.y)]
    OccupiedByTerrain(Position),
    #[error("komórka ({x}, {y}) jest zajęta przez inny obiekt", x = .0.x, y = .0.y)]
    CellOccupied(Position),
    #[error("{0:?} już istnieje na mapie; przenieś go zamiast dodawać drugi")]
    DuplicateMarker(ObjectType),
    #[error("{0:?} nie jest markerem (Start, Exit, Key)")]
    NotAMarker(ObjectType),
    #[error("{0:?} nie jest umieszczony na mapie")]
    MarkerNotPlaced(ObjectType),
}

/// Dokument opisujący poziom: **Dimensions**, **Grid**, **Layer** i **Placed Element**.
///
/// Nowa mapa ma warstwę terenu (id 0) i warstwę obiektów rozgrywki (id 1). Zarządzanie
/// warstwami (PIWO25) rozszerza ten zestaw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelMap {
    id: Uuid,
    version: u64,
    dimensions: Dimensions,
    layers: Vec<Layer>,
}

impl LevelMap {
    /// Warstwa terenu tworzona wraz z mapą.
    pub const TERRAIN_LAYER: LayerId = LayerId(0);
    /// Warstwa obiektów rozgrywki tworzona wraz z mapą.
    pub const OBJECT_LAYER: LayerId = LayerId(1);

    /// Pusta mapa z nowym identyfikatorem i wersją 0.
    pub fn new(dimensions: Dimensions) -> Self {
        Self::with_id(Uuid::new_v4(), dimensions)
    }

    /// Pusta mapa o zadanym identyfikatorze (testy, wczytywanie).
    pub fn with_id(id: Uuid, dimensions: Dimensions) -> Self {
        Self {
            id,
            version: 0,
            dimensions,
            layers: vec![
                Layer::new(Self::TERRAIN_LAYER, LayerKind::Terrain, 0),
                Layer::new(Self::OBJECT_LAYER, LayerKind::GameplayObject, 1),
            ],
        }
    }

    pub const fn id(&self) -> Uuid {
        self.id
    }

    pub const fn version(&self) -> u64 {
        self.version
    }

    pub const fn dimensions(&self) -> Dimensions {
        self.dimensions
    }

    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub fn layer(&self, id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id() == id)
    }

    /// Terrain Brush: umieszcza teren w komórce warstwy terenu. `Ok(None)` oznacza, że w
    /// komórce był już ten sam teren (brak zmiany, wersja bez zmian).
    pub fn place_terrain(
        &mut self,
        layer: LayerId,
        position: Position,
        terrain_type: TerrainType,
    ) -> Result<Option<MapChanged>, EditError> {
        let index = self.checked_layer(layer, LayerKind::Terrain, position)?;
        let element = PlacedElement::Terrain(TerrainElement { terrain_type });
        if self.layers[index].get(position) == Some(&element) {
            return Ok(None);
        }
        self.layers[index].insert(position, element);
        Ok(Some(self.commit()))
    }

    /// Eraser: usuwa element ze wskazanej komórki wskazanej warstwy; inne warstwy nietknięte.
    /// Pusta komórka daje `Ok(None)`.
    pub fn erase(
        &mut self,
        layer: LayerId,
        position: Position,
    ) -> Result<Option<MapChanged>, EditError> {
        let index = self.layer_index(layer)?;
        self.check_bounds(position)?;
        match self.layers[index].remove(position) {
            Some(_) => Ok(Some(self.commit())),
            None => Ok(None),
        }
    }

    /// Object Brush: umieszcza **Gameplay Object**. Dla **Start**, **Exit** i **Key**
    /// obowiązuje kontrakt 10: najwyżej jeden z rodzaju, wolny teren, w granicach i bez
    /// kolizji z innym obiektem. Wróg wymaga tylko wolnej komórki w tej warstwie.
    /// Powtórzenie tego samego obiektu w tym samym miejscu to `Ok(None)`.
    pub fn place_object(
        &mut self,
        layer: LayerId,
        position: Position,
        object_type: ObjectType,
    ) -> Result<Option<MapChanged>, EditError> {
        let index = self.checked_layer(layer, LayerKind::GameplayObject, position)?;
        let element = PlacedElement::Gameplay(GameplayObject { object_type });
        let existing = self.layers[index].get(position);
        if existing == Some(&element) {
            return Ok(None);
        }
        if existing.is_some() {
            return Err(EditError::CellOccupied(position));
        }
        if object_type.is_marker() {
            if self.marker_location(object_type).is_some() {
                return Err(EditError::DuplicateMarker(object_type));
            }
            self.check_marker_target(position)?;
        }
        self.layers[index].insert(position, element);
        Ok(Some(self.commit()))
    }

    /// Przenosi istniejący marker; te same reguły co przy wstawianiu. Przeniesienie na
    /// bieżącą pozycję to `Ok(None)`.
    pub fn move_marker(
        &mut self,
        object_type: ObjectType,
        to: Position,
    ) -> Result<Option<MapChanged>, EditError> {
        if !object_type.is_marker() {
            return Err(EditError::NotAMarker(object_type));
        }
        let (layer, from) = self
            .marker_location(object_type)
            .ok_or(EditError::MarkerNotPlaced(object_type))?;
        self.check_bounds(to)?;
        if from == to {
            return Ok(None);
        }
        self.check_marker_target(to)?;
        let index = self.layer_index(layer)?;
        let element = PlacedElement::Gameplay(GameplayObject { object_type });
        self.layers[index].remove(from);
        self.layers[index].insert(to, element);
        Ok(Some(self.commit()))
    }

    /// Pozycja markera (**Start**, **Exit**, **Key**), jeśli jest umieszczony.
    pub fn marker(&self, object_type: ObjectType) -> Option<Position> {
        self.marker_location(object_type).map(|(_, p)| p)
    }

    /// Czy komórka jest zajęta przez teren na co najmniej jednej warstwie terenu
    /// (kontrakt 1). **Gameplay Object** nigdy nie jest liczony.
    pub fn is_terrain_occupied(&self, position: Position) -> bool {
        self.layers
            .iter()
            .filter(|l| l.kind() == LayerKind::Terrain)
            .any(|l| l.get(position).is_some())
    }

    fn marker_location(&self, object_type: ObjectType) -> Option<(LayerId, Position)> {
        self.layers
            .iter()
            .filter(|l| l.kind() == LayerKind::GameplayObject)
            .find_map(|l| {
                l.elements().find_map(|(p, e)| match e {
                    PlacedElement::Gameplay(g) if g.object_type == object_type => Some((l.id(), p)),
                    _ => None,
                })
            })
    }

    /// Walidacja miejsca dla markera (kontrakt 10): granice, wolny teren, brak innego obiektu.
    fn check_marker_target(&self, position: Position) -> Result<(), EditError> {
        self.check_bounds(position)?;
        if self.is_terrain_occupied(position) {
            return Err(EditError::OccupiedByTerrain(position));
        }
        let collides = self
            .layers
            .iter()
            .filter(|l| l.kind() == LayerKind::GameplayObject)
            .any(|l| l.get(position).is_some());
        if collides {
            return Err(EditError::CellOccupied(position));
        }
        Ok(())
    }

    fn check_bounds(&self, position: Position) -> Result<(), EditError> {
        if self.dimensions.contains(position) {
            Ok(())
        } else {
            Err(EditError::OutOfBounds(position))
        }
    }

    fn layer_index(&self, id: LayerId) -> Result<usize, EditError> {
        self.layers
            .iter()
            .position(|l| l.id() == id)
            .ok_or(EditError::UnknownLayer(id))
    }

    fn checked_layer(
        &self,
        id: LayerId,
        kind: LayerKind,
        position: Position,
    ) -> Result<usize, EditError> {
        let index = self.layer_index(id)?;
        if self.layers[index].kind() != kind {
            return Err(EditError::WrongLayerKind(id));
        }
        self.check_bounds(position)?;
        Ok(index)
    }

    fn commit(&mut self) -> MapChanged {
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

    const T: LayerId = LevelMap::TERRAIN_LAYER;
    const O: LayerId = LevelMap::OBJECT_LAYER;

    fn map(w: u32, h: u32) -> LevelMap {
        LevelMap::new(Dimensions::new(w, h).unwrap())
    }

    fn p(x: i32, y: i32) -> Position {
        Position::new(x, y)
    }

    fn terrain_at(m: &LevelMap, layer: LayerId, pos: Position) -> Option<TerrainType> {
        match m.layer(layer)?.get(pos)? {
            PlacedElement::Terrain(t) => Some(t.terrain_type),
            PlacedElement::Gameplay(_) => None,
        }
    }

    // --- PIWO23: Terrain Brush ---

    #[test]
    fn terrain_brush_places_selected_type_in_valid_cell() {
        let mut m = map(4, 4);
        let event = m.place_terrain(T, p(1, 2), TerrainType::Soil).unwrap();
        assert_eq!(terrain_at(&m, T, p(1, 2)), Some(TerrainType::Soil));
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
        let before = m.clone();
        for pos in [p(4, 0), p(0, 4), p(-1, 0), p(0, -1)] {
            assert_eq!(
                m.place_terrain(T, pos, TerrainType::Rock),
                Err(EditError::OutOfBounds(pos))
            );
        }
        assert_eq!(m, before);
    }

    #[test]
    fn terrain_brush_same_type_twice_is_noop_without_version_bump() {
        let mut m = map(4, 4);
        m.place_terrain(T, p(0, 0), TerrainType::Rock).unwrap();
        assert_eq!(m.place_terrain(T, p(0, 0), TerrainType::Rock), Ok(None));
        assert_eq!(m.version(), 1);
    }

    #[test]
    fn terrain_brush_replaces_other_type_and_bumps_version() {
        let mut m = map(4, 4);
        m.place_terrain(T, p(0, 0), TerrainType::Rock).unwrap();
        m.place_terrain(T, p(0, 0), TerrainType::Soil).unwrap();
        assert_eq!(terrain_at(&m, T, p(0, 0)), Some(TerrainType::Soil));
        assert_eq!(m.version(), 2);
    }

    #[test]
    fn terrain_brush_rejects_object_layer_and_unknown_layer() {
        let mut m = map(4, 4);
        assert_eq!(
            m.place_terrain(O, p(0, 0), TerrainType::Rock),
            Err(EditError::WrongLayerKind(O))
        );
        assert_eq!(
            m.place_terrain(LayerId(9), p(0, 0), TerrainType::Rock),
            Err(EditError::UnknownLayer(LayerId(9)))
        );
        assert_eq!(m.version(), 0);
    }

    // --- PIWO24: Eraser ---

    #[test]
    fn eraser_removes_only_the_given_cell() {
        let mut m = map(4, 4);
        m.place_terrain(T, p(1, 1), TerrainType::Rock).unwrap();
        m.place_terrain(T, p(2, 1), TerrainType::Rock).unwrap();
        assert!(m.erase(T, p(1, 1)).unwrap().is_some());
        assert_eq!(terrain_at(&m, T, p(1, 1)), None);
        assert_eq!(terrain_at(&m, T, p(2, 1)), Some(TerrainType::Rock));
    }

    #[test]
    fn eraser_does_not_touch_other_layers_at_same_position() {
        let mut m = map(4, 4);
        m.place_object(O, p(1, 1), ObjectType::Enemy).unwrap();
        m.place_terrain(T, p(1, 1), TerrainType::Rock).unwrap();
        m.erase(T, p(1, 1)).unwrap();
        assert!(m.layer(O).unwrap().get(p(1, 1)).is_some());
    }

    #[test]
    fn erasing_empty_cell_is_safe_noop() {
        let mut m = map(4, 4);
        let before = m.clone();
        assert_eq!(m.erase(T, p(2, 2)), Ok(None));
        assert_eq!(m, before);
    }

    #[test]
    fn eraser_outside_bounds_is_an_error_without_change() {
        let mut m = map(4, 4);
        let before = m.clone();
        assert_eq!(m.erase(T, p(9, 9)), Err(EditError::OutOfBounds(p(9, 9))));
        assert_eq!(m, before);
    }

    // --- PIWO28: Object Brush i kontrakt 10 ---

    #[test]
    fn markers_and_enemy_can_be_placed_on_object_layer() {
        let mut m = map(5, 5);
        m.place_object(O, p(0, 0), ObjectType::Start).unwrap();
        m.place_object(O, p(4, 4), ObjectType::Exit).unwrap();
        m.place_object(O, p(2, 2), ObjectType::Key).unwrap();
        m.place_object(O, p(1, 3), ObjectType::Enemy).unwrap();
        m.place_object(O, p(3, 1), ObjectType::Enemy).unwrap();
        assert_eq!(m.marker(ObjectType::Start), Some(p(0, 0)));
        assert_eq!(m.marker(ObjectType::Exit), Some(p(4, 4)));
        assert_eq!(m.marker(ObjectType::Key), Some(p(2, 2)));
        assert_eq!(m.version(), 5);
    }

    #[test]
    fn second_marker_of_same_type_is_rejected() {
        let mut m = map(5, 5);
        m.place_object(O, p(0, 0), ObjectType::Start).unwrap();
        let before = m.clone();
        assert_eq!(
            m.place_object(O, p(1, 1), ObjectType::Start),
            Err(EditError::DuplicateMarker(ObjectType::Start))
        );
        assert_eq!(m, before);
    }

    #[test]
    fn marker_on_terrain_is_rejected_on_any_terrain_layer() {
        let mut m = map(5, 5);
        m.place_terrain(T, p(1, 1), TerrainType::Rock).unwrap();
        assert_eq!(
            m.place_object(O, p(1, 1), ObjectType::Exit),
            Err(EditError::OccupiedByTerrain(p(1, 1)))
        );
        assert_eq!(m.marker(ObjectType::Exit), None);
    }

    #[test]
    fn marker_outside_bounds_is_rejected() {
        let mut m = map(5, 5);
        assert_eq!(
            m.place_object(O, p(5, 0), ObjectType::Start),
            Err(EditError::OutOfBounds(p(5, 0)))
        );
    }

    #[test]
    fn marker_on_another_marker_or_enemy_is_rejected() {
        let mut m = map(5, 5);
        m.place_object(O, p(1, 1), ObjectType::Start).unwrap();
        m.place_object(O, p(2, 2), ObjectType::Enemy).unwrap();
        assert_eq!(
            m.place_object(O, p(1, 1), ObjectType::Exit),
            Err(EditError::CellOccupied(p(1, 1)))
        );
        assert_eq!(
            m.place_object(O, p(2, 2), ObjectType::Key),
            Err(EditError::CellOccupied(p(2, 2)))
        );
    }

    #[test]
    fn object_brush_rejects_terrain_layer() {
        let mut m = map(5, 5);
        assert_eq!(
            m.place_object(T, p(0, 0), ObjectType::Start),
            Err(EditError::WrongLayerKind(T))
        );
    }

    #[test]
    fn placing_same_object_again_is_noop() {
        let mut m = map(5, 5);
        m.place_object(O, p(1, 1), ObjectType::Start).unwrap();
        assert_eq!(m.place_object(O, p(1, 1), ObjectType::Start), Ok(None));
        assert_eq!(m.version(), 1);
    }

    #[test]
    fn move_marker_moves_and_validates_target() {
        let mut m = map(5, 5);
        m.place_object(O, p(0, 0), ObjectType::Start).unwrap();
        m.place_object(O, p(3, 3), ObjectType::Exit).unwrap();
        m.place_terrain(T, p(2, 0), TerrainType::Rock).unwrap();

        assert!(m.move_marker(ObjectType::Start, p(1, 0)).unwrap().is_some());
        assert_eq!(m.marker(ObjectType::Start), Some(p(1, 0)));
        assert_eq!(m.layer(O).unwrap().get(p(0, 0)), None);

        assert_eq!(
            m.move_marker(ObjectType::Start, p(2, 0)),
            Err(EditError::OccupiedByTerrain(p(2, 0)))
        );
        assert_eq!(
            m.move_marker(ObjectType::Start, p(3, 3)),
            Err(EditError::CellOccupied(p(3, 3)))
        );
        assert_eq!(
            m.move_marker(ObjectType::Start, p(-1, 0)),
            Err(EditError::OutOfBounds(p(-1, 0)))
        );
        assert_eq!(m.marker(ObjectType::Start), Some(p(1, 0)));
        assert_eq!(m.move_marker(ObjectType::Start, p(1, 0)), Ok(None));
    }

    #[test]
    fn move_marker_errors_for_enemy_and_missing_marker() {
        let mut m = map(5, 5);
        assert_eq!(
            m.move_marker(ObjectType::Enemy, p(0, 0)),
            Err(EditError::NotAMarker(ObjectType::Enemy))
        );
        assert_eq!(
            m.move_marker(ObjectType::Key, p(0, 0)),
            Err(EditError::MarkerNotPlaced(ObjectType::Key))
        );
    }

    #[test]
    fn gameplay_objects_do_not_change_terrain_occupancy() {
        let mut m = map(5, 5);
        m.place_object(O, p(1, 1), ObjectType::Start).unwrap();
        m.place_object(O, p(2, 2), ObjectType::Enemy).unwrap();
        for y in 0..5 {
            for x in 0..5 {
                assert!(!m.is_terrain_occupied(p(x, y)));
            }
        }
        m.place_terrain(T, p(3, 3), TerrainType::Rock).unwrap();
        assert!(m.is_terrain_occupied(p(3, 3)));
    }

    #[test]
    fn terrain_edit_over_marker_is_allowed_and_keeps_marker() {
        // Kontrakt 10: późniejsza edycja terenu może unieważnić marker; analiza to zgłosi.
        let mut m = map(5, 5);
        m.place_object(O, p(1, 1), ObjectType::Start).unwrap();
        assert!(m.place_terrain(T, p(1, 1), TerrainType::Rock).is_ok());
        assert_eq!(m.marker(ObjectType::Start), Some(p(1, 1)));
    }
}
