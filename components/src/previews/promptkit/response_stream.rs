use crate::ui::promptkit::response_stream::{Appearance, ResponseStream};
use incular::prelude::*;

pub fn preview() -> Widget {
    let answer = ResponseStream::new("This answer is typed, one letter after the other.");
    SizedBox::new().width(360.0).child(answer).into()
}

/// Fade
pub fn fade() -> Widget {
    let answer = ResponseStream::new(
        "This one fades in word by word. No word jumps to the next line on the way.",
    )
    .appearance(Appearance::Fade);
    SizedBox::new().width(360.0).child(answer).into()
}
