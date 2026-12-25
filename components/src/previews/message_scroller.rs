use crate::ui::{
    bubble::{Bubble, BubbleSide, BubbleVariant},
    button::{Button, ButtonSize, ButtonVariant},
    marker::{Marker, MarkerVariant},
    message_scroller::{MessageScroller, MessageScrollerHandle},
};
use incular::prelude::*;

fn conversation() -> Vec<Widget> {
    let theirs = |text: &str| Bubble::new(text).variant(BubbleVariant::Secondary).into();
    let own = |text: &str| Bubble::new(text).side(BubbleSide::End).into();
    vec![
        Marker::new("Yesterday")
            .variant(MarkerVariant::Separator)
            .into(),
        theirs("The boat is ready. We only need a name for it."),
        own("How about Tuesday?"),
        theirs("As the name, or as the day we go?"),
        Marker::new("Today")
            .variant(MarkerVariant::Separator)
            .into(),
        own("Both."),
        theirs("Tuesday on Tuesday it is. Bring a jacket, the wind picks up after four."),
    ]
}

pub fn preview() -> Widget {
    let messages = Signal::new(0_u32);
    let sent = messages.clone();
    let scroller = Builder::new(move |_| {
        let more = (1..=messages.get()).map(|count| {
            Bubble::new(format!("One more thing, number {count}."))
                .side(BubbleSide::End)
                .into()
        });
        MessageScroller::new("Chat with Ada", conversation().into_iter().chain(more))
            .spacing(12.0)
            .into()
    });
    let send = Button::new("Send another")
        .size(ButtonSize::Small)
        .on_press(move || {
            sent.update(|count| *count += 1);
        });
    Column::new([
        SizedBox::new().height(280.0).child(scroller).into(),
        Widget::from(send),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}

/// Going to a message
///
/// A handle scrolls it from anywhere in the app.
pub fn handle() -> Widget {
    let handle = MessageScrollerHandle::new();
    let button = |label: &str, go: fn(&MessageScrollerHandle)| {
        let handle = handle.clone();
        Button::new(label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || go(&handle))
    };
    let buttons = Row::new([
        button("First", MessageScrollerHandle::to_start),
        button("Today", |handle| handle.to_item(4)),
        button("Newest", MessageScrollerHandle::to_end),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0);
    let scroller = MessageScroller::new("Chat with Ada", conversation())
        .spacing(12.0)
        .handle(handle.clone());
    Column::new([
        buttons.into(),
        Widget::from(SizedBox::new().height(240.0).child(scroller)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
