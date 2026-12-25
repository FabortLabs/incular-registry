use crate::ui::{
    attachment::Attachment,
    avatar::Avatar,
    bubble::{Bubble, BubbleSide, BubbleVariant},
    button::{Button, ButtonVariant},
    icons::lucide,
    message::Message,
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let theirs = Message::new([
        Bubble::new("The train leaves at nine. Shall I get the tickets?")
            .variant(BubbleVariant::Secondary),
    ])
    .avatar(Avatar::new("Ada Lovelace").size(32.0))
    .header("Ada Lovelace");
    let own = Message::new([Bubble::new("Yes please, two of them.").side(BubbleSide::End)])
        .side(BubbleSide::End)
        .footer("Read at 9:41");
    Column::new([theirs, own])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}

/// Several bubbles
///
/// One picture for everything that someone says in a row.
pub fn several() -> Widget {
    Message::new([
        Bubble::new("I found the photos.").variant(BubbleVariant::Secondary),
        Bubble::new("There are about three hundred.").variant(BubbleVariant::Secondary),
        Bubble::new("I will send you the best ten.").variant(BubbleVariant::Secondary),
    ])
    .avatar(Avatar::new("Grace Hopper").size(32.0))
    .footer("Grace, 14:20")
    .into()
}

/// With an attachment
pub fn attachment() -> Widget {
    let file = Attachment::new("floor-plan.pdf")
        .detail("PDF, 1.2 MB")
        .icon(|color| vector(lucide::FILE_TEXT, 16.0, color));
    let content: [Widget; 2] = [
        Align::new(AlignmentDirectional::CENTER_END, file)
            .height_factor(1.0)
            .into(),
        Bubble::new("The kitchen is on the left now.")
            .side(BubbleSide::End)
            .into(),
    ];
    Message::new(content).side(BubbleSide::End).into()
}

/// With actions
///
/// Buttons under an answer that has no box.
pub fn actions() -> Widget {
    let answer = Bubble::new(
        "Water boils at a lower temperature up there, so pasta takes a few minutes longer.",
    )
    .variant(BubbleVariant::Ghost);
    let button = |label, icon| {
        Button::icon(label, move |color| vector(icon, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(|| {})
    };
    let actions = Row::new([
        button("Copy", lucide::COPY),
        button("Good answer", lucide::THUMBS_UP),
        button("Bad answer", lucide::THUMBS_DOWN),
        button("Try again", lucide::REFRESH_CW),
    ])
    .main_axis_size(MainAxisSize::Min);
    Message::new([answer]).actions(actions).into()
}
