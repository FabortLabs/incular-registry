use crate::ui::promptkit::response_stream::{Appearance, ResponseStream};
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(
            Column::new([
                ResponseStream::new("This answer is typed, one letter after the other."),
                ResponseStream::new(
                    "This one fades in word by word. No word jumps to the next line \
                     on the way, because the room for it is there from the start.",
                )
                .appearance(Appearance::Fade),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(20.0),
        )
        .into()
}
