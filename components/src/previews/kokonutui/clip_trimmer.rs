use crate::ui::{kokonutui::clip_trimmer::ClipTrimmer, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new((Duration::from_secs(6), Duration::from_secs(21))),
        |kept, _| {
            let sky = [
                0x001e_3a8a,
                0x003b_82f6,
                0x0093_c5fd,
                0x00fd_e68a,
                0x00fb_923c,
                0x00be_123c,
            ];
            let frames = sky.map(|color| {
                Container::new()
                    .background(LinearGradient::new(
                        Offset::ZERO,
                        Offset::new(0.0, 60.0),
                        GradientStops::even(&[hex(color), hex(0x001f_2937)]),
                    ))
                    .child(SizedBox::expand())
            });
            ClipTrimmer::new("Clip", Duration::from_secs(30), kept.clone(), frames).into()
        },
    )
}
