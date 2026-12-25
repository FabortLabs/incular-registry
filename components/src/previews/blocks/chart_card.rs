use crate::ui::{
    blocks::chart_card::ChartCard,
    chart::{Chart, ChartCurve, ChartSeries},
};
use incular::prelude::*;

const DAYS: [&str; 28] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28",
];
const DESKTOP: [f32; 28] = [
    222.0, 97.0, 167.0, 242.0, 373.0, 301.0, 245.0, 409.0, 59.0, 261.0, 327.0, 292.0, 342.0, 137.0,
    120.0, 138.0, 446.0, 364.0, 243.0, 89.0, 137.0, 224.0, 138.0, 387.0, 215.0, 75.0, 383.0, 315.0,
];
const PHONE: [f32; 28] = [
    150.0, 180.0, 120.0, 260.0, 290.0, 340.0, 180.0, 320.0, 110.0, 190.0, 350.0, 210.0, 380.0,
    220.0, 170.0, 190.0, 360.0, 410.0, 180.0, 150.0, 200.0, 170.0, 230.0, 290.0, 250.0, 130.0,
    420.0, 240.0,
];

pub fn preview() -> Widget {
    let ranges = [(28, "4 weeks"), (14, "2 weeks"), (7, "1 week")];
    let card = ChartCard::new("Visitors", ranges, |days| {
        let from = DAYS.len() - days;
        let series = [
            ChartSeries::area("Desktop", DESKTOP.into_iter().skip(from)),
            ChartSeries::area("Phone", PHONE.into_iter().skip(from)),
        ];
        Chart::new("Visitors per day", DAYS.into_iter().skip(from), series)
            .curve(ChartCurve::Smooth)
            .stacked()
            .into()
    })
    .description("Everyone who came in February");
    Padding::new(EdgeInsets::all(8.0), card).into()
}
