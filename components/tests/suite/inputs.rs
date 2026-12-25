//! Fields, sliders, pickers and searchable lists.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{Role, SemanticAction},
    text::{TextEditingValue, TextSelection},
};
use incular_registry_components::ui::{
    autocomplete::Autocomplete,
    button::Button,
    calendar::{Calendar, DateRange},
    color_picker::{ColorPicker, Hsv, read_hex, write_hex},
    combobox::Combobox,
    command::Command,
    date::{Date, Weekday},
    date_picker::DatePicker,
    field::Field,
    form::{Form, FormField},
    input::Input,
    input_group::{Addon, InputGroup},
    input_mask::{apply_mask, format_masked, input_mask, unmask},
    input_otp::InputOtp,
    option_list::{ListOption, matches},
    phone_input::{COUNTRIES, PhoneInput},
    slider::Slider,
    textarea::Textarea,
    theme::{Theme, hex},
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), Container::new().width(400.0).child(content))
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn act(app: &mut Harness, role: Role, label: &str, action: SemanticAction) -> bool {
    let id = app.node(role, label).id;
    let done = app.runtime.dispatch_semantic_action(id, action);
    app.settle();
    done
}

fn describes(app: &Harness, text: &str) -> bool {
    app.nodes().any(|node| format!("{node:?}").contains(text))
}

#[test]
fn an_input_key_handler_sees_keys_first() {
    let text = TextEditingController::with_text("ab");
    let (seen, record) = log();
    let mut app = show(Input::new("Name", text.clone()).on_key(move |event| {
        record(event.code);
        event.code == Code::Backspace
    }));
    app.key(Code::Tab);
    app.key(Code::Backspace);
    assert_eq!(text.text(), "ab", "the handler used the key");
    app.key(Code::Delete);
    assert_eq!(*seen.borrow(), [Code::Backspace, Code::Delete]);
}

#[test]
fn an_input_group_button_is_its_own_control() {
    let site = TextEditingController::with_text("example.com");
    let clear = site.clone();
    let mut app = show(
        InputGroup::new(Input::new("Website", site.clone())).trailing(Addon::Button(
            Button::new("Clear").on_press(move || clear.clear()),
        )),
    );
    app.click(Role::Button, "Clear");
    assert_eq!(site.text(), "");
    app.click(Role::TextField, "Website");
    app.text("a");
    assert_eq!(site.text(), "a");
}

#[test]
fn a_field_ties_its_label_and_error_to_the_control() {
    let email = TextEditingController::new();
    let edited = email.clone();
    let mut app = show(
        Field::new("Email", move |field| field.input(edited.clone()).into())
            .description("Work address")
            .error(Some("Required".into())),
    );
    let bounds = app.node(Role::TextField, "Email").bounds;
    assert!(describes(&app, "Required"));
    assert!(!describes(&app, "Work address"));
    app.click_at(Offset::new(bounds.origin.x + 8.0, bounds.origin.y - 14.0));
    app.text("a@b");
    assert_eq!(
        email.text(),
        "a@b",
        "a click on the label focuses the field"
    );
}

#[test]
fn a_form_focuses_the_first_wrong_field_and_then_submits() {
    let (name, email) = (
        TextEditingController::with_text("Ada"),
        TextEditingController::new(),
    );
    let (sent, record) = log();
    let required = |text: &str| text.is_empty().then(|| "Required".to_owned());
    let mut app = show(Form::new(
        "Sign up",
        [
            FormField::text("Name", name, required),
            FormField::text("Email", email.clone(), required),
        ],
        move || record(()),
    ));
    assert!(!describes(&app, "Required"), "no errors before a try");
    app.click(Role::Button, "Submit");
    assert!(sent.borrow().is_empty());
    assert!(describes(&app, "Required"));
    app.text("a@b");
    assert_eq!(email.text(), "a@b", "the wrong field has focus");
    assert!(!describes(&app, "Required"), "the error follows the text");
    app.click(Role::Button, "Submit");
    assert_eq!(sent.borrow().len(), 1);
}

