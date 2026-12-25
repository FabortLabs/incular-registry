//! The behaviour of what came from `SmoothUI` to be handled: stickers, paper,
//! wheels and dials.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    flow_chart::{FlowArrow, FlowChart, FlowStep},
    smoothui::{
        anatomy_deck::AnatomyDeck,
        barcode_scan::{BarcodeScan, bars},
        book::Book,
        coverflow::Coverflow,
        face_unlock::{FaceUnlock, Lock},
        folder_tabs::FolderTabs,
        gravity_letters::GravityLetters,
        orbit_wheel::OrbitWheel,
        paper_toss::PaperToss,
        parcel_stack::ParcelStack,
        peelable_sticker::PeelableSticker,
        pendulum_badge::PendulumBadge,
        pixel_canvas::{PixelCanvas, Pixels},
        sleep_stages::{SleepStages, Stage},
        storage_scan::{StorageItem, StorageScan},
        stretch_stepper::StretchStepper,
        time_machine::TimeMachine,
        transfer_dial::{Transfer, TransferDial},
        wallet::{Wallet, WalletCard},
        week_rail::{Week, WeekRail},
    },
    theme::Theme,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 520],
        SizedBox::new()
            .width(420.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn value(app: &Harness, role: Role, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

fn boxes(names: [&'static str; 3]) -> [(&'static str, Container); 3] {
    names.map(|name| (name, Container::new().color(Color::BLACK)))
}

#[test]
fn a_barcode_has_a_start_a_check_digit_and_an_end() {
    // Six widths for each sign, and seven for the end.
    let code = bars("AB");
    assert_eq!(code.len(), 6 * 4 + 7);
    assert_eq!(code[..6], [2, 1, 1, 2, 1, 4]);
    // 104 + 33 + 2 * 34 = 205, and 205 % 103 = 102.
    assert_eq!(code[18..24], [4, 1, 1, 1, 3, 1]);
    assert_eq!(code[24..], [2, 3, 3, 1, 1, 1, 2]);
    assert_eq!(bars("Añ"), bars("A"));

    let app = show(BarcodeScan::new("order 7", "A-7"));
    assert_eq!(value(&app, Role::Image, "Barcode of order 7"), "A-7");
}

#[test]
fn a_book_says_its_title_and_who_wrote_it() {
    let app = show(Book::new("Tides", "R. Okafor"));
    app.node(Role::Image, "Tides by R. Okafor");
}

#[test]
fn letters_fall_when_they_are_pressed() {
    let fallen = Signal::new(false);
    let mut app = show(GravityLetters::new("Down", fallen.clone()));
    let at = center(app.node(Role::GenericContainer, "Down").bounds);
    app.click_at(at);
    assert!(fallen.get_untracked());
    app.settle();
    app.click_at(at);
    assert!(!fallen.get_untracked());
}

#[test]
fn a_file_is_thrown_into_the_bin_and_comes_back() {
    let gone = Signal::new(false);
    let mut app = show(PaperToss::new("a.txt", gone.clone()));
    let at = center(app.node(Role::Button, "Throw a.txt away").bounds);
    // A small move does nothing.
    app.drag(at, Offset::new(at.x + 30.0, at.y + 4.0));
    assert!(!gone.get_untracked());
    app.settle();
    app.drag(at, Offset::new(at.x, at.y - 140.0));
    assert!(gone.get_untracked());
    app.settle();
    app.click(Role::Button, "Undo");
    assert!(!gone.get_untracked());
    app.click(Role::Button, "Throw a.txt away");
    assert!(gone.get_untracked());
}

#[test]
fn a_sticker_comes_off_beyond_the_middle_and_sticks_again() {
    let peeled = Signal::new(false);
    let under = Text::new("Secret");
    let size = Size::new(200.0, 160.0);
    let mut app = show(PeelableSticker::new(
        "the label",
        Container::new().color(Color::BLACK),
        size,
        under,
        peeled.clone(),
    ));
    let sticker = app.node(Role::Button, "Peel the label off").bounds;
    assert!(app.find(Role::Text, "Secret").is_none());
    let corner = Offset::new(
        sticker.origin.x + size.width - 6.0,
        sticker.origin.y + size.height - 6.0,
    );
    app.drag(corner, Offset::new(corner.x - 40.0, corner.y - 30.0));
    assert!(!peeled.get_untracked());
    app.settle();
    app.drag(corner, Offset::new(corner.x - 185.0, corner.y - 145.0));
    assert!(peeled.get_untracked());
    app.settle();
    app.click(Role::Button, "Stick the label on again");
    assert!(!peeled.get_untracked());
}

#[test]
fn a_badge_swings_and_hangs_still_in_the_end() {
    let mut app = show(PendulumBadge::new("Noor", "Speaker", "No. 1"));
    let rest = app.node(Role::Button, "Swing the badge of Noor").bounds;
    app.click(Role::Button, "Swing the badge of Noor");
    app.advance(Duration::from_millis(80));
    let away = app.node(Role::Button, "Swing the badge of Noor").bounds;
    assert!((away.origin.x - rest.origin.x).abs() > 3.0);
    app.advance(Duration::from_secs(6));
    let still = app.node(Role::Button, "Swing the badge of Noor").bounds;
    assert!((still.origin.x - rest.origin.x).abs() < 0.5);
}

#[test]
fn pixels_are_filled_up_to_another_colour() {
    let (red, blue) = (Color::rgba(255, 0, 0, 255), Color::rgba(0, 0, 255, 255));
    let mut pixels = Pixels::from_rows(&["..0..", "..0..", "..0.."], &[red]);
    pixels.fill(0, 1, Some(blue));
    assert_eq!(pixels.get(1, 2), Some(blue));
    assert_eq!(pixels.get(2, 0), Some(red));
    assert_eq!(pixels.get(3, 0), None);
    pixels.fill(9, 9, Some(blue));
    assert_eq!(pixels.get(9, 9), None);
}

#[test]
fn pixels_are_drawn_with_the_pointer_and_with_keys() {
    let pixels = Signal::new(Pixels::new(8, 4));
    let mut app = show(PixelCanvas::new("Drawing", pixels.clone()).pixel_size(20.0));
    let area = app.node(Role::Image, "Drawing").bounds.origin;
    let cell = |x: f32, y: f32| {
        Offset::new(
            x.mul_add(20.0, area.x + 10.0),
            y.mul_add(20.0, area.y + 10.0),
        )
    };
    app.drag(cell(1.0, 1.0), cell(5.0, 1.0));
    assert_eq!(
        value(&app, Role::Image, "Drawing"),
        "5 of 32 pixels are drawn"
    );
    app.click(Role::Button, "Erase");
    app.click_at(cell(3.0, 1.0));
    assert_eq!(pixels.get_untracked().get(3, 1), None);
    app.click(Role::Button, "Fill");
    app.click(Role::Radio, "Colour 2");
    app.click_at(cell(0.0, 3.0));
    assert!(value(&app, Role::Image, "Drawing").starts_with("32 of"));
    app.click(Role::Button, "Clear");
    app.click(Role::Button, "Draw");
    app.click_at(cell(7.0, 3.0));
    app.key(Code::ArrowRight);
    app.key(Code::ArrowDown);
    app.key(Code::Space);
    assert!(pixels.get_untracked().get(1, 1).is_some());
    assert!(value(&app, Role::Image, "Drawing").ends_with("Column 2, row 2"));
}

#[test]
fn storage_is_cleaned_up_by_item() {
    let cleared = Rc::new(Cell::new(None));
    let heard = cleared.clone();
    let items = [
        StorageItem::new("Photos", 60.0, Color::BLACK),
        StorageItem::new("Bin", 12.5, Color::WHITE).clearable(),
    ];
    let mut app = show(StorageScan::new("Disk", 100.0, items, move |index| {
        heard.set(Some(index));
    }));
    app.node(Role::Text, "72.5 GB used, 27.5 GB free");
    app.click(Role::Button, "Clean up");
    assert_eq!(cleared.get(), Some(1));
}

#[test]
fn covers_turn_by_drag_and_by_keys() {
    let front = Signal::new(0);
    let mut app = show(Coverflow::new(
        "Albums",
        boxes(["A", "B", "C"]),
        front.clone(),
    ));
    let area = center(app.node(Role::Group, "Albums").bounds);
    app.drag(area, Offset::new(area.x - 110.0, area.y));
    assert_eq!(front.get_untracked(), 1);
    app.key(Code::ArrowRight);
    app.key(Code::ArrowRight);
    assert_eq!(front.get_untracked(), 2);
    assert_eq!(value(&app, Role::Group, "Albums"), "C, 3 of 3");
    app.settle();
    // A press on the picture at the left brings it to the front.
    app.click_at(Offset::new(area.x - 115.0, area.y - 10.0));
    assert_eq!(front.get_untracked(), 1);
}

#[test]
fn layers_come_apart() {
    let open = Signal::new(false);
    let size = Size::new(120.0, 100.0);
    let mut app = show(AnatomyDeck::new(
        "Card",
        size,
        boxes(["A", "B", "C"]),
        open.clone(),
    ));
    let deck = app.node(Role::Button, "Card");
    assert_eq!(deck.description.as_deref(), Some("Layers: A, B, C"));
    app.click(Role::Button, "Card");
    assert!(open.get_untracked());
}

#[test]
fn the_past_is_behind_the_front_window() {
    let front = Signal::new(0);
    let windows = [("Now", "Text now"), ("Then", "Text then")];
    let windows = windows.map(|(name, text)| (name, Text::new(text)));
    let size = Size::new(200.0, 80.0);
    let mut app = show(TimeMachine::new("Past", size, windows, front.clone()));
    app.node(Role::Text, "Text now");
    assert!(app.find(Role::Text, "Text then").is_none());
    app.click(Role::Button, "Older");
    app.settle();
    assert_eq!(front.get_untracked(), 1);
    app.node(Role::Text, "Text then");
    app.click(Role::Button, "Older");
    assert_eq!(front.get_untracked(), 1);
    app.click(Role::Button, "Newer");
    assert_eq!(front.get_untracked(), 0);
}

#[test]
fn a_card_comes_out_of_the_wallet_and_goes_back() {
    let chosen = Signal::new(None);
    let cards = [
        WalletCard::new("Savings", "01", "10", Color::BLACK),
        WalletCard::new("Travel", "02", "20", Color::WHITE),
    ];
    let mut app = show(Wallet::new(cards, chosen.clone()));
    let label = "Savings, ending in 01";
    let before = app.node(Role::Button, label).bounds.origin.y;
    let at = Offset::new(
        center(app.node(Role::Button, label).bounds).x,
        before + 12.0,
    );
    app.click_at(at);
    app.settle();
    assert_eq!(chosen.get_untracked(), Some(0));
    let up = app.node(Role::Button, label).bounds.origin.y;
    assert!(up < before - 40.0, "{up} is not above {before}");
    app.click_at(Offset::new(at.x, up + 12.0));
    assert_eq!(chosen.get_untracked(), None);
}

#[test]
fn a_wheel_turns_by_drag_keys_and_press() {
    let chosen = Signal::new(0);
    let items = ["A", "B", "C", "D"].map(|name| (name, Container::new().color(Color::BLACK)));
    let mut app = show(OrbitWheel::new("Letter", items, chosen.clone()));
    let area = app.node(Role::Group, "Letter").bounds;
    let middle = center(area);
    // The thing at the right is a quarter further on.
    app.click_at(Offset::new(middle.x + 105.0, middle.y));
    assert_eq!(chosen.get_untracked(), 1);
    app.settle();
    app.key(Code::ArrowLeft);
    app.key(Code::ArrowLeft);
    assert_eq!(value(&app, Role::Group, "Letter"), "D, 4 of 4");
    app.settle();
    // From the top a quarter to the right: what was at the left comes up.
    app.drag(
        Offset::new(middle.x, middle.y - 60.0),
        Offset::new(middle.x + 80.0, middle.y),
    );
    assert_eq!(chosen.get_untracked(), 2);
}

#[test]
fn a_face_opens_what_is_private() {
    let lock = Signal::new(Lock::Locked);
    let looks = Rc::new(Cell::new(0));
    let count = looks.clone();
    let private = SizedBox::new()
        .width(240.0)
        .height(140.0)
        .child(Text::new("Code 42"));
    let mut app = show(FaceUnlock::new(
        "Show it",
        private,
        lock.clone(),
        move || {
            count.set(count.get() + 1);
        },
    ));
    assert!(app.find(Role::Text, "Code 42").is_none());
    app.click(Role::Button, "Show it");
    // One look at a time.
    app.click(Role::Button, "Show it");
    assert_eq!((looks.get(), lock.get_untracked()), (1, Lock::Looking));
    lock.set(Lock::Failed);
    app.advance(Duration::from_millis(20));
    assert_eq!(value(&app, Role::Button, "Show it"), "Not known. Try again");
    lock.set(Lock::Open);
    app.advance(Duration::from_secs(1));
    app.node(Role::Text, "Code 42");
}

#[test]
fn a_dial_says_how_far_a_download_is() {
    let app = show(TransferDial::new("film", Transfer::Running(0.425), || {}));
    let label = "Stop the download of film";
    assert_eq!(value(&app, Role::Button, label), "42 %");
    let app = show(TransferDial::new("film", Transfer::Done, || {}));
    app.node(Role::Button, "film is here");
}

#[test]
fn a_stretched_pill_counts_on_its_own() {
    let number = Signal::new(5);
    let mut app = show(StretchStepper::new("Guests", number.clone(), 0..=50));
    let at = center(app.node(Role::Slider, "Guests").bounds);
    app.click_at(Offset::new(at.x + 60.0, at.y));
    app.click_at(Offset::new(at.x - 60.0, at.y));
    app.key(Code::ArrowUp);
    assert_eq!(number.get_untracked(), 6);
    app.press_at(at);
    app.move_to(Offset::new(at.x + 30.0, at.y));
    app.move_to(Offset::new(at.x + 80.0, at.y));
    for _ in 0..12 {
        app.advance(Duration::from_millis(50));
    }
    let after = number.get_untracked();
    assert!(after > 9, "{after}");
    app.release_at(Offset::new(at.x + 80.0, at.y));
    app.advance(Duration::from_secs(1));
    assert_eq!(number.get_untracked(), after);
    app.key(Code::PageUp);
    app.key(Code::PageUp);
    app.key(Code::PageUp);
    app.key(Code::PageUp);
    app.key(Code::PageUp);
    assert_eq!(number.get_untracked(), 50);
}

#[test]
fn weeks_go_by() {
    let shown = Signal::new(1);
    let weeks = [Week::new("One", [0.5; 7]), Week::new("Two", [1.0; 7])];
    let mut app = show(WeekRail::new("Steps", weeks, shown.clone()));
    assert_eq!(value(&app, Role::Image, "Steps"), "Two");
    app.click(Role::Button, "Later");
    assert_eq!(shown.get_untracked(), 1);
    app.click(Role::Button, "Earlier");
    assert_eq!(value(&app, Role::Image, "Steps"), "One");
    let said = app.node(Role::Image, "Steps").description.clone();
    assert!(said.unwrap_or_default().starts_with("Monday 50 %, Tuesday"));
}

#[test]
fn a_night_is_read_part_by_part() {
    let night = [(Stage::Awake, 10), (Stage::Light, 80), (Stage::Deep, 30)];
    let mut app = show(SleepStages::new("Night", (23, 30), night));
    assert_eq!(value(&app, Role::Image, "Night"), "1 h 50 min, asleep");
    let area = app.node(Role::Image, "Night").bounds;
    let right = Offset::new(area.origin.x + area.size.width - 8.0, center(area).y);
    app.hover_at(right);
    assert_eq!(
        value(&app, Role::Image, "Night"),
        "Deep, 30 min, 01:00 to 01:30"
    );
}

#[test]
fn folders_show_the_page_of_their_tab() {
    let chosen = Signal::new(0);
    let tabs = FolderTabs::new("Trip", chosen.clone())
        .page("One", || Text::new("First page").into())
        .page("Two", || Text::new("Second page").into());
    let mut app = show(tabs);
    app.node(Role::Text, "First page");
    app.click(Role::Tab, "Two");
    app.node(Role::Text, "Second page");
    app.key(Code::ArrowLeft);
    assert_eq!(chosen.get_untracked(), 0);
}

#[test]
fn a_parcel_leaves_the_pile() {
    let count = Signal::new(2);
    let mut app = show(ParcelStack::new("Send one", count.clone(), 3));
    app.click(Role::Button, "Send one");
    assert_eq!(value(&app, Role::Button, "Send one"), "1 parcel");
    app.click(Role::Button, "Send one");
    app.click(Role::Button, "Send one");
    assert_eq!(count.get_untracked(), 0);
}

#[test]
fn a_step_says_where_it_leads() {
    let steps = [
        FlowStep::new("Ask", 0.0, 0.0),
        FlowStep::new("Do", 0.0, 1.0),
        FlowStep::new("Stop", 1.0, 1.0),
    ];
    let arrows = [
        FlowArrow::new(0, 1).label("Yes"),
        FlowArrow::new(0, 2).label("No"),
        // An arrow to nowhere is left out.
        FlowArrow::new(1, 9),
    ];
    let mut app = show(FlowChart::new("Plan", steps, arrows));
    let ask = app.node(Role::Button, "Ask").description.clone();
    assert_eq!(ask.as_deref(), Some("Yes: to Do, No: to Stop"));
    app.click(Role::Button, "Do");
    app.advance(Duration::from_millis(100));
}
