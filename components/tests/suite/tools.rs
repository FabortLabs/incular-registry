//! The behaviour of the newer Wigggle, Tool UI and ncdai components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    ncdai::{
        bookshelf::{Bookshelf, ShelfBook},
        pocket_player::{PocketPlayer, PocketState, Track},
        slide_to_unlock::SlideToUnlock,
        status_button::{StatusButton, Work},
    },
    theme::Theme,
    toolui::{
        audio_player::AudioPlayer,
        image_gallery::{ImageGallery, Picture},
        item_carousel::{CarouselItem, ItemCarousel},
        preferences_panel::{Preference, PreferencesPanel, Setting},
        social_post::{PostAction, SocialPost},
    },
    wigggle::{
        agenda::Agenda,
        bills::{Bill, Bills},
        goals::Goals,
        net_worth::NetWorth,
        portfolio::Portfolio,
        shipping::Shipping,
        spending::Spending,
        stock::Stock,
        watchlist::Watchlist,
    },
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 560],
        SizedBox::new()
            .width(440.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn value(app: &Harness, role: Role, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

fn seen(app: &Harness, text: &str) -> bool {
    app.find(Role::Text, text).is_some()
}

#[test]
fn a_stock_says_how_much_it_changed() {
    let stock = Stock::new("KITE", "Kite & Sons", [100.0, 90.0, 110.0]);
    assert!((stock.change() - 10.0).abs() < 1e-4);
    let app = show(stock);
    assert_eq!(
        value(&app, Role::Image, "KITE, Kite & Sons"),
        "110.00, +10.00 %"
    );
    let none = Stock::new("NONE", "Nothing", []);
    assert!(none.change().abs() < f64::EPSILON && none.price().abs() < f64::EPSILON);
}

#[test]
fn a_watchlist_has_room_for_three() {
    let stock = |name: &str| Stock::new(name, name, [2.0, 1.0]);
    let app = show(Watchlist::new("Watch", ["A", "B", "C", "D"].map(stock)));
    assert!(app.find(Role::ListItem, "C, 1.00, -50.00 %").is_some());
    assert!(app.find(Role::ListItem, "D, 1.00, -50.00 %").is_none());
}

#[test]
fn small_spendings_become_one() {
    let parts = [("a", 1.0), ("b", 5.0), ("c", 2.0), ("d", 1.0), ("e", 1.0)];
    let app = show(Spending::new("Spent", "€10", parts));
    let said = value(&app, Role::Image, "Spent, €10");
    assert_eq!(said, "b 50 %, c 20 %, a 10 %, Other 20 %");
}

#[test]
fn a_portfolio_and_goals_say_their_shares() {
    let portfolio = Portfolio::new("All", "€4", [("One", 3.0), ("Two", 1.0)]);
    let goals = Goals::new("Week").goal("Pages", 2, 7);
    let both = Column::new([Widget::from(portfolio), goals.into()]);
    let app = show(both.main_axis_size(MainAxisSize::Min));
    assert_eq!(value(&app, Role::Image, "All, €4"), "One 75 %, Two 25 %");
    assert_eq!(value(&app, Role::Image, "Week"), "Pages 2 of 7");
}

#[test]
fn the_arrows_look_up_an_earlier_month() {
    let points = [("May", 100.0), ("June", 110.0), ("July", 121.0)];
    let mut app = show(NetWorth::new("Saved", points, |value| {
        format!("{value:.0}")
    }));
    assert_eq!(value(&app, Role::Slider, "Saved"), "July, 121");
    app.key(Code::Tab);
    app.key(Code::ArrowLeft);
    assert_eq!(value(&app, Role::Slider, "Saved"), "June, 110");
}

#[test]
fn pointing_at_the_line_shows_the_month_there() {
    let points = [("May", 100.0), ("June", 110.0), ("July", 121.0)];
    let mut app = show(NetWorth::new("Saved", points, |value| {
        format!("{value:.0}")
    }));
    let place = app.node(Role::Slider, "Saved").bounds;
    let low = place.origin.y + place.size.height - 30.0;
    app.hover_at(Offset::new(place.origin.x + 24.0, low));
    assert_eq!(value(&app, Role::Slider, "Saved"), "May, 100");
}

#[test]
fn a_bill_is_ticked_off_and_back() {
    let paid = Signal::new(vec![1]);
    let bills = [
        Bill::new("Rent", "Monday", "€9"),
        Bill::new("Phone", "Friday", "€1"),
    ];
    let mut app = show(Bills::new("Bills", bills, paid.clone()));
    app.click(Role::Checkbox, "Rent");
    assert_eq!(paid.get(), [0, 1]);
    app.click(Role::Checkbox, "Phone");
    assert_eq!(paid.get(), [0]);
}

#[test]
fn enough_in_the_cart_ships_for_free() {
    let write = |amount: f32| format!("€{amount:.0}");
    let bar = |app: &Harness| value(app, Role::ProgressBar, "Free shipping");
    let app = show(Shipping::new(32.0, 50.0, write));
    assert_eq!(bar(&app), "€32 of €50");
    assert!(seen(&app, "€18 to go"));
    let app = show(Shipping::new(60.0, 50.0, write));
    assert!(seen(&app, "It is on us."));
}

#[test]
fn a_day_without_plans_says_so() {
    let app = show(Agenda::new("Sunday", 17));
    assert_eq!(value(&app, Role::Image, "Sunday 17"), "Nothing planned");
}

#[test]
fn a_book_opens_and_escape_closes_it() {
    let open = Signal::new(None);
    let book = |title: &str| {
        let cover = Container::new().color(Color::WHITE);
        ShelfBook::new(title, Color::BLACK, cover, Size::new(100.0, 150.0), 30.0)
    };
    let books = [book("Moss"), book("Salt")];
    let mut app = show(Bookshelf::new("Books", books, open.clone()));
    let closed = app.node(Role::Button, "Salt").bounds.size.width;
    app.click(Role::Button, "Salt");
    app.advance(Duration::from_secs(1));
    assert_eq!(open.get(), Some(1));
    let wide = app.node(Role::Button, "Salt").bounds.size.width;
    assert!((closed - 30.0).abs() < 0.5 && (wide - 100.0).abs() < 0.5);
    app.key(Code::Escape);
    assert_eq!(open.get(), None);
}

#[test]
fn only_a_slide_to_the_end_unlocks() {
    let times = Rc::new(Cell::new(0));
    let more = times.clone();
    let slide = SlideToUnlock::new("Unlock", move || more.set(more.get() + 1));
    let mut app = show(slide);
    let from = center(app.node(Role::Button, "Unlock").bounds);
    app.click(Role::Button, "Unlock");
    app.drag(from, Offset::new(from.x + 150.0, from.y));
    assert_eq!(times.get(), 0);
    app.advance(Duration::from_secs(1));
    app.press_at(from);
    for along in [30.0, 200.0, 600.0] {
        app.move_to(Offset::new(from.x + along, from.y));
    }
    app.release_at(Offset::new(from.x + 600.0, from.y));
    assert_eq!(times.get(), 1);
    app.key(Code::Enter);
    assert_eq!(times.get(), 2);
}

#[test]
fn a_busy_button_is_not_pressed_twice() {
    let work = Signal::new(Work::Idle);
    let times = Rc::new(Cell::new(0));
    let (set, more) = (work.clone(), times.clone());
    let button = StatusButton::new("Save", work.clone(), move || {
        set.set(Work::Busy);
        more.set(more.get() + 1);
    });
    let mut app = show(button.done("Saved"));
    app.click(Role::Button, "Save");
    app.click(Role::Button, "Save, busy");
    assert_eq!(times.get(), 1);
    work.set(Work::Done);
    app.settle();
    assert!(app.find(Role::Button, "Saved").is_some());
}

fn player(state: &PocketState) -> PocketPlayer {
    let track = |title: &str| Track::new(title, "Ada", Duration::from_mins(2));
    PocketPlayer::new(["One", "Two", "Three"].map(track), state.clone())
}

#[test]
fn the_pocket_player_goes_through_its_songs() {
    let state = PocketState::default();
    let mut app = show(player(&state));
    app.key(Code::Tab);
    for _ in 0..5 {
        app.key(Code::ArrowDown);
    }
    app.key(Code::ArrowUp);
    assert!(app.find(Role::Status, "Songs, Two").is_some());
    app.click(Role::Button, "Play the marked song");
    assert!(state.playing.get() && state.track.get() == Some(1));
    assert!(app.find(Role::Status, "Two by Ada").is_some());
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Next");
    assert_eq!(state.track.get(), Some(0));
    app.click(Role::Button, "Play or pause");
    assert!(!state.playing.get());
    app.click(Role::Button, "Menu");
    assert!(app.find(Role::Status, "Songs, Two").is_some());
}

#[test]
fn turning_the_wheel_moves_the_mark() {
    let state = PocketState::default();
    let mut app = show(player(&state));
    let middle = center(app.node(Role::Button, "Play the marked song").bounds);
    let on = |angle: f32| {
        let (up, along) = angle.sin_cos();
        Offset::new(along.mul_add(50.0, middle.x), up.mul_add(50.0, middle.y))
    };
    app.press_at(on(-1.1));
    for step in [-0.9, -0.6, -0.3, 0.0, 0.3, 0.6] {
        app.move_to(on(step));
    }
    app.release_at(on(0.6));
    assert!(app.find(Role::Status, "Songs, Three").is_some());
}

#[test]
fn a_sound_is_wound_and_starts_again_from_its_end() {
    let (position, playing) = (Signal::new(60.0), Signal::new(false));
    let player = AudioPlayer::new(
        "Notes",
        "Ada",
        Duration::from_mins(1),
        position.clone(),
        playing.clone(),
    );
    let mut app = show(player);
    app.click(Role::Button, "Play");
    assert!(playing.get() && position.get().abs() < 1e-9);
    // The player is in the middle of the window, which is 640 wide.
    let thumb = center(app.node(Role::Slider, "Position").bounds);
    app.click_at(Offset::new(320.0, thumb.y));
    assert!((position.get() - 30.0).abs() < 1.5);
}

#[test]
fn a_picture_opens_large_and_the_next_one_follows() {
    let picture =
        |caption: &str| Picture::new(caption, 1.5, || Container::new().color(Color::BLACK).into());
    let mut app = show(ImageGallery::new("Skies", ["Dawn", "Dusk"].map(picture)));
    app.click(Role::Button, "Enlarge Dusk");
    app.advance(Duration::from_millis(500));
    assert!(app.find(Role::Image, "Dusk").is_some());
    app.click(Role::Button, "Next");
    assert!(app.find(Role::Image, "Dawn").is_some());
    app.click(Role::Button, "Close");
    app.advance(Duration::from_millis(500));
    assert!(app.find(Role::Image, "Dawn").is_none());
}

#[test]
fn a_carousel_of_things_scrolls_card_by_card() {
    let item = |name: &str| CarouselItem::new(name, "€1", Container::new().color(Color::BLACK));
    let items = ["A", "B", "C", "D", "E", "F"].map(item);
    let mut app = show(ItemCarousel::new("Lamps", "Buy", items, |_| {}));
    app.settle();
    let left = |app: &Harness| app.node(Role::Text, "B").bounds.origin.x;
    let before = left(&app);
    app.click(Role::Button, "Further");
    app.settle();
    let after = left(&app);
    assert!((before - after - 192.0).abs() < 1.0);
    app.click(Role::Button, "Back");
    app.settle();
    assert!((before - left(&app)).abs() < 1.0);
}

#[test]
fn preferences_are_saved_together() {
    let saved = Rc::new(RefCell::new(Vec::new()));
    let to = saved.clone();
    let preferences = [
        Preference::switch("Mentions", "Your name.", true),
        Preference::choice("Quiet", "No sound.", ["Never", "Always"], 1),
    ];
    let panel = PreferencesPanel::new("Notes", preferences, move |settings| {
        to.replace(settings);
    });
    let mut app = show(panel);
    app.click(Role::Switch, "Mentions");
    app.click(Role::Button, "Reset");
    app.click(Role::Button, "Save");
    assert!(saved.borrow().is_empty(), "nothing has changed");
    app.click(Role::Switch, "Mentions");
    app.click(Role::Button, "Save");
    assert_eq!(*saved.borrow(), [Setting::On(false), Setting::Choice(1)]);
    assert!(app.find(Role::Status, "Notes: Saved").is_some());
}

#[test]
fn a_like_counts() {
    let liked = Signal::new(false);
    let like = PostAction::new("Like", 1_299, |_| SizedBox::new().width(16.0).into());
    let like = like.toggle(liked.clone(), Color::BLACK);
    let mut app = show(SocialPost::new("Ada", "now", "Hello.").action(like));
    assert_eq!(value(&app, Role::Button, "Like"), "1299");
    app.click(Role::Button, "Like");
    assert!(liked.get());
    assert_eq!(value(&app, Role::Button, "Like"), "1300");
}
