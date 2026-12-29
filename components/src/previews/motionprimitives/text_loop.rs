use crate::ui::{motionprimitives::text_loop::TextLoop, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    sentence(|words| words)
}

/// Turning
pub fn turning() -> Widget {
    sentence(TextLoop::turning)
}

fn sentence(change: fn(TextLoop) -> TextLoop) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground).font_size(20.0);
        let words = ["walkers", "sailors", "climbers", "cyclists"];
        let words = words.map(|word| Text::new(word).style(style.clone()));
        let start = Text::new("Maps for").style(style);
        Row::new([Widget::from(start), change(TextLoop::new(words)).into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
    })
    .into()
}
