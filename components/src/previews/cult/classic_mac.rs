use crate::ui::{
    cult::classic_mac::ClassicMac,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let screen = Builder::new(|_| {
        let hello = Text::new("hello.").style(Theme::title(hex(0x1b_1a_17)).font_size(34.0));
        Container::new()
            .color(hex(0xe9_ec_e4))
            .alignment(Alignment::CENTER)
            .child(hello)
            .into()
    });
    ClassicMac::new("The word hello", screen).into()
}
