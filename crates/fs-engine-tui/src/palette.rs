//! The colours of a theme as the terminal shows them.
//!
//! Pattern: Adapter – the tokens of a theme (data of the contract) in, ratatui colours at one colour depth out. The engine adds no colour of
//! its own: a token set that lacks a token is refused as `look-unsupported`. The lengths of a theme are cells in a terminal and the radius
//! is not shown; the tokens `space-*` and `radius` are read and not drawn (declared, not silently dropped).

use fs_core_engine_contract::{SceneCode, SceneRefusal, Token, TokenSet, TokenValue, refuse};
use ratatui::style::Color;

use crate::colour::ColourDepth;

/// The colours the painters use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The page behind everything.
    pub page: Color,
    /// A surface.
    pub surface: Color,
    /// A bar.
    pub bar: Color,
    /// A line.
    pub line: Color,
    /// The text.
    pub ink: Color,
    /// The quiet text.
    pub ink_dim: Color,
    /// The chosen thing.
    pub accent: Color,
    /// The text on the accent.
    pub accent_ink: Color,
    /// A problem.
    pub problem: Color,
    /// The text of a problem.
    pub problem_ink: Color,
    /// A title.
    pub title: Color,
}

impl Palette {
    /// The palette of `tokens` at `depth`.
    ///
    /// # Errors
    /// `look-unsupported` (with `look`) when the theme lacks a colour token.
    pub fn from_tokens(
        look: &str,
        tokens: &TokenSet,
        depth: ColourDepth,
    ) -> Result<Self, SceneRefusal> {
        let colour = |token: Token| match tokens.get(token) {
            Some(TokenValue::Colour([r, g, b, _])) => Ok(depth.colour([r, g, b])),
            _ => Err(refuse(SceneCode::LookUnsupported).with_text("look", look)),
        };
        Ok(Self {
            page: colour(Token::Page)?,
            surface: colour(Token::Surface)?,
            bar: colour(Token::Bar)?,
            line: colour(Token::Line)?,
            ink: colour(Token::Ink)?,
            ink_dim: colour(Token::InkDim)?,
            accent: colour(Token::Accent)?,
            accent_ink: colour(Token::AccentInk)?,
            problem: colour(Token::Problem)?,
            problem_ink: colour(Token::ProblemInk)?,
            title: colour(Token::Title)?,
        })
    }
}
