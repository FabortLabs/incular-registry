//! What a user can do with each component, by pointer, keyboard and
//! assistive technology.

use crate::support::{Harness, center};
use incular::{
    config::TextDirection,
    prelude::*,
    semantics::{CheckedState, Role},
};
use incular_registry_components::ui::{
    button::Button,
    checkbox::Checkbox,
    dialog::Dialog,
    icon::{Glyph, icon},
    input::Input,
    menu::{Menu, MenuEntry, MenuItem},
    popover::Popover,
    popup::{PopupAlign, place},
    progress::Progress,
    radio_group::{Radio, RadioGroup},
    roving::{Direction, step},
    select::{Select, SelectOption},
    switch::Switch,
    tabs::{Tab, Tabs},
    theme::Theme,
    tooltip::Tooltip,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn column(children: Vec<Widget>) -> Column {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
}

/// A button that counts its presses.
fn counter(label: &str) -> (Button, Signal<u32>) {
    let count = Signal::new(0);
    let pressed = count.clone();
    let button = Button::new(label).on_press(move || pressed.update(|count| *count += 1));
    (button, count)
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

#[test]
fn a_button_presses_by_pointer_key_and_screen_reader() {
    let (button, count) = counter("Save");
    let mut app = show(button);
    app.click(Role::Button, "Save");
    assert_eq!(count.get(), 1);
    app.key(Code::Enter);
    app.key(Code::Space);
    assert_eq!(count.get(), 3, "a click leaves the button focused");
    assert!(app.activate(Role::Button, "Save"));
    assert_eq!(count.get(), 4);
}

#[test]
fn holding_a_key_presses_once() {
    let (button, count) = counter("Save");
    let mut app = show(button);
    app.key(Code::Tab);
    app.hold(Code::Enter, 5);
    assert_eq!(count.get(), 1);
}

#[test]
fn releasing_outside_a_button_does_not_press_it() {
    let (button, count) = counter("Save");
    let mut app = show(button);
    let center = center(app.node(Role::Button, "Save").bounds);
    app.press_at(center);
    app.move_to(Offset::new(4.0, 4.0));
    app.release_at(Offset::new(4.0, 4.0));
    assert_eq!(count.get(), 0);
}

#[test]
fn a_disabled_button_ignores_everything() {
    let (button, count) = counter("Save");
    let mut app = show(button.enabled(false));
    app.click(Role::Button, "Save");
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.activate(Role::Button, "Save");
    assert_eq!(count.get(), 0);
    assert_eq!(app.focused(), None);
    assert!(!app.node(Role::Button, "Save").state.enabled);
}

#[test]
fn tab_moves_between_controls_in_order() {
    let mut app = show(column(vec![
        Button::new("First").into(),
        Button::new("Skipped").enabled(false).into(),
        Button::new("Second").into(),
    ]));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("First"));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Second"));
    app.shift_tab();
    assert_eq!(app.focused(), Some("First"));
}

#[test]
fn a_switch_follows_and_drives_its_signal() {
    let on = Signal::new(false);
    let (changes, record) = log();
    let mut app = show(Switch::new("Wi-Fi", on.clone()).on_change(record));
    app.click(Role::Switch, "Wi-Fi");
    assert!(on.get());
    assert_eq!(app.node(Role::Switch, "Wi-Fi").state.toggled, Some(true));
    app.key(Code::Space);
    assert!(!on.get());
    assert_eq!(*changes.borrow(), [true, false]);

    on.set(true);
    app.settle();
    assert_eq!(app.node(Role::Switch, "Wi-Fi").state.toggled, Some(true));
    assert_eq!(changes.borrow().len(), 2, "only the user reports changes");
}

#[test]
fn a_checkbox_toggles_from_its_label() {
    let checked = Signal::new(false);
    let mut app = show(Checkbox::new("Accept the terms", checked.clone()));
    let bounds = app.node(Role::Checkbox, "Accept the terms").bounds;
    app.click_at(Offset::new(
        bounds.origin.x + bounds.size.width - 4.0,
        center(bounds).y,
    ));
    assert!(checked.get());
    let node = app.node(Role::Checkbox, "Accept the terms");
    assert_eq!(node.state.checked, Some(CheckedState::Checked));
}

#[test]
fn an_indeterminate_checkbox_becomes_checked() {
    let checked = Signal::new(false);
    let mut app = show(Checkbox::new("All", checked.clone()).indeterminate(true));
    let node = app.node(Role::Checkbox, "All");
    assert_eq!(node.state.checked, Some(CheckedState::Indeterminate));
    app.click(Role::Checkbox, "All");
    assert!(checked.get());
}

fn sizes(selected: Signal<Option<u8>>) -> RadioGroup<u8> {
    RadioGroup::new(
        "Size",
        selected,
        [
            Radio::new(1, "Small"),
            Radio::new(2, "Medium").enabled(false),
            Radio::new(3, "Large"),
        ],
    )
}

#[test]
fn a_radio_group_is_one_tab_stop_with_arrow_keys() {
    let selected = Signal::new(Some(3));
    let mut app = show(column(vec![
        sizes(selected.clone()).into(),
        Button::new("Next").into(),
    ]));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Large"), "Tab goes to the selected one");
    app.key(Code::ArrowDown);
    assert_eq!(
        app.focused(),
        Some("Small"),
        "it wraps past the disabled one"
    );
    assert_eq!(selected.get(), Some(1));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Next"));
    app.shift_tab();
    assert_eq!(app.focused(), Some("Small"));
}

#[test]
fn a_radio_button_reports_a_change_once() {
    let (changes, record) = log();
    let mut app = show(sizes(Signal::new(None)).on_change(record));
    app.click(Role::Radio, "Large");
    app.click(Role::Radio, "Large");
    app.click(Role::Radio, "Medium");
    assert_eq!(*changes.borrow(), [3]);
}

fn pages(selected: Signal<u8>) -> Tabs<u8> {
    let page = |value: u8, label: &str, content: &'static str| {
        Tab::new(value, label, move || Button::new(content).into())
    };
    Tabs::new(
        "Pages",
        selected,
        [
            page(1, "One", "In one"),
            page(2, "Two", "In two"),
            page(3, "Three", "In three").enabled(false),
        ],
    )
}

