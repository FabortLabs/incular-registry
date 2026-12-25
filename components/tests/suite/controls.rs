//! The behaviour of the second part of the SmoothUI components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    ncdai::wheel_picker::WheelPicker,
    pricing::{Period, Plan, Pricing},
    scroll_area::ScrollArea,
    shopping_cart::{CartLine, ShoppingCart, sum},
    smoothui::{
        bow_slider::BowSlider,
        caffeine_trace::{CaffeineTrace, Cup, left_at},
        count_badge::CountBadge,
        exposure_slider::ExposureSlider,
        filament_timer::FilamentTimer,
        helpful_pulse::{Answer, HelpfulPulse},
        latch_key::LatchKey,
        mixing_rail::MixingRail,
        notched_option::NotchedOption,
        paper_fan::PaperFan,
        pinned_list::{PinItem, PinnedList},
        relay_code::RelayCode,
        route_matrix::{RouteMatrix, Strategy},
        series_drop::{Series, SeriesDrop},
        step_layers::{Layer, StepLayers},
        undo_list::{Entry, UndoList},
        wipe::Wipe,
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [600, 500],
        Center::new(SizedBox::new().width(400.0).child(content)),
    )
}

#[test]
fn a_badge_says_how_many() {
    let count = Signal::new(3);
    let mut app = show(CountBadge::new(count.clone(), Text::new("Mail")));
    assert!(app.find(Role::Status, "3 notifications").is_some());
    count.set(1);
    app.settle();
    assert!(app.find(Role::Status, "1 notification").is_some());
    count.set(0);
    app.settle();
    assert!(app.find(Role::Status, "1 notification").is_none());
}

#[test]
fn a_timer_counts_while_it_runs() {
    let (seconds, running) = (Signal::new(59), Signal::new(true));
    let mut app = show(FilamentTimer::new(
        "Recording",
        seconds.clone(),
        running.clone(),
    ));
    app.settle();
    app.settle();
    let count = seconds.get();
    assert!((60..=61).contains(&count), "{count}");
    let node = app.node(Role::Status, "Recording");
    assert_eq!(node.value.as_deref(), Some("1:00"));
    running.set(false);
    app.settle();
    app.settle();
    app.settle();
    assert_eq!(seconds.get(), count, "it stands still");
}

#[test]
fn a_vote_is_explained_and_taken_back() {
    let answers = Rc::new(RefCell::new(Vec::new()));
    let own = answers.clone();
    let mut app = show(HelpfulPulse::new("Did it help?", move |answer| {
        own.borrow_mut().push(answer);
    }));
    app.click(Role::Button, "Not helpful");
    app.click(Role::Button, "Send the comment");
    app.click(Role::TextField, "Comment");
    app.text("Too short");
    app.click(Role::Button, "Send the comment");
    assert!(app.find(Role::Text, "Thanks for your feedback").is_some());
    app.click(Role::Button, "Undo");
    assert!(app.find(Role::Button, "Helpful").is_some());
    let text = "Too short".to_string();
    let expected = [
        Answer::Vote(false),
        Answer::Comment {
            helpful: false,
            text,
        },
        Answer::Undone,
    ];
    assert_eq!(*answers.borrow(), expected);
}

#[test]
fn a_key_and_a_fan_stay_as_they_are_put() {
    let (down, open) = (Signal::new(false), Signal::new(false));
    let mut app = show(LatchKey::new("Lights", down.clone(), |size, _| {
        SizedBox::new().width(size).height(size).into()
    }));
    app.click(Role::Button, "Lights");
    assert!(down.get());
    let mut app = show(PaperFan::new(
        "Photos",
        [Text::new("A"), Text::new("B")],
        open.clone(),
    ));
    app.click(Role::Button, "Photos");
    assert!(open.get());
}

#[test]
fn rails_and_strips_move_by_key_and_by_drag() {
    let close = |value: &Signal<f64>, to: f64| {
        let value = value.get();
        assert!((value - to).abs() < 0.01, "{value} and not {to}");
    };
    let level = Signal::new(50.0);
    let mut app = show(MixingRail::new("Voice", level.clone()));
    let middle = center(app.node(Role::Slider, "Voice").bounds);
    app.drag(middle, middle + Offset::new(400.0, 0.0));
    close(&level, 100.0);
    app.key(Code::ArrowLeft);
    close(&level, 99.0);
    let light = Signal::new(0.0);
    let mut app = show(ExposureSlider::new("Light", light.clone()));
    let middle = center(app.node(Role::Slider, "Light").bounds);
    app.drag(middle, middle + Offset::new(-52.0, 0.0));
    close(&light, 4.0);
    app.key(Code::ArrowRight);
    close(&light, 5.0);
    app.drag(middle, middle + Offset::new(-2_000.0, 0.0));
    close(&light, 50.0);
}

