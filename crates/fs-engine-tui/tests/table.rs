//! Tests: the engine draws the block `table`: the caption, the head with a rule under it, the rows, the columns of equal width, a cell cut at
//! its column, a short row left empty.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{engine, node, rows, words};
use fs_core_engine_contract::{DisplayText, Node, SlotName, SlotValue};
use fs_engine_tui::ColourDepth;

/// A list of nodes with the slot `label`.
fn labels(first_id: u64, texts: &[&str]) -> SlotValue {
    SlotValue::List(
        texts
            .iter()
            .zip(first_id..)
            .map(|(text, id)| {
                node(id, "item", (0, 0, 1, 1)).with_slot(
                    SlotName::parse("label").expect("slot"),
                    SlotValue::Text(DisplayText::new(text).expect("text")),
                )
            })
            .collect(),
    )
}

fn table(area: (i32, i32, u32, u32), cells: &[&[&str]]) -> Node {
    let rows = cells
        .iter()
        .zip(10_u64..)
        .map(|(row, id)| {
            node(id, "item", (0, 0, 1, 1)).with_slot(
                SlotName::parse("cells").expect("slot"),
                labels(id * 100, row),
            )
        })
        .collect();
    words(node(1, "table", area), "caption", "Tasks")
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            labels(2, &["Name", "Due"]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(rows),
        )
}

#[test]
fn a_table_draws_caption_head_rule_and_rows_in_columns_of_equal_width() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        table(
            (0, 0, 21, 6),
            &[&["Buy bread", "12-29"], &["Call Ben", "12-27"]],
        ),
    );
    assert_eq!(drawn[0], "Tasks");
    assert_eq!(drawn[1], "Name       Due");
    assert_eq!(drawn[2], "\u{2500}".repeat(21));
    assert_eq!(drawn[3], "Buy bread  12-29");
    assert_eq!(drawn[4], "Call Ben   12-27");
}

#[test]
fn a_long_cell_is_cut_at_its_column_and_a_short_row_leaves_the_rest_empty() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        table(
            (0, 0, 15, 6),
            &[&["Write the quarterly report", "12-31"], &["Alone"]],
        ),
    );
    // 15 wide, a gap of one: the columns are 7 and 7 wide
    assert_eq!(drawn[3], "Write t 12-31");
    assert_eq!(drawn[4], "Alone");
}

#[test]
fn rows_beyond_the_height_are_not_drawn() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(
        &tui,
        table(
            (0, 0, 21, 4),
            &[&["One", "1"], &["Two", "2"], &["Three", "3"]],
        ),
    );
    assert_eq!(drawn[3], "One        1");
    assert!(drawn.iter().all(|row| !row.contains("Two")));
}
