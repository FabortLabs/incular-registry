use crate::ui::{
    smoothui::series_drop::{Series, SeriesDrop},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let series = [
        ("Oak", 0x25_63_eb, 3.1, 0.30, 0.9),
        ("Pine", 0xd9_77_06, 1.4, 0.45, 2.1),
        ("Birch", 0x05_96_69, 2.2, 0.15, 4.0),
        ("Teak", 0xdb_27_77, 4.0, -0.05, 5.2),
    ];
    let series = series.map(|(name, color, start, slope, wave)| {
        let values = (0..24_u8).map(move |day| {
            let day = f32::from(day);
            let quick = day.mul_add(1.9, wave).sin();
            let swing = quick.mul_add(0.5, day.mul_add(0.7, wave).sin());
            swing.mul_add(0.7, day.mul_add(slope, start)).max(0.0)
        });
        Series::new(name, hex(color), values)
    });
    let chart = SeriesDrop::new("Price of wood", series, Signal::new(vec![0, 2]));
    SizedBox::new().width(400.0).child(chart).into()
}
