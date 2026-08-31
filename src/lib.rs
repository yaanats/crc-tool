//! Streaming checksum helpers behind the `crc-tool` command line tool.
//!
//! A single [`Digest`] record hides which accumulator produced the value, so
//! the binary only has to pick an [`Algorithm`] and print the result.

pub mod algo;
pub mod crc;

use std::io::{self, Read};

pub use algo::{known_names, to_hex, Algorithm};

/// Buffer size used while folding a reader; a multiple of the Adler block.
pub const CHUNK: usize = 64 * 1024;

/// Result of hashing one input source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    pub algorithm: Algorithm,
    pub value: u32,
    pub bytes: u64,
}

impl Digest {
    /// Lowercase zero-padded hex representation of the digest value.
    pub fn hex(&self) -> String {
        to_hex(self.value, self.algorithm.width())
    }
}

/// Hashes everything readable from `reader` with the selected algorithm.
pub fn hash_reader<R: Read>(reader: &mut R, algorithm: Algorithm) -> io::Result<Digest> {
    let mut buffer = vec![0u8; CHUNK];
    let mut bytes = 0u64;
    let mut crc_state = crc::Crc32::new();
    let mut adler_state = crc::Adler32::new();
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        bytes += read as u64;
        match algorithm {
            Algorithm::Crc32 => crc_state.update(&buffer[..read]),
            Algorithm::Adler32 => adler_state.update(&buffer[..read]),
        }
    }
    let value = match algorithm {
        Algorithm::Crc32 => crc_state.finish(),
        Algorithm::Adler32 => adler_state.finish(),
    };
    Ok(Digest { algorithm, value, bytes })
}
