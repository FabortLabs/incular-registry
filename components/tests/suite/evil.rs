//! What the Evil Charts show and say.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    date::Date,
    evilcharts::{
        composed_chart::{ComposedChart, Drawn, Stacking},
        curve::{Curve, sampled},
        heatmap_chart::HeatmapChart,
        score_arc::ScoreArc,
    },
    theme::Theme,
};

fn sized(content: impl Into<Widget>) -> Harness {
    let content = SizedBox::new().width(400.0).height(300.0).child(content);
    let content = Align::new(Alignment::TOP_LEFT, content);
    Harness::new(Theme::light(), content)
}

/// What assistive technology reads in place of the chart called `label`.
fn read(app: &Harness, label: &str) -> String {
    let chart = app.find(Role::Image, label);
    chart
        .and_then(|chart| chart.value.clone())
        .unwrap_or_default()
}

#[test]
fn every_series_is_told() {
    let series = [
        Drawn::bars("Tea", [30.0, 10.0]),
        Drawn::bars("Milk", [10.0, 30.0]),
    ];
    let chart = ComposedChart::new("Cups", ["Mon", "Tue"], series).stacking(Stacking::Shares);
    let app = sized(chart);
    assert_eq!(
        read(&app, "Cups"),
        "Mon: Tea 30, Milk 10; Tue: Tea 10, Milk 30"
    );
}

#[test]
fn a_monotone_line_stays_between_its_values() {
    let points = [
        Offset::new(0.0, 0.0),
        Offset::new(10.0, 50.0),
        Offset::new(20.0, 50.0),
        Offset::new(30.0, 10.0),
    ];
    let samples = sampled(&points, Curve::Monotone);
    assert!(samples.len() > 40);
    assert!(samples.iter().all(|point| (0.0..=50.01).contains(&point.y)));
    assert_eq!(samples.last(), points.last());
    let back: Vec<Offset> = points.iter().rev().copied().collect();
    let samples = sampled(&back, Curve::Monotone);
    assert!(samples.iter().all(|point| (0.0..=50.01).contains(&point.y)));
}

#[test]
fn days_are_chosen_with_keys() {
    let start = Date::new(2026, 3, 1).expect("a day");
    let chosen = Signal::new(None);
    let days = (0_u8..60).map(f32::from);
    let mut app = sized(
        HeatmapChart::new("Runs", start, days)
            .unit("km")
            .chosen(chosen.clone()),
    );
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    app.key(Code::ArrowDown);
    let value = app.node(Role::Button, "Runs").value.clone();
    assert_eq!(value.as_deref(), Some("8 km on 9 March 2026"));
    app.key(Code::Enter);
    assert_eq!(chosen.get(), Some(8));
    app.key(Code::Enter);
    assert_eq!(chosen.get(), None);
}

#[test]
fn a_score_is_told_with_its_band() {
    let bands = [(50.0, "Low"), (80.0, "Fine"), (100.0, "Great")];
    let app = sized(ScoreArc::new("Health", 62.0, bands));
    assert_eq!(read(&app, "Health"), "62, Fine");
}
