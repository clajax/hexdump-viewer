use hexdump_core::{format_dump, parse_args, HexError, Options};

#[test]
fn default_width_is_sixteen() {
    let cli = parse_args(["sample.bin"]).expect("arguments should parse");
    assert_eq!(cli.path, "sample.bin");
    assert_eq!(cli.width, 16);
    assert!(!cli.help);
}

#[test]
fn width_flag_can_follow_path() {
    let cli = parse_args(["sample.bin", "--width", "8"]).expect("arguments should parse");
    assert_eq!(cli.width, 8);
}

#[test]
fn width_can_use_equals_form() {
    let cli = parse_args(["--width=4", "sample.bin"]).expect("arguments should parse");
    assert_eq!(cli.width, 4);
    assert_eq!(cli.path, "sample.bin");
}

#[test]
fn help_does_not_require_path() {
    let cli = parse_args(["--help"]).expect("help should parse");
    assert!(cli.help);
    assert!(cli.path.is_empty());
}

#[test]
fn missing_path_is_reported() {
    let error = parse_args(["--width", "8"]).expect_err("path is required");
    assert_eq!(error, HexError::MissingPath);
}

#[test]
fn zero_width_is_rejected() {
    let error = Options::new(0).expect_err("zero is invalid");
    assert_eq!(error, HexError::WidthOutOfRange { width: 0 });
}

#[test]
fn dump_has_offsets_and_ascii_gutter() {
    let dump = format_dump(b"ABC", 16).expect("dump should format");
    assert!(dump.starts_with("00000000  41 42 43"));
    assert!(dump.contains("|ABC|"));
    assert_eq!(dump.lines().count(), 1);
}

#[test]
fn non_printable_bytes_become_dots() {
    let dump = format_dump(&[0x00, 0x1f, 0x7f, 0x80], 4).expect("dump should format");
    assert!(dump.contains("|....|"));
}

#[test]
fn lines_advance_by_width() {
    let dump = format_dump(&[0x41, 0x42, 0x43, 0x44, 0x45], 2).expect("dump should format");
    let lines: Vec<&str> = dump.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].starts_with("00000000"));
    assert!(lines[1].starts_with("00000002"));
    assert!(lines[2].starts_with("00000004"));
}
