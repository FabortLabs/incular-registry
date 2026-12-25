use crate::ui::{magicui::scroll_progress::ScrollProgress, scroll_area::ScrollArea, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, context| {
        let style = Theme::text(Theme::of(context).foreground);
        let line = |number: u8| Text::new(format!("Line {number} of many")).style(style.clone());
        let lines = Column::new((1..=40).map(line))
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0);
        let page = ScrollArea::new(lines).controller(scroll.clone());
        Column::new([
            Widget::from(ScrollProgress::new(scroll.clone()).height(4.0)),
            SizedBox::new().height(240.0).child(page).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .into()
    })
}
