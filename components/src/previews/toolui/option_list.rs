use crate::ui::toolui::{choices::Answer, option_list::OptionList};
use incular::prelude::*;

pub fn preview() -> Widget {
    let answers = [
        Answer::new("Train").description("4 hours, one change"),
        Answer::new("Bus").description("6 hours, no change"),
        Answer::new("Plane").description("1 hour, and the way to the airport"),
    ];
    let list = OptionList::new("How would you like to travel?", Signal::new(None), answers)
        .on_confirm(|_places| {});
    SizedBox::new().width(400.0).child(list).into()
}

/// Several answers
pub fn several() -> Widget {
    let answers = ["Milk", "Bread", "Apples"].map(Answer::new);
    let list = OptionList::new("What do we need?", Signal::new(None), answers).several();
    SizedBox::new().width(400.0).child(list).into()
}
