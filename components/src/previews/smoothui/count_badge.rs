use crate::ui::{
    avatar::Avatar,
    button::{Button, ButtonVariant},
    smoothui::count_badge::{Corner, CountBadge},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let count = Signal::new(3);
    let more = count.clone();
    let button = Button::new("Messages")
        .variant(ButtonVariant::Outline)
        .on_press(move || more.update(|count| *count += 1));
    let read = count.clone();
    let clear = Button::new("Read all")
        .variant(ButtonVariant::Ghost)
        .on_press(move || {
            read.set(0);
        });
    Row::new([Widget::from(CountBadge::new(count, button)), clear.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}

/// Dot
pub fn dot() -> Widget {
    let face = Avatar::new("Ada Holt").size(44.0);
    CountBadge::new(Signal::new(1), face)
        .inset(6.0)
        .dot(true)
        .ping(true)
        .into()
}

/// Corners
pub fn corners() -> Widget {
    let corners = [
        (Corner::TopLeft, 7),
        (Corner::TopRight, 42),
        (Corner::BottomLeft, 250),
        (Corner::BottomRight, 1),
    ];
    let badges = corners.map(|(corner, count)| {
        let face = Avatar::new("Tom Reed").size(44.0);
        CountBadge::new(Signal::new(count), face)
            .corner(corner)
            .inset(4.0)
    });
    Wrap::new(badges).spacing(32.0).into()
}
