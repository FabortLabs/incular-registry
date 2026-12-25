use crate::ui::neobrutalism::radio_group::RadioGroup;
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = ["Small", "Medium", "Much too large"];
    RadioGroup::new("Size", Signal::new(Some(1)), options).into()
}
