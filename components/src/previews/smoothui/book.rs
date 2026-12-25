use crate::ui::smoothui::book::Book;
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    Book::new("The Quiet Harbour", "Ines Marlow").into()
}

/// Colours and pictures
pub fn colors() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 130.0),
        GradientStops::even(&[
            Color::rgba(253, 186, 116, 255),
            Color::rgba(190, 24, 93, 255),
        ]),
    );
    let sky = Container::new().decoration(BoxDecoration::new().gradient(sky));
    let books = [
        Book::new("Small Fires", "Tom Ashby")
            .color(Color::rgba(76, 5, 25, 255))
            .picture(sky),
        Book::new("On Paper", "Lena Voss").color(Color::rgba(250, 204, 21, 255)),
        Book::new("Tides", "R. Okafor").color(Color::rgba(12, 74, 110, 255)),
    ];
    let books = books.map(|book| Widget::from(book.width(130.0)));
    Wrap::new(books).spacing(24.0).run_spacing(24.0).into()
}
