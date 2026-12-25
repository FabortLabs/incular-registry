use crate::ui::{
    eightbit::{pixel::words, tabs::Tabs},
    theme::Theme,
};
use incular::prelude::*;

fn page(text: &'static str) -> Widget {
    Builder::new(move |context| words(text, Theme::of(context).foreground, 13.0).into()).into()
}

pub fn preview() -> Widget {
    Tabs::new("Book", Signal::new(0))
        .tab("Map", || page("Two rooms are still dark."))
        .tab("Beasts", || page("Bat, slime, angry goose."))
        .tab("Spells", || page("Spark. Costs 4 mana."))
        .into()
}