#[test]
fn tabs_show_one_panel_and_move_with_arrows() {
    let selected = Signal::new(1);
    let mut app = show(pages(selected.clone()));
    assert!(app.find(Role::Button, "In one").is_some());
    app.click(Role::Tab, "Two");
    assert!(app.find(Role::Button, "In one").is_none());
    assert!(app.find(Role::Button, "In two").is_some());
    app.key(Code::ArrowRight);
    assert_eq!(selected.get(), 1, "the disabled tab is skipped");
    assert_eq!(app.focused(), Some("One"));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("In one"), "Tab leaves the row of tabs");
}

#[test]
fn an_input_edits_its_controller() {
    let controller = TextEditingController::new();
    let (submitted, record) = log();
    let mut app = show(Input::new("Name", controller.clone()).on_submit(record));
    app.key(Code::Tab);
    app.text("Ada");
    assert_eq!(controller.text(), "Ada");
    app.key(Code::Enter);
    assert_eq!(*submitted.borrow(), ["Ada"]);
}

fn file_menu(record: impl Fn(&'static str) + Clone + 'static) -> Menu {
    let item = |label: &'static str| {
        let record = record.clone();
        MenuItem::new(label, move || record(label))
    };
    Menu::new(
        Button::new("File"),
        [
            MenuEntry::Label("Document".into()),
            item("Rename").into(),
            item("Share").enabled(false).into(),
            MenuEntry::Separator,
            item("Delete").into(),
            item("Restore").into(),
        ],
    )
}

fn is_open(app: &Harness) -> bool {
    app.find(Role::MenuItem, "Rename").is_some()
}

#[test]
fn a_menu_opens_chooses_and_closes_by_pointer() {
    let (chosen, record) = log();
    let mut app = show(file_menu(record));
    assert!(!is_open(&app));
    app.click(Role::Button, "File");
    assert!(is_open(&app));
    assert_eq!(app.node(Role::Button, "File").state.expanded, Some(true));
    app.click(Role::MenuItem, "Share");
    assert!(is_open(&app), "a disabled item does nothing");
    app.click(Role::MenuItem, "Delete");
    assert!(!is_open(&app));
    assert_eq!(*chosen.borrow(), ["Delete"]);
}

#[test]
fn a_menu_closes_on_a_click_elsewhere_or_on_its_button() {
    let (chosen, record) = log();
    let mut app = show(file_menu(record));
    app.click(Role::Button, "File");
    app.click_at(Offset::new(4.0, 4.0));
    assert!(!is_open(&app));
    app.click(Role::Button, "File");
    assert!(is_open(&app));
    app.click(Role::Button, "File");
    assert!(!is_open(&app));
    assert!(chosen.borrow().is_empty());
}

