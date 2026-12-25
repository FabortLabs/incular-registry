use crate::ui::{
    theme::Theme,
    vector::{Fill, Ink, Line, Linear, Part, Tint, Vector, vector},
};
use incular::{prelude::*, rendering::TileMode};

/// A house in the app's colour. `cargo incular add icons/lucide/house` writes
/// one like it to `ui/icons/lucide.rs`.
const HOUSE: Vector = Vector::new(
    24.0,
    24.0,
    &[Part::Line(
        Line::new(
            "M9 21v-7h6v7M3 10l9-7 9 7v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
            2.0,
        )
        .round(),
    )],
);

/// A drop with colours of its own.
const DROP: Vector = Vector::new(
    24.0,
    24.0,
    &[
        Part::Fill(
            Fill::new("M12 2c4 5 7 8 7 12a7 7 0 0 1-14 0c0-4 3-7 7-12z").ink(Ink::Linear(Linear {
                from: (5.0, 2.0),
                to: (19.0, 21.0),
                stops: &[
                    (0.0, Tint::Color(0x22_D3_EE_FF)),
                    (1.0, Tint::Color(0x25_63_EB_FF)),
                ],
                spread: TileMode::Clamp,
            })),
        ),
        Part::Line(
            Line::new("M8.5 14a3.5 3.5 0 0 0 3.5 3.5", 1.5)
                .round()
                .tint(Tint::Color(0xFF_FF_FF_B3)),
        ),
    ],
);

pub fn preview() -> Widget {
    Builder::new(|context| vector(HOUSE, 48.0, Theme::of(context).foreground)).into()
}

/// Sizes
///
/// Drawings stay sharp at any size.
pub fn sizes() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).foreground;
        Row::new([16.0, 24.0, 48.0, 96.0].map(|size| vector(HOUSE, size, color)))
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
    })
    .into()
}

/// Colours of its own
///
/// The colour you give is only for the parts without one.
pub fn colorful() -> Widget {
    Builder::new(|context| vector(DROP, 72.0, Theme::of(context).foreground)).into()
}
