use crate::ui::{
    diceui::{
        presentation::Presentation,
        slides::{Item, Look, Slide},
    },
    theme::hex,
};
use incular::prelude::*;

fn slides() -> Vec<Slide> {
    let (ink, paper, blue) = (hex(0x000f_172a), hex(0x00f8_fafc), hex(0x0025_63eb));
    let shape = |color: Color| Look::Box {
        color,
        radius: 12.0,
    };
    let first = [
        Item::new(shape(blue), [80.0, 150.0, 12.0, 200.0]),
        Item::text("The tides", 84.0, ink, [120.0, 150.0, 640.0, 110.0]).bold(),
        Item::text("What moves the sea", 36.0, ink, [120.0, 290.0, 640.0, 60.0]),
        Item::new(
            Look::Oval {
                color: hex(0x00fb_bf24),
            },
            [740.0, 60.0, 140.0, 140.0],
        ),
    ];
    let second = [
        Item::text("Twice a day", 60.0, paper, [80.0, 60.0, 800.0, 90.0]).bold(),
        Item::new(shape(blue), [80.0, 200.0, 380.0, 260.0]),
        Item::new(shape(hex(0x000e_a5e9)), [500.0, 200.0, 380.0, 260.0]),
        Item::text("High", 40.0, paper, [110.0, 230.0, 300.0, 60.0]),
        Item::text("Low", 40.0, paper, [530.0, 230.0, 300.0, 60.0]),
    ];
    let third = [Item::text("Questions?", 84.0, ink, [240.0, 210.0, 480.0, 110.0]).bold()];
    vec![
        Slide::new(paper, first),
        Slide::new(ink, second),
        Slide::new(hex(0x00fd_e68a), third),
    ]
}

/// Choose something on the slide, then drag it.
pub fn preview() -> Widget {
    let slides = Signal::new(slides());
    let slides = Presentation::new(slides);
    SizedBox::new().height(420.0).child(slides).into()
}

/// To look at only
pub fn fixed() -> Widget {
    let slides = Presentation::new(Signal::new(slides())).fixed();
    SizedBox::new().height(380.0).child(slides).into()
}