#[test]
fn a_menu_works_by_keyboard() {
    let (chosen, record) = log();
    let mut app = show(column(vec![
        file_menu(record).into(),
        Button::new("Next").into(),
    ]));
    app.key(Code::Tab);
    app.key(Code::ArrowDown);
    assert!(is_open(&app));
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(*chosen.borrow(), ["Delete"], "it skips what is not enabled");
    assert_eq!(app.focused(), Some("File"));

    app.key(Code::ArrowUp);
    app.key(Code::Enter);
    assert_eq!(
        chosen.borrow().last(),
        Some(&"Restore"),
        "Up opens at the end"
    );

    app.key(Code::Enter);
    app.key(Code::Escape);
    assert!(!is_open(&app));
    assert_eq!(app.focused(), Some("File"));

    app.key(Code::Enter);
    app.key(Code::Tab);
    assert!(!is_open(&app));
    assert_eq!(app.focused(), Some("Next"));
    assert_eq!(chosen.borrow().len(), 2);
}

#[test]
fn typing_a_letter_cycles_through_matching_items() {
    let (chosen, record) = log();
    let mut app = show(file_menu(record));
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.character(Code::KeyR, "r");
    app.key(Code::Enter);
    assert_eq!(*chosen.borrow(), ["Restore"], "it starts after Rename");
}

fn numbers(selected: Signal<Option<u32>>) -> Select<u32> {
    let options = (0..40).map(|value| SelectOption::new(value, format!("Option {value}")));
    Select::new("Number", selected, options).placeholder("Pick one")
}

#[test]
fn a_select_shows_and_changes_its_value() {
    let selected = Signal::new(None);
    let (changes, record) = log();
    let mut app = show(
        Container::new()
            .width(200.0)
            .child(numbers(selected.clone()).on_change(record)),
    );
    let value = |app: &Harness| app.node(Role::Button, "Number").value.clone();
    assert_eq!(value(&app).as_deref(), Some("Pick one"));
    app.click(Role::Button, "Number");
    app.click(Role::ListItem, "Option 2");
    assert_eq!(selected.get(), Some(2));
    assert_eq!(value(&app).as_deref(), Some("Option 2"));
    assert_eq!(*changes.borrow(), [2]);
    assert!(app.find(Role::ListItem, "Option 2").is_none());
}

#[test]
fn a_long_select_scrolls_to_what_the_keyboard_highlights() {
    let selected = Signal::new(Some(3));
    let mut app = show(
        Container::new()
            .width(200.0)
            .child(numbers(selected.clone())),
    );
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.key(Code::End);
    let last = app.node(Role::ListItem, "Option 39").bounds;
    let trigger = app.node(Role::Button, "Number").bounds;
    assert!(
        last.origin.y > trigger.origin.y && last.origin.y + last.size.height <= 480.0,
        "the last option is in view: {last:?}"
    );
    app.key(Code::Enter);
    assert_eq!(selected.get(), Some(39));
}

#[test]
fn a_select_opens_scrolled_to_its_value() {
    let mut app = show(
        Container::new()
            .width(200.0)
            .child(numbers(Signal::new(Some(30)))),
    );
    app.click(Role::Button, "Number");
    let chosen = app.node(Role::ListItem, "Option 30").bounds;
    assert!(
        chosen.origin.y >= 0.0 && chosen.origin.y + chosen.size.height <= 480.0,
        "the chosen option is in view: {chosen:?}"
    );
}

#[test]
fn a_popover_takes_focus_and_gives_it_back() {
    let mut app = show(Popover::new(Button::new("Resize"), |_, popover| {
        let popover = popover.clone();
        Button::new("Apply")
            .on_press(move || popover.close())
            .into()
    }));
    for close in [Code::Enter, Code::Escape] {
        app.click(Role::Button, "Resize");
        assert_eq!(app.focused(), Some("Apply"), "focus moves into the panel");
        app.key(close);
        assert!(app.find(Role::Button, "Apply").is_none());
        assert_eq!(app.focused(), Some("Resize"));
    }
    app.click(Role::Button, "Resize");
    app.click_at(Offset::new(4.0, 4.0));
    assert!(app.find(Role::Button, "Apply").is_none());
}

