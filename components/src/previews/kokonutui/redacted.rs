use crate::ui::kokonutui::redacted::{Part, Redacted};
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = Redacted::new([
        Part::plain("Please send the parcel to"),
        Part::secret("name", "Noor Verhage"),
        Part::plain("at"),
        Part::secret("address", "8 Canal Street"),
        Part::plain("and write to"),
        Part::secret("email", "noor@example.com"),
        Part::plain("once it is on its way."),
    ]);
    SizedBox::new().width(360.0).child(text).into()
}
