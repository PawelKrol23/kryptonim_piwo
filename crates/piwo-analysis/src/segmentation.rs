//! **Segmentation** obrazu w skali szarości do **Binary Mask**: próg stały lub Otsu.
//! Parametry i konwencje: `docs/algorithms/segmentation.md`.

use serde::{Deserialize, Serialize};

use crate::image::GrayImage;
use crate::mask::BinaryMask;

/// Sposób wyznaczenia progu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Threshold {
    /// Próg zadany przez użytkownika.
    Fixed(u8),
    /// Próg wyznaczony metodą Otsu.
    Otsu,
}

/// Która klasa jest obiektem (wartość 1 w masce).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Foreground {
    /// Piksele o jasności `<= próg` (np. ciemny szkic na jasnym tle).
    Dark,
    /// Piksele o jasności `> próg`.
    Light,
}

/// Ustawienia **Segmentation**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentationSettings {
    pub threshold: Threshold,
    pub foreground: Foreground,
}

impl Default for SegmentationSettings {
    fn default() -> Self {
        Self {
            threshold: Threshold::Otsu,
            foreground: Foreground::Dark,
        }
    }
}

/// Próg Otsu: maksymalizuje wariancję międzyklasową. Klasa niska to `<= próg`.
/// Remis rozstrzyga najmniejszy próg. Dla obrazu jednolitego (brak podziału na dwie
/// niepuste klasy) zwraca `None`.
pub fn otsu_threshold(image: &GrayImage) -> Option<u8> {
    let mut histogram = [0u64; 256];
    for &v in image.data() {
        histogram[usize::from(v)] += 1;
    }
    let total: u64 = histogram.iter().sum();
    let sum_all: u64 = histogram
        .iter()
        .enumerate()
        .map(|(level, &count)| level as u64 * count)
        .sum();

    let mut weight_low = 0u64;
    let mut sum_low = 0u64;
    let mut best: Option<(u8, f64)> = None;
    for level in 0..=255u8 {
        let count = histogram[usize::from(level)];
        weight_low += count;
        sum_low += u64::from(level) * count;
        if weight_low == 0 {
            continue;
        }
        let weight_high = total - weight_low;
        if weight_high == 0 {
            break;
        }
        let mean_low = sum_low as f64 / weight_low as f64;
        let mean_high = (sum_all - sum_low) as f64 / weight_high as f64;
        let diff = mean_low - mean_high;
        let between = weight_low as f64 * weight_high as f64 * diff * diff;
        if best.is_none_or(|(_, b)| between > b) {
            best = Some((level, between));
        }
    }
    best.map(|(level, _)| level)
}

/// **Segmentation** do **Binary Mask** o wymiarach obrazu. Dla Otsu na obrazie
/// jednolitym wynikiem jest maska pusta (brak wykrywalnej struktury).
pub fn segment(image: &GrayImage, settings: &SegmentationSettings) -> BinaryMask {
    let threshold = match settings.threshold {
        Threshold::Fixed(t) => Some(t),
        Threshold::Otsu => otsu_threshold(image),
    };
    let data: Vec<u8> = match threshold {
        None => vec![0; image.data().len()],
        Some(t) => image
            .data()
            .iter()
            .map(|&v| match settings.foreground {
                Foreground::Dark => u8::from(v <= t),
                Foreground::Light => u8::from(v > t),
            })
            .collect(),
    };
    BinaryMask::from_valid(image.width(), image.height(), data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::mask_to_ascii;

    fn gray(v: &[u8], w: u32, h: u32) -> GrayImage {
        GrayImage::new(w, h, v.to_vec()).unwrap()
    }

    #[test]
    fn otsu_separates_bimodal_image_with_smallest_tie() {
        let img = gray(&[50, 50, 200, 200, 50, 200], 6, 1);
        assert_eq!(otsu_threshold(&img), Some(50));
    }

    #[test]
    fn otsu_on_uniform_image_is_none_and_mask_is_empty() {
        let img = gray(&[128; 9], 3, 3);
        assert_eq!(otsu_threshold(&img), None);
        for fg in [Foreground::Dark, Foreground::Light] {
            let m = segment(
                &img,
                &SegmentationSettings {
                    threshold: Threshold::Otsu,
                    foreground: fg,
                },
            );
            assert!(m.is_empty());
        }
    }

    #[test]
    fn dark_foreground_marks_dark_strokes() {
        let img = gray(&[255, 0, 255, 255, 0, 255], 3, 2);
        let m = segment(&img, &SegmentationSettings::default());
        assert_eq!(mask_to_ascii(&m), ".#.\n.#.");
    }

    #[test]
    fn light_foreground_is_complement_of_dark_for_fixed_threshold() {
        let img = gray(&[10, 100, 200, 30], 2, 2);
        let t = Threshold::Fixed(100);
        let dark = segment(
            &img,
            &SegmentationSettings {
                threshold: t,
                foreground: Foreground::Dark,
            },
        );
        let light = segment(
            &img,
            &SegmentationSettings {
                threshold: t,
                foreground: Foreground::Light,
            },
        );
        assert_eq!(mask_to_ascii(&dark), "##\n.#");
        assert_eq!(mask_to_ascii(&light), "..\n#.");
        assert_eq!(dark.count_ones() + light.count_ones(), 4);
    }

    #[test]
    fn fixed_threshold_extremes() {
        let img = gray(&[0, 255], 2, 1);
        let all = segment(
            &img,
            &SegmentationSettings {
                threshold: Threshold::Fixed(255),
                foreground: Foreground::Dark,
            },
        );
        assert_eq!(all.count_ones(), 2);
        let none = segment(
            &img,
            &SegmentationSettings {
                threshold: Threshold::Fixed(255),
                foreground: Foreground::Light,
            },
        );
        assert!(none.is_empty());
    }

    #[test]
    fn mask_has_image_dimensions() {
        let img = gray(&[0; 12], 4, 3);
        let m = segment(&img, &SegmentationSettings::default());
        assert_eq!((m.width(), m.height()), (4, 3));
    }
}