#[test]
fn a_popover_focuses_a_text_field_that_comes_first() {
    let width = TextEditingController::new();
    let field = width.clone();
    let mut app = show(Popover::new(Button::new("Resize"), move |_, _| {
        column(vec![
            Input::new("Width", field.clone()).into(),
            Button::new("Apply").into(),
        ])
        .into()
    }));
    app.click(Role::Button, "Resize");
    app.text("320");
    assert_eq!(width.text(), "320");
}

fn confirm(open: &Signal<bool>) -> Dialog {
    let close = open.clone();
    Dialog::new("Delete file?", open.clone()).actions(move || {
        let close = close.clone();
        vec![
            Button::new("Keep").into(),
            Button::new("Delete")
                .on_press(move || {
                    close.set(false);
                })
                .into(),
        ]
    })
}

fn dialog_app(adjust: impl Fn(Dialog) -> Dialog) -> (Harness, Signal<bool>, Signal<u32>) {
    let open = Signal::new(false);
    let (behind, presses) = counter("Behind");
    let show_dialog = open.clone();
    let app = show(column(vec![
        Button::new("Open")
            .on_press(move || {
                show_dialog.set(true);
            })
            .into(),
        behind.into(),
        adjust(confirm(&open)).into(),
    ]));
    (app, open, presses)
}

#[test]
fn a_dialog_traps_focus_and_gives_it_back() {
    let (mut app, open, _) = dialog_app(|dialog| dialog);
    app.click(Role::Button, "Open");
    assert!(app.find(Role::Dialog, "Delete file?").is_some());
    let mut visited = Vec::new();
    for _ in 0..4 {
        visited.push(app.focused().map(str::to_owned));
        app.key(Code::Tab);
    }
    assert!(
        visited
            .iter()
            .flatten()
            .all(|label| ["Keep", "Delete", "Close"].contains(&label.as_str())),
        "focus stays in the dialog: {visited:?}"
    );
    assert_eq!(visited.iter().flatten().count(), 4, "{visited:?}");
    app.key(Code::Escape);
    assert!(!open.get());
    assert!(app.find(Role::Dialog, "Delete file?").is_none());
    assert_eq!(app.focused(), Some("Open"));
}

#[test]
fn a_dialog_blocks_what_is_behind_it() {
    let (mut app, open, presses) = dialog_app(|dialog| dialog);
    let behind = center(app.node(Role::Button, "Behind").bounds);
    open.set(true);
    app.settle();
    assert!(
        app.find(Role::Button, "Behind").is_none(),
        "a screen reader cannot leave the dialog"
    );
    app.click_at(Offset::new(4.0, 4.0));
    assert!(!open.get(), "a click outside closes it");
    app.click_at(behind);
    assert_eq!(presses.get(), 1);
}

#[test]
fn a_dialog_that_needs_an_answer_cannot_be_dismissed() {
    let (mut app, open, _) = dialog_app(|dialog| dialog.dismissible(false));
    app.click(Role::Button, "Open");
    app.key(Code::Escape);
    app.click_at(Offset::new(4.0, 4.0));
    assert!(open.get());
    assert!(app.find(Role::Button, "Close").is_none());
    app.click(Role::Button, "Delete");
    assert!(!open.get());
}

#[test]
fn a_dialog_fits_a_small_window() {
    let dialog = confirm(&Signal::new(true)).content(|_| {
        Container::new()
            .height(2_000.0)
            .child(Text::new("Long"))
            .into()
    });
    let app = Harness::sized(Theme::light(), [240, 200], Center::new(dialog));
    let delete = app.node(Role::Button, "Delete").bounds;
    assert!(
        delete.origin.y + delete.size.height <= 200.0,
        "the actions stay in view: {delete:?}"
    );
}

fn has_tooltip(app: &Harness) -> bool {
    app.nodes()
        .any(|node| node.label.as_deref() == Some("Saves to disk"))
}

#[test]
fn a_tooltip_shows_on_rest_and_keyboard_focus_only() {
    let mut app = show(Tooltip::new("Saves to disk", Button::new("Save")));
    let center = center(app.node(Role::Button, "Save").bounds);
    app.move_to(center);
    assert!(!has_tooltip(&app), "it waits");
    app.advance(Duration::from_millis(500));
    app.settle();
    assert!(has_tooltip(&app));
    app.move_to(Offset::new(4.0, 4.0));
    app.advance(Duration::from_millis(500));
    app.settle();
    assert!(!has_tooltip(&app));

    app.key(Code::Tab);
    assert!(has_tooltip(&app));
    app.key(Code::Tab);
    app.settle();
}

