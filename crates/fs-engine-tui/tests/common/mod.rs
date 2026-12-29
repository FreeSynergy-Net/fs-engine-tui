//! Shared helpers of the tests: a palette, scenes and the rows of a drawn frame (each test file uses some of them).

#![allow(
    dead_code,
    reason = "every test file takes its own part of the helpers"
)]

use fs_core_engine_contract::{
    AiMark, BlockName, CheckedScene, ConnectionAudience, DisplayText, DrawTarget, EngineDraw,
    FrameFace, Geometry, IconName, LookName, Node, NodeId, PromptFace, Scene, SlotName, SlotValue,
    TokenSet, TrustedLayer,
};
use fs_engine_tui::{ColourDepth, Palette, TuiEngine};

pub const THEME: [(&str, &str); 15] = [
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

pub fn tokens() -> TokenSet {
    TokenSet::from_pairs(THEME).expect("the theme")
}

pub fn engine(depth: ColourDepth) -> TuiEngine {
    TuiEngine::new(Palette::from_tokens("default", &tokens(), depth).expect("a palette"))
}

pub fn node(id: u64, block: &str, (x, y, width, height): (i32, i32, u32, u32)) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(x, y, width, height).expect("geometry"),
    )
}

pub fn words(node: Node, slot: &str, text: &str) -> Node {
    node.with_slot(
        SlotName::parse(slot).expect("slot"),
        SlotValue::Text(DisplayText::new(text).expect("text")),
    )
}

/// A scene with an EMPTY trusted layer (a client may send one): the golden rows read the client tree alone.
pub fn scene(root: Node) -> Scene {
    Scene::new(
        LookName::parse("default").expect("look"),
        root,
        TrustedLayer::empty(),
    )
}

/// A scene with a frame at the top row, an AI mark and the given prompt.
pub fn scene_with_trusted(root: Node, ai: AiMark, prompt: Option<PromptFace>) -> Scene {
    let width = u32::try_from(root.geometry.x()).unwrap_or(0) + root.geometry.width();
    let frame = FrameFace {
        program: DisplayText::new("Tasks").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
        geometry: Geometry::new(0, 0, width.max(1), 1).expect("frame"),
    };
    let trusted = TrustedLayer::new(
        frame,
        ai,
        Geometry::new(0, 1, width.max(1), 1).expect("zone"),
        prompt,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
}

pub fn checked(scene: &Scene) -> CheckedScene<'_> {
    scene
        .check_for(ConnectionAudience::Compositor)
        .expect("a checked scene")
}

/// The rows of the frame drawn for `root`.
pub fn rows(engine: &TuiEngine, root: Node) -> Vec<String> {
    let drawn = scene(root);
    let frame = engine
        .draw(DrawTarget(1), checked(&drawn))
        .expect("a frame");
    String::from_utf8(frame.bytes)
        .expect("text rows")
        .lines()
        .map(str::to_owned)
        .collect()
}