#[test]
fn a_new_code_is_asked_for() {
    let code = Signal::new("AB-1".to_string());
    let own = code.clone();
    let mut app = show(RelayCode::new(code, move || {
        own.set("CD-2".into());
    }));
    assert!(app.find(Role::Text, "Code AB-1").is_some());
    app.click(Role::Button, "New code");
    assert!(app.find(Role::Text, "Code CD-2").is_some());
    app.click(Role::Button, "Copy code");
    assert!(
        app.find(Role::Button, "Copied").is_none(),
        "without a clipboard"
    );
}

#[test]
fn a_strategy_changes_the_shares() {
    let strategy = |name: &str, shares: [u8; 2]| Strategy {
        name: name.into(),
        cost: format!("{name} cost"),
        shares: shares.to_vec(),
    };
    let strategies = [strategy("Cheap", [90, 10]), strategy("Best", [0, 100])];
    let chosen = Signal::new(0);
    let matrix = RouteMatrix::new("Which", ["Small", "Large"], strategies, chosen.clone());
    let mut app = show(matrix);
    assert!(app.find(Role::Text, "90 %").is_some());
    app.click(Role::Radio, "Best");
    assert_eq!(chosen.get(), 1);
    assert!(app.find(Role::Text, "100 %").is_some());
    assert!(app.find(Role::Text, "Best cost").is_some());
}

#[test]
fn cups_wear_off_and_move() {
    let cup = [Cup::new("Tea", 100.0, 8.0)];
    assert!(left_at(&cup, 7.9).abs() < 0.01, "before it there is none");
    let half = left_at(&cup, 13.0);
    assert!((half - 50.0).abs() < 0.5, "{half}");
    let cups = Signal::new(cup.to_vec());
    let hour = || cups.get().first().map(|cup| cup.hour);
    let mut app = show(CaffeineTrace::new(cups.clone()));
    let place = center(app.node(Role::Slider, "Tea").bounds);
    app.drag(place, place + Offset::new(92.0, 0.0));
    assert_eq!(hour(), Some(14.0));
    app.key(Code::ArrowLeft);
    assert_eq!(hour(), Some(13.75));
    let value = app.node(Role::Slider, "Tea").value.clone();
    assert_eq!(value.as_deref(), Some("13:45"));
}

fn entries() -> Signal<Vec<Entry>> {
    Signal::new(vec![Entry::new(1, "A", ""), Entry::new(2, "B", "")])
}

#[test]
fn an_entry_comes_back_or_goes_for_good() {
    let (list, gone) = (entries(), Rc::new(RefCell::new(Vec::new())));
    let own = gone.clone();
    let mut app = show(UndoList::new("Files", list.clone(), move |entry| {
        own.borrow_mut().push(entry.id);
    }));
    app.click(Role::Button, "Delete A");
    app.click(Role::Button, "Bring back A");
    app.advance(Duration::from_secs(5));
    assert_eq!(list.get().len(), 2);
    app.click(Role::Button, "Delete B");
    app.advance(Duration::from_secs(5));
    app.advance(Duration::from_secs(1));
    assert_eq!(*gone.borrow(), [2]);
    assert_eq!(list.get().len(), 1);
}

#[test]
fn rows_are_pinned_up_to_a_number() {
    let pinned = Signal::new(vec![1]);
    let items = ["A", "B", "C"].map(|name| PinItem::new(name, "Text"));
    let mut app = show(PinnedList::new(items, pinned.clone()).most(2));
    let top = |app: &Harness, name: &str| app.node(Role::Button, name).bounds.origin.y;
    assert!(top(&app, "B") < top(&app, "A"));
    app.click(Role::Button, "C");
    assert_eq!(pinned.get(), [1, 2]);
    app.advance(Duration::from_secs(1));
    assert!(top(&app, "C") < top(&app, "A"));
    app.click(Role::Button, "A");
    assert_eq!(pinned.get(), [1, 2], "there is no more room");
    app.click(Role::Button, "B");
    assert_eq!(pinned.get(), [2]);
}

#[test]
fn steps_and_options_are_chosen() {
    let active = Signal::new(0);
    let layers = ["One", "Two"].map(|name| Layer::new(name, Text::new("On it")));
    let mut app = show(StepLayers::new("Step", layers, active.clone()));
    app.click(Role::Radio, "Two");
    assert_eq!(active.get(), 1);
    app.key(Code::ArrowUp);
    assert_eq!(active.get(), 0);
    let chosen = Signal::new(false);
    let mut app = show(NotchedOption::new("Paint", "Two coats", chosen.clone()));
    app.click(Role::Checkbox, "Paint");
    assert!(chosen.get());
}

