use crate::ui::autocomplete::Autocomplete;
use incular::prelude::*;

pub fn preview() -> Widget {
    let city = TextEditingController::new();
    let cities = ["Amsterdam", "Bratislava", "Lisbon", "Madrid", "Warsaw"];
    let field = Autocomplete::new("City", city, cities).placeholder("Where to?");
    SizedBox::new().width(240.0).child(field).into()
}
