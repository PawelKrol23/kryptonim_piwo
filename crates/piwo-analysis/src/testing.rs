//! Pomocnicze funkcje dla testów w całym workspace.

use crate::mask::BinaryMask;

/// Buduje maskę z ASCII: `#` = 1, `.` = 0, wiersze oddzielone znakiem nowej linii.
/// Puste linie na początku i końcu oraz wcięcia (spacje) są ignorowane.
///
/// Funkcja jest przeznaczona do testów i panikuje przy niepoprawnym wzorcu.
pub fn mask_from_ascii(art: &str) -> BinaryMask {
    let rows: Vec<&str> = art
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    assert!(!rows.is_empty(), "wzorzec ASCII jest pusty");
    let width = rows[0].chars().count();
    let mut data = Vec::with_capacity(width * rows.len());
    for row in &rows {
        assert_eq!(row.chars().count(), width, "wiersze mają różną długość");
        for c in row.chars() {
            data.push(match c {
                '#' => 1,
                '.' => 0,
                other => panic!("niedozwolony znak '{other}' we wzorcu ASCII"),
            });
        }
    }
    BinaryMask::new(width as u32, rows.len() as u32, data).expect("poprawna maska z ASCII")
}

/// Odwrotność [`mask_from_ascii`]: wiersze `#`/`.` bez końcowego znaku nowej linii.
pub fn mask_to_ascii(mask: &BinaryMask) -> String {
    let w = mask.width() as usize;
    mask.data()
        .chunks(w)
        .map(|row| {
            row.iter()
                .map(|&v| if v == 1 { '#' } else { '.' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_roundtrip() {
        let m = mask_from_ascii(
            "
            #.#
            .#.
            ",
        );
        assert_eq!((m.width(), m.height()), (3, 2));
        assert_eq!(mask_to_ascii(&m), "#.#\n.#.");
    }
}