#[test]
fn a_bent_rail_throws_its_marker_further() {
    let value = Signal::new(0.0);
    let mut app = show(BowSlider::new("Far", value.clone()));
    let bounds = app.node(Role::Slider, "Far").bounds;
    let start = Offset::new(bounds.origin.x + 14.0, bounds.origin.y + 80.0);
    app.drag(start, start + Offset::new(186.0, 0.0));
    assert!((value.get() - 50.0).abs() < 0.01, "{}", value.get());
    app.advance(Duration::from_secs(2));
    app.drag(start, start + Offset::new(186.0, 47.0));
    assert!(value.get() > 54.0, "{}", value.get());
    app.key(Code::Home);
    assert!(value.get().abs() < 0.01);
}

#[test]
fn a_series_is_dropped_into_the_chart() {
    let shown = Signal::new(vec![0]);
    let series = ["Oak", "Pine"].map(|name| Series::new(name, Color::BLACK, [1.0, 2.0, 3.0]));
    let mut app = show(SeriesDrop::new("Wood", series, shown.clone()));
    let chip = center(app.node(Role::Button, "Pine").bounds);
    app.drag(chip, chip - Offset::new(-60.0, 100.0));
    assert_eq!(shown.get(), [0, 1]);
    app.click(Role::Button, "Oak");
    assert_eq!(shown.get(), [1]);
    app.hover_at(chip - Offset::new(60.0, 100.0));
    assert!(app.find(Role::Text, "1.0").is_some());
}

#[test]
fn a_wipe_leaves_the_new_one() {
    let key = Signal::new(0);
    let own = key.clone();
    let mut app = show(SizedBox::new().height(200.0).child(Builder::new(move |_| {
        let key = own.get();
        Wipe::new(key, Text::new(format!("Scene {key}"))).into()
    })));
    assert!(app.find(Role::Text, "Scene 0").is_some());
    key.set(1);
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Text, "Scene 1").is_some());
    assert!(app.find(Role::Text, "Scene 0").is_none());
}

#[test]
fn a_wheel_picker_keeps_the_page_still() {
    let chosen = Signal::new(3);
    let options = (0..10).map(|index| index.to_string());
    let picker = WheelPicker::new("Hour", options, chosen.clone());
    let picker = SizedBox::new().width(100.0).height(180.0).child(picker);
    let page = Column::new([Widget::from(picker), SizedBox::new().height(900.0).into()]);
    let mut app = Harness::sized(Theme::light(), [300, 300], ScrollArea::new(page));
    let place = |app: &Harness| center(app.node(Role::Slider, "Hour").bounds);
    let before = place(&app);
    app.wheel(before, -50.0);
    app.settle();
    assert_ne!(chosen.get_untracked(), 3);
    assert_eq!(place(&app), before);
}

#[test]
fn a_plan_is_priced_by_period_and_chosen() {
    let (period, chosen) = (Signal::new(Period::Month), Rc::new(RefCell::new(None)));
    let own = chosen.clone();
    let plans = [
        Plan::new("One", "$2", "$1"),
        Plan::new("Two", "$4", "$3").action("Take two"),
    ];
    let mut app = show(Pricing::new(plans, period, move |index| {
        *own.borrow_mut() = Some(index);
    }));
    assert!(app.find(Role::Text, "$4").is_some());
    app.click(Role::Radio, "Yearly");
    assert!(app.find(Role::Text, "$3").is_some());
    app.click(Role::Button, "Take two");
    assert_eq!(*chosen.borrow(), Some(1));
}

#[test]
fn a_cart_sums_up_what_is_in_it() {
    let lines = Signal::new(vec![
        CartLine::new(1, "Rope", 1_500),
        CartLine::new(2, "Hook", 250),
    ]);
    let cart = ShoppingCart::new(lines.clone(), || {}).delivery(500, Some(3_000));
    let mut app = show(cart);
    assert!(app.find(Role::Text, "$22.50").is_some());
    assert!(
        app.find(Role::Text, "Free delivery for $12.50 more")
            .is_some()
    );
    app.click(Role::Button, "One Rope more");
    assert_eq!(sum(&lines.get()), 3_250);
    assert!(app.find(Role::Text, "Free").is_some());
    app.click(Role::Button, "Remove Rope");
    assert_eq!(lines.get().len(), 1);
    app.click(Role::Button, "Remove Hook");
    assert!(app.find(Role::Text, "Nothing in here yet").is_some());
}
