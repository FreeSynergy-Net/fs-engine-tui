//! Row: the terminal engine has no graphics stack in its dependency tree: no Bevy, no wgpu, no window system, no Blinc. A user with no GPU
//! must be able to run it; a dependency that pulls one in turns this row red.
//!
//! Pattern: Tree scan (the package names of the resolved lock file); mutant: add `wgpu` to `[dependencies]` -> red.

use std::fs;

/// Crates that mean a graphics stack (the name itself or the name followed by `-` or `_`).
const FORBIDDEN: [&str; 9] = [
    "bevy",
    "wgpu",
    "winit",
    "blinc",
    "vulkano",
    "ash",
    "glutin",
    "softbuffer",
    "skia",
];

fn forbidden(name: &str) -> bool {
    FORBIDDEN.iter().any(|f| {
        name == *f || name.starts_with(&format!("{f}-")) || name.starts_with(&format!("{f}_"))
    })
}

#[test]
fn the_dependency_tree_holds_no_graphics_stack() {
    let lock = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock");
    let text = fs::read_to_string(lock).expect("the lock file of the workspace");
    assert!(
        text.contains("name = \"fs-engine-tui\""),
        "the lock names this crate"
    );
    let mut found: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .filter(|name| forbidden(name))
        .collect();
    found.sort_unstable();
    found.dedup();
    assert_eq!(found, Vec::<&str>::new(), "a graphics crate is in the tree");
}

#[test]
fn the_names_of_the_graphics_stacks_are_recognised() {
    for name in [
        "bevy",
        "bevy_render",
        "wgpu",
        "wgpu-hal",
        "winit",
        "blinc_gpu",
        "ash",
    ] {
        assert!(forbidden(name), "{name}");
    }
    for name in ["ratatui", "ashpd", "crossterm", "washer"] {
        assert!(!forbidden(name), "{name}");
    }
}
