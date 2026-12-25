//! What a user can do with the components that show and arrange content.

use crate::support::Harness;
use incular::{
    prelude::*,
    semantics::{CheckedState, Role},
};
use incular_registry_components::ui::{
    accordion::{Accordion, AccordionItem},
    avatar::{Avatar, AvatarStack, initials},
    breadcrumb::Breadcrumb,
    button::Button,
    button_group::ButtonGroup,
    collapsible::Collapsible,
    item::Item,
    list::List,
    pagination::{Pagination, window},
    rating::Rating,
    stepper::{Step, Stepper},
    table::{Table, TableColumn},
    tags::{Tags, with},
    theme::Theme,
    theme_switcher::{ThemeChoice, ThemeSwitcher},
    toggle::Toggle,
    toggle_group::{ToggleGroup, ToggleItem},
    typography::{Typography, pieces},
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

/// A section's content: a button, so tests can find it.
fn content(label: &'static str) -> impl Fn() -> Widget + 'static {
    move || Button::new(label).into()
}

#[test]
fn a_collapsible_opens_by_pointer_key_and_screen_reader() {
    let open = Signal::new(false);
    let (changes, record) = log();
    let mut app =
        show(Collapsible::new("Advanced", open.clone(), content("Reset")).on_change(record));
    assert_eq!(
        app.node(Role::Button, "Advanced").state.expanded,
        Some(false)
    );
    assert!(app.find(Role::Button, "Reset").is_none());
    app.click(Role::Button, "Advanced");
    assert!(open.get());
    app.node(Role::Button, "Reset");
    assert_eq!(
        app.node(Role::Button, "Advanced").state.expanded,
        Some(true)
    );
    app.key(Code::Space);
    assert!(!open.get());
    app.activate(Role::Button, "Advanced");
    assert_eq!(*changes.borrow(), [true, false, true]);
}

fn sections() -> [AccordionItem<u8>; 3] {
    [
        AccordionItem::new(1, "One", content("In one")),
        AccordionItem::new(2, "Two", content("In two")),
        AccordionItem::new(3, "Three", content("In three")).enabled(false),
    ]
}

#[test]
fn a_single_accordion_keeps_one_section_open() {
    let open = Signal::new(Some(1));
    let mut app = show(Accordion::single(open.clone(), sections()));
    app.node(Role::Button, "In one");
    app.click(Role::Button, "Two");
    assert_eq!(open.get(), Some(2));
    assert!(app.find(Role::Button, "In one").is_none());
    app.key(Code::Enter);
    assert_eq!(open.get(), None, "the open section closes");
    app.click(Role::Button, "Three");
    assert_eq!(open.get(), None, "a disabled section stays closed");
}

#[test]
fn a_multiple_accordion_opens_sections_independently() {
    let open = Signal::new(vec![1]);
    let mut app = show(Accordion::multiple(open.clone(), sections()));
    app.click(Role::Button, "Two");
    assert_eq!(open.get(), [1, 2]);
    app.click(Role::Button, "One");
    assert_eq!(open.get(), [2]);
}

#[test]
fn a_toggle_reports_its_state() {
    let on = Signal::new(false);
    let (changes, record) = log();
    let mut app = show(Toggle::new("Bold", on.clone()).on_change(record));
    app.click(Role::Button, "Bold");
    assert_eq!(app.node(Role::Button, "Bold").state.toggled, Some(true));
    app.key(Code::Enter);
    app.activate(Role::Button, "Bold");
    assert!(on.get());
    assert_eq!(*changes.borrow(), [true, false, true]);
}

fn alignments() -> [ToggleItem<u8>; 3] {
    [
        ToggleItem::new(1, "Left"),
        ToggleItem::new(2, "Center").enabled(false),
        ToggleItem::new(3, "Right"),
    ]
}

#[test]
fn a_toggle_group_is_one_tab_stop_with_arrow_keys() {
    let on = Signal::new(Some(3));
    let group = ToggleGroup::single("Alignment", on.clone(), alignments());
    let mut app = show(
        Column::new([Widget::from(group), Button::new("Next").into()])
            .main_axis_size(MainAxisSize::Min),
    );
    app.key(Code::Tab);
    assert_eq!(
        app.focused(),
        Some("Right"),
        "Tab goes to the one that is on"
    );
    app.key(Code::ArrowLeft);
    assert_eq!(app.focused(), Some("Left"), "it skips the disabled one");
    assert_eq!(on.get(), Some(3), "moving does not toggle");
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Next"));
    app.shift_tab();
    assert_eq!(app.focused(), Some("Left"), "Tab comes back");
    app.key(Code::Space);
    assert_eq!(on.get(), Some(1));
    app.key(Code::Space);
    assert_eq!(on.get(), None);
}

#[test]
fn a_multiple_toggle_group_toggles_independently() {
    let on = Signal::new(vec![1]);
    let mut app = show(ToggleGroup::multiple("Style", on.clone(), alignments()));
    app.click(Role::Button, "Right");
    assert_eq!(on.get(), [1, 3]);
    app.click(Role::Button, "Left");
    assert_eq!(on.get(), [3]);
}

#[test]
fn a_button_group_names_its_buttons() {
    let (presses, record) = log();
    let mut app = show(ButtonGroup::new(
        "Actions",
        [
            Button::new("Archive").on_press(move || record(())),
            Button::new("Report"),
        ],
    ));
    app.node(Role::Group, "Actions");
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(presses.borrow().len(), 1);
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Report"));
}

#[test]
fn initials_come_from_the_first_and_last_name() {
    assert_eq!(initials("Ada Lovelace"), "AL");
    assert_eq!(initials("  juan  carlos  de la vega "), "JV");
    assert_eq!(initials("élodie"), "É");
    assert_eq!(initials(""), "");
}

/// A PNG of one red pixel.
const RED: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0,
    0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 0, 0, 3, 1,
    1, 0, 201, 254, 146, 239, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[test]
fn an_avatar_is_named_with_and_without_its_picture() {
    for bytes in [RED, b"not a picture"] {
        let app = show(Avatar::new("Ada Lovelace").image(Image::memory(bytes)));
        let bounds = app.node(Role::Image, "Ada Lovelace").bounds;
        assert_eq!(bounds.size, Size::new(40.0, 40.0));
    }
}

#[test]
fn an_avatar_stack_counts_the_rest() {
    let names = ["Ann A", "Bob B", "Cat C", "Dan D"];
    let app = show(AvatarStack::new(names.map(Avatar::new)).most(2));
    app.node(Role::Image, "+2");
    let left = |label| app.node(Role::Image, label).bounds.origin.x;
    assert!(
        (left("Bob B") - left("Ann A") - 33.0).abs() < 0.5,
        "discs overlap"
    );
    assert!(app.find(Role::Image, "Cat C").is_none());
}

#[test]
fn breadcrumb_links_go_to_the_pages_above() {
    let (visited, record) = log();
    let home = record.clone();
    let mut app = show(
        Breadcrumb::new("Breadcrumb", "Invoices")
            .link("Home", move || home("home"))
            .link("Billing", move || record("billing")),
    );
    app.click(Role::Link, "Home");
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.activate(Role::Link, "Home");
    assert_eq!(*visited.borrow(), ["home", "billing", "home"]);
    app.node(Role::Navigation, "Breadcrumb");
    assert!(app.find(Role::Link, "Invoices").is_none());
}

#[test]
fn a_page_window_keeps_the_ends_and_its_length() {
    let pages = |current, count| -> Vec<usize> {
        // Zero stands for left out pages.
        window(current, count)
            .into_iter()
            .map(Option::unwrap_or_default)
            .collect()
    };
    assert!(pages(1, 0).is_empty());
    assert_eq!(pages(2, 3), [1, 2, 3]);
    assert_eq!(pages(4, 7), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(pages(1, 12), [1, 2, 3, 4, 5, 0, 12]);
    assert_eq!(pages(4, 12), [1, 2, 3, 4, 5, 0, 12]);
    assert_eq!(pages(5, 12), [1, 0, 4, 5, 6, 0, 12]);
    assert_eq!(pages(8, 12), [1, 0, 7, 8, 9, 0, 12]);
    assert_eq!(pages(9, 12), [1, 0, 8, 9, 10, 11, 12]);
    for count in 8..20 {
        for current in 1..=count {
            let pages = pages(current, count);
            assert_eq!(pages.len(), 7);
            assert!(pages.contains(&current));
        }
    }
}

#[test]
fn pagination_moves_by_page_and_by_arrow() {
    let page = Signal::new(1);
    let (changes, record) = log();
    let mut app = show(Pagination::new("Pages", page.clone(), 9).on_change(record));
    assert!(!app.node(Role::Button, "Previous page").state.enabled);
    app.click(Role::Button, "Next page");
    assert_eq!(page.get(), 2);
    app.click(Role::Button, "Page 5");
    assert!(app.node(Role::Button, "Page 5").state.selected);
    assert_eq!(app.focused(), Some("Page 5"), "focus follows its page");
    app.key(Code::Enter);
    app.click(Role::Button, "Page 9");
    assert!(!app.node(Role::Button, "Next page").state.enabled);
    app.activate(Role::Button, "Previous page");
    assert_eq!(*changes.borrow(), [2, 5, 9, 8]);
}

#[test]
fn an_item_is_pressed_apart_from_its_actions() {
    let (presses, record) = log();
    let action = record.clone();
    let mut app = show(
        Item::new("Storage")
            .description("12 GB used")
            .actions(Button::new("Clear").on_press(move || action("clear")))
            .on_press(move || record("open")),
    );
    app.click(Role::Button, "Storage");
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.activate(Role::Button, "Storage");
    assert_eq!(*presses.borrow(), ["open", "clear", "open"]);
}

#[test]
fn a_numbered_list_reads_its_numbers() {
    let app = show(List::numbered(["Sign up", "Log in"]));
    app.node(Role::ListItem, "2. Log in");
    let app = show(List::bulleted(["Fast"]));
    app.node(Role::ListItem, "Fast");
}

#[test]
fn a_table_has_a_cell_for_every_column() {
    let app = show(
        Table::new(
            "Invoices",
            [
                TableColumn::new("Number").flex(2),
                TableColumn::new("Amount").align_end(),
            ],
        )
        .row(["INV-1", "$5"])
        .row(["INV-2"])
        .row(["INV-3", "$7", "extra"]),
    );
    app.node(Role::Table, "Invoices");
    let count = |role| app.nodes().filter(|node| node.role == role).count();
    assert_eq!(count(Role::Row), 4);
    assert_eq!(count(Role::ColumnHeader), 2);
    assert_eq!(count(Role::Cell), 6);
}

#[test]
fn headings_carry_their_level() {
    let app = show(Typography::heading(9, "Setup"));
    let level = app.nodes().find_map(|node| node.state.heading_level);
    assert_eq!(level, Some(4), "levels are clamped");
}

#[test]
fn paired_backticks_mark_code() {
    assert_eq!(
        pieces("Run `cargo run` now"),
        [("Run ", false), ("cargo run", true), (" now", false)]
    );
    assert_eq!(pieces("`a``b`"), [("a", true), ("b", true)]);
    assert_eq!(pieces("a ` alone"), [("a ` alone", false)]);
    assert!(pieces("").is_empty());
}

#[test]
fn a_rating_is_picked_by_pointer_and_arrow_keys() {
    let stars = Signal::new(0);
    let (changes, record) = log();
    let mut app = show(Rating::new("Rating", stars.clone()).on_change(record));
    app.click(Role::Radio, "3 stars");
    app.key(Code::ArrowRight);
    assert_eq!(stars.get(), 4);
    let node = app.node(Role::Radio, "4 stars");
    assert_eq!(node.state.checked, Some(CheckedState::Checked));
    app.activate(Role::Radio, "1 star");
    assert_eq!(*changes.borrow(), [3, 4, 1]);

    let app = show(Rating::new("Average", stars).read_only(true));
    app.node(Role::Image, "Average: 1 of 5");
}

#[test]
fn a_stepper_says_which_steps_are_done() {
    let app = show(Stepper::new("Checkout", 1, ["A", "B", "C"].map(Step::new)));
    let state = |label| app.node(Role::ListItem, label).value.clone();
    assert_eq!(state("1. A").as_deref(), Some("Done"));
    assert_eq!(state("2. B").as_deref(), Some("Current"));
    assert_eq!(state("3. C").as_deref(), Some("Not started"));
}

#[test]
fn a_theme_choice_follows_the_system_only_when_asked() {
    let dark = Brightness::Dark;
    assert_eq!(ThemeChoice::System.theme_on(dark), Theme::dark());
    assert_eq!(ThemeChoice::Light.theme_on(dark), Theme::light());
    assert_eq!(ThemeChoice::Dark.theme_on(Brightness::Light), Theme::dark());
}

#[test]
fn a_theme_switcher_is_picked_by_pointer_and_arrow_keys() {
    let choice = Signal::new(ThemeChoice::System);
    let mut app = show(ThemeSwitcher::new(choice.clone()));
    app.click(Role::Radio, "Light");
    assert_eq!(choice.get(), ThemeChoice::Light);
    app.key(Code::ArrowRight);
    assert_eq!(choice.get(), ThemeChoice::Dark);
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(ToString::to_string).collect()
}

#[test]
fn a_new_tag_is_trimmed_and_unique() {
    let tags = words(&["rust"]);
    assert_eq!(with(&tags, " gui "), Some(words(&["rust", "gui"])));
    assert_eq!(with(&tags, "rust"), None);
    assert_eq!(with(&tags, "  "), None);
}

#[test]
fn tags_are_added_and_removed() {
    let tags = Signal::new(words(&["a", "b", "c"]));
    let draft = TextEditingController::new();
    let mut app = show(Tags::new("Topics", tags.clone()).field(draft.clone(), "Add"));
    app.click(Role::Button, "Remove b");
    assert_eq!(tags.get(), words(&["a", "c"]));
    assert_eq!(app.focused(), Some("Remove c"), "focus stays in the tags");
    app.key(Code::Enter);
    assert_eq!(app.focused(), Some("Remove a"));
    app.activate(Role::Button, "Remove a");
    assert!(tags.get().is_empty());

    app.click(Role::TextField, "Topics");
    app.text("new");
    app.key(Code::Enter);
    assert_eq!(tags.get(), words(&["new"]));
    assert_eq!(draft.text(), "");
}
