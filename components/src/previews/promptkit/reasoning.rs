use crate::ui::promptkit::reasoning::Reasoning;
use incular::prelude::*;

pub fn preview() -> Widget {
    let so_far = "The invoice is dated the 3rd and terms are 30 days, so it is \
        due on the 2nd of next month. That is a Sunday, which moves it to";
    SizedBox::new()
        .width(360.0)
        .child(Reasoning::new(so_far, true).title("Working out the date"))
        .into()
}
