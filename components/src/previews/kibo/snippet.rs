use crate::ui::kibo::snippet::Snippet;
use incular::prelude::*;

pub fn preview() -> Widget {
    let selected = Signal::new(0);
    let commands = [
        ("Cargo", "cargo install incular-cli"),
        ("Binary", "cargo binstall incular-cli"),
    ];
    // Hand the text to your app's clipboard here.
    Snippet::new(selected, commands, |_text| {}).into()
}
