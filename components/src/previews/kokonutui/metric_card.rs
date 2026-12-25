use crate::ui::{drawing::scatter, kokonutui::metric_card::MetricCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = (0..60_u16).map(|day| {
        let weekend = if day % 7 < 2 { 0.6 } else { 1.0 };
        let growth = f32::from(day).mul_add(9.0, 700.0);
        let value = scatter(day * 11).mul_add(0.5, 0.75) * weekend * growth;
        let name = if day < 30 {
            format!("Sep {}", day + 1)
        } else {
            format!("Oct {}", day - 29)
        };
        (name, value)
    });
    let card = MetricCard::new("Revenue", days).unit("$");
    SizedBox::new().width(420.0).child(card).into()
}
