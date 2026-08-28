//! CRC-32 (IEEE 802.3) and Adler-32 checksums.
//!
//! Both digests expose a streaming state so a file can be folded in fixed
//! size chunks instead of being held in memory.

/// Reflected polynomial for the IEEE 802.3 CRC-32 variant.
const CRC32_POLY: u32 = 0xEDB8_8320;

/// Modulus applied before the Adler-32 sums would overflow `u32`.
const ADLER_MOD: u32 = 65521;

/// Builds the 256-entry byte-wise lookup table for CRC-32.
pub fn table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (index, slot) in table.iter_mut().enumerate() {
        let mut crc = index as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ CRC32_POLY
            } else {
                crc >> 1
            };
        }
        *slot = crc;
    }
    table
}

/// Incremental CRC-32 state.
#[derive(Debug, Clone)]
pub struct Crc32 {
    table: [u32; 256],
    state: u32,
}

impl Crc32 {
    /// Creates a state with the register preloaded with all ones.
    pub fn new() -> Self {
        Self { table: table(), state: 0xFFFF_FFFF }
    }

    /// Folds one chunk into the running digest.
    pub fn update(&mut self, bytes: &[u8]) {
        let mut crc = self.state;
        for &byte in bytes {
            let slot = ((crc ^ u32::from(byte)) & 0xFF) as usize;
            crc = (crc >> 8) ^ self.table[slot];
        }
        self.state = crc;
    }

    /// Returns the finalised digest, XORed with all ones.
    pub fn finish(&self) -> u32 {
        self.state ^ 0xFFFF_FFFF
    }
}

/// Incremental Adler-32 state.
#[derive(Debug, Clone)]
pub struct Adler32 {
    low: u32,
    high: u32,
}

impl Adler32 {
    /// Creates a state with `low` seeded to one, as the specification asks.
    pub fn new() -> Self {
        Self { low: 1, high: 0 }
    }

    /// Folds one chunk into the running digest, reducing after each byte.
    pub fn update(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.low = (self.low + u32::from(byte)) % ADLER_MOD;
            self.high = (self.high + self.low) % ADLER_MOD;
        }
    }

    /// Packs the two sums into the conventional 32-bit result.
    pub fn finish(&self) -> u32 {
        (self.high << 16) | self.low
    }
}

/// One-shot CRC-32 over a byte slice.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut state = Crc32::new();
    state.update(bytes);
    state.finish()
}

/// One-shot Adler-32 over a byte slice.
pub fn adler32(bytes: &[u8]) -> u32 {
    let mut state = Adler32::new();
    state.update(bytes);
    state.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_answer() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn adler32_known_answer() {
        assert_eq!(adler32(b"123456789"), 0x091E_01DE);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }
}
