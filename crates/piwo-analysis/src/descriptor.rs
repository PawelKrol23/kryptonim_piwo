//! Fixed-length numerical `Descriptor` summarizing `Skeleton` and `FeaturePoint` geometry.

use serde::{Deserialize, Serialize};

/// Immutable fixed-length numerical summary of an analyzed `Skeleton` and its `FeaturePoint` set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Descriptor {
    components: Vec<f64>,
}

impl Descriptor {
    /// Creates a `Descriptor` from a fixed-order vector of normalized components.
    #[must_use]
    pub fn new(components: Vec<f64>) -> Self {
        Self { components }
    }

    /// Ordered numeric components of the descriptor.
    #[must_use]
    pub fn components(&self) -> &[f64] {
        &self.components
    }

    /// Number of components in this descriptor.
    #[must_use]
    pub fn len(&self) -> usize {
        self.components.len()
    }

    /// Returns `true` if the descriptor contains zero components.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }
}
