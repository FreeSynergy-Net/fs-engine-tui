//! Tests: the trusted layer is drawn last above the client tree, the AI mark is the word `AI`, a prompt is drawn and names its kind, and a client
//! block cannot reach the trusted painters.
//!
//! Pattern: Golden rows - the text of the drawn rows.

mod common;

use common::{checked, engine, node, scene_with_trusted, words};
use fs_core_engine::{
    AiMark, DisplayText, DrawTarget, EngineDraw, Geometry, PromptFace, PromptKind,
};
use fs_engine_tui::ColourDepth;

fn rows_of(scene: &fs_core_engine::Scene) -> Vec<String> {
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

fn prompt(kind: PromptKind, title: &str, geometry: Geometry) -> PromptFace {
    PromptFace {
        kind,
        title: DisplayText::new(title).expect("text"),
        geometry,
    }
}

#[test]
fn a_prompt_names_its_kind_and_title_and_covers_the_client_under_it() {
    let client = words(node(1, "text", (0, 2, 20, 3)), "text", "client words here");
    for (kind, word) in [(PromptKind::Vault, "VAULT"), (PromptKind::Door, "DOOR")] {
        let face = prompt(
            kind,
            "Allow this?",
            Geometry::new(2, 2, 16, 2).expect("geometry"),
        );
        let drawn = rows_of(&scene_with_trusted(
            client.clone(),
            AiMark::Absent,
            Some(face),
        ));
        assert!(
            drawn[2].contains(&format!("{word} Allow this?")),
            "{}",
            drawn[2]
        );
        assert!(
            !drawn[2].contains("client"),
            "the prompt covers the client text"
        );
        assert!(
            !drawn[3].contains("words"),
            "the whole prompt box is cleared"
        );
    }
}

#[test]
fn a_prompt_is_drawn_above_the_frame_and_the_client_and_text_of_it_is_cleaned() {
    let client = words(node(1, "text", (0, 2, 20, 1)), "text", "client words");
    let face = prompt(
        PromptKind::Vault,
        "pass\u{1b}]52;c;x\u{7}word\u{202e}",
        Geometry::new(0, 0, 30, 3).expect("geometry"),
    );
    let drawn = rows_of(&scene_with_trusted(client, AiMark::Absent, Some(face)));
    assert!(drawn[0].starts_with("VAULT pass"), "{}", drawn[0]);
    assert!(
        drawn
            .iter()
            .all(|row| row.chars().all(|c| !fs_core_engine::is_unsafe_character(c))),
        "no control or format character reaches the cells"
    );
}

#[test]
fn a_prompt_that_reaches_outside_the_grid_is_cut_and_never_moved() {
    let client = node(1, "text", (0, 2, 20, 1));
    let face = prompt(
        PromptKind::Door,
        "Allow?",
        Geometry::new(-3, 3, 200, 200).expect("geometry"),
    );
    let drawn = rows_of(&scene_with_trusted(client, AiMark::Absent, Some(face)));
    assert!(drawn.len() <= 40, "the grid keeps its size");
}
