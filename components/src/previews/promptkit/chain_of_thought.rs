use crate::ui::promptkit::chain_of_thought::{ChainOfThought, Thought};
use incular::prelude::*;

pub fn preview() -> Widget {
    let chain = ChainOfThought::new([
        Thought::new(
            "Understood the question",
            ["They want the fastest train that arrives before noon."],
        ),
        Thought::new(
            "Compared the trains",
            ["The 8:02 arrives at 10:47.", "The 9:15 arrives at 12:20."],
        )
        .open(true),
        Thought::new("Settled on the 8:02", ["It leaves an hour to spare."]),
    ]);
    SizedBox::new().width(360.0).child(chain).into()
}
