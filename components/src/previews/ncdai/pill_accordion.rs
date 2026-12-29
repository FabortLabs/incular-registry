use crate::ui::{
    ncdai::pill_accordion::{Pill, PillAccordion},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(None),
        |open, _| {
            // Your pictures go here.
            let picture = |color| Container::new().color(hex(color));
            PillAccordion::new(
                "The bicycle",
                open.clone(),
                picture(0xb8_c4_ce),
                [
                    Pill::new(
                        "Colors",
                        "Four finishes, all mixed into the metal, so that a scratch shows \
                         the same color below.",
                    )
                    .picture(picture(0xd9_a4_7a)),
                    Pill::new("Frame", "Folded from one sheet of recycled aluminum.")
                        .picture(picture(0x8f_a8_8b)),
                    Pill::new("Battery", "Ninety kilometers, and full again over lunch.")
                        .picture(picture(0x7f_8f_b5)),
                    Pill::new("Lights", "They see the dusk before you do."),
                ],
            )
            .height(420.0)
            .into()
        },
    )
}
