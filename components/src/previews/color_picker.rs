use crate::ui::{color_picker::ColorPicker, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let accent = Signal::new(hex(0x25_63_eb));
    let picker = ColorPicker::new("Accent colour", accent).swatches([
        hex(0xdc_26_26),
        hex(0xd9_77_06),
        hex(0x16_a3_4a),
        hex(0x25_63_eb),
        hex(0x93_33_ea),
    ]);
    SizedBox::new().width(200.0).child(picker).into()
}

/// Without swatches
pub fn plain() -> Widget {
    let color = Signal::new(hex(0x16_a3_4a));
    let picker = ColorPicker::new("Label colour", color);
    SizedBox::new().width(200.0).child(picker).into()
}

/// Disabled
pub fn disabled() -> Widget {
    let color = Signal::new(hex(0x93_33_ea));
    let picker = ColorPicker::new("Brand colour", color).enabled(false);
    SizedBox::new().width(200.0).child(picker).into()
}
