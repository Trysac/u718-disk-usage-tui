use disk_usage_tui::{escape_name, format_size};

#[test]
fn format_size_binary_and_si() {
    assert_eq!(format_size(1536, false), "1.5 KiB");
    assert_eq!(format_size(1500, true), "1.5 kB");
    assert_eq!(format_size(0, false), "0 B");
    assert_eq!(format_size(1024, false), "1 KiB");
    assert_eq!(format_size(1000, true), "1 kB");
    assert_eq!(format_size(1_048_576, false), "1 MiB");
    assert_eq!(format_size(1_000_000, true), "1 MB");
}

#[test]
fn escape_control_characters() {
    assert_eq!(escape_name("normal name"), "normal name");
    assert_eq!(escape_name("\x1b[2J"), "\\x1b[2J");
    assert_eq!(escape_name("a\nb"), "a\\x0ab");
}

#[test]
fn format_size_larger_units_and_more_escapes() {
    assert_eq!(format_size(1 << 30, false), "1 GiB");
    assert_eq!(format_size(1_000_000_000, true), "1 GB");
    assert_eq!(format_size(1_536 * 1024, false), "1.5 MiB");
    assert_eq!(format_size(u64::MAX, false), "16 EiB");
    assert_eq!(format_size(u64::MAX, true), "18.4 EB");
    assert_eq!(escape_name("a\tb"), "a\\x09b");
    assert_eq!(escape_name("caf\u{e9}"), "caf\u{e9}");
}
