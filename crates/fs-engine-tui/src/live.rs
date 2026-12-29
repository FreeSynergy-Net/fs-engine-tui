//! The live loop: the terminal put in raw mode on the alternate screen, the buffer of the engine shown on it, the input handed to the host.
//!
//! Pattern: Adapter (ratatui's terminal over crossterm behind the contract's `WindowHost`) with a guard that puts the terminal back on every
//! way out of the loop (the end, an error, a panic: `ratatui::init` installs the panic hook that restores first). The person ends the loop
//! with `ctrl-c` (raw mode swallows the signal); that is the frontend's detach, never the end of the program. It is run on a pseudo terminal by the row `tests/pty.rs`
//! (draw, a key, a resize, `ctrl-c`, a panic of the host, `SIGTERM`); `SIGTERM` and `SIGHUP` end the loop like `ctrl-c`; a signal that kills the process without unwinding (SIGKILL) leaves the terminal
//! raw, `reset` puts it back.

use std::io::stdout;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossterm::event::{
    DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, poll, read,
};
use crossterm::execute;
use fs_core_engine_contract::{
    DrawTarget, EngineFailure, Presenting, SceneRefusal, WindowHost, WindowSpec, engine_failed,
};
use ratatui::DefaultTerminal;

use crate::engine::TuiEngine;
use crate::input::{key_input, mouse_input};

/// How long one wait for an input lasts; the host draws again after each wait.
const TICK: Duration = Duration::from_millis(100);

/// The terminal while the loop runs: put back when this value goes.
struct Guard {
    terminal: DefaultTerminal,
}

impl Guard {
    fn enter() -> Result<Self, SceneRefusal> {
        let terminal = ratatui::init();
        if execute!(stdout(), EnableMouseCapture).is_err() {
            ratatui::restore();
            return Err(engine_failed(EngineFailure::Other));
        }
        Ok(Self { terminal })
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), DisableMouseCapture);
        ratatui::restore();
    }
}

/// The flag that the termination signals of the system (`SIGTERM`, `SIGHUP`) set: the loop ends on it and the guard puts the terminal back,
/// where a process killed by the default action of the signal would leave the terminal in raw mode. (No signal on other systems.)
fn termination() -> Arc<AtomicBool> {
    let flag = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for signal in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGHUP] {
        let _ = signal_hook::flag::register(signal, Arc::clone(&flag));
    }
    flag
}

/// Is the event the key that ends the loop (`ctrl-c`)?
fn is_detach(event: &Event) -> bool {
    matches!(event, Event::Key(key)
        if key.kind != KeyEventKind::Release
            && key.code == KeyCode::Char('c')
            && key.modifiers.contains(KeyModifiers::CONTROL))
}

/// Shows the windows of `host` on the terminal until the person detaches (`ctrl-c`) or the host answers `Presenting::Close`.
///
/// # Errors
/// `engine-failed` when the terminal cannot be entered or read (the words go to standard error); the refusals of the host's `open` and
/// `redraw` are returned as they came.
pub fn run<H: WindowHost>(
    engine: &Arc<TuiEngine>,
    spec: &WindowSpec,
    mut host: H,
) -> Result<(), SceneRefusal> {
    let ended = termination();
    let mut guard = Guard::enter()?;
    // the title of the window is the title of the terminal's tab, when it has one
    let _ = execute!(
        stdout(),
        crossterm::terminal::SetTitle(spec.title().as_str())
    );
    host.open()?;
    let mut target: Option<DrawTarget> = None;
    loop {
        if ended.load(Ordering::Relaxed) || host.redraw()? == Presenting::Close {
            return Ok(());
        }
        target = engine.latest().or(target);
        if let Some(buffer) = target.and_then(|t| engine.buffer(t)) {
            guard
                .terminal
                .draw(|frame| frame.buffer_mut().merge(&buffer))
                .map_err(|why| {
                    eprintln!("terminal: {why}");
                    engine_failed(EngineFailure::Other)
                })?;
        }
        if !poll(TICK).map_err(|_| engine_failed(EngineFailure::Other))? {
            continue;
        }
        let event = read().map_err(|_| engine_failed(EngineFailure::Other))?;
        if is_detach(&event) {
            return Ok(());
        }
        let raw = match event {
            Event::Key(key) => key_input(key),
            Event::Mouse(mouse) => mouse_input(mouse),
            _ => None,
        };
        if let (Some(raw), Some(target)) = (raw, target) {
            host.input(target, raw);
        }
    }
}
