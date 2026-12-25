//! What the Bklit charts show and say.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    bklit::{
        brush_chart::BrushChart,
        live_line_chart::LiveLineChart,
        profit_loss_line::ProfitLossLine,
        stat_flow::StatFlow,
        sunburst::{Sunburst, SunburstPart},
        violin_chart::ViolinChart,
    },
    evilcharts::chart::Series,
    theme::Theme,
};
use std::time::Duration;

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
fn a_violin_reads_its_quarters() {
    let chart = ViolinChart::new("Times", [("Search", [1.0, 2.0, 3.0, 4.0, 5.0])]);
    let text = read(&sized(chart), "Times");
    assert_eq!(text, "Search: Upper quarter 4, Median 3, Lower quarter 2");
}

#[test]
fn violins_without_a_spread_are_drawn() {
    let groups = [
        ("None", vec![]),
        ("One", vec![3.0]),
        ("Same", vec![2.0, 2.0]),
    ];
    let mut app = sized(ViolinChart::new("Times", groups));
    app.settle();
    assert!(read(&app, "Times").starts_with("None: ; One: Upper quarter 3"));
}

#[test]
fn a_loss_is_named_where_the_pointer_is() {
    let chart = ProfitLossLine::new("Result", [("Jan", 5.0), ("Feb", 2.0)]).level(4.0);
    let mut app = sized(chart);
    app.hover_at(Offset::new(300.0, 100.0));
    app.settle();
    assert_eq!(read(&app, "Result"), "Jan: 5; Feb: 2");
}

#[test]
fn a_live_line_goes_on_with_each_value() {
    let values = Signal::new(vec![1.0, 2.0, 3.0]);
    let mut app = sized(LiveLineChart::new("Load", values.clone()).shown(2));
    assert_eq!(read(&app, "Load"), "3");
    values.update(|values| values.push(4.5));
    app.advance(Duration::from_millis(300));
    app.settle();
    assert_eq!(read(&app, "Load"), "4.5");
}

#[test]
fn a_live_line_starts_without_values() {
    let app = sized(LiveLineChart::new("Load", Signal::new(Vec::new())));
    assert_eq!(read(&app, "Load"), "");
}

#[test]
fn a_brush_chooses_what_is_shown() {
    let shown = Signal::new((1.0, 2.0));
    let days = ["Mon", "Tue", "Wed", "Thu"];
    let series = [Series::new("Visits", [1.0, 2.0, 3.0, 4.0])];
    let mut app = sized(BrushChart::new("Visits", days, series, shown.clone()));
    assert_eq!(read(&app, "Visits"), "Tue: Visits 2; Wed: Visits 3");
    shown.set((0.0, 3.0));
    app.settle();
    assert!(read(&app, "Visits").ends_with("Thu: Visits 4"));
}

#[test]
fn a_brush_on_nothing_shows_nothing() {
    let shown = Signal::new((3.0, 1.0));
    let app = sized(BrushChart::new("Visits", [""; 0], [], shown));
    assert_eq!(read(&app, "Visits"), "");
}

#[test]
fn a_sunburst_adds_up_and_names_the_way_to_a_part() {
    let parts = [
        SunburstPart::of(
            "Home",
            [
                SunburstPart::new("Rent", 60.0),
                SunburstPart::new("Power", 15.0),
            ],
        ),
        SunburstPart::new("Food", 25.0),
    ];
    let text = read(&sized(Sunburst::new("Spending", parts)), "Spending");
    let read = "Home: 75 (75%); Home › Rent: 60 (60%); Home › Power: 15 (15%); Food: 25 (25%)";
    assert_eq!(text, read);
}

#[test]
fn a_stat_reads_every_value_with_its_unit() {
    let stat = StatFlow::new("Revenue", [("May", 10.0), ("June", 1500.0)]).unit("€");
    assert_eq!(read(&sized(stat), "Revenue"), "May: €10; June: €1,500");
}
