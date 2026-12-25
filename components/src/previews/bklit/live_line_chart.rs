use crate::ui::{bklit::live_line_chart::LiveLineChart, timer::every};
use incular::prelude::*;
use std::time::Duration;

/// The value of a made-up measurement at a second.
fn load(second: u16) -> f32 {
    let at = f32::from(second);
    (at * 0.31)
        .sin()
        .mul_add(9.0, (at * 0.83).cos().mul_add(5.0, 42.0))
}

pub fn preview() -> Widget {
    const PERIOD: Duration = Duration::from_millis(800);
    let values = Signal::new((0..32).map(load).collect::<Vec<f32>>());
    let (next, list) = (std::cell::Cell::new(32), values.clone());
    let chart = LiveLineChart::new("Load in percent", values).period(PERIOD);
    let tick = move || {
        let second = next.get();
        next.set(second + 1);
        list.update(|values| {
            values.remove(0);
            values.push(load(second));
        });
    };
    every(PERIOD, Signal::new(true), tick, chart)
}
