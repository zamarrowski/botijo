//! Writes bots as SVG files, where the command runs.
//!
//! ```sh
//! cargo run --example svg -- ada                  # ada.svg
//! cargo run --example svg -- ada plush sleeping   # with a finish and a state
//! cargo run --example svg                         # sheet.svg, with all of them
//! ```

use std::{
    env,
    error::Error,
    fmt::{self, Write},
    fs,
};

use botijo::{Finish, Options, State, render};

/// How large each bot of a sheet is, and how much room it takes.
const SIZE: f64 = 88.0;
const CELL: f64 = 104.0;

/// A bot with whatever finish and state the words after its name say.
fn bot_called(name: &str, words: &[String]) -> Result<Options, String> {
    words.iter().try_fold(Options::new(name).size(256.0), |options, word| {
        if let Ok(finish) = word.parse::<Finish>() {
            Ok(options.finish(finish))
        } else if let Ok(state) = word.parse::<State>() {
            Ok(options.state(state))
        } else {
            Err(format!("there is no finish or state called \"{word}\""))
        }
    })
}

/// Every state in a row of its own, and every finish in a column.
fn sheet() -> Result<String, fmt::Error> {
    let [width, height] =
        [Finish::ALL.len(), State::ALL.len()].map(|cells| (cells + 1) as f64 * CELL);
    let mut sheet = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" \
         font-family=\"system-ui, sans-serif\" font-size=\"13\" text-anchor=\"middle\" \
         fill=\"#667\"><rect width=\"100%\" height=\"100%\" fill=\"#f4f3f8\"/>"
    );

    for (column, finish) in Finish::ALL.iter().enumerate() {
        let left = (column + 1) as f64 * CELL;

        write!(sheet, "<text x=\"{}\" y=\"{}\">{finish}</text>", left + SIZE / 2.0, CELL * 0.7)?;

        for (row, state) in State::ALL.iter().enumerate() {
            let top = (row + 1) as f64 * CELL;
            let bot = render(&Options::new("ada").size(SIZE).finish(*finish).state(*state));

            write!(sheet, "<g transform=\"translate({left} {top})\">{bot}</g>")?;
        }
    }

    for (row, state) in State::ALL.iter().enumerate() {
        let middle = (row + 1) as f64 * CELL + SIZE / 2.0;

        write!(sheet, "<text x=\"{}\" y=\"{middle}\">{state}</text>", CELL / 2.0)?;
    }

    Ok(sheet + "</svg>")
}

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = env::args().skip(1).collect();
    let (file, svg) = match words.split_first() {
        Some((name, words)) => {
            (format!("{}.svg", name.replace(['/', '\\'], "-")), render(&bot_called(name, words)?))
        }
        None => ("sheet.svg".to_owned(), sheet()?),
    };

    fs::write(&file, &svg)?;
    println!("{file}, {:.1} kB", svg.len() as f64 / 1000.0);

    Ok(())
}
