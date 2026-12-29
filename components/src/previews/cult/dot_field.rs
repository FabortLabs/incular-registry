use crate::ui::{
    cult::dot_field::DotField,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn words(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let words = Text::new(text).style(Theme::title(theme.foreground).font_size(28.0));
        IgnorePointer::new(Center::new(words)).into()
    })
    .into()
}

pub fn preview() -> Widget {
    let field = DotField::new(words("Move over the dots"));
    SizedBox::new().height(300.0).child(field).into()
}

/// Close dots
pub fn close() -> Widget {
    let field = DotField::new(words("A finer grid"))
        .gap(10.0)
        .dot(1.0)
        .wave(6.0, 110.0)
        .colors([0x25_63_eb, 0x06_b6_d4].map(hex));
    SizedBox::new().height(300.0).child(field).into()
}
