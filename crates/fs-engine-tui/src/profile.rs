//! The engine profile of the terminal engine, read from its data file.
//!
//! Pattern: Adapter – `data/engine-profile.toml` (yes or no per capability word, the required tokens) is read by the one reader of
//! the theme crate and checked by the contract's `EngineProfile`; the engine holds no capability in code.

use fs_core_engine_contract::EngineProfile;
use fs_core_engine_theme::read_engine_profile;

/// The data of the profile.
const PROFILE: &str = include_str!("../data/engine-profile.toml");

/// The profile of the engine.
///
/// # Panics
/// Never: the data file is read by a test.
#[must_use]
pub fn engine_profile() -> EngineProfile {
    read_engine_profile(PROFILE).expect("the profile of the engine reads")
}
