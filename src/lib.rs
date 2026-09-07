//! Hex dump formatting and argument parsing for the `hexd` command.

use std::fmt;

/// The accepted range for bytes shown on one output line.
pub const MIN_WIDTH: usize = 1;
pub const MAX_WIDTH: usize = 64;

/// Errors returned while parsing options or formatting a dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HexError {
    /// The requested line width is outside the supported range.
    WidthOutOfRange { width: usize },
    /// A flag that needs a value was not followed by one.
    MissingValue { flag: &'static str },
    /// A flag was supplied but is not recognised.
    UnknownFlag { flag: String },
    /// A numeric flag value could not be parsed.
    InvalidNumber { flag: &'static str, value: String },
    /// No input path was supplied.
    MissingPath,
    /// The computed offset cannot be represented in 64 bits.
    OffsetOverflow,
    /// Reading the input file failed.
    Io { path: String, message: String },
}

impl fmt::Display for HexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WidthOutOfRange { width } => write!(
                formatter,
                "width {width} is outside the supported range {MIN_WIDTH}..={MAX_WIDTH}"
            ),
            Self::MissingValue { flag } => write!(formatter, "{flag} requires a value"),
            Self::UnknownFlag { flag } => write!(formatter, "unknown option: {flag}"),
            Self::InvalidNumber { flag, value } => {
                write!(formatter, "{flag} expects a positive integer, got {value}")
            }
            Self::MissingPath => formatter.write_str("missing input path"),
            Self::OffsetOverflow => formatter.write_str("dump offset overflow"),
            Self::Io { path, message } => write!(formatter, "cannot read {path}: {message}"),
        }
    }
}

impl std::error::Error for HexError {}

/// Validated formatting options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub width: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self { width: 16 }
    }
}

impl Options {
    /// Build options after checking that the width is supported.
    pub fn new(width: usize) -> Result<Self, HexError> {
        if (MIN_WIDTH..=MAX_WIDTH).contains(&width) {
            Ok(Self { width })
        } else {
            Err(HexError::WidthOutOfRange { width })
        }
    }
}

/// Parsed command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub path: String,
    pub width: usize,
    pub help: bool,
}

impl Cli {
    pub fn options(&self) -> Options {
        Options { width: self.width }
    }
}

/// Parse arguments without a shell, stopping at the first bad option.
pub fn parse_args<I, S>(args: I) -> Result<Cli, HexError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut path = None;
    let mut width = Options::default().width;
    let mut help = false;
    let mut arguments = args.into_iter().map(Into::into);

    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => help = true,
            "-w" | "--width" => {
                let value = arguments
                    .next()
                    .ok_or(HexError::MissingValue { flag: "--width" })?;
                width = parse_width(&value)?;
            }
            value if value.starts_with("--width=") => {
                let raw = value.trim_start_matches("--width=");
                width = parse_width(raw)?;
            }
            value if value.starts_with('-') => {
                return Err(HexError::UnknownFlag {
                    flag: value.to_string(),
                });
            }
            value => {
                if path.is_some() {
                    return Err(HexError::UnknownFlag {
                        flag: value.to_string(),
                    });
                }
                path = Some(value.to_string());
            }
        }
    }

    if help {
        return Ok(Cli {
            path: path.unwrap_or_default(),
            width,
            help: true,
        });
    }

    Ok(Cli {
        path: path.ok_or(HexError::MissingPath)?,
        width,
        help,
    })
}

fn parse_width(value: &str) -> Result<usize, HexError> {
    let width = value
        .parse::<usize>()
        .map_err(|_| HexError::InvalidNumber {
            flag: "--width",
            value: value.to_string(),
        })?;
    Options::new(width).map(|options| options.width)
}

/// Render a complete dump. Each line contains an eight-digit offset, the
/// selected number of hexadecimal octets, and an ASCII gutter.
pub fn format_dump(bytes: &[u8], width: usize) -> Result<String, HexError> {
    let options = Options::new(width)?;
    let mut output = String::new();

    for (line_number, chunk) in bytes.chunks(options.width).enumerate() {
        let offset = line_number
            .checked_mul(options.width)
            .ok_or(HexError::OffsetOverflow)?;
        let offset = u64::try_from(offset).map_err(|_| HexError::OffsetOverflow)?;
        output.push_str(&format!("{offset:08x}  "));

        for column in 0..options.width {
            match chunk.get(column) {
                Some(byte) => output.push_str(&format!("{byte:02x} ")),
                None => output.push_str("   "),
            }
        }

        output.push_str(" |");
        for byte in chunk {
            output.push(printable(*byte));
        }
        output.push_str("|\n");
    }

    Ok(output)
}

fn printable(byte: u8) -> char {
    if byte.is_ascii_graphic() || byte == b' ' {
        char::from(byte)
    } else {
        '.'
    }
}
