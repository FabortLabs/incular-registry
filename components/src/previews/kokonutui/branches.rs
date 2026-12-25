use crate::ui::{
    bubble::{Bubble, BubbleVariant},
    kokonutui::branches::Branches,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |current, _| {
            let answers = [
                "Call it Harbour.",
                "Call it Lantern: it shows the way, and it is short.",
                "Call it Fieldnotes.",
            ];
            let answers = answers.map(|text| Bubble::new(text).variant(BubbleVariant::Secondary));
            Branches::new("Answers", current.clone(), answers).into()
        },
    )
}
