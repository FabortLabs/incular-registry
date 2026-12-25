use crate::ui::{
    kibo::live_cursors::{LiveCursors, Presence},
    theme::{Theme, hex},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

/// Where they are at `turn`. Yours comes from the network.
fn people(turn: u8) -> Vec<Presence> {
    let place = |x: f32, y: f32| {
        let (sin, cos) = (f32::from(turn) * 0.9).sin_cos();
        Offset::new(cos.mul_add(60.0, x), sin.mul_add(40.0, y))
    };
    vec![
        Presence::new("Ada", hex(0x05_96_69), place(80.0, 70.0)),
        Presence::new("Grace", hex(0xdb_27_77), place(230.0, 120.0)).message("Here?"),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(people(0)), Signal::new(0_u8)),
        |(shown, turn), context| {
            let theme = Theme::of(context);
            let page = Container::new().width(400.0).height(230.0).decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(12.0)),
            );
            let (moved, turn) = (shown.clone(), turn.clone());
            every(
                Duration::from_millis(900),
                Signal::new(true),
                move || {
                    turn.update(|turn| *turn = turn.wrapping_add(1));
                    moved.set(people(turn.get_untracked()));
                },
                LiveCursors::new(page, shown.clone()).glide(Duration::from_millis(800)),
            )
        },
    )
}
