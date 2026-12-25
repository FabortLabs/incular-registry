use crate::ui::{
    icon::{Glyph, icon},
    toggle_group::{ToggleGroup, ToggleItem},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let alignment = Signal::new(Some("left"));
    ToggleGroup::single(
        "Alignment",
        alignment,
        [
            ToggleItem::new("left", "Left"),
            ToggleItem::new("center", "Center"),
            ToggleItem::new("right", "Right"),
        ],
    )
    .into()
}

/// Several at once
pub fn multiple() -> Widget {
    let style = Signal::new(vec!["bold", "underline"]);
    ToggleGroup::multiple(
        "Style",
        style,
        [
            ToggleItem::new("bold", "Bold"),
            ToggleItem::new("italic", "Italic"),
            ToggleItem::new("underline", "Underline"),
        ],
    )
    .into()
}

/// Icons
pub fn icons() -> Widget {
    ToggleGroup::single(
        "Appearance",
        Signal::new(Some("sun")),
        [
            ToggleItem::icon("sun", "Light", |color| icon(Glyph::Sun, 16.0, color)),
            ToggleItem::icon("moon", "Dark", |color| icon(Glyph::Moon, 16.0, color)),
        ],
    )
    .into()
}

/// Disabled
pub fn disabled() -> Widget {
    ToggleGroup::single(
        "Speed",
        Signal::new(Some(1)),
        [
            ToggleItem::new(1, "Normal"),
            ToggleItem::new(2, "Fast").enabled(false),
        ],
    )
    .into()
}
