//! Git object ids, parsed once where they enter arz.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// A full git object id: 40 lowercase hex digits (SHA-1) or 64 (SHA-256).
///
/// ```
/// use arz_core::ObjectId;
///
/// let id = ObjectId::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
/// assert_eq!(id.short12(), "0123456789ab");
/// assert!(ObjectId::parse("0123456").is_none());
/// assert!(ObjectId::parse("0123456789ABCDEF0123456789ABCDEF01234567").is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(transparent)]
#[schemars(
    description = "A full git object id: 40 lowercase hex digits, or 64 in a SHA-256 repository"
)]
pub struct ObjectId(#[schemars(pattern(r"^([0-9a-f]{40}|[0-9a-f]{64})$"))] String);

/// Reading an id checks it as [`ObjectId::parse`] does, so a facts file cannot carry a short,
/// uppercase or malformed id.
impl<'de> Deserialize<'de> for ObjectId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!("{text:?} is not a full, lowercase git object id"))
        })
    }
}

impl ObjectId {
    /// Parses a full, lowercase object id; anything else is `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let full_length = matches!(text.len(), 40 | 64);
        let lowercase_hex = text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        (full_length && lowercase_hex).then(|| Self(text.to_owned()))
    }

    /// Parses an object id from bytes git printed.
    #[must_use]
    pub fn parse_bytes(bytes: &[u8]) -> Option<Self> {
        std::str::from_utf8(bytes).ok().and_then(Self::parse)
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first twelve hex digits, used in output paths (SPEC §3.1).
    #[must_use]
    pub fn short12(&self) -> &str {
        self.0.get(..12).unwrap_or(&self.0)
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::ObjectId;

    #[test]
    fn accepts_sha1_and_sha256_lengths_only() {
        assert!(ObjectId::parse(&"a".repeat(40)).is_some());
        assert!(ObjectId::parse(&"a".repeat(64)).is_some());
        assert!(ObjectId::parse(&"a".repeat(41)).is_none());
        assert!(ObjectId::parse(&"g".repeat(40)).is_none());
        assert!(ObjectId::parse("").is_none());
    }
}
