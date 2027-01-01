//! Living botijo avatars for the terminal, and SVG and PNG files of them.

mod args;
mod export;
mod gallery;
mod help;
mod list;
mod run;
mod screen;
mod session;
mod show;
mod words;

use std::{
    env,
    io::{self, IsTerminal, Write},
    process::ExitCode,
};

use args::Command;

/// What it returns when nobody can understand what was asked for, as most
/// programs do.
const MISUSED: u8 = 2;

fn act(command: Command) -> io::Result<u8> {
    match command {
        Command::Show(show) => return show::show(&show),
        Command::Svg(export) => export::svg(&export)?,
        Command::Png(export) => export::png(&export)?,
        Command::List(kind) => list::list(kind)?,
        Command::Help(topic) => print(&highlighted(&topic.text()))?,
        Command::Version => print(&format!("botijo {}\n", env!("CARGO_PKG_VERSION")))?,
        Command::Gallery(gallery) => return gallery::gallery(gallery),
        Command::Run(run) => return run::run(&run),
    }

    Ok(0)
}

/// Writes to the standard output, which may be a file or a pipe.
fn print(text: &str) -> io::Result<()> {
    let mut output = io::stdout().lock();

    output.write_all(text.as_bytes())?;
    output.flush()
}

/// The titles of a text stand out where there are colours.
fn highlighted(text: &str) -> String {
    let is_plain = !io::stdout().is_terminal() || env::var_os("NO_COLOR").is_some();

    if is_plain {
        return text.to_owned();
    }

    text.lines()
        .map(|line| match line.strip_suffix(':').filter(|title| !title.starts_with(' ')) {
            Some(title) => format!("\x1b[1m{title}\x1b[m\n"),
            None => format!("{line}\n"),
        })
        .collect()
}

fn complain(problem: &str) {
    // If there is nowhere to write it, there is nobody to read it.
    let _ = writeln!(io::stderr(), "botijo: {problem}");
}

fn main() -> ExitCode {
    let command = match args::parse(env::args_os().skip(1)) {
        Ok(command) => command,
        Err(problem) => {
            complain(&problem);
            return MISUSED.into();
        }
    };

    match act(command) {
        Ok(code) => code.into(),
        // Whoever was reading has had enough, as `head` does.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            complain(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
