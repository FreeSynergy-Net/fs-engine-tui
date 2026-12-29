//! Tests: the engine draws the block `grid`: the head with the sort marks and a rule, the rows with the marks of their state in front, the
//! cells in columns of equal width, a short row left empty, the position line of a page, a headless grid without head.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{engine, node, rows, words};
use fs_core_engine::{Node, SlotName, SlotValue};
use fs_engine_tui::ColourDepth;

fn slot(name: &str) -> SlotName {
    SlotName::parse(name).expect("slot")
}

fn column(id: u64, label: &str, order: Option<&str>, sortable: bool, rank: Option<i64>) -> Node {
    let mut n = words(node(id, "item", (0, 0, 1, 1)), "label", label);
    if let Some(order) = order {
        n = words(n, "order", order);
    }
    if sortable {
        n = n.with_slot(slot("sortable"), SlotValue::Flag(true));
    }
    if let Some(rank) = rank {
        n = n.with_slot(slot("rank"), SlotValue::Number(rank));
    }
    n
}

fn row(id: u64, cells: &[&str], selected: bool, current: bool) -> Node {
    let list = cells
        .iter()
        .zip(id * 100..)
        .map(|(text, cell_id)| words(node(cell_id, "item", (0, 0, 1, 1)), "label", text))
        .collect();
    let mut n = node(id, "item", (0, 0, 1, 1)).with_slot(slot("cells"), SlotValue::List(list));
    if selected {
        n = n.with_slot(slot("selected"), SlotValue::Flag(true));
    }
    if current {
        n = n.with_slot(slot("current"), SlotValue::Flag(true));
    }
    n
}

fn grid(width: u32, columns: Vec<Node>, rows_list: Vec<Node>) -> Node {
    node(1, "grid", (0, 0, width, 8))
        .with_slot(slot("columns"), SlotValue::List(columns))
        .with_slot(slot("rows"), SlotValue::List(rows_list))
}

fn two_columns() -> Vec<Node> {
    vec![
        column(2, "Name", None, false, None),
        column(3, "Due", None, false, None),
    ]
}

#[test]
fn the_head_a_rule_and_the_rows_are_drawn_with_the_marks_of_their_state() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        grid(
            24,
            two_columns(),
            vec![
                row(10, &["Buy bread", "12-29"], true, true),
                row(11, &["Call Ben", "12-27"], false, false),
            ],
        ),
    );
    assert_eq!(drawn[0], "   Name       Due");
    assert_eq!(drawn[1], "\u{2500}".repeat(24));
    assert_eq!(drawn[2], ">* Buy bread  12-29");
    assert_eq!(drawn[3], "   Call Ben   12-27");
}

#[test]
fn a_headless_grid_has_no_head_and_no_rule() {
    let tui = engine(ColourDepth::TrueColour);
    let headless = grid(
        24,
        two_columns(),
        vec![row(10, &["Buy bread", "12-29"], false, false)],
    )
    .with_slot(slot("headless"), SlotValue::Flag(true));
    let drawn = rows(&tui, headless);
    assert_eq!(drawn[0], "   Buy bread  12-29");
}

#[test]
fn the_sort_marks_are_glyphs_and_the_rank_shows_only_for_more_than_one() {
    let tui = engine(ColourDepth::TrueColour);
    let one = grid(
        24,
        vec![
            column(2, "Name", Some("ascending"), true, Some(1)),
            column(3, "Due", None, true, None),
        ],
        vec![],
    );
    assert_eq!(rows(&tui, one)[0], "   Name \u{25b2}     Due \u{2195}");
    let two = grid(
        24,
        vec![
            column(2, "Name", Some("ascending"), true, Some(1)),
            column(3, "Due", Some("descending"), true, Some(2)),
        ],
        vec![],
    );
    assert_eq!(rows(&tui, two)[0], "   Name \u{25b2}1    Due \u{25bc}2");
}

#[test]
fn a_short_row_leaves_the_rest_empty_and_a_long_cell_is_cut() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        grid(
            18,
            two_columns(),
            vec![
                row(10, &["Write the quarterly report", "12-31"], false, false),
                row(11, &["Alone"], false, false),
            ],
        ),
    );
    assert_eq!(drawn[3], "   Alone");
    assert!(drawn[2].starts_with("   Write"), "{:?}", drawn[2]);
    assert!(drawn[2].chars().count() <= 18, "{:?}", drawn[2]);
}

#[test]
fn a_page_of_a_longer_list_says_where_it_is() {
    let tui = engine(ColourDepth::TrueColour);
    let page = grid(
        24,
        two_columns(),
        vec![
            row(10, &["a", "1"], false, false),
            row(11, &["b", "2"], false, false),
        ],
    )
    .with_slot(slot("count"), SlotValue::Number(12))
    .with_slot(slot("offset"), SlotValue::Number(2));
    let drawn = rows(&tui, page);
    assert_eq!(drawn[4], "3-4/12");
}

#[test]
fn a_mark_of_a_row_stands_before_its_first_cell() {
    let tui = engine(ColourDepth::TrueColour);
    let marked = words(row(10, &["Buy bread", "12-29"], false, false), "mark", "!");
    let drawn = rows(&tui, grid(24, two_columns(), vec![marked]));
    assert_eq!(drawn[2], "   ! Buy brea 12-29");
}
