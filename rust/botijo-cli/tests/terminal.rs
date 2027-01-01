//! What the program does in a terminal, and how it leaves it.
#![cfg(target_os = "linux")]

use std::{
    fs::File,
    io::{Read, Write},
    os::unix::process::ExitStatusExt,
    process::{Child, Command, ExitStatus},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    fs::{Mode, OFlags, open},
    io::{FdFlags, fcntl_setfd},
    process::{Pid, Signal, kill_process},
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{Termios, Winsize, tcgetattr, tcsetwinsize},
};

const BOTIJO: &str = env!("CARGO_BIN_EXE_botijo");
/// What the terminal says of itself: its name, the pixels of its cells and, at
/// last, what every terminal does.
const SELF: &str = "\x1bP>|ghostty 1.3.1\x1b\\\x1b[6;20;10t\x1b[?62;22c";
/// Much more than anything here takes.
const PATIENCE: Duration = Duration::from_secs(20);

/// A terminal with the program in it. It answers what terminals are asked, and
/// keeps all that it is told.
struct Terminal {
    keyboard: File,
    screen: JoinHandle<()>,
    is_closed: Arc<AtomicBool>,
    child: Program,
    said: Arc<Mutex<String>>,
    /// How it was before the program.
    before: Termios,
}

/// A test that fails leaves nothing behind.
struct Program(Child);

impl Drop for Program {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What a shell would give.
fn code_of(status: ExitStatus) -> i32 {
    status.code().or_else(|| status.signal().map(|signal| 128 + signal)).expect("it has ended")
}

/// Answers as a terminal would, and adds to what it has been told, until it is
/// closed.
fn listen(mut screen: File, said: &Mutex<String>, is_closed: &AtomicBool) {
    let mut chunk = [0; 4096];

    while !is_closed.load(Ordering::Relaxed) {
        let wait = Timespec { tv_sec: 0, tv_nsec: 20_000_000 };

        if poll(&mut [PollFd::new(&screen, PollFlags::IN)], Some(&wait)) == Ok(0) {
            continue;
        }

        let Ok(count @ 1..) = screen.read(&mut chunk) else { return };
        let text = String::from_utf8_lossy(&chunk[..count]).into_owned();

        // Where the cursor is, and what kind of terminal this is.
        for (question, answer) in [("\x1b[6n", "\x1b[3;1R"), ("\x1b[c", SELF)] {
            if text.contains(question) {
                screen.write_all(answer.as_bytes()).expect("it can answer");
            }
        }

        said.lock().expect("nobody panics").push_str(&text);
    }
}

impl Terminal {
    fn with(args: &[&str]) -> Self {
        Self::after("", &[&[BOTIJO], args].concat())
    }

    /// Runs a script of the shell, where `$botijo` is the program.
    fn shell(script: &str) -> Self {
        Self::after("", &["sh", "-c", script])
    }

    /// A terminal where somebody has typed something before the program starts.
    fn after(typed: &str, program: &[&str]) -> Self {
        let screen = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("there are terminals");

        fcntl_setfd(&screen, FdFlags::CLOEXEC).expect("it is open");
        grantpt(&screen).expect("it is ours");
        unlockpt(&screen).expect("it is ours");
        tcsetwinsize(&screen, Winsize { ws_row: 24, ws_col: 80, ws_xpixel: 0, ws_ypixel: 0 })
            .expect("it is a terminal");

        let name = ptsname(&screen, Vec::new()).expect("it has a name");
        let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
        let end = || open(&name, flags, Mode::empty()).expect("it is ours");
        let before = tcgetattr(&screen).expect("it is a terminal");
        // The program has to be the one that somebody is using in there.
        let mut keyboard = File::from(screen);
        let mut command = Command::new("setsid");

        command
            .arg("--ctty")
            .args(program)
            .env("botijo", BOTIJO)
            .env("TERM", "xterm-256color")
            .env_remove("NO_COLOR")
            .env_remove("TMUX")
            .env_remove("STY")
            .stdin(end())
            .stdout(end())
            .stderr(end());
        keyboard.write_all(typed.as_bytes()).expect("it is open");

        let child = command.spawn().expect("the program starts");
        let said = Arc::new(Mutex::new(String::new()));
        let screen = keyboard.try_clone().expect("it is open");
        let is_closed = Arc::new(AtomicBool::new(false));
        let (text, end) = (Arc::clone(&said), Arc::clone(&is_closed));
        let screen = thread::spawn(move || listen(screen, &text, &end));

        Self { keyboard, screen, is_closed, child: Program(child), said, before }
    }

