//! The painter of the block `avatar`: the round mark of a person or thing as its initials in brackets, with the presence as a word, and a
//! group of marks with the count of the rest.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`), over the values of the model of `fs-core-component`. The node carries
//! the text slots `name` and `presence` (one of online, away, busy, offline); a group node has the flag `group`, the list `people` (each such a
//! node) and the number `max`. A picture needs graphics: this engine draws the initials, always. The presence is a word after the mark, never a
//! colour alone, and the rest of a group is `+N` (no words of its own). Text goes through the output floor like every painter.

use fs_core_component::avatar::{Avatar, AvatarGroup, DEFAULT_SHOWN, Presence};
use fs_core_engine::Node;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::palette::Palette;

/// The marks around the initials.
const OPEN: &str = "(";
const CLOSE: &str = ")";

fn presence_of(word: &str) -> Option<Presence> {
    [
        Presence::Online,
        Presence::Away,
        Presence::Busy,
        Presence::Offline,
    ]
    .into_iter()
    .find(|presence| presence.word() == word)
}

fn avatar_of(node: &Node) -> Avatar {
    Avatar {
        key: String::new(),
        name: node.text_slot("name").unwrap_or("").to_owned(),
        picture: None,
        presence: node.text_slot("presence").and_then(presence_of),
    }
}

fn group_of(node: &Node) -> AvatarGroup {
    AvatarGroup {
        people: node.list_slot("people").iter().map(avatar_of).collect(),
        max: node
            .number_slot("max")
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(DEFAULT_SHOWN),
    }
}

/// The text of one mark: the initials in brackets, then the presence word when it is known.
pub fn mark_text(avatar: &Avatar) -> String {
    let mut text = format!("{OPEN}{}{CLOSE}", avatar.initials());
    if let Some(presence) = avatar.presence {
        text.push(' ');
        text.push_str(presence.word());
    }
    text
}

/// The text of a group: its marks side by side, then the count of the rest.
pub fn group_text(group: &AvatarGroup) -> String {
    let mut parts: Vec<String> = group.shown().iter().map(mark_text).collect();
    parts.extend(group.count_text());
    parts.join(" ")
}

/// Paints the avatar (or the group) of `node` into the first line of `area`.
pub fn paint(buffer: &mut Buffer, area: Rect, node: &Node, palette: &Palette) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let text = if node.flag_slot("group") {
        group_text(&group_of(node))
    } else {
        mark_text(&avatar_of(node))
    };
    let shown = crate::clean::fit(&crate::clean::text(&text), usize::from(area.width));
    buffer.set_string(area.x, area.y, shown, ink);
}
