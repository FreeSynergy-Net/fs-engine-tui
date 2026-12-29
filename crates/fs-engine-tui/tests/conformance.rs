//! Tests: the engine passes every row of the conformance suite of the contract kit, the same rows as every other engine.
//!
//! Pattern: Conformance suite (the kit runs the rows against any `EngineDraw`).

mod common;

use common::engine;
use fs_core_engine_kit::run_engine;
use fs_engine_tui::ColourDepth;

#[test]
fn the_terminal_engine_passes_every_row() {
    for depth in [
        ColourDepth::TrueColour,
        ColourDepth::Indexed256,
        ColourDepth::Ansi16,
    ] {
        let report = run_engine(&engine(depth));
        assert!(report.is_complete(), "{depth:?}: {:?}", report.rows);
    }
}
