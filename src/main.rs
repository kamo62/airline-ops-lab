mod simulation;
mod timetable;

use std::borrow::Cow;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use simulation::simulate;
use timetable::Fixture;

const DEFAULT_FIXTURE: &str = include_str!("../fixtures/jnb.json");

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let fixture_path = args.next();
    if args.next().is_some() {
        return Err("Usage: cargo run --quiet -- [fixture.json]".into());
    }

    let source = match fixture_path {
        Some(path) => Cow::Owned(fs::read_to_string(path)?),
        None => Cow::Borrowed(DEFAULT_FIXTURE),
    };
    let fixture: Fixture = serde_json::from_str(&source)?;
    let output = simulate(&fixture)?;

    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &output)?;
    writeln!(stdout)?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("airline-ops-lab: {error}");
            ExitCode::FAILURE
        }
    }
}
