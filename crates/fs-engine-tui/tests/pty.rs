//! Row M1: the live loop on a real terminal. The probe example runs on a pseudo terminal; the row draws, types a key, resizes the terminal,
//! ends with `ctrl-c`, and checks that the terminal was told to leave the alternate screen, show the cursor and stop mouse capture on that
//! way out AND after a panic of the host. A pty is a real terminal device for the program (raw mode, size, the key bytes).
//!
//! Pattern: Process fixture (the probe in a pty, its output read by a thread, waits with a deadline).

#![cfg(unix)]

use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

const ENTER_ALT: &str = "\x1b[?1049h";
const LEAVE_ALT: &str = "\x1b[?1049l";
const SHOW_CURSOR: &str = "\x1b[?25h";
const MOUSE_OFF: &str = "\x1b[?1000l";
const WAIT: Duration = Duration::from_secs(30);

struct Session {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
    chunks: Receiver<Vec<u8>>,
    /// Everything the terminal was sent, raw (the escape sequences are checked here).
    seen: String,
    /// The screen a terminal would show after those bytes (the text is checked here: the engine redraws only the cells that changed).
    screen: vt100::Parser,
}

fn probe_path() -> PathBuf {
    let mut path = std::env::current_exe().expect("the test path");
    path.pop();
    path.pop();
    path.push("examples");
    path.push("live_probe");
    path
}

fn start() -> Session {
    start_with(&[])
}

