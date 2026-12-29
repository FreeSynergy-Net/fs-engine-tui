//! The engine profile of the terminal engine, read from its data file.
//!
//! Pattern: Adapter – `data/engine-profile.toml` (yes or no per capability word, the required tokens) is parsed with the foreign TOML
//! reader and checked by the contract's `EngineProfile`; the engine holds no capability in code.

use fs_core_engine_contract::EngineProfile;

/// The data of the profile.
const PROFILE: &str = include_str!("../data/engine-profile.toml");

/// The profile of the engine.
///
/// # Panics
/// Never: the data file is read by a test.
#[must_use]
pub fn engine_profile() -> EngineProfile {
    read(PROFILE).expect("the profile of the engine reads")
}

fn read(text: &str) -> Option<EngineProfile> {
    let table: toml::Table = text.parse().ok()?;
    let capabilities: Vec<(&str, &str)> = table
        .get("capabilities")?
        .as_table()?
        .iter()
        .map(|(word, value)| Some((word.as_str(), value.as_str()?)))
        .collect::<Option<_>>()?;
    let required: Vec<&str> = table
        .get("tokens")?
        .get("required")?
        .as_array()?
        .iter()
        .map(toml::Value::as_str)
        .collect::<Option<_>>()?;
    EngineProfile::from_pairs(capabilities, required).ok()
}
