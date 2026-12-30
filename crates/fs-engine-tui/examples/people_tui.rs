//! The people window in the terminal, all SAMPLE DATA, no host: a table of people (columns, a marked selection, windowed rows, sort keys) and the detail page of
//! the selected person. Keys: arrows, page up/down, home/end select; `1` `2` `3` sort by the column (again = descending), `0` clears the sort; a press on a row
//! selects it; the wheel scrolls; `ctrl-c` leaves.
//!
//! Pattern: Fixture (a `WindowHost` over the model of `people/scene.rs`).

#[path = "people/scene.rs"]
mod scene;

use std::sync::Arc;

use fs_core_engine::{
    ConnectionAudience, DisplayText, DrawTarget, EngineDraw, Extent, Presenting, RawInput,
    SceneRefusal, TokenSet, WindowHost, WindowSpec,
};
use fs_engine_tui::{ColourDepth, Palette, TuiEngine, run};

const THEME: [(&str, &str); 15] = [
    ("page", "#f7f8fb"),
    ("surface", "#ffffff"),
    ("bar", "#eceef4"),
    ("line", "#c9cdd8"),
    ("ink", "#1d2230"),
    ("ink-dim", "#5d6475"),
    ("accent", "#dbe6ff"),
    ("accent-ink", "#12326e"),
    ("problem", "#fde4e1"),
    ("problem-ink", "#7a1410"),
    ("title", "#dfe3ee"),
    ("space-small", "4px"),
    ("space", "8px"),
    ("space-large", "12px"),
    ("radius", "4px"),
];

struct Window {
    engine: Arc<TuiEngine>,
    people: scene::People,
}

impl Window {
    fn draw(&self) -> Result<(), SceneRefusal> {
        let scene = self.people.scene();
        let checked = scene.check_for(ConnectionAudience::Compositor)?;
        self.engine.draw(DrawTarget(1), checked).map(|_| ())
    }
}

impl WindowHost for Window {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        self.draw()
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        self.draw()?;
        Ok(Presenting::Keep)
    }

    fn resized(&mut self, _target: DrawTarget, extent: Extent) -> bool {
        self.people.columns = extent.width();
        self.people.rows = extent.height();
        true
    }

    fn input(&mut self, _target: DrawTarget, raw: RawInput) -> bool {
        self.people.apply(&raw.gesture, scene::People::row_at)
    }
}

fn main() {
    let tokens = TokenSet::from_pairs(THEME).expect("the theme");
    let palette =
        Palette::from_tokens("default", &tokens, ColourDepth::TrueColour).expect("a palette");
    let engine = Arc::new(TuiEngine::new(palette));
    let spec = WindowSpec::new(DisplayText::new("people").expect("title"), 640, 480, true)
        .expect("a window");
    let window = Window {
        engine: Arc::clone(&engine),
        people: scene::People::new(),
    };
    if let Err(refusal) = run(&engine, &spec, window) {
        eprintln!("people: the window ended with {refusal:?}");
        std::process::exit(1);
    }
}
