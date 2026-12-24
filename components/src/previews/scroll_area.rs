use crate::ui::{scroll_area::ScrollArea, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let versions = (1..=20)
            .rev()
            .map(|minor| Text::new(format!("Version 1.{minor}")).style(Theme::text(theme.foreground)));
        let list = Column::new(versions)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0);
        Container::new()
            .width(240.0)
            .height(200.0)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ScrollArea::new(list).always_visible())
            .into()
    })
    .into()
}
