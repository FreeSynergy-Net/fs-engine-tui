//! The colour depth of a terminal and the nearest colour at each depth.
//!
//! Pattern: Strategy – one function per depth; the depth is read once from the environment (`COLORTERM`, `TERM`) or given by the caller.

use ratatui::style::Color;

/// How many colours the terminal can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourDepth {
    /// 24 bit colour.
    TrueColour,
    /// The 256 colour palette.
    Indexed256,
    /// The 16 ANSI colours.
    Ansi16,
}

/// The 16 ANSI colours with the usual red, green, blue of a terminal.
const ANSI: [(Color, [u8; 3]); 16] = [
    (Color::Black, [0, 0, 0]),
    (Color::Red, [128, 0, 0]),
    (Color::Green, [0, 128, 0]),
    (Color::Yellow, [128, 128, 0]),
    (Color::Blue, [0, 0, 128]),
    (Color::Magenta, [128, 0, 128]),
    (Color::Cyan, [0, 128, 128]),
    (Color::Gray, [192, 192, 192]),
    (Color::DarkGray, [128, 128, 128]),
    (Color::LightRed, [255, 0, 0]),
    (Color::LightGreen, [0, 255, 0]),
    (Color::LightYellow, [255, 255, 0]),
    (Color::LightBlue, [0, 0, 255]),
    (Color::LightMagenta, [255, 0, 255]),
    (Color::LightCyan, [0, 255, 255]),
    (Color::White, [255, 255, 255]),
];

impl ColourDepth {
    /// The depth the given environment values say: `colorterm` is `truecolor` or `24bit` for 24 bit, a `term` with `256color` is 256, else 16.
    #[must_use]
    pub fn from_words(colorterm: Option<&str>, term: Option<&str>) -> Self {
        if matches!(colorterm, Some("truecolor" | "24bit")) {
            Self::TrueColour
        } else if term.is_some_and(|t| t.contains("256color")) {
            Self::Indexed256
        } else {
            Self::Ansi16
        }
    }

    /// The depth of this process's terminal (`COLORTERM` and `TERM`).
    #[must_use]
    pub fn from_environment() -> Self {
        let colorterm = std::env::var("COLORTERM").ok();
        let term = std::env::var("TERM").ok();
        Self::from_words(colorterm.as_deref(), term.as_deref())
    }

    /// The colour of `rgb` at this depth (the alpha of a token is not shown by a terminal).
    #[must_use]
    pub fn colour(self, rgb: [u8; 3]) -> Color {
        match self {
            Self::TrueColour => Color::Rgb(rgb[0], rgb[1], rgb[2]),
            Self::Indexed256 => Color::Indexed(indexed(rgb)),
            Self::Ansi16 => nearest_ansi(rgb),
        }
    }
}

/// The index in the 256 palette: the grey ramp for a grey, else the 6x6x6 cube.
fn indexed(rgb: [u8; 3]) -> u8 {
    let [r, g, b] = rgb;
    if r == g && g == b {
        return match r {
            0..=7 => 16,
            248..=255 => 231,
            grey => 232 + (grey - 8) / 10,
        };
    }
    let step = |c: u8| (u16::from(c) * 5 + 127) / 255;
    let index = 16 + 36 * step(r) + 6 * step(g) + step(b);
    u8::try_from(index).unwrap_or(231)
}

fn nearest_ansi(rgb: [u8; 3]) -> Color {
    let distance = |other: [u8; 3]| -> u32 {
        rgb.iter()
            .zip(other)
            .map(|(a, b)| u32::from(a.abs_diff(b)).pow(2))
            .sum()
    };
    ANSI.iter()
        .min_by_key(|(_, value)| distance(*value))
        .map_or(Color::Reset, |(color, _)| *color)
}
