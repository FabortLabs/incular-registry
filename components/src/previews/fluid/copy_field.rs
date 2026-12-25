use crate::ui::fluid::copy_field::CopyField;
use incular::prelude::*;

pub fn preview() -> Widget {
    let field = CopyField::new("Invite link", "https://example.com/join/7f3k", |_text| {
        // Write the text to the clipboard here.
        true
    });
    SizedBox::new().width(320.0).child(field).into()
}
