//! Polish user-interface labels for catalogue types and editor tools.

use piwo_domain::{LayerKind, ObjectType, TerrainType, Tool};

/// Polish name of a `TerrainType`, e.g. `skała`.
#[must_use]
pub const fn terrain_type_label(terrain_type: TerrainType) -> &'static str {
    match terrain_type {
        TerrainType::Rock => "skała",
        TerrainType::Soil => "ziemia",
        TerrainType::Sand => "piasek",
        TerrainType::Ice => "lód",
    }
}

/// Polish name of an `ObjectType`, e.g. `Wyjście`.
#[must_use]
pub const fn object_type_label(object_type: ObjectType) -> &'static str {
    match object_type {
        ObjectType::Start => "Start",
        ObjectType::Exit => "Wyjście",
        ObjectType::Key => "Klucz",
        ObjectType::Enemy => "Wróg",
    }
}

/// Polish genitive name of a `LayerKind`, used as "warstwa …", e.g. `terenu`.
#[must_use]
pub const fn layer_kind_label(kind: LayerKind) -> &'static str {
    match kind {
        LayerKind::Terrain => "terenu",
        LayerKind::GameplayObject => "obiektów rozgrywki",
    }
}

/// Polish description of a `Tool` with its selected type, e.g. `Pędzel terenu: skała`.
#[must_use]
pub fn tool_label(tool: Tool) -> String {
    match tool {
        Tool::TerrainBrush(terrain_type) => {
            format!("Pędzel terenu: {}", terrain_type_label(terrain_type))
        }
        Tool::ObjectBrush(object_type) => {
            format!("Pędzel obiektów: {}", object_type_label(object_type))
        }
        Tool::Eraser => "Gumka".to_owned(),
        Tool::FloodFill(terrain_type) => {
            format!("Wypełnianie: {}", terrain_type_label(terrain_type))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_type_labels_are_distinct() {
        let labels: std::collections::BTreeSet<_> = TerrainType::ALL
            .into_iter()
            .map(terrain_type_label)
            .collect();
        assert_eq!(labels.len(), TerrainType::ALL.len());
    }

    #[test]
    fn tool_labels_name_the_selected_type() {
        assert_eq!(
            tool_label(Tool::TerrainBrush(TerrainType::Soil)),
            "Pędzel terenu: ziemia"
        );
        assert_eq!(
            tool_label(Tool::ObjectBrush(ObjectType::Key)),
            "Pędzel obiektów: Klucz"
        );
        assert_eq!(tool_label(Tool::Eraser), "Gumka");
        assert_eq!(
            tool_label(Tool::FloodFill(TerrainType::Rock)),
            "Wypełnianie: skała"
        );
    }
}
