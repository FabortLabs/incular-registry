use crate::ui::{
    fancy::vertical_cut_reveal::{Start, VerticalCutReveal},
    letters::Split,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    VerticalCutReveal::new("Good morning").into()
}

/// From the middle
pub fn center() -> Widget {
    VerticalCutReveal::new("From the middle")
        .start(Start::Center)
        .into()
}

/// From the end
pub fn last() -> Widget {
    VerticalCutReveal::new("From the end")
        .start(Start::Last)
        .into()
}

/// Downwards
pub fn downwards() -> Widget {
    VerticalCutReveal::new("From above").downwards().into()
}

/// By word
pub fn words() -> Widget {
    VerticalCutReveal::new("One word at a time")
        .split(Split::Words)
        .into()
}
