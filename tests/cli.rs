//! End-to-end checks against the built binary.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_crc-tool");

fn sample(name: &str, contents: &[u8]) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("checksum-cli-{}-{}", std::process::id(), name));
    fs::write(&path, contents).expect("write sample file");
    path
}

#[test]
fn crc32_known_answer_over_cli() {
    let path = sample("crc32.bin", b"123456789");
    let output = Command::new(BIN)
        .arg(&path)
        .arg("--algo")
        .arg("crc32")
        .output()
        .expect("run binary");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("utf8 stdout");
    assert!(text.starts_with("cbf43926"), "unexpected output: {text}");
    assert!(text.contains("9 bytes"));
    let _ = fs::remove_file(path);
}

#[test]
fn list_reports_both_algorithms() {
    let output = Command::new(BIN).arg("--list").output().expect("run binary");
    let text = String::from_utf8(output.stdout).expect("utf8 stdout");
    let mut names: Vec<&str> = text.lines().collect();
    names.sort_unstable();
    assert_eq!(names, vec!["adler32", "crc32"]);
}

#[test]
fn unknown_algorithm_exits_with_two() {
    let status = Command::new(BIN)
        .arg("--algo")
        .arg("md5")
        .arg("missing.bin")
        .status()
        .expect("run binary");
    assert_eq!(status.code(), Some(2));
}
