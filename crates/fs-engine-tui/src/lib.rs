//! `fs-engine-tui`: the terminal engine of the compositor. It implements `EngineDraw` of `fs-core-engine` and draws a checked scene
//! into a grid of character cells (a `ratatui` buffer): no GPU, no graphics library, no window system. Geometry is counted in CELLS, lengths
//! of the theme are cells, and the radius of a theme is declared as not shown.
//!
//! The trusted layer (frame with the program identity, the AI mark, the safe zone, the vault and door prompt) is drawn LAST, above the whole
//! client tree, by painters that no client block name can reach.
//!
//! The colours come from the tokens of a theme (`Palette`), as truecolor where the terminal says it can, else 256 or 16 colours
//! (`ColourDepth`). A cue never rests on colour alone: a selected line has a mark, a disabled one is struck through, a problem has a mark.
//! The frame answered to the compositor is the text of the rows (`FrameFormat::Cells`); the coloured buffer is read by the live host
//! through [`TuiEngine::buffer`].
//!
//! Pattern: Adapter (a ratatui buffer behind the engine draw port) with a Strategy for the colour depth.
//!
//! Written with AI help (Claude Sonnet 5.5); AI participation is named openly in this repository.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod area;
mod clean;
mod colour;
pub mod detail_page;
mod engine;
pub mod form_field;
mod input;
mod live;
mod paint;
mod palette;
mod profile;
pub mod search_field;
mod table;
mod trusted;

pub use clean::{fit as fit_text, text as clean_text};
pub use colour::ColourDepth;
pub use engine::{BLOCKS, TuiEngine};
pub use input::{key_input, key_name, mouse_input};
pub use live::run;
pub use palette::Palette;
pub use profile::engine_profile;
