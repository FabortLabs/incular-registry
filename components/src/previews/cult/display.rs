use crate::ui::{
    cult::display::Display,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(320.0, 180.0),
        GradientStops::even(&[hex(0x1e_1b_4b), hex(0x7e_22_ce), hex(0xf9_a8_d4)]),
    );
    let text = Text::new("Good evening").style(Theme::title(Color::WHITE).font_size(24.0));
    let screen = Container::new()
        .decoration(BoxDecoration::new().gradient(light))
        .child(Center::new(text));
    Display::new(screen).into()
}
