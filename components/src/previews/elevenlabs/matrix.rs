use crate::ui::{
    elevenlabs::matrix::{Lights, Matrix, Pattern},
    now::now,
    theme::hex,
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let moving = |name: &str, pattern| Matrix::moving(name, pattern).dot(8.0);
    Wrap::new([
        moving("Loading", Pattern::Loader),
        moving("A pulse", Pattern::Pulse),
        moving("A wave", Pattern::Wave),
        moving("A snake", Pattern::Snake),
    ])
    .spacing(28.0)
    .run_spacing(28.0)
    .into()
}

/// Numbers
///
/// Digits, colons and spaces, such as the time.
pub fn numbers() -> Widget {
    now(|now| {
        let minutes = now.local().rem_euclid(86_400) / 60;
        let time = format!("{:02}:{:02}", minutes / 60, minutes % 60);
        Matrix::new(time.clone(), Lights::number(&time))
            .color(hex(0xf9_73_17))
            .into()
    })
}

/// Levels
///
/// Your audio code says how loud each column is.
pub fn levels() -> Widget {
    let levels = Signal::new(vec![0.6; 14]);
    let shown = levels.clone();
    let board = Builder::new(move |_| {
        Matrix::new("How loud it is", Lights::levels(&shown.get(), 7))
            .color(hex(0x22_c5_5e))
            .into()
    });
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.1);
        let time = time.get_untracked();
        let level = |band: u8| {
            let band = f32::from(band);
            let wave = band.mul_add(1.3, time * 6.0).sin() * band.mul_add(-0.7, time * 2.9).cos();
            wave.mul_add(0.45, 0.5)
        };
        levels.set((0..14).map(level).collect());
    };
    every(Duration::from_millis(100), Signal::new(true), listen, board)
}
