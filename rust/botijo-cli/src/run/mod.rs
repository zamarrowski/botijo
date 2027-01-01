#[cfg(unix)]
mod command;
#[cfg(unix)]
mod console;
#[cfg(unix)]
mod dock;
#[cfg(unix)]
mod kept;
#[cfg(unix)]
mod keyboard;
#[cfg(unix)]
mod live;
#[cfg(unix)]
mod report;
#[cfg(unix)]
mod signals;
#[cfg(unix)]
mod watch;

use std::{ffi::OsStr, io, process::Command};

use crate::{args::Run, complain};

/// What shells return for a command that is not there.
const MISSING: u8 = 127;
/// And for one that cannot be run.
const REFUSED: u8 = 126;

fn program_of(run: &Run) -> &OsStr {
    &run.command[0]
}

/// Runs a command with a bot next to it. Returns the exit code of the command.
pub(crate) fn run(run: &Run) -> io::Result<u8> {
    let result = start(run);
    let (code, problem) = match &result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => (MISSING, "no such command"),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            (REFUSED, "it cannot be run")
        }
        _ => return result,
    };

    complain(&format!("{}: {problem}", program_of(run).display()));
    Ok(code)
}

/// Without anybody to see the bot, the command takes our place, so that nothing
/// is different.
#[cfg(unix)]
fn start(run: &Run) -> io::Result<u8> {
    use std::os::unix::process::CommandExt;

    // What the command prints there may have to wait, even if nobody is looking.
    let console = console::Console::find().filter(|console| run.is_quiet || console.is_in_front());

    if let Some(console) = console {
        return live::live(run, &console);
    }

    Err(Command::new(program_of(run)).args(&run.command[1..]).exec())
}

#[cfg(not(unix))]
fn start(run: &Run) -> io::Result<u8> {
    let status = Command::new(program_of(run)).args(&run.command[1..]).status()?;

    // Codes are much larger here than those that we can return.
    std::process::exit(status.code().unwrap_or(1))
}
