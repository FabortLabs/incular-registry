use crate::ui::diceui::editable::Editable;
use incular::prelude::*;

/// Press the text to change it.
pub fn preview() -> Widget {
    let title = Signal::new("Plans for the summer".to_owned());
    let editable = Editable::new("Title", title);
    SizedBox::new().width(280.0).child(editable).into()
}

/// Empty
pub fn empty() -> Widget {
    let editable =
        Editable::new("Nickname", Signal::new(String::new())).placeholder("Add a nickname");
    SizedBox::new().width(280.0).child(editable).into()
}
