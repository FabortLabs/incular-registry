use crate::ui::eightbit::chapter_intro::ChapterIntro;
use incular::prelude::*;

pub fn preview() -> Widget {
    let intro = ChapterIntro::new(
        "Chapter 2",
        "The Salt Road",
        "The sea left long ago. Its ships are still here, and so is what sank them.",
    );
    SizedBox::new().height(260.0).child(intro).into()
}
