//! Name-to-implementation registry for the supported checksum algorithms.
//!
//! The index is a plain `HashMap` rebuilt per call: the table is tiny, and a
//! map keeps the command line parser free of a match ladder.

use std::collections::HashMap;
use std::str::FromStr;

/// Checksum algorithms this crate can compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Crc32,
    Adler32,
}

impl Algorithm {
    /// Canonical lowercase name used on the command line and in output.
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Crc32 => "crc32",
            Algorithm::Adler32 => "adler32",
        }
    }

    /// Digest width in bytes, used to pad hex output.
    pub fn width(self) -> usize {
        match self {
            Algorithm::Crc32 | Algorithm::Adler32 => 4,
        }
    }
}

impl FromStr for Algorithm {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        registry()
            .remove(&value.to_ascii_lowercase())
            .ok_or_else(|| format!("unknown algorithm: {value}"))
    }
}

/// Builds the name index accepted by `--algo`.
pub fn registry() -> HashMap<String, Algorithm> {
    let mut index = HashMap::new();
    index.insert(Algorithm::Crc32.name().to_string(), Algorithm::Crc32);
    index.insert(Algorithm::Adler32.name().to_string(), Algorithm::Adler32);
    index
}

/// Sorted list of accepted names, used by `--list` and error messages.
pub fn known_names() -> Vec<&'static str> {
    let mut names = vec![Algorithm::Crc32.name(), Algorithm::Adler32.name()];
    names.sort_unstable();
    names
}

/// Renders a digest as zero-padded lowercase hex.
pub fn to_hex(value: u32, width: usize) -> String {
    format!("{:0width$x}", value, width = width * 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_ignores_case() {
        assert_eq!("CRC32".parse::<Algorithm>().unwrap(), Algorithm::Crc32);
    }

    #[test]
    fn hex_is_padded_to_the_digest_width() {
        assert_eq!(to_hex(0x1E, Algorithm::Adler32.width()), "0000001e");
    }
}
