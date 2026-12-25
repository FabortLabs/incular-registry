//! What the Dice UI components do when they are used.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role, text::TextSelection};
use incular_registry_components::ui::{
    button::Button,
    diceui::{
        action_bar::ActionBar,
        angle_slider::AngleSlider,
        badge_overflow::BadgeOverflow,
        checkbox_group::CheckboxGroup,
        cropper::{Crop, Cropper},
        editable::Editable,
        faceted::{FacetOption, Faceted},
        key_value::{KeyValue, parse},
        mention::{Mention, mention_at},
        query_builder::{Compare, Query, QueryBuilder},
        relative_time_card::ago,
        scroll_spy::{ScrollSpy, SpySection},
        segmented_input::{Segment, SegmentedInput},
        selection_toolbar::{SelectionAction, SelectionToolbar},
        shortcut_recorder::ShortcutRecorder,
        shortcuts_dialog::{ShortcutGroup, ShortcutsDialog},
        speed_dial::{SpeedAction, SpeedDial},
        tour::{Tour, TourStep},
    },
    theme::Theme,
};
use std::{collections::BTreeSet, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn sized(content: impl Into<Widget>) -> Harness {
    show(SizedBox::new().width(400.0).child(content))
}

fn says(app: &Harness, text: &str) -> bool {
    app.nodes().any(|node| {
        node.label
            .as_deref()
            .is_some_and(|label| label.contains(text))
            || node
                .value
                .as_deref()
                .is_some_and(|value| value.contains(text))
    })
}

#[test]
fn a_bar_is_there_while_something_is_selected() {
    let selected = Signal::new(0);
    let clear = selected.clone();
    let page = SizedBox::new().height(200.0).child(Button::new("Page"));
    let bar = ActionBar::new(page, selected.clone(), [Button::new("Share")]).on_clear(move || {
        clear.set(0);
    });
    let mut app = sized(bar);
    assert!(app.find(Role::Button, "Share").is_none());
    selected.set(3);
    app.settle();
    assert!(says(&app, "3 selected"));
    app.click(Role::Button, "Clear selection");
    assert_eq!(selected.get_untracked(), 0);
    app.advance(Duration::from_millis(500));
    app.settle();
    assert!(app.find(Role::Button, "Share").is_none());
    selected.set(2);
    app.settle();
    app.key(Code::Tab);
    app.key(Code::Escape);
    assert_eq!(selected.get_untracked(), 0);
}

#[test]
fn an_angle_goes_around() {
    let angle = Signal::new(350);
    let mut app = show(AngleSlider::new("Angle", angle.clone()).step(5));
    let ring = app.node(Role::Slider, "Angle").bounds;
    app.key(Code::Tab);
    for expected in [355, 0, 5] {
        app.key(Code::ArrowRight);
        assert_eq!(angle.get_untracked(), expected);
    }
    app.key(Code::PageDown);
    assert_eq!(angle.get_untracked(), 315);
    app.key(Code::End);
    assert_eq!(angle.get_untracked(), 355);
    let middle = center(ring);
    app.click_at(Offset::new(middle.x + 50.0, middle.y));
    assert_eq!(angle.get_untracked(), 90);
    let below = Offset::new(middle.x, middle.y + 50.0);
    app.drag(Offset::new(middle.x + 50.0, middle.y), below);
    assert_eq!(angle.get_untracked(), 180);
}

#[test]
fn badges_without_room_are_counted() {
    let labels = ["One", "Two", "Three", "Four", "Five", "Six"];
    let app = show(
        SizedBox::new()
            .width(150.0)
            .child(BadgeOverflow::new(labels)),
    );
    assert!(says(&app, "One"));
    assert!(says(&app, "and "));
    let all = show(
        SizedBox::new()
            .width(600.0)
            .child(BadgeOverflow::new(labels)),
    );
    assert!(says(&all, "Six") && !says(&all, "and "));
}

#[test]
fn one_box_checks_all() {
    let checked = Signal::new(BTreeSet::from([1]));
    let group = CheckboxGroup::new("Folders", ["A", "B"], checked.clone()).all("All");
    let mut app = show(group);
    app.click(Role::Checkbox, "All");
    assert_eq!(checked.get_untracked(), BTreeSet::from([0, 1]));
    app.click(Role::Checkbox, "A");
    assert_eq!(checked.get_untracked(), BTreeSet::from([1]));
    app.click(Role::Checkbox, "All");
    app.click(Role::Checkbox, "All");
    assert!(checked.get_untracked().is_empty());
}

#[test]
fn a_crop_stays_in_the_picture() {
    let crop = Signal::new(Crop::default());
    let cropper = Cropper::new("Photo", SizedBox::expand(), 2.0, crop);
    let mut app = sized(cropper.clone());
    let whole = cropper.area();
    assert!((whole.width - 0.5).abs() < 0.001 && (whole.height - 1.0).abs() < 0.001);
    let place = center(app.node(Role::Image, "Photo").bounds);
    app.drag(place, Offset::new(place.x + 900.0, place.y + 900.0));
    let area = cropper.area();
    assert!(area.left.abs() < 0.001 && area.top.abs() < 0.001);
    app.wheel(place, -200.0);
    assert!(cropper.area().width < whole.width);
    app.key(Code::Tab);
    for _ in 0..80 {
        app.key(Code::ArrowRight);
        app.key(Code::ArrowDown);
    }
    let area = cropper.area();
    assert!((area.left + area.width - 1.0).abs() < 0.001);
    assert!((area.top + area.height - 1.0).abs() < 0.001);
}

#[test]
fn a_text_is_changed_in_place() {
    let text = Signal::new("Old".to_owned());
    let mut app = sized(Editable::new("Title", text.clone()));
    app.click(Role::Button, "Edit Title");
    app.text("New");
    app.key(Code::Enter);
    assert_eq!(text.get_untracked(), "New");
    app.key(Code::Enter);
    app.text("Other");
    app.key(Code::Escape);
    assert_eq!(text.get_untracked(), "New");
    assert_eq!(app.focused(), Some("Edit Title"));
}

#[test]
fn leaving_the_field_keeps_the_text() {
    let text = Signal::new("Old".to_owned());
    let editable = Editable::new("Title", text.clone());
    let page = Column::new([Widget::from(editable), Button::new("Next").into()]);
    let mut app = sized(page.main_axis_size(MainAxisSize::Min));
    app.click(Role::Button, "Edit Title");
    app.text("New");
    app.click(Role::Button, "Next");
    assert_eq!(text.get_untracked(), "New");
}

#[test]
fn several_are_chosen_before_the_list_closes() {
    let chosen = Signal::new(BTreeSet::new());
    let options = ["Red", "Green", "Blue"].map(FacetOption::new);
    let mut app = show(Faceted::new("Colour", chosen.clone(), options));
    app.click(Role::Button, "Colour");
    app.key(Code::Enter);
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(chosen.get_untracked(), BTreeSet::from([0, 1]));
    app.text("blu");
    app.key(Code::Enter);
    assert_eq!(chosen.get_untracked(), BTreeSet::from([0, 1, 2]));
    app.click(Role::Button, "Clear");
    assert!(chosen.get_untracked().is_empty());
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::TextField, "Search Colour").is_none());
}

