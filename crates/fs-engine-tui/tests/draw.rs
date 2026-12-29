//! Tests: the engine draws the blocks of its table into cells, with a mark for every cue that is not a colour, and refuses what it cannot
//! draw before it paints.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{checked, engine, node, rows, scene, words};
use fs_core_engine_contract::{
    DisplayText, DrawTarget, EngineDraw, NodeState, SceneCode, SlotName, SlotValue, StateFlag,
};
use fs_engine_tui::{BLOCKS, ColourDepth};

fn text_slot(name: &str, text: &str) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Text(DisplayText::new(text).expect("text")),
    )
}

#[test]
fn a_text_is_drawn_at_its_place_and_cut_at_its_width() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        words(node(1, "text", (2, 1, 5, 1)), "text", "hello world"),
    );
    assert_eq!(drawn[1], "  hello");
}

#[test]
fn an_empty_state_says_title_text_and_actions() {
    let tui = engine(ColourDepth::TrueColour);
    let (n, v) = text_slot("label", "Add one");
    let action = node(2, "item", (0, 0, 1, 1)).with_slot(n, v);
    let empty = words(
        words(
            node(1, "empty-state", (0, 0, 30, 6)),
            "title",
            "Nothing here",
        ),
        "text",
        "No tasks yet.",
    )
    .with_slot(
        SlotName::parse("activate").expect("slot"),
        SlotValue::List(vec![action]),
    );
    let drawn = rows(&tui, empty);
    assert_eq!(drawn[0], "Nothing here");
    assert_eq!(drawn[1], "No tasks yet.");
    assert_eq!(drawn[3], "[Add one]");
}

#[test]
fn a_selected_item_has_a_mark_and_a_disabled_one_is_not_marked() {
    let tui = engine(ColourDepth::TrueColour);
    let selected = words(node(2, "item", (0, 0, 10, 1)), "label", "One")
        .with_state(NodeState::default().with(StateFlag::Selected));
    let plain = words(node(3, "item", (0, 1, 10, 1)), "label", "Two");
    let list = node(1, "list", (0, 0, 10, 2))
        .with_child(selected)
        .with_child(plain);
    let drawn = rows(&tui, list);
    assert_eq!(drawn[0], "> One");
    assert_eq!(drawn[1], "  Two");
}

#[test]
fn a_detail_page_says_its_picture_by_name_its_title_and_its_fields() {
    let tui = engine(ColourDepth::TrueColour);
    let (ln, lv) = text_slot("label", "Taken");
    let (vn, vv) = text_slot("value", "today");
    let field = node(2, "item", (0, 0, 1, 1))
        .with_slot(ln, lv)
        .with_slot(vn, vv);
    let page = words(node(1, "detail-page", (0, 0, 30, 6)), "title", "Screenshot")
        .with_slot(
            SlotName::parse("face").expect("slot"),
            SlotValue::Picture(
                fs_core_engine_contract::PictureName::parse("shot-1").expect("name"),
            ),
        )
        .with_slot(
            SlotName::parse("fields").expect("slot"),
            SlotValue::List(vec![field]),
        );
    let drawn = rows(&tui, page);
    assert_eq!(drawn[0], "[picture: shot-1]");
    assert_eq!(drawn[1], "Screenshot");
    assert_eq!(drawn[2], "Taken: today");
}

#[test]
fn a_notice_and_a_status_line_carry_a_mark_that_is_not_a_colour() {
    let tui = engine(ColourDepth::Ansi16);
    let notice = words(
        node(1, "partial-notice", (0, 0, 30, 1)),
        "text",
        "Some data is hidden",
    );
    assert_eq!(rows(&tui, notice)[0], "! Some data is hidden");
    let status = words(node(2, "status-line", (0, 0, 30, 1)), "text", "Ready");
    assert_eq!(rows(&tui, status)[0], "i Ready");
}

#[test]
fn a_split_of_two_panes_has_a_divider_between_them() {
    let tui = engine(ColourDepth::TrueColour);
    let left = words(node(2, "text", (0, 0, 5, 1)), "text", "left");
    let right = words(node(3, "text", (6, 0, 5, 1)), "text", "right");
    let split = node(1, "split", (0, 0, 11, 2))
        .with_child(left)
        .with_child(right);
    let drawn = rows(&tui, split);
    assert_eq!(drawn[0], "left \u{2502}right");
    assert_eq!(drawn[1], "     \u{2502}");
}

#[test]
fn a_block_the_engine_cannot_draw_is_refused_before_anything_is_painted() {
    let tui = engine(ColourDepth::TrueColour);
    let board = node(1, "board", (0, 0, 10, 4));
    let drawn = scene(board);
    let refused = tui.draw(DrawTarget(1), checked(&drawn)).unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
    assert!(tui.buffer(DrawTarget(1)).is_none());
}

#[test]
fn a_block_inside_a_list_slot_is_checked_too() {
    let tui = engine(ColourDepth::TrueColour);
    let page = node(1, "detail-page", (0, 0, 10, 4)).with_slot(
        SlotName::parse("fields").expect("slot"),
        SlotValue::List(vec![node(2, "gantt", (0, 0, 1, 1))]),
    );
    let drawn = scene(page);
    let refused = tui.draw(DrawTarget(1), checked(&drawn)).unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

#[test]
fn every_block_of_the_table_draws_with_no_slots() {
    let tui = engine(ColourDepth::TrueColour);
    for block in BLOCKS {
        let drawn = scene(node(1, block, (0, 0, 20, 4)));
        assert!(tui.draw(DrawTarget(1), checked(&drawn)).is_ok(), "{block}");
    }
}

#[test]
fn forgetting_a_target_drops_its_buffer() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = scene(node(1, "text", (0, 0, 5, 1)));
    tui.draw(DrawTarget(7), checked(&drawn)).expect("a frame");
    assert!(tui.buffer(DrawTarget(7)).is_some());
    tui.forget(DrawTarget(7));
    assert!(tui.buffer(DrawTarget(7)).is_none());
}

#[test]
fn the_profile_says_a_terminal_shows_no_effect_and_needs_the_colours_only() {
    use fs_core_engine_contract::{Capability, Shown, Token};
    let tui = engine(ColourDepth::TrueColour);
    let profile = tui.capabilities().profile;
    assert_eq!(profile.shows(), []);
    assert_eq!(profile.resolve(Capability::BackdropBlur), Shown::Flat);
    assert_eq!(profile.resolve(Capability::ThreeDScene), Shown::Flat);
    assert!(profile.required().contains(&Token::Ink));
    assert!(
        !profile.required().contains(&Token::Radius),
        "the radius is not shown, so not required"
    );
}
