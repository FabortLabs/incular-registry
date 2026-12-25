use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    motionprimitives::toolbar_expandable::{Tool, ToolbarExpandable},
    theme::Theme,
};
use incular::prelude::*;

fn tool(label: &str, glyph: Glyph, text: &'static str, action: &'static str) -> Tool {
    Tool::new(
        label,
        move |color| icon(glyph, 18.0, color),
        move || {
            Builder::new(move |context| {
                let style = Theme::text(Theme::of(context).card_foreground);
                Column::new([
                    Widget::from(Text::new(text).style(style)),
                    Button::new(action).variant(ButtonVariant::Outline).into(),
                ])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
            })
            .into()
        },
    )
}

pub fn preview() -> Widget {
    let open = Signal::new(None);
    let tools = [
        tool("Documents", Glyph::Folder, "3 files changed", "Open folder"),
        tool(
            "Messages",
            Glyph::File,
            "You have 3 new messages.",
            "View all",
        ),
        tool("Favourites", Glyph::Star, "Nothing starred yet", "Browse"),
        tool("Screens", Glyph::Monitor, "1 screen connected", "Arrange"),
    ];
    ToolbarExpandable::new("Workspace", open, tools).into()
}
