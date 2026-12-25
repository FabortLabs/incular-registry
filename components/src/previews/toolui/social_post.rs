use crate::ui::{
    icons::lucide,
    toolui::social_post::{PostAction, SocialPost},
    vector::{Vector, vector},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn action(name: &str, count: u32, icon: Vector) -> PostAction {
    PostAction::new(name, count, move |color| vector(icon, 16.0, color))
}

pub fn preview() -> Widget {
    let like = action("Like", 1_283, lucide::HEART);
    SocialPost::new(
        "Ines Marsh",
        "@inesmarsh · 2 h",
        "The lighthouse is open to visitors again. Bring a coat, and someone to share the soup with.",
    )
    .action(action("Reply", 48, lucide::MESSAGE_CIRCLE))
    .action(action("Repost", 212, lucide::REPEAT_2))
    .action(like.toggle(Signal::new(true), Color::rgba(244, 63, 94, 255)))
    .action(action("Share", 0, lucide::SHARE_2))
    .into()
}

/// With a picture
pub fn picture() -> Widget {
    let dusk = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 180.0),
        GradientStops::even(&[Color::rgba(30, 27, 75, 255), Color::rgba(251, 146, 60, 255)]),
    );
    let like = action("Like", 311, lucide::HEART);
    SocialPost::new(
        "Ruth Oduya",
        "Night train driver · 1 d",
        "The best window is mine.",
    )
    .media(Container::new().background(dusk), 180.0)
    .action(like.toggle(Signal::new(false), Color::rgba(244, 63, 94, 255)))
    .action(action("Comment", 27, lucide::MESSAGE_CIRCLE))
    .action(action("Send", 0, lucide::SEND))
    .into()
}
