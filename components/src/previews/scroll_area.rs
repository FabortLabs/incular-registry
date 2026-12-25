use crate::ui::{avatar::Avatar, scroll_area::ScrollArea, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let versions = (1..=20).rev().map(|minor| {
            Text::new(format!("Version 1.{minor}")).style(Theme::text(theme.foreground))
        });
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

/// Horizontal
pub fn horizontal() -> Widget {
    let people = [
        "Ada",
        "Grace",
        "Alan",
        "Katherine",
        "Edsger",
        "Barbara",
        "Donald",
        "Radia",
    ];
    let row = Row::new(people.map(|name| Avatar::new(name).size(64.0)))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0);
    let area = ScrollArea::new(Padding::all(12.0, row))
        .horizontal()
        .always_visible();
    SizedBox::new()
        .width(320.0)
        .height(100.0)
        .child(area)
        .into()
}
