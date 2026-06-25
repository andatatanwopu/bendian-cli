mod converter;

use std::env;
use std::process::ExitCode;

use converter::{convert, Direction};

const USAGE: &str = "usage: bendian <0xHEX> --to <le|be>";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.len() != 3 {
        return Err("expected a hex value and a --to target".to_string());
    }
    if args[1] != "--to" {
        return Err("missing --to flag".to_string());
    }
    let direction = Direction::parse(&args[2]).map_err(|error| error.to_string())?;
    convert(&args[0], direction).map_err(|error| error.to_string())
}
