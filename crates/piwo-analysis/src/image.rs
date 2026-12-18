//! Raw image buffers: RGB8 (`RgbImage`) and 8-bit grayscale (`GrayImage`).

use crate::error::AnalysisError;

/// Validates dimensions and buffer length; returns the expected element count.
pub(crate) fn expected_len(
    width: u32,
    height: u32,
    channels: usize,
    actual: usize,
) -> Result<usize, AnalysisError> {
    if width == 0 || height == 0 {
        return Err(AnalysisError::InvalidDimensions { width, height });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(channels))
        .ok_or(AnalysisError::InvalidDimensions { width, height })?;
    if expected != actual {
        return Err(AnalysisError::BufferLengthMismatch { expected, actual });
    }
    Ok(expected)
}

/// RGB8 image in row-major order: pixel `(x, y)` starts at `3 * (y * width + x)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl RgbImage {
    /// Creates an `RgbImage` from a row-major `R, G, B` buffer.
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, AnalysisError> {
        expected_len(width, height, 3, data.len())?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Image width in pixels (`> 0`).
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Image height in pixels (`> 0`).
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Raw `R, G, B` bytes in row-major order.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Pixel `(x, y)`; `None` outside the image.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 3]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = 3 * (y as usize * self.width as usize + x as usize);
        Some([self.data[i], self.data[i + 1], self.data[i + 2]])
    }

    /// Crop of size `width x height` starting at `(x, y)`.
    pub fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Result<Self, AnalysisError> {
        let out = AnalysisError::CropOutOfBounds {
            width: self.width,
            height: self.height,
        };
        if width == 0 || height == 0 {
            return Err(AnalysisError::InvalidDimensions { width, height });
        }
        let x_end = x.checked_add(width).ok_or_else(|| out.clone())?;
        let y_end = y.checked_add(height).ok_or_else(|| out.clone())?;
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

/// 8-bit grayscale image in row-major order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrayImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl GrayImage {
    /// Creates a `GrayImage` from a row-major intensity buffer.
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, AnalysisError> {
        expected_len(width, height, 1, data.len())?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Constructor for algorithms that guarantee a valid buffer length themselves.
    pub(crate) fn from_valid(width: u32, height: u32, data: Vec<u8>) -> Self {
        debug_assert_eq!(data.len(), width as usize * height as usize);
        Self {
            width,
            height,
            data,
        }
    }

    /// Image width in pixels (`> 0`).
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Image height in pixels (`> 0`).
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Raw intensities in row-major order.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Intensity at `(x, y)`; `None` outside the image.
    #[must_use]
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
        assert_eq!(
            RgbImage::new(2, 2, vec![0; 11]),
            Err(AnalysisError::BufferLengthMismatch {
                expected: 12,
                actual: 11,
            })
        );
        assert!(GrayImage::new(2, 2, vec![0; 4]).is_ok());
    }

    #[test]
    fn crop_extracts_expected_pixels() {
        // 3x2 image: pixels numbered 0..6 in the red channel.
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
        assert_eq!(
            img.crop(1, 1, 2, 1),
            Err(AnalysisError::CropOutOfBounds {
                width: 2,
                height: 2
            })
        );
        assert!(img.crop(0, 0, 0, 1).is_err());
        assert!(img.crop(u32::MAX, 0, 2, 1).is_err());
    }
}
