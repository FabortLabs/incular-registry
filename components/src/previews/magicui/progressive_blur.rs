use crate::ui::{
    magicui::progressive_blur::ProgressiveBlur, scroll_area::ScrollArea, theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let lines = Builder::new(|context| {
        let style = Theme::text(Theme::of(context).foreground);
        let line = |number: u8| Text::new(format!("Line {number} of many")).style(style.clone());
        Column::new((1..=30).map(line))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(10.0)
            .into()
    });
    ProgressiveBlur::new(ScrollArea::new(lines))
        .height(120.0)
        .into()
}
