//! Kokonut UI's pickers, panels and ratings, used with the pointer and the
//! keyboard.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    kokonutui::{
        avatar_picker::AvatarPicker,
        face::Face,
        helpful_rating::{HelpfulRating, Rating},
        liquid_slider::LiquidSlider,
        platform_picker::{PickerStep, Platform, PlatformPicker},
        stack_panel::{StackPage, StackPanel, StackRow, StackSection},
    },
    slider::Scale,
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

#[test]
fn a_name_always_has_the_same_face() {
    assert_eq!(Face::new("Maya Chen"), Face::new("Maya Chen"));
    assert_ne!(Face::new("Maya Chen"), Face::new("Jun Park"));
}

#[test]
fn faces_are_picked_with_the_arrow_keys_and_at_random() {
    let seed = Signal::new("Ada".to_owned());
    let picked = Rc::new(RefCell::new(Vec::new()));
    let told = picked.clone();
    let picker = AvatarPicker::new(seed.clone(), ["Ada", "Grace"])
        .on_change(move |seed| told.borrow_mut().push(seed.to_owned()));
    let mut harness = Harness::new(Theme::light(), picker);
    harness.click(Role::Radio, &Face::new("Ada").description);
    harness.key(Code::ArrowRight);
    assert_eq!(seed.get_untracked(), "Grace");
    harness.click(Role::Button, "Another face");
    harness.click(Role::Button, "Another face");
    let picked = picked.borrow();
    assert_eq!(picked.len(), 3);
    assert_ne!(picked[1], picked[2]);
}

#[test]
fn a_rating_is_sent_with_its_reasons_and_note() {
    let sent = Rc::new(RefCell::new(None));
    let told = sent.clone();
    let rating = HelpfulRating::new("Did it help?", move |rating| {
        *told.borrow_mut() = Some(rating);
    });
    let mut harness = Harness::new(Theme::light(), rating);
    assert!(harness.find(Role::Button, "Send").is_none());
    harness.click(Role::Radio, "Awful");
    harness.click(Role::Button, "Out of date");
    // The reasons of the other side do not fit any more.
    harness.click(Role::Radio, "Good");
    assert!(harness.find(Role::Button, "Out of date").is_none());
    harness.click(Role::Button, "Clear steps");
    harness.click(Role::Button, "Good examples");
    harness.click(Role::Button, "Good examples");
    harness.click(Role::TextArea, "Note");
    harness.text("Thanks");
    harness.click(Role::Button, "Send");
    let expected = Rating {
        level: 3,
        reasons: vec!["Clear steps".into()],
        note: "Thanks".into(),
    };
    assert_eq!(*sent.borrow(), Some(expected));
    assert!(harness.find(Role::Button, "Send").is_none());
}

#[test]
fn a_glass_is_filled_with_the_pointer_and_the_keyboard() {
    let value = Signal::new(500.0);
    let slider = LiquidSlider::new("Water", value.clone(), Scale::new(0.0, 1000.0, 50.0))
        .describe(|value| format!("{value} ml"));
    let mut harness = Harness::new(Theme::light(), slider);
    let glass = harness.node(Role::Slider, "Water").bounds;
    let middle = center(glass);
    harness.drag(middle, Offset::new(middle.x, glass.origin.y + 2.0));
    assert!((value.get_untracked() - 1000.0).abs() < f64::EPSILON);
    harness.key(Code::ArrowDown);
    assert!((value.get_untracked() - 950.0).abs() < f64::EPSILON);
    harness.advance(Duration::from_secs(20));
    harness.settle();
    let told = harness.node(Role::Slider, "Water").value.clone();
    assert_eq!(told.as_deref(), Some("950 ml"));
}

#[test]
fn a_platform_is_connected_in_two_steps() {
    let step = Signal::new(PickerStep::Picking);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let told = asked.clone();
    let platforms = ["Mail", "Chat"].map(|name| Platform::new(name, Color::BLACK));
    let picker = PlatformPicker::new(platforms, step.clone(), move |index| {
        told.borrow_mut().push(index);
    });
    let mut harness = Harness::new(Theme::light(), picker);
    harness.click(Role::Button, "Mail");
    harness.click(Role::Button, "Back");
    harness.click(Role::Button, "Chat");
    harness.click(Role::Button, "Continue with Chat");
    assert_eq!(*asked.borrow(), [1]);
    assert_eq!(step.get_untracked(), PickerStep::Connecting(1));
    assert!(harness.find(Role::Button, "Continue with Chat").is_none());
}

#[test]
fn no_platform_can_be_added_past_the_limit() {
    let step = Signal::new(PickerStep::Picking);
    let platform = Platform::new("Mail", Color::BLACK).connected(2);
    let picker = PlatformPicker::new([platform], step.clone(), |_| {}).limit(2);
    let mut harness = Harness::new(Theme::light(), picker);
    harness.click(Role::Button, "Mail, 2 accounts");
    assert_eq!(step.get_untracked(), PickerStep::Picking);
}

#[test]
fn pages_open_and_escape_goes_back() {
    let sound = Signal::new(false);
    let look = Signal::new("Light".to_owned());
    let choices = ["Light", "Dark"].map(|name| StackRow::picks(name, look.clone()));
    let pages = [
        StackPage::new(
            "first",
            "Settings",
            [StackSection::new([
                StackRow::opens("Appearance", "look"),
                StackRow::switch("Sounds", sound.clone()),
            ])],
        ),
        StackPage::new("look", "Theme", [StackSection::new(choices)]),
    ];
    let mut harness = Harness::new(Theme::light(), StackPanel::new(pages));
    harness.click(Role::Switch, "Sounds");
    assert!(sound.get_untracked());
    harness.click(Role::Button, "Appearance");
    harness.advance(Duration::from_millis(400));
    assert!(harness.find(Role::Button, "Appearance").is_none());
    harness.click(Role::Radio, "Dark");
    assert_eq!(look.get_untracked(), "Dark");
    harness.key(Code::Escape);
    harness.advance(Duration::from_millis(400));
    assert!(harness.find(Role::Button, "Appearance").is_some());
    assert!(harness.find(Role::Button, "Back to Settings").is_none());
}
