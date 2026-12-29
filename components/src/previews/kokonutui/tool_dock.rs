use crate::ui::{
    icon::{Glyph, icon},
    kokonutui::tool_dock::{DockEdge, DockTool, ToolDock},
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new("Draw".to_owned()),
                Signal::new(DockEdge::Bottom),
            )
        },
        |(picked, edge), context| {
            let theme = Theme::of(context);
            let hint = Text::new(format!("{} is picked", picked.get()))
                .style(Theme::text(theme.muted_foreground));
            let canvas = Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(16.0)),
                )
                .child(hint);
            let drawn = |glyph| move |color| mark(glyph, 18.0, color);
            let arrow = |name: &str, glyph| DockTool::new(name, drawn(glyph));
            let dock = ToolDock::new("Tools", picked.clone(), edge.clone(), canvas)
                .tool(DockTool::new("Draw", drawn(Mark::Pencil)).key(Code::KeyP, "P"))
                .group([
                    arrow("Arrow right", Mark::ArrowRight).key(Code::KeyA, "A"),
                    arrow("Arrow up", Mark::ArrowUp).key(Code::KeyU, "U"),
                    arrow("Arrow down", Mark::ArrowDown),
                ])
                .tool(
                    DockTool::new("Star", |color| icon(Glyph::Star, 18.0, color))
                        .key(Code::KeyS, "S"),
                )
                .tool(DockTool::new("Pin", drawn(Mark::Pin)).key(Code::KeyC, "C"))
                .tool(DockTool::new("Erase", drawn(Mark::Trash)).key(Code::KeyE, "E"));
            SizedBox::new().height(340.0).child(dock).into()
        },
    )
}
