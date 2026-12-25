use crate::ui::astryx::line_clamp::LineClamp;
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = "The house stood at the end of the pier for sixty years. Its keeper wrote down \
                every ship that passed, the weather, and what he had for supper. When the light \
                was turned off, the books went to the library in town, where anyone can read \
                them, and where most people only look for their own name.";
    SizedBox::new()
        .width(360.0)
        .child(LineClamp::new(text, 3))
        .into()
}

/// Short text
///
/// Without a button, because all of it fits.
pub fn short() -> Widget {
    let text = LineClamp::new("The pier closes at nine.", 3);
    SizedBox::new().width(360.0).child(text).into()
}
