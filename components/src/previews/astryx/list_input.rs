use crate::ui::astryx::list_input::{Field, Fields, ListInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let rows = [["Flour", "500 g"], ["Pears", "3"], ["Butter", "120 g"]];
    let rows = Signal::new(rows.map(Fields::new).to_vec());
    let fields = [Field::new("Name", 2), Field::new("Amount", 1)];
    let list = ListInput::new("Ingredients", "ingredient", fields, rows).most(6);
    SizedBox::new().width(420.0).child(list).into()
}
