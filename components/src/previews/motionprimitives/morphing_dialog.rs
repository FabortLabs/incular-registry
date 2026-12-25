use crate::ui::{
    motionprimitives::morphing_dialog::MorphingDialog,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    widgets::BuildContext,
};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |open, _| {
            MorphingDialog::new("Angle lamp", "Brass, 1960s", open.clone(), picture, || {
                Builder::new(|context: &BuildContext<'_>| {
                    Text::new(
                        "It holds any pose that you give it, and has been \
                         rewired for the bulbs of today.",
                    )
                    .style(Theme::text(Theme::of(context).muted_foreground))
                    .into()
                })
                .into()
            })
            .into()
        },
    )
}

fn picture() -> Widget {
    Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(300.0, 180.0),
            GradientStops::even(&[hex(0x00b4_5309), hex(0x00fd_e68a)]),
        ))
        .child(SizedBox::expand())
        .into()
}
