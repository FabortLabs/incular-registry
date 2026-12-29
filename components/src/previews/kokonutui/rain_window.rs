use crate::ui::{
    drawing::{fade, scatter},
    kokonutui::rain_window::RainWindow,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient, RadialGradient},
    prelude::*,
};

/// Street lights at night.
fn street(canvas: &mut Canvas, size: Size) {
    const LIGHTS: [u32; 5] = [0xfb_bf_24, 0xf8_71_71, 0x60_a5_fa, 0xfd_e6_8a, 0x34_d3_99];
    let all = Rect::from_origin_size(Offset::ZERO, size);
    let sky = [0x0b_12_20, 0x1e_29_3b, 0x0f_17_2a].map(hex);
    let foot = Offset::new(0.0, size.height);
    let sky = LinearGradient::new(Offset::ZERO, foot, GradientStops::even(&sky));
    canvas.draw_rect(all, &Paint::new().brush(sky));
    for (index, light) in (0_u16..).zip(LIGHTS.iter().cycle().take(15)) {
        let [x, y, wide] = [0, 1, 2].map(|part| scatter(index * 3 + part));
        let at = Offset::new(x * size.width, y.mul_add(0.5, 0.35) * size.height);
        let radius = wide.mul_add(0.05, 0.03) * size.width;
        let glow = [0.9, 0.75, 0.0].map(|light_part| fade(hex(*light), light_part));
        let glow = RadialGradient::new(at, radius, GradientStops::even(&glow));
        canvas.draw_circle(at, radius, &Paint::new().brush(glow));
    }
}

/// Evening
pub fn preview() -> Widget {
    let words = Text::new("Wipe the window").style(Theme::title(Color::WHITE).font_size(28.0));
    let words = IgnorePointer::new(Center::new(words));
    let window = RainWindow::new(street, words);
    SizedBox::new().height(320.0).child(window).into()
}

/// Downpour
pub fn downpour() -> Widget {
    let window = RainWindow::new(street, SizedBox::shrink())
        .rain(1.0)
        .fog(0.25);
    SizedBox::new().height(320.0).child(window).into()
}
