use crate::ui::{ncdai::mobius_loop::MobiusLoop, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    MobiusLoop::new("Thinking").size(64.0).into()
}

/// Next to text
pub fn text() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).muted_foreground;
        let text = Text::new("Thinking it over").style(Theme::text(color));
        let ring = MobiusLoop::new("Thinking").size(20.0).color(color);
        Row::new([Widget::from(ring), text.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}
