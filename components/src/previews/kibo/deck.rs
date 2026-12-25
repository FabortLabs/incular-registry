use crate::ui::{
    button::{Button, ButtonVariant},
    kibo::deck::Deck,
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let colors = [
        ("Sunrise", hex(0xfb_70_15)),
        ("Meadow", hex(0x16_a3_4a)),
        ("Harbour", hex(0x25_63_eb)),
        ("Dusk", hex(0x93_33_ea)),
        ("Embers", hex(0xdc_26_26)),
    ];
    let cards = colors.map(|(name, color)| {
        let name = Text::new(name).style(TextStyle::new().font_size(20.0).color(Color::WHITE));
        Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(16.0)),
            )
            .child(name)
    });
    let top = Signal::new(0);
    let again = top.clone();
    let again = Button::new("Start again")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            again.set(0);
        });
    Deck::new("Places", Size::new(220.0, 220.0), cards, top)
        .empty(Center::new(again))
        .into()
}