    fn said(&self) -> String {
        self.said.lock().expect("nobody panics").clone()
    }

    /// Waits until the program says something.
    fn expect(&self, text: &str) {
        let start = Instant::now();

        while !self.said().contains(text) {
            assert!(start.elapsed() < PATIENCE, "no {text:?} in {:?}", self.said());
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn press(&mut self, keys: &str) {
        self.keyboard.write_all(keys.as_bytes()).expect("it is open");
    }

    /// Waits for the end, which has to leave the terminal as it was. Returns the
    /// exit code that a shell would give, and all that was said.
    fn end(mut self) -> (i32, String) {
        let start = Instant::now();
        let status = loop {
            if let Some(status) = self.child.0.try_wait().expect("it is ours") {
                break status;
            }

            assert!(start.elapsed() < PATIENCE, "it does not end: {:?}", self.said());
            thread::sleep(Duration::from_millis(10));
        };
        let after = tcgetattr(&self.keyboard).expect("it is a terminal");

        assert_eq!(self.before.local_modes, after.local_modes);
        assert_eq!(self.before.input_modes, after.input_modes);
        assert_eq!(self.before.output_modes, after.output_modes);
        // What was said just before may still be on its way.
        thread::sleep(Duration::from_millis(50));

        (code_of(status), self.said())
    }

    /// Closes the window, or loses the connection. Returns the exit code.
    fn close(self) -> i32 {
        let Self { keyboard, screen, is_closed, mut child, .. } = self;

        is_closed.store(true, Ordering::Relaxed);
        screen.join().expect("nobody panics");
        drop(keyboard);

        let start = Instant::now();

        loop {
            if let Some(status) = child.0.try_wait().expect("it is ours") {
                return code_of(status);
            }

            assert!(start.elapsed() < PATIENCE, "it goes on without a terminal");

            thread::sleep(Duration::from_millis(10));
        }
    }

    fn signal(&self, signal: Signal) {
        kill_process(Pid::from_child(&self.child.0), signal).expect("it is running");
    }
}

/// What was said, in lines that end as in a file.
fn text_of(said: &str) -> String {
    said.replace('\r', "")
}

/// Whether something that is turned on is off again at the end.
fn is_undone(said: &str, on: &str, off: &str) -> bool {
    said.rfind(off) > said.rfind(on)
}

#[test]
fn should_leave_with_any_key_and_leave_everything_as_it_was() {
    let mut terminal = Terminal::with(&["ada"]);

    terminal.expect("press any key");
    terminal.press("x");

    let (code, said) = terminal.end();

    assert_eq!(code, 0);
    assert!(is_undone(&said, "\x1b[?25l", "\x1b[?25h"), "the cursor is back");
    assert!(is_undone(&said, "\x1b[?1003h", "\x1b[?1003l"), "the mouse is back");
    assert!(!said.contains("\x1b[2J"), "the rest of the screen is not ours");
}

#[test]
fn should_return_what_programs_do_when_they_are_stopped() {
    let mut terminal = Terminal::with(&["ada"]);

    terminal.expect("press any key");
    terminal.press("\x03");
    assert_eq!(terminal.end().0, 130);

    let terminal = Terminal::with(&["ada"]);

    terminal.expect("press any key");
    terminal.signal(Signal::TERM);

    let (code, said) = terminal.end();

    assert_eq!(code, 143);
    assert!(is_undone(&said, "\x1b[?25l", "\x1b[?25h"), "the cursor is back");
}

#[test]
fn should_end_with_its_terminal() {
    for args in [vec!["ada"], vec!["gallery"], vec!["run", "--", "sleep", "60"]] {
        let terminal = Terminal::with(&args);

        // All of them draw something by then.
        terminal.expect("\x1b[?2026l");
        assert_eq!(terminal.close(), 129, "{args:?}");
    }
}

#[test]
fn should_leave_by_itself_after_some_time() {
    assert_eq!(Terminal::with(&["ada", "--for", "0.2"]).end().0, 0);
}

#[test]
fn should_show_real_pixels_if_asked_to() {
    for (args, has_pixels) in [
        (vec!["ada", "--for", "0.2"], false),
        (vec!["ada", "--for", "0.2", "--pixels"], true),
        (vec!["ada", "--still"], false),
        (vec!["ada", "--still", "--pixels"], true),
    ] {
        let (code, said) = Terminal::with(&args).end();

        assert_eq!(code, 0, "{args:?}");
        assert_eq!(said.contains("\x1b_Ga=T,U=1,"), has_pixels, "{args:?}");
    }
}

#[test]
fn should_not_write_colors_in_a_file() {
    let script = "file=$(mktemp); $botijo ada > $file; od -c $file; rm $file";
    let (_, said) = Terminal::shell(script).end();

    assert!(said.contains("342") && !said.contains("033"), "{said}");
}

#[test]
fn should_fit_its_pictures_in_the_terminal() {
    let (_, said) = Terminal::with(&["ada", "grace", "linus", "alan", "--still"]).end();
    // After the questions to the terminal there are only blocks and their colours.
    let (_, drawn) = said.rsplit_once("\x1b[c").expect("it asks what the terminal is");

    for line in drawn.lines() {
        let blocks = line.split('\x1b').enumerate().map(|(at, part)| match at {
            0 => part,
            _ => part.split_once('m').expect("it is a colour").1,
        });

        assert!(blocks.map(|part| part.chars().count()).sum::<usize>() <= 80, "{line:?}");
    }
}

#[test]
fn should_give_the_screen_back_after_the_gallery() {
    let mut terminal = Terminal::with(&["gallery", "grace"]);

    terminal.expect("quit");
    terminal.press("23");
    terminal.press("\t\x1b[B\x1b[C");
    terminal.press("q");

    let (code, said) = terminal.end();

    assert_eq!(code, 0);
    assert!(is_undone(&said, "\x1b[?1049h", "\x1b[?1049l"));
    assert!(said.trim_end().ends_with("botijo grace --finish matte"), "how to get it again");
}

#[test]
fn should_run_a_command_and_give_all_the_rows_back() {
    let (code, said) =
        Terminal::with(&["run", "--", "sh", "-c", "echo one; stty size <&1; exit 3"]).end();

    assert_eq!(code, 3);
    assert!(said.contains("one\r"));
    assert!(said.contains("\x1b[1;19r"), "the last five rows are for the bot");
    assert!(is_undone(&said, "\x1b[1;19r", "\x1b[r"));
    assert!(said.contains("exit code 3"));
}

#[test]
fn should_tell_a_command_how_much_it_has() {
    let (_, said) = Terminal::with(&["run", "--", "sh", "-c", "stty size < /dev/tty"]).end();

    assert!(said.contains("24 80"), "the terminal is as large as ever");

    let (_, said) = Terminal::with(&["run", "--", "tput", "lines"]).end();

    assert!(said.contains("19\r"), "but the last rows are not for the command: {said:?}");
}

#[test]
fn should_stop_with_the_command() {
    let mut terminal = Terminal::with(&["run", "--", "sleep", "60"]);

    terminal.expect("sleep 60");
    terminal.press("\x03");

    let (code, said) = terminal.end();

    assert_eq!(code, 130);
    assert!(said.contains("interrupted"));
    assert!(is_undone(&said, "\x1b[1;19r", "\x1b[r"));
}

#[test]
fn should_pass_signals_on_to_the_command() {
    for (signal, code, name) in [
        (Signal::TERM, 143, "SIGTERM"),
        (Signal::INT, 130, "interrupted"),
        (Signal::QUIT, 131, "SIGQUIT"),
    ] {
        let terminal = Terminal::with(&["run", "--", "sleep", "60"]);

        terminal.expect("sleep 60");
        terminal.signal(signal);

        let (ended, said) = terminal.end();

        assert_eq!(ended, code);
        assert!(said.contains(name), "{said:?}");
    }
}

#[test]
fn should_press_ctrl_c_only_once() {
    let script = "n=0; trap 'n=$((n+1))' INT; echo ready; sleep 60; sleep 0.3; echo got $n";
    let mut terminal = Terminal::with(&["run", "--", "sh", "-c", script]);

    terminal.expect("ready\r");
    terminal.press("\x03");
    terminal.expect("got 1\r");

    assert_eq!(terminal.end().0, 0);
}

#[test]
fn should_be_quiet_unless_something_fails() {
    for (code, is_shown) in [(0, false), (7, true)] {
        let script = format!("echo out$((40+2)); echo err$((40+2)) >&2; exit {code}");
        let (ended, said) = Terminal::with(&["run", "-q", "--", "sh", "-c", &script]).end();

        assert_eq!(ended, code);
        assert_eq!(text_of(&said).contains("out42\nerr42\n"), is_shown, "{said:?}");
    }
}

#[test]
fn should_let_the_output_go_to_a_file_even_if_quiet() {
    let script = "file=$(mktemp); $botijo run -q -- echo data > $file; od -c $file; rm $file";
    let (_, said) = Terminal::shell(script).end();

    assert!(said.contains(r"d   a   t   a  \n"), "{said:?}");
}

#[test]
fn should_not_wait_for_what_a_command_leaves_behind() {
    let start = Instant::now();
    let script = "(while sleep 0.05; do echo tick; done) & echo bye";
    let (code, said) = Terminal::with(&["run", "--", "sh", "-c", script]).end();

    assert_eq!(code, 0);
    assert!(said.contains("bye\r"), "{said:?}");
    assert!(start.elapsed() < PATIENCE / 4);
}

#[test]
fn should_show_all_that_a_command_says_before_it_ends() {
    // It ends at any moment between two frames.
    for count in 0..20 {
        let script = format!("sleep 0.0{count:02}; seq 1000 2000; echo the end");
        let (_, said) = Terminal::with(&["run", "--", "sh", "-c", &script]).end();

        for line in ["2000\n", "the end\n"] {
            assert!(text_of(&said).contains(line), "{count}: {said:?}");
        }
    }
}

#[test]
fn should_read_keys_the_way_the_command_wants() {
    // As `nano` and `htop` do, it asks the terminal that it prints to.
    let script = "stty -icanon -echo <&1; printf ready; head -c1 | od -An -c; printf over";
    let mut terminal = Terminal::with(&["run", "--", "sh", "-c", script]);

    terminal.expect("ready");
    // No need to press Enter.
    thread::sleep(Duration::from_millis(200));
    terminal.press("x");
    terminal.expect("over");

    assert_eq!(terminal.end().0, 0);
}

#[test]
fn should_let_people_answer_a_command() {
    let mut terminal = Terminal::with(&["run", "--", "sh", "-c", "read name; echo hi $name"]);

    terminal.expect("read name");
    terminal.press("ada\n");

    let (code, said) = terminal.end();

    assert_eq!(code, 0);
    assert!(said.contains("hi ada"));
}

#[test]
fn should_leave_to_the_command_what_was_typed_before() {
    let command = [BOTIJO, "run", "--", "sh", "-c", "read name; echo hi $name"];
    let (_, said) = Terminal::after("grace\n", &command).end();

    assert!(said.contains("hi grace"), "{said:?}");

    // The line may be by half.
    let mut terminal = Terminal::after("gra", &command);

    terminal.expect("read name");
    terminal.press("ce\n");
    assert!(terminal.end().1.contains("hi grace"));
}
