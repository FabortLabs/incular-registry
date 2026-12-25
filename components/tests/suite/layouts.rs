//! The behaviour of the UI Layouts and Fluid Functionalism components.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    fluid::{
        carousel_dots::CarouselDots,
        confirmation::{Confirmation, Verdict},
        thinking_indicator::ThinkingIndicator,
        toolbar::{Tool, Toolbar},
    },
    theme::Theme,
    uilayouts::{
        genie::Genie,
        image_reveal::{ImageReveal, RevealRow},
        image_tabs::{ImageTab, ImageTabs},
        link_card::LinkCard,
        masked_picture::{MaskedPicture, PictureShape},
        photo_card::PhotoCard,
        product_card::ProductCard,
        progressive_carousel::{ProgressiveCarousel, ProgressiveSlide},
        special_offer::SpecialOffer,
        thumbnail_carousel::{Shot, ThumbnailCarousel},
    },
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 560],
        SizedBox::new()
            .width(440.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn picture() -> Widget {
    Container::new().color(Color::BLACK).into()
}

/// A count, and what adds one to it.
fn counter() -> (Rc<Cell<u32>>, impl Fn() + Clone) {
    let times = Rc::new(Cell::new(0));
    let more = times.clone();
    (times, move || more.set(more.get() + 1))
}

#[test]
fn a_window_goes_into_the_dock_and_comes_back() {
    let open = Signal::new(true);
    let window = Text::new("Notes");
    let mut app = show(Genie::new(window, Size::new(300.0, 200.0), open.clone()));
    assert!(app.find(Role::Text, "Notes").is_some());
    open.set(false);
    app.settle();
    app.settle();
    assert!(app.find(Role::Text, "Notes").is_none());
    open.set(true);
    app.settle();
    app.settle();
    assert!(app.find(Role::Text, "Notes").is_some());
}

#[test]
fn a_row_with_a_picture_is_pressed_through_the_picture() {
    let pressed = Rc::new(Cell::new(None));
    let to = pressed.clone();
    let rows = ["One", "Two"].map(|title| RevealRow::new(title, "Note", picture()));
    let mut app = show(ImageReveal::new(rows, move |row| to.set(Some(row))));
    let two = center(app.node(Role::Button, "Two").bounds);
    app.hover_at(two);
    app.settle();
    app.click_at(two);
    assert_eq!(pressed.get(), Some(1));
}

#[test]
fn one_answer_is_open_at_a_time() {
    let selected = Signal::new(0);
    let tab = |title: &str, text: &str| ImageTab::new(title, text, picture());
    let tabs = [tab("Where?", "Here."), tab("When?", "Now.")];
    let mut app = show(ImageTabs::new(selected.clone(), tabs));
    assert!(app.find(Role::Text, "Here.").is_some());
    app.click(Role::Button, "When?");
    app.settle();
    assert_eq!(selected.get(), 1);
    assert!(app.find(Role::Text, "Here.").is_none());
    assert!(app.find(Role::Text, "Now.").is_some());
}

#[test]
fn cards_are_pressed() {
    let (links, more) = counter();
    let card = LinkCard::new("Title", "Text", "Go", picture(), more);
    let mut app = show(card);
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(links.get(), 1);

    let (visits, more) = counter();
    let mut app = show(PhotoCard::new("Lighthouse", "Visit", picture(), more));
    app.click(Role::Button, "Visit Lighthouse");
    assert_eq!(visits.get(), 1);
}

#[test]
fn the_text_over_a_photo_is_always_read_out() {
    let card = PhotoCard::new("Ines", "Meet", picture(), || {}).about("A keeper", Color::BLACK);
    assert!(show(card).find(Role::Text, "A keeper").is_some());
}

#[test]
fn a_product_is_kept_and_bought() {
    let kept = Signal::new(false);
    let (bought, more) = counter();
    let card = ProductCard::new("Lamp", "€48", "Brass", picture(), kept.clone(), more);
    let mut app = show(card);
    app.click(Role::Button, "Keep Lamp");
    assert!(kept.get());
    app.click(Role::Button, "Add to cart");
    assert_eq!(bought.get(), 1);
}

fn places(current: &Signal<usize>) -> ProgressiveCarousel {
    let slides = ["Harbour", "Forest"].map(|title| ProgressiveSlide::new(title, picture()));
    ProgressiveCarousel::new("Places", current.clone(), slides).each(Duration::from_secs(2))
}

#[test]
fn slides_go_on_by_themselves_unless_pointed_at() {
    let current = Signal::new(0);
    let mut app = show(places(&current));
    for _ in 0..3 {
        app.settle();
    }
    assert_eq!(current.get(), 1);
    app.click(Role::Button, "Harbour");
    for _ in 0..5 {
        app.settle();
    }
    assert_eq!(current.get(), 0, "it waits under the pointer");
}

#[test]
fn slides_stay_for_people_who_want_less_motion() {
    let current = Signal::new(0);
    let mut app = show(places(&current));
    app.reduce_motion();
    for _ in 0..5 {
        app.settle();
    }
    assert_eq!(current.get(), 0);
}

#[test]
fn an_offer_ends() {
    let offer = |left| {
        SpecialOffer::new("Lamps", "Now", left)
            .code("WARM")
            .over("Too late")
    };
    let app = show(offer(Duration::from_secs(90)));
    assert!(app.find(Role::Button, "Copy WARM").is_some());
    let app = show(offer(Duration::ZERO));
    assert!(app.find(Role::Text, "Too late").is_some());
    assert!(app.find(Role::Button, "Copy WARM").is_none());
}

#[test]
fn a_small_picture_shows_the_large_one() {
    let current = Signal::new(0);
    let shots = ["Front", "Garden"].map(|label| Shot::new(label, picture()));
    let mut app = show(ThumbnailCarousel::new("House", current.clone(), shots));
    app.click(Role::Button, "Show Garden");
    app.settle();
    assert_eq!(current.get(), 1);
    assert!(app.find(Role::Image, "Garden").is_some());
}

#[test]
fn a_masked_picture_has_a_name_and_a_size() {
    let shape = PictureShape::Ticket;
    let picture = MaskedPicture::new("A sunset", picture(), shape).size(Size::new(90.0, 60.0));
    let app = show(picture);
    assert_eq!(
        app.node(Role::Image, "A sunset").bounds.size,
        Size::new(90.0, 60.0)
    );
}

#[test]
fn a_dot_goes_to_its_slide() {
    let current = Signal::new(0);
    let mut app = show(CarouselDots::new(3, current.clone()));
    app.click(Role::Button, "Go to slide 3");
    app.settle();
    assert_eq!(current.get(), 2);
    let wide = |label: &str| app.node(Role::Button, label).bounds.size.width;
    assert!(wide("Go to slide 3") > wide("Go to slide 1"));
}

#[test]
fn an_answer_replaces_the_question_and_moves_nothing() {
    let verdict = Signal::new(Verdict::Asked);
    let answer = Rc::new(Cell::new(None));
    let to = answer.clone();
    let ask = Confirmation::new("Send?", verdict.clone()).on_answer(move |yes| to.set(Some(yes)));
    let mut app = show(ask);
    let high = |app: &Harness| app.node(Role::GenericContainer, "Send?").bounds.size.height;
    let before = high(&app);
    app.click(Role::Button, "Deny");
    assert_eq!(
        (verdict.get(), answer.get()),
        (Verdict::Denied, Some(false))
    );
    assert!(app.find(Role::Text, "Denied").is_some());
    assert!(app.find(Role::Button, "Approve").is_none());
    assert!((high(&app) - before).abs() < 0.1);
}

#[test]
fn thinking_is_said_once() {
    let mut app = show(ThinkingIndicator::new(["Thinking", "Planning"]));
    app.advance(Duration::from_secs(5));
    assert!(app.find(Role::Status, "Thinking").is_some());
}

#[test]
fn a_toolbar_has_one_tab_stop() {
    let bold = Signal::new(false);
    let (links, more) = counter();
    let draw = |_| SizedBox::new().width(16.0).into();
    let tools = [
        Tool::switch("Bold", draw, bold.clone()),
        Tool::new("Undo", draw, || {}).enabled(false),
        Tool::new("Link", draw, more).apart(),
    ];
    let mut app = show(Toolbar::new("Text", tools));
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert!(bold.get());
    app.key(Code::ArrowRight);
    app.key(Code::Enter);
    assert_eq!(links.get(), 1, "the arrow passes what is not enabled");
    app.key(Code::ArrowRight);
    app.key(Code::Enter);
    assert!(!bold.get(), "it goes round");
}
