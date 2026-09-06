# crc-tool

`crc-tool` computes CRC-32 (IEEE 802.3) and Adler-32 digests for files.
It exists for reproducible artefact checks on build and archival machines
where installing third-party checksum tools is not an option.

## Quick start

```
cargo build --release
./target/release/crc-tool samples/notes.bin --algo crc32
```

```
cbf43926  samples/notes.bin  9 bytes
```

The digest is lowercase hex, then two spaces, the path exactly as given, the
byte count, and the literal word `bytes`.

## How it works

CRC-32 uses the reflected IEEE polynomial `0xEDB88320` with a 256-entry
lookup table built once per process; the register starts at `0xFFFFFFFF` and
the result is XORed with the same constant. Adler-32 keeps two running sums,
`low` and `high`, reduced modulo 65521 after every byte. Both accumulators
are streaming, so input is read in 64 KiB chunks through `BufReader` and is
never fully resident in memory.

## Options

| Flag | Argument | Default | Meaning |
| --- | --- | --- | --- |
| `--algo` | `crc32` or `adler32` | `crc32` | Digest to compute |
| `--list` | none | off | Print accepted algorithm names |
| `-h`, `--help` | none | off | Print usage text |
| positional | one or more paths | none | Files to hash |

Exit codes are `0` for success, `1` when an input file cannot be read, and
`2` for a malformed command line, including unknown algorithm names.

## Output and examples

```
$ crc-tool --list
adler32
crc32

$ crc-tool samples/notes.bin samples/archive.bin
cbf43926  samples/notes.bin  9 bytes
11e60398  samples/archive.bin  9 bytes
```

## Project layout

- `src/crc.rs` — accumulators and known-answer tests.
- `src/algo.rs` — name registry, parsing, and hex formatting.
- `src/lib.rs` — `hash_reader` and the `Digest` record.
- `src/main.rs` — argument parsing and exit handling.
- `tests/cli.rs` — end-to-end runs of the built binary.

## Development and tests

```
cargo test
cargo check --all-targets
```

## Limitations and license

Adler-32 is weaker than CRC-32 on short inputs and neither algorithm is a
cryptographic hash, so neither should verify untrusted content. Released
under the MIT license; see `LICENSE`.

Source: https://github.com/yaanats/crc-tool