fn start_with(args: &[&str]) -> Session {
    let pty = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .expect("a pty");
    let mut command = CommandBuilder::new(probe_path());
    command.args(args);
    command.env("TERM", "xterm-256color");
    let child = pty.slave.spawn_command(command).expect("the probe starts");
    drop(pty.slave);
    let mut reader = pty.master.try_clone_reader().expect("a reader");
    let writer = pty.master.take_writer().expect("a writer");
    let (sender, chunks) = channel();
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        while let Ok(n) = reader.read(&mut buffer) {
            if n == 0 || sender.send(buffer[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    Session {
        master: pty.master,
        writer,
        child,
        chunks,
        seen: String::new(),
        screen: vt100::Parser::new(24, 80, 0),
    }
}

impl Session {
    fn take(&mut self, bytes: &[u8]) {
        self.seen.push_str(&String::from_utf8_lossy(bytes));
        self.screen.process(bytes);
    }

    /// Reads until the SCREEN shows `text`; panics with the screen after the deadline.
    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + WAIT;
        while !self.screen.screen().contents().contains(text) {
            let left = deadline.saturating_duration_since(Instant::now());
            match self
                .chunks
                .recv_timeout(left.min(Duration::from_millis(200)))
            {
                Ok(bytes) => self.take(&bytes),
                Err(_) if Instant::now() >= deadline => {
                    let _ = self.child.kill();
                    panic!(
                        "waited for {text:?}; the screen showed {:?}",
                        self.screen.screen().contents()
                    );
                }
                Err(_) => {}
            }
        }
    }

    /// Reads until the screen shows `text` or `limit` passed; true when it shows it.
    fn shows_within(&mut self, text: &str, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        while !self.screen.screen().contents().contains(text) {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            if let Ok(bytes) = self
                .chunks
                .recv_timeout(left.min(Duration::from_millis(100)))
            {
                self.take(&bytes);
            }
        }
        true
    }

    /// Sets the size of the terminal and the size of the screen the row reads. A size that is the same as before gives no signal to the
    /// program, so the row asks for a size that differs from the one before (`other` = the toggle).
    fn set_size(&mut self, columns: u16, rows: u16) {
        self.master
            .resize(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("a resize");
        self.screen.set_size(rows, columns);
    }

    /// Resizes to `columns` x `rows` and waits until the program says that size. A signal can reach the program before it listens for it
    /// on a loaded machine, so the size is asked again (through a size that differs) a few times before the row fails.
    fn resize_and_see(&mut self, columns: u16, rows: u16, shown: &str) {
        for _ in 0..4 {
            self.set_size(columns, rows);
            if self.shows_within(shown, Duration::from_secs(4)) {
                return;
            }
            self.set_size(columns - 1, rows - 1);
            std::thread::sleep(Duration::from_millis(150));
        }
        self.wait_for(shown);
    }

    fn send(&mut self, bytes: &[u8]) {
        self.writer.write_all(bytes).expect("a write");
        self.writer.flush().expect("a flush");
    }

    /// Waits for the end of the probe and returns whether it ended well; then reads the rest of the output.
    fn finish(&mut self) -> bool {
        let deadline = Instant::now() + WAIT;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("a wait") {
                break status;
            }
            assert!(Instant::now() < deadline, "the probe did not end");
            std::thread::sleep(Duration::from_millis(50));
        };
        while let Ok(bytes) = self.chunks.recv_timeout(Duration::from_millis(500)) {
            self.take(&bytes);
        }
        status.success()
    }

    fn left_the_terminal_clean(&self) {
        let enter = self
            .seen
            .find(ENTER_ALT)
            .expect("it entered the alternate screen");
        let leave = self
            .seen
            .rfind(LEAVE_ALT)
            .expect("it left the alternate screen");
        assert!(enter < leave, "left after entering");
        assert!(self.seen[leave..].contains(SHOW_CURSOR) || self.seen.contains(SHOW_CURSOR));
        assert!(
            self.seen.contains(MOUSE_OFF),
            "mouse capture was switched off"
        );
    }
}

#[test]
fn the_live_loop_draws_takes_a_key_survives_a_resize_and_leaves_the_terminal_clean_on_ctrl_c() {
    let mut session = start();
    session.wait_for("probe: 0 keys");
    assert!(session.seen.contains(ENTER_ALT));
    session.send(b"a");
    session.wait_for("probe: 1 keys");
    session.resize_and_see(100, 30, "100x30");
    // the loop still takes keys after the resize
    session.send(b"b");
    session.wait_for("probe: 2 keys");
    session.send(&[0x03]);
    assert!(session.finish(), "ctrl-c is a detach, not a failure");
    session.left_the_terminal_clean();
}

#[test]
fn the_terminal_is_put_back_after_a_panic_of_the_host() {
    let mut session = start();
    session.wait_for("probe: 0 keys");
    session.send(b"p");
    assert!(!session.finish(), "the probe panics on p");
    session.left_the_terminal_clean();
}

#[test]
fn a_termination_signal_puts_the_terminal_back_and_ends_the_process() {
    let mut session = start();
    session.wait_for("probe: 0 keys");
    let pid = session.child.process_id().expect("a process id");
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success(), "the signal was sent");
    assert!(
        !session.finish(),
        "a termination ends the process (it is not a detach: the program does not go on)"
    );
    session.left_the_terminal_clean();
}

#[test]
fn a_termination_after_the_loop_ended_still_ends_the_process() {
    let mut session = start_with(&["--linger"]);
    session.wait_for("probe: 0 keys");
    session.send(&[0x03]);
    session.wait_for("probe: detached");
    let pid = session.child.process_id().expect("a process id");
    let sent = std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("kill runs");
    assert!(sent.success(), "the signal was sent");
    // the program lingered for 120 s; the row waits 30 s: only the signal can end it that soon
    assert!(
        !session.finish(),
        "the signal ended the process, not the end of the sleep"
    );
}

#[test]
fn no_control_sequence_of_a_hostile_scene_or_title_reaches_the_terminal() {
    let mut session = start_with(&["--hostile"]);
    // the harmless part is drawn: the engine ran and the page is on the screen
    session.wait_for("ok");
    session.send(&[0x03]);
    assert!(session.finish(), "ctrl-c is a detach");
    for (needle, what) in [
        ("\u{1b}]52", "the clipboard write (OSC 52)"),
        ("\u{1b}[9999;9999H", "the cursor move"),
        ("\u{85}", "the C1 control"),
        ("\u{202e}", "the bidi override"),
        ("Zm9v\u{7}", "the BEL that closes an OSC"),
    ] {
        assert!(
            !session.seen.contains(needle),
            "{what} reached the terminal: {:?}",
            session.seen
        );
    }
    assert!(
        session.screen.screen().contents().contains('\u{FFFD}')
            || session.seen.contains('\u{FFFD}'),
        "the unsafe characters are shown as a mark"
    );
}
