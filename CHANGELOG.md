# Changelog

Version = tag.

## 0.0.1

- **Added (AI help, Claude Sonnet 5.5): the terminal engine, first slice.** `TuiEngine` implements `EngineDraw` over a `ratatui` buffer per draw target; the blocks `app-window`, `detail-page`, `empty-state`, `item`, `list`, `partial-notice`, `split`, `status-line`, `text`, `workbench`; the one look `default` with the colours of a theme token set (`Palette`) at the colour depth of the terminal (`ColourDepth`: truecolor, 256, 16); the frame is the text of the rows (`FrameFormat::Cells`). The trusted layer is drawn last above the client tree (frame, AI mark, safe zone); a scene with a vault or door prompt is refused before any paint as `prompt-unsupported`; a surface left of or above the grid is shortened, never moved. The engine profile is data (`data/engine-profile.toml`): no capability, the colour tokens required. The live terminal loop (`run`, `key_input`, `mouse_input`; crossterm through ratatui). Rows: the key and mouse words, the trusted rows, the colour depth, the conformance suite of the contract kit, and a tree row that keeps Bevy, wgpu, winit and Blinc out.