#[test]
fn pairs_are_pasted() {
    let text = "# hosts\nexport A=1\n\nB = \"two words\"\nnothing\nC='x=y'";
    let pairs = [("A", "1"), ("B", "two words"), ("C", "x=y")];
    let pairs = pairs.map(|(name, value)| (name.to_owned(), value.to_owned()));
    assert_eq!(parse(text), pairs);

    let seen = Signal::new(Vec::new());
    let now = seen.clone();
    let list = KeyValue::new("Name", [("", ""), ("Z", "9")]).on_change(move |pairs| {
        now.set(pairs.to_vec());
    });
    let mut app = sized(list);
    app.click(Role::TextField, "Name 1");
    app.text("A=1");
    let z = ("Z".to_owned(), "9".to_owned());
    assert_eq!(seen.get_untracked(), [pairs[0].clone(), z.clone()]);
    app.click(Role::Button, "Remove 1");
    assert_eq!(seen.get_untracked(), [z]);
}

#[test]
fn a_mention_needs_a_word_of_its_own() {
    assert_eq!(mention_at("hi @ad", 6, '@'), Some(3..6));
    assert_eq!(mention_at("@", 1, '@'), Some(0..1));
    assert_eq!(mention_at("ada@example", 11, '@'), None);
    assert_eq!(mention_at("@ada and", 8, '@'), None);
    assert_eq!(mention_at("hi", 9, '@'), None);
}

