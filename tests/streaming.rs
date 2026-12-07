//! Chunk-boundary behaviour for `hash_reader`.

use std::io::Cursor;

use checksum_core::crc::{adler32, crc32};
use checksum_core::{hash_reader, Algorithm, CHUNK};

fn payload(len: usize) -> Vec<u8> {
    (0..len).map(|index| (index % 251) as u8).collect()
}

#[test]
fn chunked_reading_matches_one_shot_crc32() {
    let data = payload(CHUNK * 2 + 37);
    let mut cursor = Cursor::new(data.clone());
    let digest = hash_reader(&mut cursor, Algorithm::Crc32).expect("hash");
    assert_eq!(digest.value, crc32(&data));
    assert_eq!(digest.bytes, data.len() as u64);
    assert_eq!(digest.hex().len(), 8);
}

#[test]
fn chunked_reading_matches_one_shot_adler32() {
    let data = payload(CHUNK + 1);
    let mut cursor = Cursor::new(data.clone());
    let digest = hash_reader(&mut cursor, Algorithm::Adler32).expect("hash");
    assert_eq!(digest.value, adler32(&data));
}