#[test]
fn a_slider_works_by_key_pointer_and_screen_reader() {
    let value = Signal::new(50.0);
    let (changes, record) = log();
    let mut app = show(
        Slider::new("Volume", value.clone())
            .scale(0.0, 100.0, 5.0)
            .on_change(record),
    );
    app.key(Code::Tab);
    for (key, expected) in [
        (Code::ArrowRight, "55"),
        (Code::ArrowDown, "50"),
        (Code::PageUp, "100"),
        (Code::Home, "0"),
        (Code::ArrowLeft, "0"),
        (Code::End, "100"),
    ] {
        app.key(key);
        assert_eq!(value.get().to_string(), expected, "{key:?}");
    }
    assert_eq!(changes.borrow().len(), 5, "the stop at 0 is no change");
    assert!(act(
        &mut app,
        Role::Slider,
        "Volume",
        SemanticAction::Decrement
    ));
    assert_eq!(value.get().to_string(), "95");
    // The slider is 400 wide in a 640 window, so its middle is at 320.
    let thumb = center(app.node(Role::Slider, "Volume").bounds);
    app.drag(thumb, Offset::new(320.0, thumb.y));
    assert_eq!(value.get().to_string(), "50");
    app.click_at(Offset::new(130.0, thumb.y));
    assert_eq!(
        value.get().to_string(),
        "0",
        "a press on the track moves the thumb"
    );
}

#[test]
fn a_range_slider_keeps_its_ends_in_order() {
    let range = Signal::new((20.0, 60.0));
    let mut app = show(Slider::range("From", "To", range.clone()));
    app.key(Code::Tab);
    app.key(Code::End);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 60.0)");
    app.key(Code::Tab);
    app.key(Code::Home);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 60.0)");
    app.key(Code::ArrowRight);
    assert_eq!(format!("{:?}", range.get()), "(60.0, 61.0)");
}

#[test]
fn a_right_to_left_slider_is_mirrored() {
    let value = Signal::new(20.0);
    let slider = Slider::new("Volume", value.clone());
    let mut app = show(Directionality::new(TextDirection::Rtl, slider));
    assert!(app.node(Role::Slider, "Volume").bounds.origin.x > 320.0);
    app.key(Code::Tab);
    app.key(Code::ArrowLeft);
    assert_eq!(value.get().to_string(), "21");
}

#[test]
fn a_mask_formats_text_and_keeps_the_caret() {
    const DATE: &str = "##/##/####";
    assert_eq!(format_masked(DATE, "12"), "12");
    assert_eq!(format_masked(DATE, "123"), "12/3");
    assert_eq!(format_masked(DATE, "12a/3-120269"), "12/31/2026");
    assert_eq!(format_masked("+1 ###", "+1 55"), "+1 55");
    assert_eq!(format_masked("@@-##", "4ab7"), "ab-7");
    assert_eq!(unmask("+1 (###) ###", "+1 (555) 01"), "55501");

    let edit = |text: &str, caret: usize| {
        let value = TextEditingValue::new(text).with_selection(TextSelection::collapsed(caret));
        let value = apply_mask(DATE, &value);
        (value.text, value.selection.extent)
    };
    assert_eq!(edit("123", 3), ("12/3".into(), 4), "typing at the end");
    assert_eq!(edit("192/3", 2), ("19/23".into(), 2), "typing inside");
    assert_eq!(edit("1934/5", 3), ("19/34/5".into(), 4), "past a slash");
    assert_eq!(edit("1/34", 1), ("13/4".into(), 1), "deleting inside");
    assert_eq!(edit("1234", 2), ("12/34".into(), 2), "deleting a slash");
    assert_eq!(edit("12/34", 0), ("12/34".into(), 0));
}

#[test]
fn a_masked_input_formats_typing() {
    let date = TextEditingController::new();
    let mut app = show(input_mask("##/##", Input::new("Expiry", date.clone())));
    app.key(Code::Tab);
    for digit in ["0", "9", "2", "x", "7"] {
        app.text(digit);
    }
    assert_eq!(date.text(), "09/27");
    app.key(Code::Backspace);
    app.key(Code::Backspace);
    assert_eq!(date.text(), "09");
}

