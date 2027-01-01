//! Writes a bot that plays by itself, as an SVG that works in any `<img>`.
//!
//! ```sh
//! cargo run --release --example film -- ada love
//! cargo run --release --example film -- ada love ada.svg
//! ```

use std::{env, error::Error, fs, process::ExitCode, time::Instant};

use botijo::{Options, State, record};

fn state_called(name: &str) -> Result<State, String> {
    name.parse().map_err(|error| {
        let names: Vec<String> = State::ALL.iter().map(ToString::to_string).collect();

        format!("{error}. These are: {}", names.join(", "))
    })
}

/// Writes the film and tells how it went.
fn film(mut words: impl Iterator<Item = String>) -> Result<String, Box<dyn Error>> {
    let name = words.next().unwrap_or_else(|| "ada".into());
    let state = state_called(&words.next().unwrap_or_else(|| "happy".into()))?;
    let path = words.next().unwrap_or_else(|| format!("{state}.svg"));
    let start = Instant::now();
    let svg = record(&Options::new(name.as_str()).state(state));
    let took = start.elapsed();

    fs::write(&path, &svg)?;

    Ok(format!("{path}: {name} is {state}, {} KB in {took:.1?}", svg.len().div_ceil(1000)))
}

fn main() -> ExitCode {
    match film(env::args().skip(1)) {
        Ok(text) => {
            println!("{text}");

            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");

            ExitCode::FAILURE
        }
    }
}
