//! A probe for the live loop: one window with one line of text, run on the real terminal it is started on. It exists for the pty row
//! `tests/pty.rs`, which starts it on a pseudo terminal, sends keys and a resize, and reads what the terminal was told. The key `p` makes the
//! host panic, to prove the terminal is put back on that way out too; `ctrl-c` detaches.
//!
//! Pattern: Fixture (a `WindowHost` that draws one scene and counts what it is given).

use std::sync::Arc;

use fs_core_engine_contract::{
    BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineDraw, Geometry, Gesture,
    LookName, Node, NodeId, Presenting, RawInput, Scene, SceneRefusal, SlotName, SlotValue,
    TokenSet, TrustedLayer, WindowHost, WindowSpec,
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

struct Probe {
    engine: Arc<TuiEngine>,
    typed: usize,
}

impl Probe {
    fn scene(&self) -> Scene {
        let text = format!("probe: {} keys", self.typed);
        let root = Node::new(
            NodeId::new(1),
            BlockName::parse("text").expect("block"),
            Geometry::new(0, 0, 40, 3).expect("geometry"),
        )
        .with_slot(
            SlotName::parse("text").expect("slot"),
            SlotValue::Text(DisplayText::new(&text).expect("text")),
        );
        Scene::new(
            LookName::parse("default").expect("look"),
            root,
            TrustedLayer::empty(),
        )
    }

    fn draw(&self) -> Result<(), SceneRefusal> {
        let scene = self.scene();
        let checked = scene.check_for(ConnectionAudience::Compositor)?;
        self.engine.draw(DrawTarget(1), checked).map(|_| ())
    }
}

impl WindowHost for Probe {
    fn open(&mut self) -> Result<(), SceneRefusal> {
        self.draw()
    }

    fn redraw(&mut self) -> Result<Presenting, SceneRefusal> {
        self.draw()?;
        Ok(Presenting::Keep)
    }

    fn input(&mut self, _target: DrawTarget, raw: RawInput) -> bool {
        if let Gesture::TextInput(text) = &raw.gesture {
            assert!(text.as_str() != "p", "the probe panics on the key p");
        }
        self.typed += 1;
        true
    }
}

fn main() {
    let tokens = TokenSet::from_pairs(THEME).expect("the theme");
    let palette =
        Palette::from_tokens("default", &tokens, ColourDepth::TrueColour).expect("a palette");
    let engine = Arc::new(TuiEngine::new(palette));
    let spec = WindowSpec::new(DisplayText::new("probe").expect("title"), 640, 480, true)
        .expect("a window");
    let probe = Probe {
        engine: Arc::clone(&engine),
        typed: 0,
    };
    if let Err(refusal) = run(&engine, &spec, probe) {
        eprintln!("probe: {refusal:?}");
        std::process::exit(2);
    }
    // `--linger`: the program goes on after a detach (a host keeps running); the row sends it a termination then
    println!("probe: detached");
    if std::env::args().any(|a| a == "--linger") {
        std::thread::sleep(std::time::Duration::from_secs(120));
    }
}
