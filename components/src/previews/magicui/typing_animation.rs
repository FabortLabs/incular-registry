use crate::ui::magicui::typing_animation::TypingAnimation;
use incular::prelude::*;

pub fn preview() -> Widget {
    TypingAnimation::new(["Design", "Build", "Ship"]).into()
}
