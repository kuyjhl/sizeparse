mod units;

use std::env;
use std::process::ExitCode;
use units::{format_size, parse_size, ParseError, Unit};

const USAGE: &str = "usage: sizeparse <size> [--to <unit>]";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        return Err(USAGE.to_string());
    }

    let mut size_arg = None;
    let mut target = Unit::B;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--to" => {
                index += 1;
                let label = args.get(index).ok_or_else(|| USAGE.to_string())?;
                target = Unit::from_label(label)
                    .ok_or_else(|| format!("unknown target unit: {label}"))?;
            }
            value if value.starts_with("--") => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if size_arg.replace(value.to_string()).is_some() {
                    return Err("size provided more than once".to_string());
                }
            }
        }
        index += 1;
    }

    let size_arg = size_arg.ok_or_else(|| USAGE.to_string())?;
    let size = parse_size(&size_arg).map_err(display_error)?;
    Ok(format_size(size, target))
}

fn display_error(error: ParseError) -> String {
    format!("could not parse size: {error}")
}
