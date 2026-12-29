# fs-engine-tui

The terminal engine of the FreeSynergy compositor. It implements `EngineDraw` of `fs-core-engine-contract` and draws a checked scene into a grid of character cells (a `ratatui` buffer): no GPU, no graphics library, no window system. A person with no graphics adapter can run a program through it. Geometry is counted in cells; the colours come from the tokens of a theme at the depth the terminal has (truecolor, else 256, else 16 colours); a cue never rests on colour alone (a selected line has the mark `>`, a notice has `!`, a disabled line is struck through); the radius of a theme is declared as not shown.

Blocks drawn today: `app-window`, `detail-page`, `empty-state`, `item`, `list`, `partial-notice`, `split`, `status-line`, `text` and `workbench`. A block it does not draw is refused as `block-unsupported`, so the compositor shows the partial notice for it. The picture of a detail page is said by its name (`[picture: name]`); a terminal draws no image. The trusted layer (the frame with the program, the AI mark and the safe zone) is drawn last, above the client tree; a scene with a vault or door prompt is refused before any paint (`prompt-unsupported`) until there is input to answer it; the live loop over crossterm (`live::run`: raw mode, the alternate screen, mouse and key input to the host, `ctrl-c` detaches, the terminal is put back on every way out) is built and not yet run on a real terminal (see the CHECKLIST). The frame answered to the compositor is the text of the rows (`FrameFormat::Cells`); the coloured buffer is shown on the terminal.

A test row keeps the dependency tree free of Bevy, wgpu, winit and Blinc.

Written with AI help (Claude Sonnet 5.5); AI participation is named openly in this repository.

Working version, only lightly tested, may change.
