use crate::ui::{
    diceui::tail_view::{Level, LogLine, TailView},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const MESSAGES: [(Level, &str); 11] = [
    (Level::Info, "GET /api/orders 200 in 42ms"),
    (Level::Info, "GET /api/orders/1042 200 in 18ms"),
    (Level::Info, "cache hit orders:recent"),
    (Level::Info, "POST /api/checkout 201 in 131ms"),
    (
        Level::Warning,
        "slow query: select * from orders took 812ms",
    ),
    (Level::Info, "GET /api/customers 200 in 37ms"),
    (Level::Info, "worker 3 picked up job send-receipt"),
    (Level::Info, "GET /health 200 in 1ms"),
    (Level::Info, "job send-receipt finished in 240ms"),
    (
        Level::Error,
        "POST /api/refunds 500: payment provider timed out",
    ),
    (Level::Info, "retrying refund in 5s"),
];

fn line(index: usize) -> LogLine {
    let (level, text) = MESSAGES[index % MESSAGES.len()];
    let (hours, minutes, seconds) = (9 + index / 3600, index / 60 % 60, index % 60);
    LogLine::new(format!("{hours:02}:{minutes:02}:{seconds:02}"), level, text)
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let lines: Vec<_> = (0..200).map(line).collect();
            (Signal::new(lines), Signal::new(true))
        },
        |(lines, running), _| {
            let log = TailView::new("Server log", lines.clone());
            let lines = lines.clone();
            let more = move || lines.update(|lines| lines.push(line(lines.len())));
            every(Duration::from_millis(700), running.clone(), more, log)
        },
    )
}
