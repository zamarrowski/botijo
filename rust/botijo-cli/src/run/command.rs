use std::{
    fs::File,
    io::{self, IsTerminal},
    os::{fd::OwnedFd, unix::process::ExitStatusExt},
    process::{Child, Command, ExitStatus, Stdio},
};

use rustix::{
    fs::{Mode, OFlags, fchmod, open},
    io::{FdFlags, fcntl_setfd},
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{Winsize, tcsetwinsize},
};
use signal_hook::{consts::SIGINT, low_level::signal_name};

use super::{program_of, report::Ending};
use crate::args::Run;

/// A terminal for the command.
fn terminal(size: Winsize) -> io::Result<(File, OwnedFd)> {
    let reader = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;

    // If the command had this end too, we would never know that it has closed.
    fcntl_setfd(&reader, FdFlags::CLOEXEC)?;
    grantpt(&reader)?;
    unlockpt(&reader)?;
    tcsetwinsize(&reader, size)?;

    let flags = OFlags::WRONLY | OFlags::NOCTTY | OFlags::CLOEXEC;
    let writer = open(ptsname(&reader, Vec::new())?, flags, Mode::empty())?;

    // Nobody types here. Pagers look for the keyboard in the terminal that they
    // print to, and would wait forever. If they cannot, they use the right one.
    fchmod(&writer, Mode::WUSR)?;

    Ok((reader.into(), writer))
}

/// The same for a command without a terminal.
fn pipe() -> io::Result<(File, OwnedFd)> {
    let (reader, writer) = io::pipe()?;

    Ok((OwnedFd::from(reader).into(), writer.into()))
}

/// Opens a place for what a command prints: a terminal like the one that somebody
/// is looking at, if there is any. Returns where to read it and where to print it.
pub(super) fn open_output(size: Option<Winsize>) -> io::Result<(File, OwnedFd)> {
    size.map_or_else(pipe, terminal)
}

/// Starts a command that prints there. What goes to a file or to another program
/// stays as it is, unless nobody has to see it yet.
pub(super) fn start(run: &Run, output: &OwnedFd) -> io::Result<Child> {
    let place = |is_terminal: bool| -> io::Result<Stdio> {
        Ok(if is_terminal || run.is_quiet { output.try_clone()?.into() } else { Stdio::inherit() })
    };

    Command::new(program_of(run))
        .args(&run.command[1..])
        .stdout(place(io::stdout().is_terminal())?)
        .stderr(place(io::stderr().is_terminal())?)
        .spawn()
}

pub(super) fn ending_of(status: ExitStatus) -> Ending {
    match (status.signal(), status.code()) {
        (Some(SIGINT), _) => Ending::Interrupted,
        (Some(signal), _) => Ending::Killed(signal_name(signal).unwrap_or("a signal")),
        (_, Some(0)) => Ending::Success,
        (_, code) => Ending::Failure(code.unwrap_or(1) as u8),
    }
}

/// The exit code that a shell would give for the same.
pub(super) fn code_of(status: ExitStatus) -> u8 {
    let code = status.signal().map_or_else(|| status.code(), |signal| Some(128 + signal));

    code.unwrap_or(1) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_tell_how_a_command_has_ended() {
        let status = |script: &str| {
            Command::new("sh").args(["-c", script]).status().expect("there is a shell")
        };

        for (script, ending, code) in [
            ("exit 0", Ending::Success, 0),
            ("exit 101", Ending::Failure(101), 101),
            ("kill -INT $$", Ending::Interrupted, 130),
            ("kill -TERM $$", Ending::Killed("SIGTERM"), 143),
        ] {
            let status = status(script);

            assert_eq!((ending_of(status), code_of(status)), (ending, code), "{script}");
        }
    }
}
