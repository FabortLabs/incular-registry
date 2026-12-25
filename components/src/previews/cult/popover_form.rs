use crate::ui::cult::popover_form::PopoverForm;
use incular::prelude::*;

pub fn preview() -> Widget {
    PopoverForm::new("Feedback", |_text| {
        // Send it here.
    })
    .into()
}