#[test]
fn progress_reports_a_clamped_percentage() {
    for (fraction, percent) in [(0.255, 26.0), (-1.0, 0.0), (7.0, 100.0), (f32::NAN, 0.0)] {
        let app = show(Progress::new("Upload", fraction));
        let node = app.node(Role::ProgressBar, "Upload");
        assert_eq!(node.state.numeric_value, Some(percent));
    }
}

#[test]
fn a_theme_change_reaches_open_components() {
    let dark = Signal::new(false);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    let probe: Widget = Popover::new(Button::new("Open"), move |context, _| {
        sink.borrow_mut().push(Theme::of(context));
        icon(Glyph::Check, 16.0, Theme::of(context).foreground)
    })
    .into();
    let toggle = dark.clone();
    let mut app = Harness::from_build([300, 300], move || {
        let theme = if toggle.get() {
            Theme::dark()
        } else {
            Theme::light()
        };
        theme.scope(Center::new(probe.clone()))
    });
    app.click(Role::Button, "Open");
    assert_eq!(seen.borrow().last(), Some(&Theme::light()));
    dark.set(true);
    app.settle();
    assert_eq!(seen.borrow().last(), Some(&Theme::dark()));
}

#[test]
fn floating_content_flips_and_stays_in_the_window() {
    let window = Size::new(400.0, 300.0);
    let content = Size::new(100.0, 80.0);
    let anchor = |x, y| Rect::from_origin_size(Offset::new(x, y), Size::new(60.0, 30.0));
    let below = place(anchor(50.0, 50.0), content, window, PopupAlign::Start);
    assert_eq!(below, Offset::new(50.0, 84.0));
    let above = place(anchor(50.0, 250.0), content, window, PopupAlign::Start);
    assert_eq!(above, Offset::new(50.0, 166.0));
    let end = place(anchor(200.0, 50.0), content, window, PopupAlign::End);
    assert_eq!(end.x, 160.0);
    let right = place(anchor(370.0, 50.0), content, window, PopupAlign::Start);
    assert_eq!(right.x, 292.0);
    let left = place(anchor(0.0, 50.0), content, window, PopupAlign::End);
    assert_eq!(left.x, 8.0);
}

#[test]
fn arrow_keys_wrap_skip_and_follow_text_direction() {
    let vertical = |code, current, enabled: &[bool]| {
        step(
            code,
            current,
            enabled,
            Direction::Vertical,
            TextDirection::Ltr,
        )
    };
    let items = [false, true, false, true];
    assert_eq!(vertical(Code::ArrowDown, None, &items), Some(1));
    assert_eq!(vertical(Code::ArrowDown, Some(1), &items), Some(3));
    assert_eq!(vertical(Code::ArrowDown, Some(3), &items), Some(1));
    assert_eq!(vertical(Code::ArrowUp, Some(1), &items), Some(3));
    assert_eq!(vertical(Code::ArrowUp, None, &items), Some(3));
    assert_eq!(vertical(Code::Home, Some(3), &items), Some(1));
    assert_eq!(vertical(Code::End, Some(1), &items), Some(3));
    assert_eq!(vertical(Code::ArrowDown, Some(9), &items), Some(1));
    assert_eq!(vertical(Code::ArrowDown, Some(0), &[false, false]), None);
    assert_eq!(vertical(Code::ArrowDown, None, &[]), None);
    assert_eq!(vertical(Code::ArrowRight, Some(1), &items), None);
    let rtl = step(
        Code::ArrowLeft,
        Some(0),
        &[true, true],
        Direction::Horizontal,
        TextDirection::Rtl,
    );
    assert_eq!(rtl, Some(1));
}

#[test]
fn an_obscured_input_does_not_reveal_its_text() {
    let password = TextEditingController::new();
    let mut app = show(Input::new("Password", password.clone()).obscured(true));
    app.key(Code::Tab);
    app.text("secret");
    assert_eq!(password.text(), "secret");
    assert!(!app.dump().contains("secret"));
    let spoken = app.nodes().filter_map(|node| node.value.as_deref());
    assert!(spoken.into_iter().all(|value| !value.contains("secret")));
}
