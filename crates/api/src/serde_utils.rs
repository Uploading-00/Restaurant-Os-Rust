//! Serde helpers shared by request DTOs.

use serde::{Deserialize, Deserializer};

/// Deserialize `Option<T>` while preserving the distinction between "field
/// absent" (`None`) and "field present with JSON null" (`Some(None)`).
///
/// `serde`'s built-in `Option` impl maps JSON `null` straight to the outer
/// `None`, which makes `Option<Option<T>>` unable to detect an explicit
/// clearing request. Use it as
/// `#[serde(default, deserialize_with = "deserialize_some")]` on the
/// clearable fields of PATCH bodies.
pub(crate) fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}
