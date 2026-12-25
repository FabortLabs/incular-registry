use crate::ui::{aspect_ratio::AspectRatio, theme::Theme};
use incular::prelude::*;

fn picture(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .color(theme.muted)
            .alignment(Alignment::CENTER)
            .child(Text::new(text).style(Theme::label(theme.muted_foreground)))
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    AspectRatio::new(16.0 / 9.0, picture("16:9")).into()
}

/// Square
pub fn square() -> Widget {
    let square = AspectRatio::new(1.0, picture("1:1"));
    SizedBox::new().width(180.0).child(square).into()
}

/// Portrait
pub fn portrait() -> Widget {
    let portrait = AspectRatio::new(9.0 / 16.0, picture("9:16"));
    SizedBox::new().width(140.0).child(portrait).into()
}
