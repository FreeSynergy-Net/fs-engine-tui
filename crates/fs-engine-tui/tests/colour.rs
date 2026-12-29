//! Tests: the colour depth is read from the two words of the environment, and a colour lands on the nearest colour of each depth.
//!
//! Pattern: Table of cases.

use fs_engine_tui::ColourDepth;
use ratatui::style::Color;

#[test]
fn the_depth_follows_colorterm_then_term() {
    assert_eq!(
        ColourDepth::from_words(Some("truecolor"), None),
        ColourDepth::TrueColour
    );
    assert_eq!(
        ColourDepth::from_words(Some("24bit"), Some("xterm")),
        ColourDepth::TrueColour
    );
    assert_eq!(
        ColourDepth::from_words(None, Some("xterm-256color")),
        ColourDepth::Indexed256
    );
    assert_eq!(
        ColourDepth::from_words(None, Some("linux")),
        ColourDepth::Ansi16
    );
    assert_eq!(ColourDepth::from_words(None, None), ColourDepth::Ansi16);
}

#[test]
fn truecolour_keeps_the_colour_and_the_lower_depths_take_the_nearest() {
    let blue = [0x12, 0x32, 0x6e];
    assert_eq!(
        ColourDepth::TrueColour.colour(blue),
        Color::Rgb(0x12, 0x32, 0x6e)
    );
    assert!(matches!(
        ColourDepth::Indexed256.colour(blue),
        Color::Indexed(16..=231)
    ));
    assert_eq!(ColourDepth::Ansi16.colour(blue), Color::Blue);
}

#[test]
fn a_grey_takes_the_grey_ramp_and_the_extremes_the_ends() {
    assert_eq!(
        ColourDepth::Indexed256.colour([0, 0, 0]),
        Color::Indexed(16)
    );
    assert_eq!(
        ColourDepth::Indexed256.colour([255, 255, 255]),
        Color::Indexed(231)
    );
    assert!(matches!(
        ColourDepth::Indexed256.colour([128, 128, 128]),
        Color::Indexed(232..=255)
    ));
    assert_eq!(ColourDepth::Ansi16.colour([255, 255, 255]), Color::White);
    assert_eq!(ColourDepth::Ansi16.colour([0, 0, 0]), Color::Black);
}
