//! **Binary Mask**: macierz 0/1 z informacją o przesunięciu i skali.

use crate::error::AnalysisError;
use crate::image::expected_len;

/// Odniesienie maski do współrzędnych źródła: piksel `(x, y)` maski odpowiada
/// `(offset_x + x * scale, offset_y + y * scale)` w źródle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskTransform {
    pub offset_x: i32,
    pub offset_y: i32,
    pub scale: u32,
}

impl Default for MaskTransform {
    fn default() -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            scale: 1,
        }
    }
}

/// Maska 0/1 w układzie wierszowym, indeks `y * width + x`; 1 to analizowany obiekt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryMask {
    width: u32,
    height: u32,
    data: Vec<u8>,
    transform: MaskTransform,
}

impl BinaryMask {
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, AnalysisError> {
        expected_len(width, height, 1, data.len())?;
        if let Some(&bad) = data.iter().find(|&&v| v > 1) {
            return Err(AnalysisError::NotBinary(bad));
        }
        Ok(Self {
            width,
            height,
            data,
            transform: MaskTransform::default(),
        })
    }

    /// Konstruktor dla algorytmów, które same gwarantują poprawny rozmiar i wartości 0/1.
    pub(crate) fn from_valid(width: u32, height: u32, data: Vec<u8>) -> Self {
        debug_assert_eq!(data.len(), width as usize * height as usize);
        debug_assert!(data.iter().all(|&v| v <= 1));
        Self {
            width,
            height,
            data,
            transform: MaskTransform::default(),
        }
    }

    pub fn with_transform(mut self, transform: MaskTransform) -> Self {
        self.transform = transform;
        self
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub const fn transform(&self) -> MaskTransform {
        self.transform
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Wartość piksela; poza maską zawsze `false` (zero padding).
    pub fn get(&self, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x >= i64::from(self.width) || y >= i64::from(self.height) {
            return false;
        }
        self.data[y as usize * self.width as usize + x as usize] == 1
    }

    /// Liczba pikseli o wartości 1.
    pub fn count_ones(&self) -> usize {
        self.data.iter().filter(|&&v| v == 1).count()
    }

    pub fn is_empty(&self) -> bool {
        self.count_ones() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_binary_values_and_wrong_size() {
        assert_eq!(
            BinaryMask::new(2, 1, vec![0, 2]),
            Err(AnalysisError::NotBinary(2))
        );
        assert!(BinaryMask::new(2, 2, vec![0, 1]).is_err());
    }

    #[test]
    fn get_uses_zero_padding_outside_mask() {
        let m = BinaryMask::new(2, 1, vec![1, 1]).unwrap();
        assert!(m.get(1, 0));
        assert!(!m.get(2, 0));
        assert!(!m.get(-1, 0));
        assert!(!m.get(0, 1));
    }

    #[test]
    fn counts_ones() {
        let m = BinaryMask::new(3, 1, vec![1, 0, 1]).unwrap();
        assert_eq!(m.count_ones(), 2);
        assert!(!m.is_empty());
    }
}
