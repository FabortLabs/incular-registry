use crate::ui::{
    kokonutui::dot_field::DotField,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::from(Builder::new(|context: &BuildContext<'_>| {
        let words =
            Text::new("Move over the dots").style(Theme::label(Theme::of(context).foreground));
        field(DotField::new(), Center::new(words).into())
    }))
}

/// Colour and gap
pub fn color() -> Widget {
    let dots = DotField::new()
        .color(hex(0x00a8_55f7))
        .gap(11.0)
        .reach(130.0);
    field(dots, SizedBox::shrink().into())
}

fn field(dots: DotField, over: Widget) -> Widget {
    let layers = [
        Positioned::fill(dots),
        Positioned::fill(IgnorePointer::new(over)),
    ];
    SizedBox::new()
        .width(420.0)
        .height(240.0)
        .child(Stack::new(layers))
        .into()
}
