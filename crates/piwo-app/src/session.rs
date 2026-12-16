//! Editor session state and `LevelMap` lifecycle use cases (PIWO12).

use piwo_domain::{
    DEFAULT_MAP_NAME, Dimensions, LevelMap, MAX_DIMENSION, MapChanged, PlacedElement,
};

use crate::error::AppError;

/// Stateful application facade managing the currently open `LevelMap` document.
#[derive(Debug, Default)]
pub struct EditorSession {
    current_map: Option<LevelMap>,
}

impl EditorSession {
    /// Creates an `EditorSession` with no open document.
    #[must_use]
    pub const fn new() -> Self {
        Self { current_map: None }
    }

    /// Returns a read-only reference to the currently open `LevelMap`, if any.
    #[must_use]
    pub const fn current_map(&self) -> Option<&LevelMap> {
        self.current_map.as_ref()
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
        self.current_map = Some(new_map);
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

        // Zero width
        assert_eq!(
            session.create_new_map_from_text("Inna", "0", "10"),
            Err(AppError::NonPositiveDimensions {
                width: 0,
                height: 10
            })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        // Negative height
        assert_eq!(
            session.create_new_map_from_text("Inna", "15", "-8"),
            Err(AppError::NonPositiveDimensions {
                width: 15,
                height: -8
            })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        // Non-numeric text
        assert_eq!(
            session.create_new_map_from_text("Inna", "abc", "10"),
            Err(AppError::InvalidDimensionFormat)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        // Empty text
        assert_eq!(
            session.create_new_map_from_text("Inna", "", "10"),
            Err(AppError::InvalidDimensionFormat)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        // Oversized integer
        assert_eq!(
            session.create_new_map_from_text("Inna", "99999999999999999999999999", "10"),
            Err(AppError::DimensionsTooLarge { max: MAX_DIMENSION })
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));

        // Blank document name
        assert_eq!(
            session.create_new_map_from_text("   ", "16", "16"),
            Err(AppError::EmptyName)
        );
        assert_eq!(session.current_map(), Some(&original_snapshot));
    }
}
