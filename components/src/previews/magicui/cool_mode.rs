use crate::ui::{
    button::Button, icons::lucide, magicui::cool_mode::CoolMode, theme::hex, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let colors = [hex(0xef_44_44), hex(0xf5_9e_0b), hex(0x3b_82_f6)];
    let button = Button::new("Press me").on_press(|| {});
    CoolMode::new(button, move |index| {
        let color = colors[usize::from(index % 3)];
        vector(lucide::ROCKET, 24.0, color)
    })
    .into()
}
