//! Surowe bufory obrazu: RGB8 i skala szarości.

use crate::error::AnalysisError;

/// Sprawdza wymiary i rozmiar bufora; zwraca oczekiwaną liczbę elementów.
pub(crate) fn expected_len(
    width: u32,
    height: u32,
    channels: usize,
    actual: usize,
) -> Result<usize, AnalysisError> {
    if width == 0 || height == 0 {
        return Err(AnalysisError::EmptyDimensions { width, height });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(channels))
        .ok_or(AnalysisError::EmptyDimensions { width, height })?;
    if expected != actual {
        return Err(AnalysisError::BufferSizeMismatch {
            width,
            height,
            expected,
            actual,
        });
    }
    Ok(expected)
}

/// Obraz RGB8 w układzie wierszowym: piksel `(x, y)` zaczyna się od `3 * (y * width + x)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl RgbImage {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, AnalysisError> {
        expected_len(width, height, 3, data.len())?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Piksel `(x, y)`; `None` poza obrazem.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = 3 * (y as usize * self.width as usize + x as usize);
        Some([self.data[i], self.data[i + 1], self.data[i + 2]])
    }

    /// Wycinek `width × height` zaczynający się w `(x, y)`.
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Result<Self, AnalysisError> {
        let out = AnalysisError::CropOutOfBounds {
            width: self.width,
            height: self.height,
        };
        if width == 0 || height == 0 {
            return Err(AnalysisError::EmptyDimensions { width, height });
        }
        let x_end = x.checked_add(width).ok_or(out)?;
        let y_end = y.checked_add(height).ok_or(out)?;
        if x_end > self.width || y_end > self.height {
            return Err(out);
        }
        let mut data = Vec::with_capacity(3 * width as usize * height as usize);
        for row in y..y_end {
            let start = 3 * (row as usize * self.width as usize + x as usize);
            data.extend_from_slice(&self.data[start..start + 3 * width as usize]);
        }
        Self::new(width, height, data)
    }
}

/// Obraz w skali szarości (8 bitów), układ wierszowy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrayImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl GrayImage {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, AnalysisError> {
        expected_len(width, height, 1, data.len())?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Konstruktor dla algorytmów, które same gwarantują poprawny rozmiar bufora.
    pub(crate) fn from_valid(width: u32, height: u32, data: Vec<u8>) -> Self {
        debug_assert_eq!(data.len(), width as usize * height as usize);
        Self {
            width,
            height,
            data,
        }
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn get(&self, x: u32, y: u32) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.data[y as usize * self.width as usize + x as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_dimensions_and_wrong_buffer_size() {
        assert!(RgbImage::new(0, 2, vec![]).is_err());
        assert!(matches!(
            RgbImage::new(2, 2, vec![0; 11]),
            Err(AnalysisError::BufferSizeMismatch {
                expected: 12,
                actual: 11,
                ..
            })
        ));
        assert!(GrayImage::new(2, 2, vec![0; 4]).is_ok());
    }

    #[test]
    fn crop_extracts_expected_pixels() {
        // 3×2: piksele numerowane 0..6 w kanale R.
        let data: Vec<u8> = (0..6u8).flat_map(|v| [v, 0, 0]).collect();
        let img = RgbImage::new(3, 2, data).unwrap();
        let c = img.crop(1, 0, 2, 2).unwrap();
        assert_eq!(c.pixel(0, 0), Some([1, 0, 0]));
        assert_eq!(c.pixel(1, 0), Some([2, 0, 0]));
        assert_eq!(c.pixel(0, 1), Some([4, 0, 0]));
        assert_eq!(c.pixel(1, 1), Some([5, 0, 0]));
        assert_eq!(c.pixel(2, 0), None);
    }

    #[test]
    fn crop_outside_image_is_error() {
        let img = RgbImage::new(2, 2, vec![0; 12]).unwrap();
        assert!(img.crop(1, 1, 2, 1).is_err());
        assert!(img.crop(0, 0, 0, 1).is_err());
        assert!(img.crop(u32::MAX, 0, 2, 1).is_err());
    }
}
