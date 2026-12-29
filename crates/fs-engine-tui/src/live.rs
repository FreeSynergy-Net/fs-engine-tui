//! The live loop: the terminal put in raw mode on the alternate screen, the buffer of the engine shown on it, the input handed to the host.
//!
//! Pattern: Adapter (ratatui's terminal over crossterm behind the contract's `WindowHost`) with a guard that puts the terminal back on every
//! way out of the loop (the end, an error, a panic: `ratatui::init` installs the panic hook that restores first). The person ends the loop
//! with `ctrl-c` (raw mode swallows the signal); that is the frontend's detach, never the end of the program. It is run on a pseudo terminal by the row `tests/pty.rs`
//! (draw, a key, a resize, `ctrl-c`, a panic of the host, `SIGTERM`); `SIGTERM` and `SIGHUP` end the loop, the terminal is put back, and then the signal is raised again so the process ends (a termination is not a detach); a signal that kills the process without unwinding (SIGKILL) leaves the terminal
//! raw, `reset` puts it back.

use std::io::stdout;
use std::sync::Arc;
use std::time::Duration;

use crossterm::event::{
    DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, poll, read,
};
use crossterm::execute;
use fs_core_engine::{
    DrawTarget, EngineFailure, Extent, Presenting, ResizeLatest, SceneRefusal, SizeUnit,
    WindowHost, WindowSpec, engine_failed,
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
        signals::watch()?;
        if !signals::begin() {
            eprintln!("terminal: one live loop at a time in a process");
            return Err(engine_failed(EngineFailure::Other));
        }
        let terminal = ratatui::init();
        if execute!(stdout(), EnableMouseCapture).is_err() {
            ratatui::restore();
            signals::end();
            return Err(engine_failed(EngineFailure::Other));
        }
        Ok(Self { terminal })
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        // the termination signals act as the system's default again before the terminal is put back
        signals::end();
        let _ = execute!(stdout(), DisableMouseCapture);
        ratatui::restore();
    }
}

/// The termination signals (`SIGTERM`, `SIGHUP`) while the loop runs: they end the loop, so the guard puts the terminal back, where the
/// default action would kill the process with the terminal in raw mode. After the loop ends they act as the default again (the process ends):
/// the handler is installed once for the process (`signal_hook` cannot restore the default by removing an action: the signal would be
/// ignored from then on), and it forwards to the system's default action while no loop runs. No signals on other systems.
mod signals {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

    use fs_core_engine::SceneRefusal;

    /// True while a loop runs (a signal then ends the loop).
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    /// The number of the signal that came during the loop (0: none).
    static ENDED: AtomicI32 = AtomicI32::new(0);

    /// Installs the handlers once for the process; a signal that cannot be watched is named on standard error and refused.
    #[cfg(unix)]
    pub fn watch() -> Result<(), SceneRefusal> {
        use std::sync::OnceLock;

        use fs_core_engine::{EngineFailure, engine_failed};
        use signal_hook::consts::{SIGHUP, SIGTERM};
        use signal_hook::low_level::{emulate_default_handler, register};

        static INSTALLED: OnceLock<Result<(), String>> = OnceLock::new();
        let installed = INSTALLED.get_or_init(|| {
            for (signal, name) in [(SIGTERM, "SIGTERM"), (SIGHUP, "SIGHUP")] {
                // SAFETY: the action only stores into atomics and calls the default handler emulation, both fit for a signal handler.
                let registered = unsafe {
                    register(signal, move || {
                        if ACTIVE.load(Ordering::SeqCst) {
                            ENDED.store(signal, Ordering::SeqCst);
                        } else {
                            let _ = emulate_default_handler(signal);
                        }
                    })
                };
                if let Err(why) = registered {
                    return Err(format!("{name}: {why}"));
                }
            }
            Ok(())
        });
        match installed {
            Ok(()) => Ok(()),
            Err(why) => {
                eprintln!("terminal: cannot watch the termination signals: {why}");
                Err(engine_failed(EngineFailure::Other))
            }
        }
    }

    /// No signals to watch on this system.
    #[cfg(not(unix))]
    #[allow(
        clippy::unnecessary_wraps,
        reason = "the same signature on every system"
    )]
    pub fn watch() -> Result<(), SceneRefusal> {
        Ok(())
    }

    /// A loop starts: a signal ends it. One live loop at a time in a process (the pair of flags is the process's): false when a loop
    /// already runs.
    pub fn begin() -> bool {
        if ACTIVE
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return false;
        }
        ENDED.store(0, Ordering::SeqCst);
        true
    }

    /// The loop is over: a signal acts as the default again.
    pub fn end() {
        ACTIVE.store(false, Ordering::SeqCst);
    }

    /// Did a termination signal come during the loop?
    pub fn ended() -> bool {
        ENDED.load(Ordering::SeqCst) != 0
    }

    /// After the terminal is put back: when a termination signal ended the loop, the signal is raised again so the process ends as the
    /// system means it (a termination is not a detach; the program does not go on).
    #[cfg(unix)]
    pub fn terminate_if_signalled() {
        let signal = ENDED.swap(0, Ordering::SeqCst);
        if signal != 0 {
            let _ = signal_hook::low_level::raise(signal);
        }
    }

    /// No signals on this system.
    #[cfg(not(unix))]
    pub fn terminate_if_signalled() {}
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
/// `engine-failed` when a loop already runs in this process (one live loop at a time), the terminal cannot be entered, or a termination signal cannot be watched or read (the words go to standard error); the refusals of the host's `open` and
/// `redraw` are returned as they came.
pub fn run<H: WindowHost>(
    engine: &Arc<TuiEngine>,
    spec: &WindowSpec,
    host: H,
) -> Result<(), SceneRefusal> {
    let result = run_loop(engine, spec, host);
    // the guard is gone, the terminal is back: a termination signal now ends the process
    signals::terminate_if_signalled();
    result
}

fn run_loop<H: WindowHost>(
    engine: &Arc<TuiEngine>,
    spec: &WindowSpec,
    mut host: H,
) -> Result<(), SceneRefusal> {
    let mut guard = Guard::enter()?;
    // the title of the window is the title of the terminal's tab, when it has one
    let _ = execute!(
        stdout(),
        crossterm::terminal::SetTitle(crate::clean::text(spec.title().as_str()))
    );
    host.open()?;
    let mut target: Option<DrawTarget> = None;
    let mut resizes = ResizeLatest::new(SizeUnit::Cells);
    loop {
        // a resize goes to the host once per frame, with the latest size only (a drag gives many)
        if let Some(target) = target
            && let Some(taken) = resizes.take()
        {
            if taken.first_clamp {
                eprintln!("terminal: the size was moved into the bounds of the cells");
            }
            host.resized(target, taken.extent);
        }
        if signals::ended() || host.redraw()? == Presenting::Close {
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
        if let Event::Resize(columns, rows) = event {
            let _ = resizes.push(Extent::new(
                SizeUnit::Cells,
                u32::from(columns),
                u32::from(rows),
            ));
            continue;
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

#[cfg(test)]
mod tests {
    use super::signals;

    #[test]
    fn a_second_loop_is_refused_while_one_runs_and_allowed_after_it_ended() {
        assert!(signals::begin(), "the first loop starts");
        assert!(!signals::begin(), "a second one is refused");
        signals::end();
        assert!(signals::begin(), "after the end a loop starts again");
        signals::end();
    }
}
