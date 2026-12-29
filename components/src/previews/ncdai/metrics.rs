use crate::ui::{
    evilcharts::{chart::Series, line_chart::LineChart},
    ncdai::metrics::{Metric, Metrics},
};
use incular::prelude::*;

fn figures() -> Metrics {
    Metrics::new([
        Metric::new("Visitors", "13,573").change(12.4),
        Metric::new("Sessions", "16,017").change(8.1),
        Metric::new("Views", "100,563").change(-3.2),
        Metric::new("Duration", "6m 21s").change(5.7),
    ])
}

pub fn preview() -> Widget {
    figures().into()
}

/// With a chart
pub fn with_chart() -> Widget {
    let days = [
        "21.07", "26.07", "31.07", "05.08", "10.08", "15.08", "20.08",
    ];
    let lines = [
        Series::new(
            "Sessions",
            [514.0, 631.0, 509.0, 540.0, 762.0, 422.0, 643.0],
        ),
        Series::new(
            "Visitors",
            [438.0, 545.0, 442.0, 465.0, 682.0, 378.0, 572.0],
        ),
    ];
    let chart = LineChart::new("Visitors and sessions", days, lines);
    Column::new([Widget::from(figures()), chart.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
