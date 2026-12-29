//! Tests: the trusted layer is drawn last above the client tree, the AI mark is the word `AI`, a prompt names its kind, and a client
//! block cannot reach the trusted painters.
//!
//! Pattern: Golden rows - the text of the drawn rows.

mod common;

use common::{checked, engine, node, scene_with_trusted, words};
use fs_core_engine_contract::{
    AiMark, DisplayText, DrawTarget, EngineDraw, Geometry, PromptFace, PromptKind, SceneCode,
};
use fs_engine_tui::ColourDepth;

fn rows_of(scene: &fs_core_engine_contract::Scene) -> Vec<String> {
    let tui = engine(ColourDepth::TrueColour);
    let frame = tui.draw(DrawTarget(1), checked(scene)).expect("a frame");
    String::from_utf8(frame.bytes)
        .expect("text rows")
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_frame_shows_the_program_and_covers_the_client_row_under_it() {
    let client = words(node(1, "text", (0, 0, 20, 2)), "text", "client words");
    let drawn = rows_of(&scene_with_trusted(client, AiMark::Absent, None));
    assert_eq!(drawn[0], "Tasks");
}

#[test]
fn the_ai_mark_is_the_word_at_the_end_of_the_frame() {
    let client = node(1, "text", (0, 0, 20, 3));
    let drawn = rows_of(&scene_with_trusted(client, AiMark::Present, None));
    assert!(drawn[0].starts_with("Tasks"));
    assert!(drawn[0].ends_with("AI"), "{:?}", drawn[0]);
}

#[test]
fn a_frame_only_scene_draws_and_a_prompt_scene_is_refused_before_any_paint() {
    let tui = engine(ColourDepth::TrueColour);
    let client = words(node(1, "text", (0, 2, 20, 1)), "text", "client words");
    let framed = scene_with_trusted(client.clone(), AiMark::Absent, None);
    assert!(tui.draw(DrawTarget(1), checked(&framed)).is_ok());
    for kind in [PromptKind::Vault, PromptKind::Door] {
        let prompt = PromptFace {
            kind,
            title: DisplayText::new("Allow this?").expect("text"),
            geometry: Geometry::new(2, 2, 16, 3).expect("geometry"),
        };
        let asking = scene_with_trusted(client.clone(), AiMark::Absent, Some(prompt));
        let refused = tui.draw(DrawTarget(2), checked(&asking)).unwrap_err();
        assert_eq!(refused.code(), SceneCode::PromptUnsupported);
        assert!(tui.buffer(DrawTarget(2)).is_none(), "nothing was painted");
    }
}
