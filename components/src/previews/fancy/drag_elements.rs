use crate::ui::{
    fancy::drag_elements::DragElements,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let notes = [
        ("Milk", 30.0, 30.0, 0x00fe_f08a),
        ("Stamps", 150.0, 70.0, 0x00bf_dbfe),
        ("Call Mum", 260.0, 20.0, 0x00fe_cdd3),
    ];
    let notes = notes.map(|(words, x, y, color)| {
        let note = Container::new()
            .width(110.0)
            .height(110.0)
            .padding(EdgeInsets::all(12.0))
            .decoration(
                BoxDecoration::new()
                    .color(hex(color))
                    .box_shadow(Theme::elevation()),
            )
            .child(Text::new(words).style(Theme::label(hex(0x0029_2524))));
        (words.to_owned(), Offset::new(x, y), note.into())
    });
    DragElements::new(Size::new(400.0, 230.0), notes).into()
}
