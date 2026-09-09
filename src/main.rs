use std::env;
use std::fs;
use std::process::ExitCode;

use hexdump_core::{format_dump, parse_args, Cli, HexError};

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hexd: {error}");
            ExitCode::from(2)
        }
    }
}

fn run<I, S>(args: I) -> Result<(), HexError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let Cli { path, width, help } = parse_args(args)?;
    if help {
        print_help();
        return Ok(());
    }

    let bytes = fs::read(&path).map_err(|error| HexError::Io {
        path,
        message: error.to_string(),
    })?;
    print!("{}", format_dump(&bytes, width)?);
    Ok(())
}

fn print_help() {
    println!("hexd - print a hexadecimal dump");
    println!();
    println!("usage: hexd <file> [--width N]");
    println!();
    println!("options:");
    println!("  -w, --width N   bytes per line, 1 through 64 (default: 16)");
    println!("  -h, --help      show this help");
}
