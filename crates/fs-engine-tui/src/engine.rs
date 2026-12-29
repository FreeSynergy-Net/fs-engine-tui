//! The engine: the draw port over a grid of cells, one buffer per draw target.
//!
//! Pattern: Port implementation (`EngineDraw`) with a Registry of buffers keyed by the target. The scene is checked by the caller
//! (`CheckedScene`); the engine refuses a block it cannot draw and a look it does not have BEFORE it paints, so nothing is half drawn. The
//! trusted layer is drawn last, above the client tree (`trusted`).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine_contract::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, LookName, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, TrustedEvent,
    refuse,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::paint;
use crate::palette::Palette;

/// The blocks this engine draws, in the order of the table. A block not in it is refused as `block-unsupported`, so the compositor shows
/// the partial notice for it.
pub const BLOCKS: [&str; 11] = [
    "app-window",
    "detail-page",
    "empty-state",
    "item",
    "list",
    "partial-notice",
    "split",
    "status-line",
    "table",
    "text",
    "workbench",
];

/// The name of the one look this engine has: the palette it was made with.
const LOOK: &str = "default";

/// The largest side of a frame, in cells.
const MAX_SIDE: u32 = 1024;

/// The terminal engine.
#[derive(Debug)]
pub struct TuiEngine {
    palette: Palette,
    buffers: Mutex<HashMap<DrawTarget, Buffer>>,
    latest: Mutex<Option<DrawTarget>>,
}

impl TuiEngine {
    /// An engine that paints with `palette`.
    #[must_use]
    pub fn new(palette: Palette) -> Self {
        Self {
            palette,
            buffers: Mutex::new(HashMap::new()),
            latest: Mutex::new(None),
        }
    }

    /// The coloured buffer last drawn for `target` (the live host puts it on the terminal), if any.
    #[must_use]
    pub fn buffer(&self, target: DrawTarget) -> Option<Buffer> {
        self.lock().get(&target).cloned()
    }

    /// The target drawn last (the one window of a terminal), if any.
    #[must_use]
    pub fn latest(&self) -> Option<DrawTarget> {
        *self
            .latest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<DrawTarget, Buffer>> {
        self.buffers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn first_unsupported(node: &Node) -> Option<&str> {
    if !BLOCKS.contains(&node.block.as_str()) {
        return Some(node.block.as_str());
    }
    node.slots
        .iter()
        .flat_map(|slot| node.list_slot(slot.name.as_str()))
        .chain(&node.children)
        .find_map(first_unsupported)
}

/// The text of the rows of a buffer, one line per row, no colour, no trailing space.
fn rows(buffer: &Buffer) -> String {
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .filter_map(|x| buffer.cell((x, y)).map(ratatui::buffer::Cell::symbol))
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl EngineDraw for TuiEngine {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: BLOCKS
                .iter()
                .map(|b| BlockName::parse(b).expect("a block name"))
                .collect(),
            max_size: MaxSize {
                width: MAX_SIDE,
                height: MAX_SIDE,
            },
            formats: vec![FrameFormat::Cells],
            looks: vec![LookName::parse(LOOK).expect("a look name")],
            profile: crate::profile::engine_profile(),
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let scene = scene.scene();
        self.capabilities().check_look(scene)?;
        // no input yet: a prompt could not be answered, and it must not be shown nowhere while the compositor thinks it is shown
        if scene.trusted.prompt().is_some() {
            return Err(refuse(SceneCode::PromptUnsupported));
        }
        if let Some(block) = first_unsupported(&scene.root) {
            return Err(refuse(SceneCode::BlockUnsupported).with_text("block", block));
        }
        let geometry = scene.root.geometry;
        let side =
            |origin: i32, extent: u32| u32::try_from(origin).unwrap_or(0).saturating_add(extent);
        let (width, height) = (
            side(geometry.x(), geometry.width()),
            side(geometry.y(), geometry.height()),
        );
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(refuse(SceneCode::SizeUnsupported)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height)));
        }
        let area = Rect::new(
            0,
            0,
            u16::try_from(width).unwrap_or(u16::MAX),
            u16::try_from(height).unwrap_or(u16::MAX),
        );
        let mut buffer = Buffer::empty(area);
        paint::scene(&mut buffer, scene, &self.palette);
        let frame = Frame {
            format: FrameFormat::Cells,
            width: geometry.width(),
            height: geometry.height(),
            bytes: rows(&buffer).into_bytes(),
        };
        self.lock().insert(target, buffer);
        *self
            .latest
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(target);
        Ok(frame)
    }

    fn deliver_client(&self, _target: DrawTarget) -> Vec<SceneEvent> {
        Vec::new()
    }

    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience == ConnectionAudience::Compositor {
            Ok(Vec::new())
        } else {
            Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience))
        }
    }

    fn forget(&self, target: DrawTarget) {
        self.lock().remove(&target);
    }
}
