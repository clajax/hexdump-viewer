use hexdump_core::{format_dump, parse_args, HexError};

#[test]
fn empty_input_produces_empty_dump() {
    let dump = format_dump(&[], 16).expect("empty input is valid");
    assert!(dump.is_empty());
}

#[test]
fn invalid_number_is_reported() {
    let error = parse_args(["sample.bin", "--width", "wide"]).expect_err("width must be numeric");
    assert_eq!(
        error,
        HexError::InvalidNumber {
            flag: "--width",
            value: String::from("wide"),
        }
    );
}

#[test]
fn missing_width_value_is_reported() {
    let error = parse_args(["sample.bin", "--width"]).expect_err("width needs a value");
    assert_eq!(error, HexError::MissingValue { flag: "--width" });
}
