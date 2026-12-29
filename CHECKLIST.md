# fs-engine-tui checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] 29.12. The trusted layer is NOT drawn yet (frame bar, AI mark, safe zone, prompts): until it is, this engine must not be offered for a window that shows a prompt. A security row on the exact head comes with it.
- [ ] 29.12. The terminal: crossterm raw mode, the alternate screen, the resize, the key and mouse input mapped to `RawInput` of the contract, the live loop through the window port (`WindowHost`, `WindowSpec` in cells), and the restore of the terminal on every way out (also on a panic).
- [ ] 29.12. The theme: read a CSS theme through the one reader of the contract kit (tokens and the part rules of the subset, a partial notice for the left-out list); today the palette is made from a token set given by the caller. The kit is a dev-only crate by its own text: the reader must live where a shipped engine may depend on it (decision for the contract owners).
- [ ] 29.12. More blocks (`grid`, `table`, `board`, `checklist`, `tile-grid`, `menu-bar`, `menu-entry`, `select`, `gantt`): each is a painter in `paint.rs`; a block not drawn is a partial notice, never a gap.
- [ ] 29.12. Lengths of a theme in cells (`space-*`) and the wide characters (a cell of two columns, combining marks) in `line`.
- [ ] 29.12. The own slot readers of the engine are the typed readers of `Node` of the contract; `fs-engine-blinc` still has its own `read.rs` (convert on the next touch there).
