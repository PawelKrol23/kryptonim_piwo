//! Image `Preprocessing` before `Segmentation`: colour conversion and a median filter.
//! Parameters and conventions: `docs/algorithms/image-preprocessing.md`.

use serde::{Deserialize, Serialize};

use crate::image::{GrayImage, RgbImage};

/// Image `Preprocessing` settings; the filter can be disabled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImagePreprocessingSettings {
    /// 3x3 median filter applied after grayscale conversion.
    pub median_filter: bool,
}

/// RGB to grayscale conversion, luminance `(299 R + 587 G + 114 B) / 1000`
/// (integer arithmetic rounded to the nearest value).
#[must_use]
pub fn to_grayscale(image: &RgbImage) -> GrayImage {
    let data: Vec<u8> = image
        .data()
        .as_chunks::<3>()
        .0
        .iter()
        .map(|px| {
            let sum = 299 * u32::from(px[0]) + 587 * u32::from(px[1]) + 114 * u32::from(px[2]);
            // The weights sum to 1000, so the rounded quotient never exceeds 255.
            ((sum + 500) / 1000) as u8
        })
        .collect();
    GrayImage::from_valid(image.width(), image.height(), data)
}

/// 3x3 median filter. At the border the window contains only pixels inside the image
/// (median of 4, 6 or 9 values; for an even count the lower median is taken).
#[must_use]
pub fn median_filter_3x3(image: &GrayImage) -> GrayImage {
    let (w, h) = (i64::from(image.width()), i64::from(image.height()));
    let mut out = Vec::with_capacity(image.data().len());
    let mut window = Vec::with_capacity(9);
    for y in 0..h {
        for x in 0..w {
            window.clear();
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    if let Some(v) = image.get(nx as u32, ny as u32) {
                        window.push(v);
                    }
                }
            }
            window.sort_unstable();
            out.push(window[(window.len() - 1) / 2]);
        }
    }
    GrayImage::from_valid(image.width(), image.height(), out)
}

/// Full image `Preprocessing`: grayscale conversion, optionally followed by the median filter.
#[must_use]
pub fn preprocess_image(image: &RgbImage, settings: &ImagePreprocessingSettings) -> GrayImage {
    let gray = to_grayscale(image);
    if settings.median_filter {
        median_filter_3x3(&gray)
    } else {
        gray
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(px: &[[u8; 3]], w: u32, h: u32) -> RgbImage {
        RgbImage::new(w, h, px.iter().flatten().copied().collect()).unwrap()
    }

    fn gray(v: &[u8], w: u32, h: u32) -> GrayImage {
        GrayImage::new(w, h, v.to_vec()).unwrap()
    }

    #[test]
    fn grayscale_of_primaries_and_extremes() {
        let g = to_grayscale(&rgb(
            &[
                [0, 0, 0],
                [255, 255, 255],
                [255, 0, 0],
                [0, 255, 0],
                [0, 0, 255],
            ],
            5,
            1,
        ));
        assert_eq!(g.data(), &[0, 255, 76, 150, 29]);
    }

    #[test]
    fn median_removes_single_pixel_noise() {
        let mut v = vec![0u8; 25];
        v[12] = 255; // single noise pixel in the centre
        let out = median_filter_3x3(&gray(&v, 5, 5));
        assert!(out.data().iter().all(|&p| p == 0));
    }

    #[test]
    fn median_removes_thin_line_which_documents_loss_of_structure() {
        // A 1 px line disappears: a filter limitation described in the documentation.
        let mut v = vec![0u8; 25];
        for x in 0..5 {
            v[2 * 5 + x] = 255;
        }
        let out = median_filter_3x3(&gray(&v, 5, 5));
        assert!(out.data().iter().all(|&p| p == 0));
    }

    #[test]
    fn median_keeps_thick_blocks_and_uniform_images() {
        let uniform = gray(&[7; 9], 3, 3);
        assert_eq!(median_filter_3x3(&uniform), uniform);
        let mut v = vec![0u8; 36];
        for y in 1..5 {
            for x in 1..5 {
                v[y * 6 + x] = 255;
            }
        }
        let out = median_filter_3x3(&gray(&v, 6, 6));
        assert_eq!(out.get(2, 2), Some(255));
        assert_eq!(out.get(3, 3), Some(255));
    }

    #[test]
    fn median_on_one_pixel_image_is_identity() {
        let img = gray(&[42], 1, 1);
        assert_eq!(median_filter_3x3(&img), img);
    }

    #[test]
    fn disabled_filter_returns_plain_grayscale() {
        let img = rgb(&[[10, 10, 10], [250, 250, 250], [10, 10, 10]], 3, 1);
        let off = preprocess_image(
            &img,
            &ImagePreprocessingSettings {
                median_filter: false,
            },
        );
        assert_eq!(off, to_grayscale(&img));
        let on = preprocess_image(
            &img,
            &ImagePreprocessingSettings {
                median_filter: true,
            },
        );
        assert_ne!(off, on);
    }
}
