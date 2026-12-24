use crate::ui::toggle_group::{ToggleGroup, ToggleItem};
use incular::prelude::*;

pub fn preview() -> Widget {
    let alignment = Signal::new(Some("left"));
    let style = Signal::new(vec!["bold", "underline"]);
    Column::new([
        Widget::from(ToggleGroup::single(
            "Alignment",
            alignment,
            [
                ToggleItem::new("left", "Left"),
                ToggleItem::new("center", "Center"),
                ToggleItem::new("right", "Right"),
            ],
        )),
        ToggleGroup::multiple(
            "Style",
            style,
            [
                ToggleItem::new("bold", "Bold"),
                ToggleItem::new("italic", "Italic"),
                ToggleItem::new("underline", "Underline"),
            ],
        )
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
