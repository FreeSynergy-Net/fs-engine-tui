//! A probe for the live loop: one window with one line of text, run on the real terminal it is started on. It exists for the pty row
//! `tests/pty.rs`, which starts it on a pseudo terminal, sends keys and a resize, and reads what the terminal was told. The key `p` makes the
//! host panic, to prove the terminal is put back on that way out too; `ctrl-c` detaches.
//!
//! Pattern: Fixture (a `WindowHost` that draws one scene and counts what it is given).

use std::sync::Arc;

use fs_core_engine::{
    BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineDraw, Extent, Geometry, Gesture,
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
    /// The size the loop last handed over (columns, rows).
    size: Option<(u32, u32)>,
    hostile: bool,
}

/// What a hostile program would put into its texts: a clipboard write (`OSC 52`), a cursor move, a BEL, a C1 control and a bidi override.
const HOSTILE: &str = "ok\u{1b}]52;c;Zm9v\u{7}\u{1b}[9999;9999H\u{85}\u{202e}end";

impl Probe {
    /// The scene of `--hostile`: a detail page (title, summary) with a table below it (caption, a column head, a cell), all with HOSTILE.
    fn hostile_scene() -> Scene {
        let text = |id: u64, block: &str, geometry: Geometry, slot: &str| {
            Node::new(
                NodeId::new(id),
                BlockName::parse(block).expect("block"),
                geometry,
            )
            .with_slot(
                SlotName::parse(slot).expect("slot"),
                SlotValue::Text(DisplayText::new(HOSTILE).expect("text")),
            )
        };
        let list = |items: Vec<Node>| SlotValue::List(items);
        let head = text(
            3,
            "item",
            Geometry::new(0, 0, 1, 1).expect("geometry"),
            "label",
        );
        let cell = text(
            5,
            "item",
            Geometry::new(0, 0, 1, 1).expect("geometry"),
            "label",
        );
        let row = Node::new(
            NodeId::new(4),
            BlockName::parse("item").expect("block"),
            Geometry::new(0, 0, 1, 1).expect("geometry"),
        )
        .with_slot(SlotName::parse("cells").expect("slot"), list(vec![cell]));
        let table = text(
            2,
            "table",
            Geometry::new(0, 4, 40, 4).expect("geometry"),
            "caption",
        )
        .with_slot(SlotName::parse("columns").expect("slot"), list(vec![head]))
        .with_slot(SlotName::parse("rows").expect("slot"), list(vec![row]));
        let mut page = text(
            1,
            "detail-page",
            Geometry::new(0, 0, 40, 8).expect("geometry"),
            "title",
        )
        .with_slot(
            SlotName::parse("summary").expect("slot"),
            SlotValue::Text(DisplayText::new(HOSTILE).expect("text")),
        );
        page.children.push(table);
        Scene::new(
            LookName::parse("default").expect("look"),
            page,
            TrustedLayer::empty(),
        )
    }

    fn scene(&self) -> Scene {
        if self.hostile {
            return Self::hostile_scene();
        }
        let text = match self.size {
            Some((columns, rows)) => format!("probe: {} keys {columns}x{rows}", self.typed),
            None => format!("probe: {} keys", self.typed),
        };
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

    fn resized(&mut self, _target: DrawTarget, extent: Extent) -> bool {
        self.size = Some((extent.width(), extent.height()));
        true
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
    let title = if std::env::args().any(|a| a == "--hostile") {
        HOSTILE
    } else {
        "probe"
    };
    let spec =
        WindowSpec::new(DisplayText::new(title).expect("title"), 640, 480, true).expect("a window");
    let probe = Probe {
        engine: Arc::clone(&engine),
        typed: 0,
        size: None,
        hostile: std::env::args().any(|a| a == "--hostile"),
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
