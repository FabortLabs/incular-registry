use crate::ui::diceui::key_value::KeyValue;
use incular::prelude::*;

/// Paste a whole `.env` file into a name.
pub fn preview() -> Widget {
    let pairs = [("HOST", "127.0.0.1"), ("PORT", "8080")];
    let list = KeyValue::new("Variable", pairs);
    SizedBox::new().width(420.0).child(list).into()
}

/// The same name twice
pub fn twice() -> Widget {
    let pairs = [("Accept", "text/html"), ("Accept", "image/png")];
    let list = KeyValue::new("Header", pairs).most(4);
    SizedBox::new().width(420.0).child(list).into()
}
