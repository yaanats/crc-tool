//! Command line front end for `crc-tool`.

use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use checksum_core::{hash_reader, known_names, Algorithm};

const USAGE: &str = "usage: crc-tool <file>... [--algo crc32|adler32] [--list]\n\noptions:\n  --algo <name>  checksum algorithm to apply (default: crc32)\n  --list         print the supported algorithm names and exit\n  -h, --help     print this message and exit\n";

/// Parsed command line.
struct Options {
    files: Vec<PathBuf>,
    algorithm: Algorithm,
    list: bool,
}

fn parse<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut files = Vec::new();
    let mut algorithm = Algorithm::Crc32;
    let mut list = false;
    let mut awaiting_algo = false;
    for arg in args {
        let text = arg.to_string_lossy().into_owned();
        if awaiting_algo {
            algorithm = text.parse()?;
            awaiting_algo = false;
            continue;
        }
        match text.as_str() {
            "--algo" => awaiting_algo = true,
            "--list" => list = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown flag: {other}"));
            }
            _ => files.push(PathBuf::from(arg)),
        }
    }
    if awaiting_algo {
        return Err("missing value for --algo".to_string());
    }
    if !list && files.is_empty() {
        return Err("no input files".to_string());
    }
    Ok(Options { files, algorithm, list })
}

fn hash_file(path: &Path, algorithm: Algorithm) -> io::Result<String> {
    let mut reader = BufReader::new(File::open(path)?);
    let digest = hash_reader(&mut reader, algorithm)?;
    Ok(format!("{}  {}  {} bytes", digest.hex(), path.display(), digest.bytes))
}

fn main() -> ExitCode {
    let options = match parse(env::args_os().skip(1)) {
        Ok(options) => options,
        Err(message) if message.starts_with("usage:") => {
            print!("{message}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(2);
        }
    };

    if options.list {
        for name in known_names() {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }

    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut status = ExitCode::SUCCESS;
    for path in &options.files {
        match hash_file(path, options.algorithm) {
            Ok(line) => {
                let _ = writeln!(out, "{line}");
            }
            Err(error) => {
                eprintln!("error: {}: {error}", path.display());
                status = ExitCode::from(1);
            }
        }
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(|item| OsString::from(*item)).collect()
    }

    #[test]
    fn default_algorithm_is_crc32() {
        let parsed = parse(args(&["a.bin"])).expect("parse");
        assert_eq!(parsed.algorithm, Algorithm::Crc32);
        assert_eq!(parsed.files.len(), 1);
    }

    #[test]
    fn algo_flag_switches_algorithm() {
        let parsed = parse(args(&["a.bin", "--algo", "adler32"])).expect("parse");
        assert_eq!(parsed.algorithm, Algorithm::Adler32);
    }
}
