//! Display the current PIWO03 variant for the topmost visible terrain.
use crate::{LevelMap, PlacedElement, terrain_type_label};

#[must_use]
pub fn terrain_variant_details(map: &LevelMap, x: u32, y: u32) -> Option<String> {
    let (layer, terrain) = map
        .layers()
        .iter()
        .rev()
        .filter(|l| l.is_visible())
        .find_map(|layer| {
            if let Some(PlacedElement::Terrain(t)) = layer.element_at(x, y) {
                Some((layer, t))
            } else {
                None
            }
        })?;
    let material = terrain
        .terrain_type()
        .map(terrain_type_label)
        .unwrap_or(&terrain.terrain_type_id);
    let id = layer.terrain_variant(x, y);
    let kind = match id {
        0 => "izolowany",
        1 | 2 | 4 | 8 => "zakończenie",
        5 | 10 => "prosta",
        3 | 6 | 9 | 12 => "zakręt",
        7 | 11 | 13 | 14 => "rozgałęzienie",
        15 => "skrzyżowanie",
        _ => return None,
    };
    let mut arrows = Vec::new();
    let mut terms = Vec::new();
    for (bit, arrow) in [(1, "↑"), (2, "→"), (4, "↓"), (8, "←")] {
        if id & bit != 0 {
            arrows.push(arrow);
            terms.push(bit.to_string());
        }
    }
    let directions = if id == 0 {
        "brak".to_owned()
    } else {
        arrows.join(" ")
    };
    let calculation = if terms.len() < 2 {
        id.to_string()
    } else {
        format!("{} = {id}", terms.join(" + "))
    };
    Some(format!(
        "Warstwa: {}\nMateriał: {material}\nWariant: {id}\nRodzaj: {kind}\nSąsiedzi: {directions}\nObliczenie: {calculation}",
        layer.name()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dimensions, LayerKind, TerrainType};
    #[test]
    fn tooltip_tracks_edits_and_layer_visibility() {
        let mut map = LevelMap::new(Dimensions::new(3, 3).unwrap());
        let id = map.active_layer_id();
        assert!(terrain_variant_details(&map, 1, 1).is_none());
        for (x, y, kind) in [
            (1, 1, "izolowany"),
            (1, 0, "zakończenie"),
            (1, 2, "prosta"),
            (0, 1, "rozgałęzienie"),
            (2, 1, "skrzyżowanie"),
        ] {
            map.place_terrain(id, x, y, TerrainType::Rock).unwrap();
            assert!(terrain_variant_details(&map, 1, 1).unwrap().contains(kind));
        }
        let text = terrain_variant_details(&map, 1, 1).unwrap();
        assert!(text.contains("↑ → ↓ ←") && text.contains("1 + 2 + 4 + 8 = 15"));
        let (upper, _) = map.add_layer("B", LayerKind::Terrain).unwrap();
        map.place_terrain(upper, 1, 1, TerrainType::Soil).unwrap();
        assert!(
            terrain_variant_details(&map, 1, 1)
                .unwrap()
                .contains("ziemia")
        );
        map.set_layer_visibility(upper, false).unwrap();
        assert_eq!(terrain_variant_details(&map, 1, 1).unwrap(), text);
        map.erase(id, 0, 1).unwrap();
        map.erase(id, 1, 2).unwrap();
        let corner = terrain_variant_details(&map, 1, 1).unwrap();
        assert!(corner.contains("zakręt") && corner.contains("1 + 2 = 3"));
        map.set_layer_visibility(id, false).unwrap();
        assert!(terrain_variant_details(&map, 1, 1).is_none());
    }
}
