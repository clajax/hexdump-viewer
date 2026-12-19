use hexdump_core::format_dump;

#[test]
fn width_one_prints_one_byte_per_line() {
    let dump = format_dump(&[0x41, 0x42], 1).expect("dump should format");
    assert_eq!(dump, "00000000  41  |A|\n00000001  42  |B|\n");
}

#[test]
fn space_is_visible_in_gutter() {
    let dump = format_dump(b" ", 1).expect("dump should format");
    assert!(dump.ends_with("| |\n"));
}
