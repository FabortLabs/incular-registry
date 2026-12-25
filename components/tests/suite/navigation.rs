//! The behaviour of the sidebar and the chart.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    chart::{Chart, ChartSeries},
    drawing::{dashes, readable},
    sidebar::{Sidebar, SidebarCollapse, SidebarLayout, SidebarState, sidebar_trigger},
    sidebar_items::{SidebarItem, SidebarSection},
    theme::Theme,
};

fn app(state: &SidebarState, collapse: SidebarCollapse, width: u16) -> (Harness, Signal<bool>) {
    let open = Signal::new(false);
    let children = open.clone();
    let sidebar = move || {
        let items = [
            SidebarItem::new("Home").active(true).on_press(|| {}),
            SidebarItem::new("Inbox").badge("3").on_press(|| {}),
            SidebarItem::new("Library").children(children.clone(), [SidebarItem::new("Albums")]),
        ];
        Sidebar::new("Main", [SidebarSection::new(items).title("Places")]).collapse(collapse)
    };
    let page = Align::new(Alignment::TOP_RIGHT, sidebar_trigger(state));
    let layout = SidebarLayout::new(state.clone(), sidebar, page);
    let app = Harness::sized(Theme::light(), [width, 600], layout);
    (app, open)
}

const TRIGGER: &str = "Toggle the sidebar";

fn width_of(app: &Harness, label: &str) -> f32 {
    app.node(Role::Link, label).bounds.size.width
}

#[test]
fn a_sidebar_hides_and_comes_back() {
    let state = SidebarState::new(true);
    let (mut app, _) = app(&state, SidebarCollapse::Hide, 1000);
    assert!(
        app.find(Role::Navigation, "Main").is_some(),
        "{}",
        app.dump()
    );
    assert!(app.node(Role::Link, "Home").state.selected);
    assert!(app.find(Role::Link, "Inbox, 3").is_some());
    app.click(Role::Button, TRIGGER);
    assert!(!state.is_open());
    assert!(app.find(Role::Navigation, "Main").is_none());
    // The focus is on the trigger, inside the layout.
    app.key_as(Code::KeyB, &KeyboardKey::default(), Modifiers::CONTROL);
    app.settle();
    assert!(state.is_open());
    assert!(app.find(Role::Navigation, "Main").is_some());
}

#[test]
fn a_sidebar_folds_to_icons() {
    let state = SidebarState::new(true);
    let (mut app, _) = app(&state, SidebarCollapse::Icons, 1000);
    assert!(width_of(&app, "Home") > 200.0);
    app.click(Role::Button, TRIGGER);
    let width = width_of(&app, "Home");
    assert!((31.0..=33.0).contains(&width), "{width}");
}

#[test]
fn an_item_shows_the_ones_under_it() {
    let state = SidebarState::new(true);
    let (mut app, open) = app(&state, SidebarCollapse::Hide, 1000);
    assert!(app.find(Role::Link, "Albums").is_none());
    app.click(Role::Button, "Library");
    assert!(open.get_untracked());
    assert!(app.find(Role::Link, "Albums").is_some(), "{}", app.dump());
}

#[test]
fn a_sidebar_covers_a_narrow_page() {
    let state = SidebarState::new(true);
    let (mut app, _) = app(&state, SidebarCollapse::Hide, 400);
    assert!(app.find(Role::Navigation, "Main").is_none());
    app.click(Role::Button, TRIGGER);
    assert!(
        app.find(Role::Navigation, "Main").is_some(),
        "{}",
        app.dump()
    );
    app.key(Code::Escape);
    assert!(app.find(Role::Navigation, "Main").is_none());
    app.click(Role::Button, TRIGGER);
    state.close_over();
    app.settle();
    assert!(app.find(Role::Navigation, "Main").is_none());
    assert!(state.is_open(), "it stays open for a wide window");
}

#[test]
fn a_chart_hides_a_series() {
    let series = [
        ChartSeries::bars("Desktop", [10.0, 20.0]),
        ChartSeries::line("Mobile", [30.0, 40.0]),
    ];
    let chart = Chart::new("Visitors", ["Mon", "Tue"], series);
    let chart = SizedBox::new().width(400.0).height(300.0).child(chart);
    let mut app = Harness::new(Theme::light(), chart);
    let spoken = |app: &Harness| {
        let node = app.node(Role::Image, "Visitors");
        node.value.clone().unwrap_or_default()
    };
    assert!(spoken(&app).contains("40"));
    app.click(Role::Button, "Mobile");
    assert!(!spoken(&app).contains("40"), "{}", spoken(&app));
    assert!(spoken(&app).contains("20"));
    // Without any there is still a chart, and a way back.
    app.click(Role::Button, "Desktop");
    app.click(Role::Button, "Mobile");
    assert!(spoken(&app).contains("40"));
}

#[test]
fn dashes_go_on_around_corners() {
    let corner = [Offset::ZERO, Offset::new(5.0, 0.0), Offset::new(5.0, 5.0)];
    let expected = [
        [Offset::ZERO, Offset::new(3.0, 0.0)],
        [Offset::new(4.0, 0.0), Offset::new(5.0, 0.0)],
        [Offset::new(5.0, 0.0), Offset::new(5.0, 2.0)],
        [Offset::new(5.0, 3.0), Offset::new(5.0, 5.0)],
    ];
    assert_eq!(dashes(&corner, 3.0, 1.0), expected);
    assert!(dashes(&corner, 0.0, 0.0).is_empty());
    assert!(dashes(&[Offset::ZERO, Offset::ZERO], 3.0, 1.0).is_empty());
}

#[test]
fn text_on_a_color_is_the_readable_one() {
    let blue = Color::from_argb32(0xff_1d_4e_d8);
    let yellow = Color::from_argb32(0xff_fa_cc_15);
    assert_eq!(readable(blue), Color::WHITE);
    assert_eq!(readable(yellow), Color::BLACK);
}
