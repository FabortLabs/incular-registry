use crate::ui::{magicui::tweet_card::TweetCard, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let post = TweetCard::new(
        "Ada Lovelace",
        "ada",
        "The engine weaves patterns of numbers just as the loom weaves flowers and leaves.",
        "12 June 2026",
    )
    .verified(true)
    .likes(1843);
    SizedBox::new().width(360.0).child(post).into()
}

/// With a picture
pub fn picture() -> Widget {
    let picture = Container::new().height(160.0).color(hex(0xf5_9e_0b));
    let post = TweetCard::new(
        "Grace Hopper",
        "grace",
        "Found the bug.",
        "9 September 2026",
    )
    .picture(picture);
    SizedBox::new().width(360.0).child(post).into()
}
