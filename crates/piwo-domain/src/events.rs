//! Zdarzenia domenowe.

use uuid::Uuid;

/// **Map Changed**: fakt zmiany treści **Level Map** z jej identyfikatorem i nową wersją.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapChanged {
    pub map_id: Uuid,
    pub version: u64,
}
