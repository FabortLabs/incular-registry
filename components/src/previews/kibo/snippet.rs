use crate::ui::{clipboard::Clipboard, kibo::snippet::Snippet};
use incular::prelude::*;

pub fn preview() -> Widget {
    let selected = Signal::new(0);
    Builder::new(move |context| {
        let clipboard = Clipboard::of(context);
        let commands = [
            ("Cargo", "cargo install incular-cli"),
            ("Binary", "cargo binstall incular-cli"),
        ];
        Snippet::new(selected.clone(), commands, move |text| {
            clipboard.write(text)
        })
        .into()
    })
    .into()
}
