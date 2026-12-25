use crate::ui::{clipboard::Clipboard, fluid::copy_field::CopyField};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let clipboard = Clipboard::of(context);
        let field = CopyField::new(
            "Invite link",
            "https://example.com/join/7f3k",
            move |text| clipboard.write(text),
        );
        SizedBox::new().width(320.0).child(field).into()
    })
    .into()
}