#[test]
fn a_phone_number_follows_its_country() {
    let country = Signal::new(COUNTRIES.last().copied());
    let number = TextEditingController::new();
    let mut app = show(PhoneInput::new("Phone", country.clone(), number.clone()));
    app.click(Role::TextField, "Phone");
    app.text("5550100");
    assert_eq!(number.text(), "(555) 010-0");
    app.click(Role::Button, "Country");
    app.click(Role::ListItem, "Spain +34");
    assert_eq!(number.text(), "555 010 0");
    let dialled = country
        .get()
        .map(|country| country.international(&number.text()));
    assert_eq!(dialled.as_deref(), Some("+345550100"));
}

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn dates_are_checked_and_written_in_iso_form() {
    assert_eq!(
        Date::new(2024, 2, 29)
            .map(|date| date.to_string())
            .as_deref(),
        Some("2024-02-29")
    );
    assert_eq!(Date::new(1900, 2, 29), None);
    assert_eq!(Date::new(2026, 0, 1), None);
    assert_eq!(date("0001-01-01"), Date::MIN);
    for wrong in [
        "2026-3-5",
        "2026-02-30",
        "2026/02/03",
        "+026-02-03",
        "",
        "2026-02-é",
    ] {
        assert!(wrong.parse::<Date>().is_err(), "{wrong}");
    }
}

#[test]
fn date_arithmetic_follows_the_calendar() {
    assert_eq!(date("2026-03-05").weekday(), Weekday::Thursday);
    assert_eq!(date("2000-01-01").weekday(), Weekday::Saturday);
    assert_eq!(date("2024-02-28").add_days(2), date("2024-03-01"));
    assert_eq!(date("2026-01-01").add_days(-1), date("2025-12-31"));
    assert_eq!(date("2024-01-31").add_months(1), date("2024-02-29"));
    assert_eq!(date("2026-01-15").add_months(-13), date("2024-12-15"));
    assert_eq!(Date::MIN.add_days(-1), Date::MIN);
    assert_eq!(Date::MIN.add_months(-1), Date::MIN);
    assert_eq!(Date::MAX.add_days(1), Date::MAX);
    assert_eq!(Date::MAX.add_months(i32::MAX), Date::MAX);
    // Every day of 800 years follows the one before it.
    let (mut day, mut weekday) = (date("1600-01-01"), 5);
    for _ in 0..292_194 {
        let next = day.add_days(1);
        assert!(next > day && next.add_days(-1) == day, "{day} {next}");
        weekday = (weekday + 1) % 7;
        assert_eq!(next.weekday(), Weekday::ALL[weekday], "{next}");
        day = next;
    }
    assert_eq!(day, date("2400-01-01"));
}

#[test]
fn a_calendar_moves_by_key_across_months() {
    let selected = Signal::new(Some(date("2026-01-31")));
    let calendar = Calendar::new(selected.clone(), date("2026-03-05"))
        .min(date("2026-01-10"))
        .max(date("2026-03-20"));
    let mut app = show(calendar);
    for _ in 0..3 {
        app.key(Code::Tab);
    }
    // The previous month cannot be picked, so its button is skipped.
    app.shift_tab();
    assert_eq!(app.focused(), Some("31 January 2026"));
    for (key, day) in [
        (Code::ArrowRight, "1 February 2026"),
        (Code::Home, "26 January 2026"),
        (Code::ArrowDown, "2 February 2026"),
        (Code::End, "8 February 2026"),
        (Code::PageDown, "8 March 2026"),
        (Code::ArrowLeft, "7 March 2026"),
        (Code::PageDown, "20 March 2026"),
        (Code::ArrowUp, "13 March 2026"),
    ] {
        app.key(key);
        assert_eq!(app.focused(), Some(day), "{key:?}");
    }
    app.key(Code::Enter);
    assert_eq!(selected.get(), Some(date("2026-03-13")));
    app.click(Role::Button, "21 March 2026");
    assert_eq!(selected.get(), Some(date("2026-03-13")), "too late");
}

