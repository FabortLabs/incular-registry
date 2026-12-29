use crate::ui::{
    cult::display::Display,
    icon::{Glyph, icon},
    motionprimitives::dock::{Dock, DockItem},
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

/// With a dock
pub fn dock() -> Widget {
    let item = |label: &str, glyph| {
        DockItem::new(label, move |color, size| icon(glyph, size, color), || {})
    };
    let dock = Dock::new(
        "Apps",
        [
            item("Files", Glyph::Folder),
            item("Music", Glyph::Volume),
            item("Films", Glyph::Play),
            item("Favourites", Glyph::Star),
        ],
    );
    let light = LinearGradient::new(
        Offset::ZERO,
        Offset::new(400.0, 225.0),
        GradientStops::even(&[hex(0x0c_4a_6e), hex(0x0e_a5_e9), hex(0xfd_e6_8a)]),
    );
    let desk = Align::new(Alignment::BOTTOM_CENTER, dock);
    let screen = Container::new()
        .padding(EdgeInsets::only(0.0, 0.0, 0.0, 8.0))
        .decoration(BoxDecoration::new().gradient(light))
        .child(desk);
    Display::new(screen).width(400.0).into()
}
