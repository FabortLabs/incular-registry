use crate::ui::{ncdai::dot_grid_spotlight::DotGridSpotlight, theme::Theme};
use incular::prelude::*;

fn panel(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::title(Theme::of(context).foreground);
        let text = Center::new(Text::new(text).style(style));
        SizedBox::new().height(200.0).child(text).into()
    })
    .into()
}

pub fn preview() -> Widget {
    DotGridSpotlight::new(panel("Move the pointer here")).into()
}

/// In a colour
pub fn color() -> Widget {
    DotGridSpotlight::new(panel("In blue"))
        .light(Color::rgba(59, 130, 246, 255))
        .gap(16.0)
        .reach(180.0)
        .into()
}