#[test]
fn a_calendar_picks_a_range() {
    let range = Signal::new(None);
    let mut app = show(Calendar::range(range.clone(), date("2026-03-05")));
    app.click(Role::Button, "10 March 2026");
    app.click(Role::Button, "Next month");
    app.click(Role::Button, "2 April 2026");
    let (start, end) = (date("2026-03-10"), Some(date("2026-04-02")));
    assert_eq!(range.get(), Some(DateRange { start, end }));
    app.click(Role::Button, "1 April 2026");
    let start = date("2026-04-01");
    assert_eq!(range.get(), Some(DateRange { start, end: None }));
}

#[test]
fn a_date_picker_closes_with_the_date() {
    let due = Signal::new(None);
    let mut app = show(DatePicker::new("Due", due.clone(), date("2026-03-05")));
    app.click(Role::Button, "Due");
    assert_eq!(
        app.focused(),
        Some("5 March 2026, today"),
        "it starts at today"
    );
    app.key(Code::Escape);
    assert_eq!(app.focused(), Some("Due"));
    assert_eq!(due.get(), None);
    app.key(Code::Enter);
    app.click(Role::Button, "12 March 2026");
    assert_eq!(due.get(), Some(date("2026-03-12")));
    assert!(app.find(Role::Button, "12 March 2026").is_none());
    assert_eq!(
        app.node(Role::Button, "Due").value.as_deref(),
        Some("12 March 2026")
    );
    assert_eq!(app.focused(), Some("Due"));
}

#[test]
fn a_search_matches_every_word() {
    assert!(matches("Open recent folder", "FOLD open"));
    assert!(matches("Open", " "));
    assert!(!matches("Open recent folder", "open file"));
}

#[test]
fn an_autocomplete_suggests_without_forcing() {
    let city = TextEditingController::new();
    let (chosen, record) = log();
    let field = Autocomplete::new("City", city.clone(), ["Lisbon", "London", "Madrid"]);
    let mut app = show(field.on_choose(record));
    app.click(Role::TextField, "City");
    app.text("l");
    assert!(app.find(Role::ListItem, "Madrid").is_none());
    assert!(app.find(Role::ListItem, "London").is_some());
    app.key(Code::ArrowDown);
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(city.text(), "London");
    assert_eq!(*chosen.borrow(), ["London"]);
    assert!(app.find(Role::ListItem, "London").is_none());
    app.key(Code::Backspace);
    app.click(Role::ListItem, "London");
    assert_eq!(city.text(), "London");
    app.key(Code::Backspace);
    app.key(Code::Escape);
    assert!(app.find(Role::ListItem, "London").is_none());
    assert_eq!(city.text(), "Londo");
}

#[test]
fn a_textarea_grows_and_counts() {
    let text = TextEditingController::new();
    let mut app = show(Textarea::new("Bio", text.clone()).lines(2, 4).limit(12));
    let height = |app: &Harness| {
        let node = app
            .nodes()
            .find(|node| node.label.as_deref() == Some("Bio"));
        node.map_or(0.0, |node| node.bounds.size.height)
    };
    let short = height(&app);
    app.key(Code::Tab);
    for line in ["a", "b", "c", "d"] {
        if line != "a" {
            app.key(Code::Enter);
        }
        app.text(line);
    }
    let tall = height(&app);
    assert!(tall > short, "{short} grows: {tall}");
    text.set_text("a\nb\nc\nd\ne\nf");
    app.settle();
    assert!((height(&app) - tall).abs() < 0.5, "it stops at four lines");
    app.text("ghijkl");
    assert_eq!(text.text().chars().count(), 12);
    assert!(describes(&app, "12 of 12 characters used"));
}

#[test]
fn a_code_field_takes_digits_and_reports_the_last() {
    let code = TextEditingController::new();
    let (done, record) = log();
    let mut app = show(InputOtp::new("Code", code.clone(), 4).on_complete(record));
    app.click(Role::TextField, "Code");
    app.text("1a2");
    assert!(done.borrow().is_empty());
    app.text("3-456");
    assert_eq!(code.text(), "1234");
    assert_eq!(*done.borrow(), ["1234"]);
    app.key(Code::Backspace);
    assert_eq!(code.text(), "123");
}

