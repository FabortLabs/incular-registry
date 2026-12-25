//! The behaviour of the neobrutalist and the eight-bit components, and of the
//! parts without a look that both are made from.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    eightbit::{self, game_menu::GameMenu, inventory::Inventory, leaderboard::Leaderboard},
    neobrutalism as brutal,
    theme::Theme,
};
use std::{cell::Cell, cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 520],
        SizedBox::new()
            .width(420.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn seen(app: &Harness, text: &str) -> bool {
    app.find(Role::Text, text).is_some()
}

#[test]
fn a_loud_slider_follows_the_pointer_and_the_keys() {
    let volume = Signal::new(40.0);
    let mut app = show(brutal::slider::Slider::new("Volume", volume.clone()));
    let place = app.node(Role::Slider, "Volume").bounds;
    let end = Offset::new(place.origin.x + place.size.width - 2.0, center(place).y);
    app.press_at(end);
    app.release_at(end);
    assert!((volume.get() - 100.0).abs() < 1e-9);
    // It has focus now.
    app.key(Code::ArrowLeft);
    assert!((volume.get() - 99.0).abs() < 1e-9);
}

#[test]
fn a_disabled_slider_stays() {
    let speed = Signal::new(40.0);
    let slider = eightbit::slider::Slider::new("Speed", speed.clone()).enabled(false);
    let mut app = show(slider);
    app.click(Role::Slider, "Speed");
    app.key(Code::ArrowRight);
    assert!((speed.get() - 40.0).abs() < 1e-9);
}

#[test]
fn a_loud_field_takes_text_and_gives_it_on_enter() {
    let text = TextEditingController::new();
    let given = Rc::new(RefCell::new(String::new()));
    let to = given.clone();
    let field = brutal::input::Input::new("Email", text.clone())
        .on_submit(move |text| to.replace(text).clear());
    let mut app = show(field);
    app.click(Role::TextField, "Email");
    app.text("me");
    assert_eq!(text.text(), "me");
    app.key(Code::Enter);
    assert_eq!(*given.borrow(), "me");
}

#[test]
fn a_blocky_field_that_is_disabled_takes_nothing() {
    let text = TextEditingController::new();
    let mut app = show(eightbit::input::Input::new("Name", text.clone()).enabled(false));
    app.click(Role::TextField, "Name");
    app.text("me");
    assert_eq!(text.text(), "");
}

#[test]
fn switches_and_boxes_turn_on() {
    let (loud, hints, buzz) = (Signal::new(false), Signal::new(false), Signal::new(true));
    let all = Column::new([
        Widget::from(brutal::switch::Switch::new("Loud", loud.clone())),
        eightbit::checkbox::Checkbox::new("Hints", hints.clone()).into(),
        eightbit::switch::Switch::new("Buzz", buzz.clone()).into(),
    ]);
    let mut app = show(all.main_axis_size(MainAxisSize::Min));
    app.click(Role::Switch, "Loud");
    app.click(Role::Checkbox, "Hints");
    app.click(Role::Switch, "Buzz");
    assert!(loud.get() && hints.get() && !buzz.get());
}

#[test]
fn a_radio_button_is_chosen_by_click_and_by_arrow() {
    let size = Signal::new(None);
    let options = ["Small", "Medium", "Large"];
    let mut app = show(brutal::radio_group::RadioGroup::new(
        "Size",
        size.clone(),
        options,
    ));
    app.click(Role::Radio, "Small");
    assert_eq!(size.get(), Some(0));
    app.key(Code::ArrowDown);
    assert_eq!(size.get(), Some(1));
}

#[test]
fn tabs_show_the_chosen_panel() {
    let page = |text: &'static str| move || Text::new(text).into();
    let loud = brutal::tabs::Tabs::new("Loud", Signal::new(0))
        .tab("One", page("first"))
        .tab("Two", page("second"));
    let blocky = eightbit::tabs::Tabs::new("Blocky", Signal::new(0))
        .tab("Map", page("rooms"))
        .tab("Beasts", page("bat"));
    let both = Column::new([Widget::from(loud), blocky.into()]);
    let mut app = show(both.main_axis_size(MainAxisSize::Min));
    assert!(seen(&app, "first") && !seen(&app, "second"));
    app.click(Role::Tab, "Two");
    app.click(Role::Tab, "Beasts");
    assert!(!seen(&app, "first") && seen(&app, "second") && seen(&app, "bat"));
}

#[test]
fn opening_a_section_closes_the_other() {
    let page = |text: &'static str| move || Text::new(text).into();
    let open = Signal::new(Some(0));
    let mut app = show(
        eightbit::accordion::Accordion::new(open.clone())
            .section("Save", page("fire"))
            .section("Key", page("barrel")),
    );
    app.click(Role::Button, "Key");
    assert!(seen(&app, "barrel") && !seen(&app, "fire"));
    app.click(Role::Button, "Key");
    assert_eq!(open.get(), None);
}

#[test]
fn a_select_sets_what_is_clicked() {
    let class = Signal::new(None);
    let select = eightbit::select::Select::new("Class", class.clone(), ["Knight", "Cook"]);
    let mut app = show(select.placeholder("Pick one"));
    app.click(Role::Button, "Class");
    app.advance(Duration::from_millis(400));
    app.click(Role::ListItem, "Cook");
    assert_eq!(class.get(), Some(1));
}

#[test]
fn escape_closes_a_loud_dialog() {
    let open = Signal::new(true);
    let dialog = brutal::dialog::Dialog::new("Sure?", "Really.", open.clone(), Vec::new);
    let mut app = show(dialog);
    app.advance(Duration::from_millis(400));
    assert!(seen(&app, "Really."));
    app.key(Code::Escape);
    assert!(!open.get());
}

#[test]
fn the_arrows_pass_the_locked_line_of_a_menu() {
    let left = Rc::new(Cell::new(false));
    let leave = left.clone();
    let menu = GameMenu::new("Paused")
        .line("Resume", || {})
        .locked("Save")
        .line("Leave", move || leave.set(true));
    let mut app = show(menu);
    app.key(Code::Tab);
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert!(left.get());
}

#[test]
fn a_leaderboard_puts_the_best_first() {
    use eightbit::leaderboard::Score;
    let scores = [Score::new("low", 1_200).own(), Score::new("high", 9_000)];
    let app = show(Leaderboard::new("Best", scores));
    assert!(app.find(Role::ListItem, "1. high, 9000 points").is_some());
    let own = app.find(Role::ListItem, "2. low, you, 1200 points");
    assert!(own.is_some());
}

#[test]
fn an_item_of_the_bag_is_described_once_chosen() {
    use eightbit::inventory::{Item, Rarity};
    let chosen = Signal::new(None);
    let items = [
        Item::new("Flask", "Heals.", SizedBox::new()).count(3),
        Item::new("Key", "Opens.", SizedBox::new()).rarity(Rarity::Epic),
    ];
    let mut app = show(Inventory::new("Bag", 3, 6, items, chosen.clone()));
    app.click(Role::Button, "Flask, 3 of them");
    assert!(seen(&app, "Flask (common)"));
    app.click(Role::Button, "Key");
    assert!(seen(&app, "Key (epic)") && seen(&app, "Opens."));
    app.click(Role::Button, "Key");
    assert_eq!(chosen.get(), None);
}

#[test]
fn a_slot_says_what_is_in_it() {
    use eightbit::save_slots::{Save, SaveSlots};
    let slot = Rc::new(Cell::new(None));
    let to = slot.clone();
    let slots = [Some(Save::new("Mira", "Level 3", "01:15")), None];
    let slots = SaveSlots::new("Load", slots, None, move |slot| to.set(Some(slot)));
    let mut app = show(slots);
    let mira = app.node(Role::Button, "Slot 1, Mira").clone();
    assert_eq!(mira.description.as_deref(), Some("Level 3, 01:15"));
    app.click(Role::Button, "Slot 2, empty");
    assert_eq!(slot.get(), Some(1));
}

#[test]
fn only_a_friend_who_is_online_can_be_invited() {
    use eightbit::friend_list::{Friend, FriendList, Presence};
    let asked = Rc::new(Cell::new(None));
    let to = asked.clone();
    let friends = [
        Friend::new("grog", "Castle", Presence::Playing),
        Friend::new("moth", "Lobby", Presence::Online),
    ];
    let mut app = show(FriendList::new("Friends", friends, move |friend| {
        to.set(Some(friend));
    }));
    app.click(Role::Button, "Invite");
    assert_eq!(asked.get(), Some(1));
}

#[test]
fn the_end_of_a_game_offers_another() {
    use eightbit::end_screen::{EndScreen, Outcome};
    let games = Rc::new(Cell::new(0));
    let more = games.clone();
    let end = EndScreen::new(Outcome::Lost, move || more.set(more.get() + 1));
    let mut app = show(end.stat("Score", "12"));
    assert!(seen(&app, "Game over"));
    app.click(Role::Button, "Try again");
    assert_eq!(games.get(), 1);
}

#[test]
fn muting_everything_stops_the_sliders() {
    use eightbit::audio_settings::AudioSettings;
    let (music, muted) = (Signal::new(60.0), Signal::new(false));
    let settings = AudioSettings::new("Sound", muted).volume("Music", music.clone());
    let mut app = show(settings);
    app.click(Role::Switch, "Mute everything");
    app.click(Role::Slider, "Music");
    assert!((music.get() - 60.0).abs() < 1e-9);
}
