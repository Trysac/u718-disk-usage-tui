use std::process::Command;
use tempfile::TempDir;

#[test]
fn export_json_works_without_terminal() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::write(root.join("file.txt"), b"hello").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(root)
        .arg("--export")
        .arg("json")
        .output()
        .expect("failed to run binary");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(json["path"], root.to_str().unwrap());
    assert_eq!(json["size"], 5);
}

#[test]
fn without_export_and_not_tty_exits_2() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(root)
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("not a terminal"));
}

#[test]
fn no_arguments_prints_usage_hint() {
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    // The usage line documents `trysac-disk-usage-tui <path> --export json` verbatim.
    assert!(stderr.contains("trysac-disk-usage-tui <path> --export json"));
}

#[test]
fn si_flag_selects_si_units() {
    // The `--si` flag switches formatting to powers of 1000: 1500 is shown as 1.5 kB.
    assert_eq!(disk_usage_tui::format_size(1500, true), "1.5 kB");
    assert_eq!(disk_usage_tui::format_size(1536, false), "1.5 KiB");

    let tmp = TempDir::new().unwrap();
    std::fs::write(tmp.path().join("blob.bin"), vec![0u8; 1500]).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(tmp.path())
        .arg("--export")
        .arg("json")
        .arg("--si")
        .output()
        .expect("failed to run binary");
    assert!(output.status.success());
}

#[test]
fn export_requires_json_format() {
    let tmp = TempDir::new().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(tmp.path())
        .arg("--export")
        .arg("xml")
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("json"));
}

#[test]
fn export_without_format_exits_1() {
    let tmp = TempDir::new().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(tmp.path())
        .arg("--export")
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("json"));
}

#[test]
fn export_nonexistent_path_exits_1() {
    let tmp = TempDir::new().unwrap();
    let missing = tmp.path().join("missing");
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(&missing)
        .arg("--export")
        .arg("json")
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Scan error"));
}

#[test]
fn unknown_argument_exits_1() {
    let tmp = TempDir::new().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_trysac-disk-usage-tui"))
        .arg(tmp.path())
        .arg("--bogus")
        .output()
        .expect("failed to run binary");
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Unknown argument"));
}
