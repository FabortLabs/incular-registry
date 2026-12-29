use crate::ui::{
    kokonutui::curtain::Curtain,
    theme::{Theme, hex},
};
use incular::prelude::*;

fn words(text: &'static str, color: Option<Color>) -> Widget {
    Builder::new(move |context| {
        let color = color.unwrap_or_else(|| Theme::of(context).foreground);
        let words = Text::new(text).style(Theme::title(color).font_size(30.0));
        IgnorePointer::new(Center::new(words)).into()
    })
    .into()
}

/// Linen
pub fn preview() -> Widget {
    let curtain = Curtain::new(words("Brush past it", None));
    SizedBox::new().height(320.0).child(curtain).into()
}

/// Velvet
pub fn velvet() -> Widget {
    let curtain = Curtain::new(words("The show starts at eight", Some(Color::WHITE)))
        .colors(hex(0xe1_1d_48), hex(0x3f_06_12))
        .pleat(34.0)
        .wind(0.5);
    SizedBox::new().height(320.0).child(curtain).into()
}
