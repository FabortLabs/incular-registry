use crate::ui::{
    button::{Button, ButtonVariant},
    ncdai::golden_hero::GoldenHero,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let hero = GoldenHero::new(
        "Plan. Build. Ship.",
        "A small studio that turns your ideas into careful software, from the first sketch \
         to the last fix.",
    )
    .actions([
        Button::new("Start a project"),
        Button::new("Learn more").variant(ButtonVariant::Outline),
    ]);
    // As it is in a window, made smaller to fit here.
    FittedBox::new(SizedBox::new().width(820.0).child(hero)).into()
}
