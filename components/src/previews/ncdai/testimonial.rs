use crate::ui::ncdai::testimonial::Testimonial;
use incular::prelude::*;

fn example() -> Testimonial {
    Testimonial::new(
        "The components look right from the start, and because the code is ours we \
         never had to wait for a fix.",
        "Ada Moreau",
        "Design engineer at Fieldnote",
    )
    .verified()
}

pub fn preview() -> Widget {
    SizedBox::new().width(380.0).child(example()).into()
}

/// In a card
pub fn framed() -> Widget {
    let card = example().framed();
    SizedBox::new().width(380.0).child(card).into()
}

/// Light under the pointer
pub fn lit() -> Widget {
    let card = example().lit();
    SizedBox::new().width(380.0).child(card).into()
}