#[test]
fn a_combobox_searches_and_picks() {
    let selected = Signal::new(None);
    let options = (0..60).map(|value| (value, format!("Option {value}")));
    let mut app = show(Combobox::new("Number", selected.clone(), options));
    app.click(Role::Button, "Number");
    app.text("5 option");
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(selected.get(), Some(15));
    assert_eq!(app.focused(), Some("Number"));
    app.key(Code::Enter);
    app.key(Code::ArrowUp);
    let last = app.node(Role::ListItem, "Option 59").bounds;
    let field = app.node(Role::TextField, "Search Number").bounds;
    assert!(
        last.origin.y > field.origin.y && last.origin.y < 480.0,
        "{last:?}"
    );
    app.click(Role::ListItem, "Option 59");
    assert_eq!(selected.get(), Some(59));
    app.key(Code::Enter);
    app.key(Code::Escape);
    assert!(app.find(Role::TextField, "Search Number").is_none());
}

#[test]
fn a_command_palette_runs_the_best_match() {
    let (ran, record) = log();
    let action = |group: &str, label: &'static str| {
        let record = record.clone();
        let mut action = ListOption::new(label, move || record(label));
        action.group = Some(group.into());
        action
    };
    let actions = [
        action("File", "New file"),
        action("File", "Open folder"),
        action("View", "Zoom in"),
    ];
    let mut app = show(Command::new("Commands", actions));
    app.click(Role::TextField, "Commands");
    app.text("zoom");
    app.key(Code::Enter);
    app.text("!");
    assert!(describes(&app, "No results"));
    app.key(Code::Enter);
    app.key(Code::Backspace);
    assert!(app.activate(Role::ListItem, "Zoom in"));
    assert_eq!(*ran.borrow(), ["Zoom in", "Zoom in"]);
}

#[test]
fn colours_convert_between_forms() {
    for rgb in [
        0x00_00_00, 0xff_ff_ff, 0x25_63_eb, 0xdc_26_26, 0x16_a3_4a, 0x80_80_80,
    ] {
        let color = hex(rgb);
        assert_eq!(Hsv::from_color(color).color(), color);
        assert_eq!(read_hex(&write_hex(color)), Some(color));
    }
    for wrong in ["", "#12345", "+12345", "#gg0000"] {
        assert_eq!(read_hex(wrong), None, "{wrong}");
    }
}

#[test]
fn a_color_picker_works_by_key_text_and_swatch() {
    let color = Signal::new(hex(0xff_00_00));
    let picker = ColorPicker::new("Accent", color.clone()).swatches([hex(0x16_a3_4a)]);
    let mut app = Harness::sized(Theme::light(), [640, 800], Center::new(picker));
    app.click(Role::Button, "Accent");
    assert_eq!(app.focused(), Some("Saturation and brightness"));
    app.key(Code::ArrowLeft);
    assert_eq!(color.get(), hex(0xff_03_03));
    app.key(Code::Tab);
    app.key(Code::PageUp);
    assert_ne!(color.get(), hex(0xff_03_03), "the hue changes");
    app.click(Role::Button, "#16a34a");
    assert_eq!(color.get(), hex(0x16_a3_4a));
    app.click(Role::TextField, "Hex code");
    app.key(Code::End);
    app.key(Code::Backspace);
    assert_eq!(color.get(), hex(0x16_a3_4a), "half a code changes nothing");
    app.text("b");
    assert_eq!(color.get(), hex(0x16_a3_4b));
}

#[test]
fn a_field_panel_scrolls_in_a_low_window() {
    let color = Signal::new(hex(0xff_00_00));
    let picker = ColorPicker::new("Accent", color.clone()).swatches([hex(0x16_a3_4a)]);
    let mut app = Harness::sized(Theme::light(), [640, 300], Center::new(picker));
    app.click(Role::Button, "Accent");
    // From the square through the hue and the code to the swatch.
    for _ in 0..3 {
        app.key(Code::Tab);
    }
    assert_eq!(app.focused(), Some("#16a34a"));
    let swatch = center(app.node(Role::Button, "#16a34a").bounds);
    assert!(swatch.y < 300.0, "it scrolled into view: {swatch:?}");
    app.click_at(swatch);
    assert_eq!(color.get(), hex(0x16_a3_4a));
}
