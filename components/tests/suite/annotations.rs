//! Charts that say more than their values, and maps.

use crate::support::{Harness, center};
use incular::prelude::*;
use incular_registry_components::ui::{
    bklit::{
        annotated_chart::{AnnotatedChart, Note, trend},
        dashboard::{Dashboard, Panel},
        dithered_area::threshold,
        glass_bars::GlassBars,
        map_stat::MapStat,
        needle_gauge::{NeedleGauge, Zone},
        particle_line::ParticleLine,
        particle_rings::{Goal, ParticleRings},
        region_map::{Region, RegionMap, within},
        stat_flow::StatFlow,
    },
    evilcharts::chart::Series,
    replay::Replay,
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

fn show(widget: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), widget)
}

fn value(app: &Harness, role: SemanticRole, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

#[test]
fn a_trend_is_the_straight_line_that_fits_best() {
    let (start, slope) = trend(&Series::new("A", [1.0, 3.0, 5.0, 7.0]), 4);
    assert!((start - 1.0).abs() < 1e-4 && (slope - 2.0).abs() < 1e-4);
    // What is only expected does not count.
    let (_, slope) = trend(&Series::new("A", [2.0, 2.0, 2.0, 90.0]), 3);
    assert!(slope.abs() < 1e-4);
    let (start, slope) = trend(&Series::new("A", [4.0]), 1);
    assert!((start - 4.0).abs() < 1e-4 && slope.abs() < f32::EPSILON);
    assert!(trend(&Series::new("A", []), 0).0.is_finite());
}

#[test]
fn notes_are_read_after_the_values() {
    let notes = [
        Note::Goal {
            value: 8.0,
            name: "Goal".into(),
        },
        Note::Deadline {
            at: 2,
            name: "Release".into(),
        },
        Note::Trend { series: 0 },
        Note::Remark {
            series: 7,
            at: 40,
            text: "Out of the chart".into(),
        },
    ];
    let series = [Series::new("Done", [2.0, 4.0, 6.0])];
    let chart = AnnotatedChart::new("Tasks", ["Mon", "Tue", "Wed"], series, notes).forecast(1);
    let app = show(SizedBox::new().width(400.0).height(240.0).child(chart));
    let said = value(&app, SemanticRole::Image, "Tasks");
    for part in ["Goal: 8", "Release: Wed", "Done rises", "expected from Wed"] {
        assert!(said.contains(part), "{part:?} is not in {said:?}");
    }
}

#[test]
fn charts_without_values_draw() {
    let none: [(&str, f32); 0] = [];
    let empty: [Series; 0] = [];
    let days: [&str; 0] = [];
    let mut app = show(Column::new([
        Widget::from(AnnotatedChart::new("Notes", days, empty, [])),
        GlassBars::new("Bars", none).live(3).into(),
        ParticleLine::new("Line", none).into(),
        ParticleRings::new("Rings", [Goal::new("Nothing", 3.0, 0.0)]).into(),
        RegionMap::new("Map", []).into(),
        RegionMap::new("Globe", []).globe().into(),
    ]));
    app.settle();
    assert_eq!(value(&app, SemanticRole::Image, "Rings"), "Nothing: 3 of 0");
}

#[test]
fn a_gauge_names_the_zone_of_its_value() {
    let zones = [
        Zone::new(60.0, Color::WHITE, "good"),
        Zone::new(100.0, Color::BLACK, "too high"),
    ];
    let gauge = |value| {
        NeedleGauge::new("Memory", value, 0.0..=100.0)
            .unit("%")
            .zones(zones.clone())
    };
    let app = show(gauge(60.0));
    assert_eq!(value(&app, SemanticRole::Meter, "Memory"), "60%, good");
    let app = show(gauge(480.0));
    assert_eq!(value(&app, SemanticRole::Meter, "Memory"), "100%, too high");
    let app = show(gauge(f32::NAN));
    assert_eq!(value(&app, SemanticRole::Meter, "Memory"), "0%, good");
}

#[test]
fn every_dot_of_a_dither_shows_at_its_own_density() {
    let mut all: Vec<f32> = (0..16).map(|dot| threshold(dot / 4, dot % 4)).collect();
    all.sort_by(f32::total_cmp);
    assert!(all.windows(2).all(|pair| pair[1] - pair[0] > 0.06));
    assert!(all[0] > 0.0 && all[15] < 1.0);
    assert!((threshold(6, 9) - threshold(2, 1)).abs() < f32::EPSILON);
}

#[test]
fn a_point_is_within_an_outline_even_where_it_bends() {
    let hook = [
        (0.0, 0.0),
        (9.0, 0.0),
        (9.0, 9.0),
        (6.0, 9.0),
        (6.0, 3.0),
        (0.0, 3.0),
    ];
    let hook = hook.map(|(x, y)| Offset::new(x, y));
    assert!(within(&hook, Offset::new(7.0, 7.0)));
    assert!(!within(&hook, Offset::new(3.0, 7.0)));
    assert!(!within(&[], Offset::ZERO));
}

fn halves() -> RegionMap {
    let half = |west: f32| {
        let east = west + 10.0;
        vec![[west, 5.0], [east, 5.0], [east, -5.0], [west, -5.0]]
    };
    let regions = [
        Region::new("West", 120.0, [half(-10.0)]),
        Region::new("East", None, [half(0.0)]),
    ];
    RegionMap::new("Visits", regions)
}

#[test]
fn a_map_tells_about_the_region_under_the_pointer() {
    let hovered = Signal::new(None);
    let map = halves().hovered(hovered.clone());
    let mut app = show(SizedBox::new().width(400.0).height(240.0).child(map));
    assert_eq!(
        value(&app, SemanticRole::Image, "Visits"),
        "West: 120; East: Not known"
    );
    let middle = center(app.node(SemanticRole::Image, "Visits").bounds);
    app.move_to(Offset::new(middle.x - 60.0, middle.y));
    assert_eq!(hovered.get_untracked(), Some(0));
    app.move_to(Offset::new(middle.x + 60.0, middle.y));
    assert_eq!(hovered.get_untracked(), Some(1));
}

#[test]
fn a_globe_turns_with_the_drag() {
    let hovered = Signal::new(None);
    let map = halves().globe().hovered(hovered.clone());
    let mut app = show(SizedBox::new().width(400.0).height(240.0).child(map));
    let all = center(app.node(SemanticRole::Image, "Visits").bounds);
    // The scale of colours is under the globe.
    let middle = Offset::new(all.x, all.y - 13.0);
    app.move_to(Offset::new(middle.x - 8.0, middle.y));
    assert_eq!(hovered.get_untracked(), Some(0));
    // What was in the middle goes to the side.
    app.drag(middle, Offset::new(middle.x + 80.0, middle.y));
    app.move_to(Offset::new(middle.x - 8.0, middle.y));
    assert_eq!(hovered.get_untracked(), None);
}

#[test]
fn a_map_card_shows_the_figure_of_a_region() {
    let mut app = show(
        SizedBox::new()
            .width(300.0)
            .child(MapStat::new("Visits", "120", halves()).change(4.0)),
    );
    assert!(app.dump().contains("In all regions"));
    let middle = center(app.node(SemanticRole::Image, "Visits").bounds);
    app.move_to(Offset::new(middle.x + 30.0, middle.y));
    assert!(app.dump().contains("\"East\"") && app.dump().contains("Not known"));
}

#[test]
fn a_change_is_read_with_its_figure() {
    let flow = StatFlow::new("Sessions", [("Mon", 3.0), ("Tue", 4.0)]).change(-2.5);
    let app = show(flow);
    let said = value(&app, SemanticRole::Image, "Sessions");
    assert!(
        said.ends_with("-2.5% compared to the period before"),
        "{said}"
    );
}

#[test]
fn replaying_builds_it_again() {
    let built = Rc::new(Cell::new(0));
    let count = built.clone();
    let mut app = show(Replay::new(move || {
        count.set(count.get() + 1);
        Text::new("Moves")
    }));
    let before = built.get();
    app.click(SemanticRole::Button, "Play again");
    assert!(built.get() > before);
}

#[test]
fn panels_are_below_each_other_where_it_is_narrow() {
    let places = |width: f32| {
        let panels = ["One", "Two"].map(|name| Panel::new(name, Text::new("Content")));
        let board = Dashboard::new("Board").panels_of(40.0, panels);
        let app = Harness::sized(
            Theme::light(),
            [900, 480],
            Align::new(
                Alignment::TOP_LEFT,
                SizedBox::new().width(width).child(board),
            ),
        );
        ["One", "Two"].map(|name| {
            let node = app.nodes().find(|node| node.label.as_deref() == Some(name));
            node.expect("the title of the panel").bounds.origin
        })
    };
    let [one, two] = places(760.0);
    assert!((one.y - two.y).abs() < 1.0 && two.x > one.x);
    let [one, two] = places(400.0);
    assert!(two.y > one.y && (one.x - two.x).abs() < 1.0);
}
