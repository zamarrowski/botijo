//! What the program does where there is no terminal, as in a script.

use std::{
    io::Read,
    process::{Command, Output, Stdio},
};

fn botijo(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_botijo"));

    command.args(args).stdin(Stdio::null());
    command
}

fn run(args: &[&str]) -> Output {
    botijo(args).output().expect("the program starts")
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn should_print_a_picture_without_colors() {
    let output = run(&["ada", "--size", "12"]);
    let text = said(&output.stdout);

    assert!(output.status.success());
    assert!(text.lines().count() == 6 && text.contains('█'));
    assert!(!text.contains('\x1b'), "a file has no colours");
}

#[test]
fn should_print_colors_if_asked_and_end_them_on_each_line() {
    let output = run(&["ada", "--size", "12", "--colors", "true"]);

    for line in said(&output.stdout).lines() {
        assert!(line.contains("\x1b[38;2;") && line.ends_with("\x1b[m"), "{line:?}");
    }
}

#[test]
fn should_say_what_is_wrong_and_suggest_the_right_thing() {
    for (args, hint) in [
        (vec!["ada", "--state", "thinkin"], "thinking"),
        (vec!["ada", "--sise", "12"], "--size"),
        (vec!["list", "shape", "--all"], "--all"),
        (vec!["ada", "--size", "zero"], "4 to 500"),
        (vec!["run"], "cargo test"),
        (vec!["help", "galery"], "gallery"),
    ] {
        let output = run(&args);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(said(&output.stderr).contains(hint), "{args:?}: {}", said(&output.stderr));
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}

#[test]
fn should_write_files() {
    let svg = said(&run(&["svg", "ada"]).stdout);
    let film = said(&run(&["svg", "ada", "--animated"]).stdout);
    let png = run(&["png", "ada", "--size", "64"]).stdout;

    assert!(svg.starts_with("<svg") && !svg.contains("<animate"));
    assert!(film.starts_with("<svg") && film.contains("<animate"));
    assert!(png.starts_with(b"\x89PNG"));
}

#[test]
fn should_stop_quietly_when_nobody_reads() {
    let mut child =
        botijo(&["list"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("it starts");

    drop(child.stdout.take());

    let mut complaints = String::new();

    child.stderr.take().expect("it is piped").read_to_string(&mut complaints).expect("it is text");
    assert_eq!(complaints, "");
    assert!(child.wait().expect("it ends").success());
}

#[test]
fn should_need_a_terminal_for_the_gallery() {
    let output = run(&["gallery"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(said(&output.stderr).contains("needs a terminal"));
}

#[cfg(unix)]
mod running {
    use super::*;

    #[test]
    fn should_only_run_the_command_without_a_terminal() {
        let output = run(&["run", "--", "sh", "-c", "echo out; echo err >&2; exit 3"]);

        assert_eq!(output.status.code(), Some(3));
        assert_eq!((said(&output.stdout), said(&output.stderr)), ("out\n".into(), "err\n".into()));
    }

    #[test]
    fn should_leave_the_options_of_the_command_to_it() {
        let output = run(&["run", "echo", "--state", "-q", "--", "ada"]);

        assert_eq!(said(&output.stdout), "--state -q -- ada\n");
    }

    #[test]
    fn should_be_quiet_unless_something_fails() {
        let script = |code: u8| format!("echo out; echo err >&2; exit {code}");

        for (code, expected) in [(0, ""), (7, "out\nerr\n")] {
            let output = run(&["run", "--quiet", "--", "sh", "-c", &script(code)]);

            assert_eq!(output.status.code(), Some(code.into()));
            assert_eq!(said(&output.stdout), expected);
        }
    }

    #[test]
    fn should_return_what_a_shell_would() {
        for (command, code) in
            [("there-is-no-such-command", 127), ("/etc/passwd", 126), ("false", 1), ("true", 0)]
        {
            assert_eq!(run(&["run", "--", command]).status.code(), Some(code), "{command}");
        }
    }
}