#[test]
fn a_name_is_mentioned() {
    let text = TextEditingController::new();
    let mut app = sized(Mention::new("Say", text.clone(), ["Ada", "Alan", "Grace"]));
    app.click(Role::TextField, "Say");
    app.text("Hi @");
    app.text("a");
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(text.text(), "Hi @Alan ");
    app.text("and @gr");
    app.key(Code::Enter);
    assert_eq!(text.text(), "Hi @Alan and @Grace ");
}

#[test]
fn a_query_is_changed() {
    let start = Query::all([Query::rule(0, Compare::Is, "x")]);
    let query = Signal::new(start.clone());
    let now = query.clone();
    let builder = QueryBuilder::new(["Name", "Age"], start).on_change(move |query| {
        now.set(query.clone());
    });
    let mut app = sized(builder);
    let fields = ["Name", "Age"].map(str::to_owned);
    let words = |query: &Signal<Query>| query.get_untracked().words(&fields).to_string();
    app.click(Role::Button, "Group");
    assert_eq!(words(&query), "Name is \"x\" and (Name is \"\")");
    app.click(Role::Button, "Joined by");
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(words(&query), "Name is \"x\" or (Name is \"\")");
    app.click(Role::Button, "Remove condition");
    assert_eq!(words(&query), "(Name is \"\")");
    app.click(Role::Button, "Remove group");
    assert_eq!(words(&query), "");
}

#[test]
fn time_is_told_in_the_largest_unit() {
    let now = 1_000_000_000;
    assert_eq!(ago(now - 5, now), "just now");
    assert_eq!(ago(now - 60, now), "1 minute ago");
    assert_eq!(ago(now - 7_300, now), "2 hours ago");
    assert_eq!(ago(now + 3 * 86_400, now), "in 3 days");
    assert_eq!(ago(now - 40_000_000, now), "1 year ago");
}

#[test]
fn a_link_scrolls_to_its_section() {
    let section = |title: &str| SpySection::new(title, 300.0, SizedBox::expand());
    let spy = ScrollSpy::new(["One", "Two", "Three"].map(section));
    let mut app = show(SizedBox::new().width(400.0).height(200.0).child(spy));
    let read = |app: &Harness| {
        let selected = app
            .nodes()
            .find(|node| node.role == Role::Link && node.state.selected);
        selected.and_then(|node| node.label.clone())
    };
    assert_eq!(read(&app).as_deref(), Some("One"));
    app.click(Role::Link, "Two");
    app.advance(Duration::from_secs(1));
    app.settle();
    assert_eq!(read(&app).as_deref(), Some("Two"));
    app.wheel(Offset::new(400.0, 240.0), 2000.0);
    app.settle();
    assert_eq!(read(&app).as_deref(), Some("Three"));
}

#[test]
fn arrows_go_from_field_to_field() {
    let first = TextEditingController::with_text("1");
    let second = TextEditingController::with_text("2");
    let input = SegmentedInput::new(
        "Parts",
        [
            Segment::new("A", first.clone()),
            Segment::new("B", second.clone()),
        ],
    );
    let mut app = sized(input);
    app.click(Role::TextField, "Parts: A");
    // Home and End do not move the caret on macOS.
    first.set_selection(TextSelection { base: 1, extent: 1 });
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Parts: B"));
    second.set_selection(TextSelection { base: 0, extent: 0 });
    app.key(Code::ArrowLeft);
    assert_eq!(app.focused(), Some("Parts: A"));
    assert_eq!(second.text(), "2");
}

