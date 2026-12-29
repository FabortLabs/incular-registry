use crate::ui::{
    bklit::{
        annotated_chart::{AnnotatedChart, Note},
        pattern::Pattern,
    },
    evilcharts::chart::Series,
};
use incular::prelude::*;

const DAYS: [&str; 14] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14",
];

pub fn preview() -> Widget {
    let orders = Series::new(
        "Orders",
        [
            42.0, 48.0, 51.0, 47.0, 58.0, 30.0, 26.0, 55.0, 61.0, 82.0, 66.0, 70.0, 38.0, 33.0,
        ],
    );
    let notes = [
        Note::Quiet(vec![5, 6, 12, 13]),
        Note::Goal {
            value: 75.0,
            name: "Goal".into(),
        },
        Note::Remark {
            series: 0,
            at: 9,
            text: "Newsletter".into(),
        },
    ];
    AnnotatedChart::new("Orders a day", DAYS, [orders], notes).into()
}

/// A forecast with its range
pub fn forecast() -> Widget {
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
    ];
    let users = Series::new(
        "Users",
        [12.0, 15.0, 19.0, 22.0, 24.0, 29.0, 33.0, 37.0, 42.0, 46.0],
    );
    let range = Note::Range {
        name: "Likely".into(),
        least: Series::new(
            "Least",
            [12.0, 15.0, 19.0, 22.0, 24.0, 29.0, 33.0, 34.0, 36.0, 37.0],
        ),
        most: Series::new(
            "Most",
            [12.0, 15.0, 19.0, 22.0, 24.0, 29.0, 33.0, 40.0, 48.0, 56.0],
        ),
    };
    let release = Note::Event {
        at: 3,
        name: "Version 2".into(),
    };
    AnnotatedChart::new("Users in thousands", months, [users], [range, release])
        .forecast(3)
        .smooth()
        .into()
}

/// A deadline, and a trend over a pattern
pub fn deadline() -> Widget {
    let open = Series::new(
        "Open tasks",
        [
            64.0, 61.0, 63.0, 55.0, 52.0, 47.0, 49.0, 41.0, 36.0, 37.0, 30.0, 24.0, 21.0, 15.0,
        ],
    );
    let notes = [
        Note::Deadline {
            at: 11,
            name: "Deadline".into(),
        },
        Note::Trend { series: 0 },
        Note::Values {
            from: 0.0,
            to: 10.0,
            name: "Ready to ship".into(),
        },
    ];
    AnnotatedChart::new("Open tasks", DAYS, [open], notes)
        .background(Pattern::Dots)
        .into()
}

/// A span of time that belongs together
pub fn span() -> Widget {
    let hours = ["06", "08", "10", "12", "14", "16", "18", "20"];
    let load = [
        Series::new("Web", [18.0, 34.0, 62.0, 71.0, 66.0, 58.0, 40.0, 22.0]),
        Series::new("Mobile", [22.0, 30.0, 35.0, 48.0, 41.0, 39.0, 57.0, 61.0]),
    ];
    let notes = [Note::Span {
        from: 2,
        to: 5,
        name: "Office hours".into(),
    }];
    AnnotatedChart::new("Requests a second", hours, load, notes)
        .smooth()
        .into()
}
