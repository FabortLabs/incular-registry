use crate::ui::ncdai::bookshelf::{Bookshelf, ShelfBook};
use incular::prelude::*;

fn cover(title: &str, author: &str, color: Color) -> Widget {
    let line = |text: &str, size: f32| {
        Text::new(text).style(TextStyle::new().color(Color::WHITE).font_size(size))
    };
    let texts = Column::new([
        Widget::from(line(title, 18.0)),
        Spacer::new().into(),
        line(author, 11.0).into(),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start);
    Container::new()
        .color(color)
        .padding(EdgeInsets::all(14.0))
        .child(texts)
        .into()
}

pub fn preview() -> Widget {
    let book = |title: &str, author: &str, color: Color, high: f32, thick: f32| {
        let size = Size::new(high * 0.68, high);
        ShelfBook::new(title, color, cover(title, author, color), size, thick)
    };
    Bookshelf::new(
        "Books",
        [
            book(
                "Tide Tables",
                "I. Marsh",
                Color::rgba(30, 64, 175, 255),
                200.0,
                32.0,
            ),
            book(
                "Small Engines",
                "R. Oduya",
                Color::rgba(153, 27, 27, 255),
                184.0,
                40.0,
            ),
            book(
                "Moss",
                "L. Fenn",
                Color::rgba(22, 101, 52, 255),
                170.0,
                26.0,
            ),
            book(
                "Night Trains",
                "A. Kovacs",
                Color::rgba(63, 63, 70, 255),
                206.0,
                36.0,
            ),
            book(
                "Salt",
                "M. Reyes",
                Color::rgba(146, 64, 14, 255),
                176.0,
                30.0,
            ),
        ],
        Signal::new(Some(2)),
    )
    .into()
}
