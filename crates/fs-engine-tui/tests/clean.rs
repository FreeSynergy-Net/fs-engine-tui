//! Tests: the output floor: an ESC, a C1 control, a BEL and a DEL in the text of a scene (a caption, a cell, a label, a status line) never
//! reach the cells, the frame or the window title.
//!
//! Pattern: Hostile rows - one injection string in every place a program's text is drawn.

mod common;

use common::{checked, engine, node, scene, words};
use fs_core_engine::{DisplayText, DrawTarget, EngineDraw, SlotName, SlotValue};
use fs_engine_tui::{ColourDepth, clean_text};

/// ESC `]52;c;` clipboard write, BEL, a C1 control, DEL and a cursor move.
const HOSTILE: &str = "ok\u{1b}]52;c;Zm9v\u{7}\u{85}\u{7f}\u{1b}[2J\u{202e} end\u{2066}";

fn labels(first_id: u64, texts: &[&str]) -> SlotValue {
    SlotValue::List(
        texts
            .iter()
            .zip(first_id..)
            .map(|(text, id)| words(node(id, "item", (0, 0, 1, 1)), "label", text))
            .collect(),
    )
}

fn hostile_table() -> fs_core_engine::Node {
    let row = words(node(20, "item", (0, 0, 1, 1)), "x", "").with_slot(
        SlotName::parse("cells").expect("slot"),
        labels(300, &[HOSTILE, "fine"]),
    );
    words(node(1, "table", (0, 0, 40, 5)), "caption", HOSTILE)
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            labels(100, &[HOSTILE, "Due"]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(vec![row]),
        )
}

fn no_control(text: &str) -> bool {
    text.chars()
        .all(|c| c == '\n' || !(c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}')))
}

#[test]
fn no_control_character_of_a_table_reaches_the_frame_or_the_cells() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = scene(hostile_table());
    let frame = tui.draw(DrawTarget(1), checked(&drawn)).expect("a frame");
    let text = String::from_utf8(frame.bytes).expect("text rows");
    assert!(no_control(&text), "the frame: {text:?}");
    assert!(text.contains("ok"), "the harmless part is drawn: {text:?}");
    let buffer = tui.buffer(DrawTarget(1)).expect("a buffer");
    for cell in &buffer.content {
        assert!(no_control(cell.symbol()), "a cell: {:?}", cell.symbol());
    }
}

#[test]
fn no_control_character_of_a_text_a_label_or_a_status_line_reaches_the_cells() {
    let tui = engine(ColourDepth::TrueColour);
    for (block, slot) in [("text", "text"), ("item", "label"), ("status-line", "text")] {
        let drawn = scene(words(node(1, block, (0, 0, 40, 2)), slot, HOSTILE));
        tui.draw(DrawTarget(2), checked(&drawn)).expect("a frame");
        let buffer = tui.buffer(DrawTarget(2)).expect("a buffer");
        for cell in &buffer.content {
            assert!(no_control(cell.symbol()), "{block}: {:?}", cell.symbol());
        }
    }
}

#[test]
fn the_title_of_the_window_is_cleaned_before_it_is_written_as_a_sequence() {
    let title = DisplayText::new(HOSTILE).expect("a text");
    let clean = clean_text(title.as_str());
    assert!(no_control(&clean));
    // every unsafe character is a visible mark, never silence
    assert_eq!(
        clean,
        "ok\u{FFFD}]52;c;Zm9v\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}[2J\u{FFFD} end\u{FFFD}"
    );
}

#[test]
fn a_wide_character_is_cut_by_display_width_and_never_runs_into_the_next_column() {
    use fs_engine_tui::fit_text;
    // a column of four cells: two wide characters fit, a third does not, and a half is never drawn
    assert_eq!(fit_text("\u{65e5}\u{672c}\u{8a9e}", 4), "\u{65e5}\u{672c}");
    assert_eq!(fit_text("\u{65e5}\u{672c}\u{8a9e}", 5), "\u{65e5}\u{672c}");
    assert_eq!(fit_text("a\u{65e5}b", 2), "a");
    assert_eq!(fit_text("abc", 2), "ab");
}

#[test]
fn the_second_column_of_a_table_starts_where_it_should_after_a_wide_cell() {
    let tui = engine(ColourDepth::TrueColour);
    let row = words(node(20, "item", (0, 0, 1, 1)), "x", "").with_slot(
        SlotName::parse("cells").expect("slot"),
        labels(300, &["\u{65e5}\u{672c}\u{8a9e}", "ab"]),
    );
    let table = words(node(1, "table", (0, 0, 9, 4)), "caption", "T")
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            labels(100, &["A", "B"]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(vec![row]),
        );
    let drawn = scene(table);
    tui.draw(DrawTarget(3), checked(&drawn)).expect("a frame");
    let buffer = tui.buffer(DrawTarget(3)).expect("a buffer");
    // two columns of four cells and a gap: the second column starts at x = 5 (row 3 is the data row)
    assert_eq!(buffer.cell((5, 3)).expect("a cell").symbol(), "a");
    assert_eq!(buffer.cell((6, 3)).expect("a cell").symbol(), "b");
}

#[test]
fn the_line_and_paragraph_separators_are_mapped_and_the_bidi_marks_pass() {
    assert_eq!(clean_text("a\u{2028}b\u{2029}c"), "a\u{FFFD}b\u{FFFD}c");
    // the marks a person writes in mixed text stay
    assert_eq!(
        clean_text("a\u{200e}b\u{200f}c\u{61c}d"),
        "a\u{200e}b\u{200f}c\u{61c}d"
    );
}

#[test]
fn every_bidi_control_and_an_escape_are_replaced() {
    let bidi = [
        '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}',
        '\u{2068}', '\u{2069}', '\u{1b}',
    ];
    for c in bidi {
        assert_eq!(
            clean_text(&format!("a{c}b")),
            "a\u{FFFD}b",
            "U+{:04X}",
            c as u32
        );
    }
}

#[test]
fn what_a_person_may_store_passes_unchanged() {
    // a Persian word with ZWNJ, an emoji family with ZWJ, the flag of England (tag characters), a soft hyphen, a zero width space
    let words = [
        "\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}",
        "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466}",
        "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}",
        "co\u{ad}operate",
        "a\u{200b}b",
    ];
    for word in words {
        assert_eq!(clean_text(word), word);
    }
}

#[test]
fn the_width_is_measured_by_grapheme_cluster() {
    use fs_engine_tui::fit_text;
    let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466}";
    let england = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}";
    // a family and a flag are each ONE cluster of two cells: they fit in two cells whole, never cut in half
    assert_eq!(fit_text(family, 2), family);
    assert_eq!(fit_text(england, 2), england);
    assert_eq!(fit_text(family, 1), "");
    // the tag characters and the zero width space take no cell; the soft hyphen takes one
    assert_eq!(fit_text("a\u{200b}b", 2), "a\u{200b}b");
    assert_eq!(fit_text("co\u{ad}op", 3), "co\u{ad}");
    // the Persian word keeps its ZWNJ
    let persian = "\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}";
    assert_eq!(fit_text(persian, 40), persian);
}
