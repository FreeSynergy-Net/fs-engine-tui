# fs-engine-tui checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] 29.12. The trusted layer draws the frame, the AI mark `AI` and the safe zone (last, above the client tree); a scene with a vault or door PROMPT is refused before any paint as `prompt-unsupported`, because there is no input yet to answer it. With the terminal part (input) the prompt painter and a security row (A3/A4) on the exact head come together.
- [ ] 29.12. The terminal: crossterm raw mode, the alternate screen, the resize, the key and mouse input mapped to `RawInput` of the contract, the live loop through the window port (`WindowHost`, `WindowSpec` in cells), and the restore of the terminal on every way out (also on a panic).
- [ ] 29.12. The theme: read a CSS theme through the one reader of the contract kit (tokens and the part rules of the subset, a partial notice for the left-out list); today the palette is made from a token set given by the caller. The kit is a dev-only crate by its own text: the reader must live where a shipped engine may depend on it (decision for the contract owners).
- [ ] 29.12. More blocks (`grid`, `table`, `board`, `checklist`, `tile-grid`, `menu-bar`, `menu-entry`, `select`, `gantt`): each is a painter in `paint.rs`; a block not drawn is a partial notice, never a gap.
- [ ] 29.12. Lengths of a theme in cells (`space-*`) and the wide characters (a cell of two columns, combining marks) in `line`.
- [ ] 29.12. The own slot readers of the engine are the typed readers of `Node` of the contract; `fs-engine-blinc` still has its own `read.rs` (convert on the next touch there).
- [ ] 29.12. (CUT not-built notice, row 13055) An undrawn block is refused as `block-unsupported` with its name BEFORE any paint (done, row in tests/draw.rs); the notice, its shared text and the log row are the compositor's. This engine holds no hand-written not-built text. The slot-readers' picture note `[picture: name]` of the detail page is a state of the terminal (no image), not a not-built text.