#[test]
fn a_selection_brings_its_actions() {
    let quoted = Signal::new(String::new());
    let quote = quoted.clone();
    let text = Text::new("Analytical Engine").style(Theme::text(Color::BLACK));
    let toolbar = SelectionToolbar::new(
        Padding::new(EdgeInsets::only(0.0, 60.0, 0.0, 0.0), text),
        [SelectionAction::new("Quote", move |text| {
            quote.set(text);
        })],
    );
    let mut app = Harness::sized(
        Theme::light(),
        [400, 200],
        Align::new(Alignment::TOP_LEFT, toolbar),
    );
    assert!(app.find(Role::Button, "Quote").is_none());
    app.drag(Offset::new(1.0, 70.0), Offset::new(300.0, 70.0));
    app.settle();
    let button = app.node(Role::Button, "Quote").bounds;
    assert!(button.origin.y < 60.0, "{button:?} is over the text");
    app.click(Role::Button, "Quote");
    assert_eq!(quoted.get_untracked(), "Analytical Engine");
    app.settle();
    assert!(app.find(Role::Button, "Quote").is_none());
}

#[test]
fn a_shortcut_is_recorded() {
    let shortcut = Signal::new(None);
    let mut app = sized(ShortcutRecorder::new("Search", shortcut.clone()));
    app.click(Role::Button, "Search");
    app.key(Code::KeyK);
    assert_eq!(shortcut.get_untracked(), None);
    app.key_as(
        Code::KeyK,
        &KeyboardKey::default(),
        Modifiers::CONTROL | Modifiers::SHIFT,
    );
    let now = shortcut
        .get_untracked()
        .map(|shortcut| shortcut.to_string());
    assert_eq!(now.as_deref(), Some("Ctrl+Shift+K"));
    app.click(Role::Button, "Clear");
    assert_eq!(shortcut.get_untracked(), None);
}

#[test]
fn shortcuts_are_searched() {
    let groups = [
        ShortcutGroup::new("Pages").shortcut("Find", ["Ctrl", "F"]),
        ShortcutGroup::new("Files").shortcut("Save", ["Ctrl", "S"]),
    ];
    let mut app = show(ShortcutsDialog::new(Signal::new(true), groups));
    assert!(says(&app, "Find") && says(&app, "Save"));
    app.text("sav");
    app.settle();
    assert!(!says(&app, "Find") && says(&app, "Save"));
    app.text("zzz");
    app.settle();
    assert!(says(&app, "No shortcut does that"));
}

#[test]
fn a_dial_opens_and_closes() {
    let sent = Signal::new(false);
    let send = sent.clone();
    let draw = |_: Color| SizedBox::shrink().into();
    let action = SpeedAction::new("Send", draw, move || {
        send.set(true);
    });
    let mut app = show(SpeedDial::new("Actions", [action]));
    assert!(app.find(Role::Button, "Send").is_none());
    app.click(Role::Button, "Actions");
    app.advance(Duration::from_millis(400));
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::Button, "Send").is_none());
    app.click(Role::Button, "Actions");
    app.advance(Duration::from_millis(400));
    app.settle();
    app.click(Role::Button, "Send");
    assert!(sent.get_untracked());
    assert!(app.find(Role::Button, "Send").is_none());
}

#[test]
fn a_tour_goes_from_part_to_part() {
    let (at, seen) = (Signal::new(None), Signal::new(None));
    let end = seen.clone();
    let steps = [
        TourStep::new("First", "Here."),
        TourStep::new("Second", "There."),
    ];
    let tour = Tour::new(at.clone(), steps).on_end(move |all| {
        end.set(Some(all));
    });
    let page = Column::new([
        tour.stop(0, Button::new("A")),
        tour.stop(1, Button::new("B")),
    ]);
    let mut app = show(page.main_axis_size(MainAxisSize::Min));
    tour.start();
    app.settle();
    assert!(says(&app, "Here."));
    app.click(Role::Button, "Next");
    assert!(says(&app, "There.") && !says(&app, "Here."));
    app.click(Role::Button, "Back");
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Done");
    assert_eq!(
        (at.get_untracked(), seen.get_untracked()),
        (None, Some(true))
    );
    tour.start();
    app.settle();
    app.key(Code::Escape);
    assert_eq!(
        (at.get_untracked(), seen.get_untracked()),
        (None, Some(false))
    );
}
