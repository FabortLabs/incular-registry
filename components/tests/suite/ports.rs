//! The behaviour of the components ported from Motion Primitives, Prompt Kit,
//! Fancy Components, Kokonut UI and Chanhdai.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{CheckedState, Role},
};
use incular_registry_components::ui::{
    letters::{Split, Stagger, count, letters, right_to_left},
    motionprimitives::{
        animated_background::AnimatedBackground,
        dock::{Dock, DockItem},
        sliding_number::SlidingNumber,
        text_effect::TextEffect,
        text_scramble::scrambled,
        toolbar_expandable::{Tool, ToolbarExpandable},
        transition_panel::TransitionPanel,
    },
    theme::Theme,
};
use std::time::Duration;

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

/// Shows what `build` returns, rebuilt when a signal it reads changes.
fn live(build: impl Fn() -> Widget + 'static) -> Harness {
    show(Builder::new(move |_| build()))
}

fn labels(app: &Harness) -> Vec<&str> {
    app.nodes()
        .filter_map(|node| node.label.as_deref())
        .collect()
}

/// A callback that counts its calls.
fn counter() -> (Signal<u32>, impl Fn() + Clone + 'static) {
    let calls = Signal::new(0);
    let counted = calls.clone();
    (calls, move || counted.update(|calls| *calls += 1))
}

#[test]
fn text_splits_into_whole_letters() {
    assert_eq!(letters("ne\u{301}e"), ["n", "e\u{301}", "e"]);
    assert_eq!(letters("👩\u{200d}🚀!"), ["👩\u{200d}🚀", "!"]);
    assert_eq!(count("two words", Split::Letters), 8);
    assert_eq!(count("two words", Split::Words), 2);
    // Arabic letters connect, so words stay whole.
    assert!(right_to_left("مرحبا"));
    assert_eq!(count("مرحبا بك", Split::Letters), 2);
}

#[test]
fn staggered_pieces_start_in_turn() {
    let stagger = Stagger {
        each: Duration::from_millis(100),
        own: Duration::from_millis(100),
        count: 4,
    };
    assert_eq!(stagger.total(), Duration::from_millis(400));
    assert!(stagger.at(0.25, 0) > 0.99);
    assert!(stagger.at(0.25, 1) < 0.01);
    assert!(stagger.at(1.0, 3) > 0.99);
}

#[test]
fn animated_text_is_read_once_and_whole() {
    let app = show(TextEffect::new("Hello out there"));
    assert_eq!(labels(&app), ["Hello out there"]);
}

#[test]
fn scrambled_text_settles_from_the_start() {
    assert_eq!(scrambled("Hello you", "#", 0.0, 0), "##### ###");
    assert_eq!(scrambled("Hello you", "#", 0.5, 0), "Hello ###");
    assert_eq!(scrambled("Hello you", "#", 1.0, 9), "Hello you");
    assert_eq!(scrambled("Hello", "", 0.0, 0), "Hello");
    let jumble = "abcdefghijklmnop";
    assert_ne!(
        scrambled("Hello you", jumble, 0.0, 1),
        scrambled("Hello you", jumble, 0.0, 2),
    );
}

#[test]
fn a_sliding_number_is_written_as_configured() {
    let number = |value| SlidingNumber::new(value);
    assert_eq!(number(42.0).text(), "42");
    assert_eq!(number(5.0).digits(2).text(), "05");
    assert_eq!(number(-3.456).decimals(2).digits(2).text(), "-03.46");
    assert_eq!(number(-0.001).decimals(1).text(), "0.0");

    let value = Signal::new(9.0);
    let shown = value.clone();
    let mut app = live(move || SlidingNumber::new(shown.get()).into());
    assert_eq!(labels(&app), ["9"]);
    value.set(10.0);
    app.settle();
    assert_eq!(labels(&app), ["10"]);
}

fn dock(presses: impl Fn() + Clone + 'static) -> Dock {
    let item = |label: &str| {
        let icon = |_, size| SizedBox::new().width(size).height(size).into();
        DockItem::new(label, icon, presses.clone())
    };
    Dock::new("Apps", [item("Mail"), item("Notes"), item("Music")])
}

#[test]
fn a_dock_grows_under_the_pointer() {
    let (presses, press) = counter();
    let mut app = show(dock(press));
    let width = |app: &Harness, label| app.node(Role::Button, label).bounds.size.width;
    assert!((width(&app, "Mail") - 40.0).abs() < 0.1);
    app.hover_at(center(app.node(Role::Button, "Mail").bounds));
    assert!((width(&app, "Mail") - 64.0).abs() < 0.1);
    assert!((width(&app, "Notes") - 50.0).abs() < 0.1);
    assert!((width(&app, "Music") - 40.0).abs() < 0.1);
    app.click(Role::Button, "Notes");
    assert_eq!(presses.get(), 1);
    app.hover_at(Offset::new(5.0, 5.0));
    assert!((width(&app, "Mail") - 40.0).abs() < 0.1);
}

#[test]
fn a_dock_is_one_tab_stop_with_arrow_keys() {
    let (presses, press) = counter();
    let mut app = show(dock(press));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Mail"));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Notes"));
    app.key(Code::End);
    assert_eq!(app.focused(), Some("Music"));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Mail"));
    app.key(Code::Enter);
    assert_eq!(presses.get(), 1);
}

#[test]
fn an_animated_background_chooses_by_pointer_and_keyboard() {
    let selected = Signal::new(0);
    let mut app = show(AnimatedBackground::new(
        "Period",
        selected.clone(),
        ["Day", "Week", "Month"],
    ));
    app.node(Role::RadioGroup, "Period");
    app.click(Role::Radio, "Month");
    assert_eq!(selected.get(), 2);
    app.key(Code::ArrowLeft);
    assert_eq!(selected.get(), 1);
    assert_eq!(app.focused(), Some("Week"));
    assert_eq!(
        app.node(Role::Radio, "Week").state.checked,
        Some(CheckedState::Checked)
    );
}

#[test]
fn an_expandable_toolbar_opens_one_panel_at_a_time() {
    let open = Signal::new(None);
    let tool = |label: &str, text: &'static str| {
        let icon = |_| SizedBox::shrink().into();
        Tool::new(label, icon, move || Text::new(text).into())
    };
    let tools = [tool("Mail", "No mail"), tool("Files", "3 files")];
    let mut app = show(ToolbarExpandable::new("Tools", open.clone(), tools));
    app.click(Role::Button, "Mail");
    assert!(labels(&app).contains(&"No mail"));
    app.click(Role::Button, "Files");
    assert!(!labels(&app).contains(&"No mail"));
    assert_eq!(app.node(Role::Button, "Files").state.expanded, Some(true));
    app.key(Code::Escape);
    assert_eq!(open.get(), None);
    assert!(app.activate(Role::Button, "Files"));
    assert_eq!(open.get(), Some(1));
}

#[test]
fn a_transition_panel_shows_only_the_active_panel() {
    let active = Signal::new(0_usize);
    let mut app = show(TransitionPanel::new(active.clone(), |index| {
        Text::new(format!("Panel {index}")).into()
    }));
    let place = |app: &Harness, label| center(app.node(Role::Text, label).bounds).x;
    let start = place(&app, "Panel 0");
    active.set(1);
    app.advance(Duration::from_millis(16));
    app.advance(Duration::from_millis(16));
    assert!(place(&app, "Panel 1") > start, "it comes from the end");
    app.settle();
    assert_eq!(labels(&app), ["Panel 1"]);
    assert!((place(&app, "Panel 1") - start).abs() < 0.1);
}
