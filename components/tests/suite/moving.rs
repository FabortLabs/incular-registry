//! What Motion Primitives, Eldora UI and Fancy Components do.

use crate::{
    rendering::{capture, renderer},
    support::{Harness, center},
};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    eldoraui::testimonial_slider::{Testimonial, TestimonialSlider},
    fancy::{
        box_3d::{Box3d, BoxSide},
        box_carousel::BoxCarousel,
        drag_elements::DragElements,
        gravity::{Body, Gravity},
        image_trail::ImageTrail,
        proximity_text::ProximityText,
        scroll_swap::ScrollSwap,
    },
    letters::{letters, places},
    motionprimitives::{
        in_view::InView, infinite_slider::InfiniteSlider, morphing_dialog::MorphingDialog,
        morphing_popover::MorphingPopover, toolbar_dynamic::ToolbarDynamic,
    },
    scroll_area::ScrollArea,
    theme::Theme,
};
use std::time::Duration;

fn shown(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn named(name: &str) -> Widget {
    Semantics::new(SizedBox::new().width(40.0).height(40.0))
        .role(SemanticRole::Image)
        .label(name)
        .container(true)
        .into()
}

fn middle(app: &Harness, role: Role, name: &str) -> Offset {
    center(app.node(role, name).bounds)
}

#[test]
fn letters_are_placed_as_the_text_is() {
    let letters = letters("ill");
    let style = TextStyle::new();
    let places = places(&letters, 20.0, &style);
    assert_eq!(places.len(), 4);
    assert_eq!(places.first(), Some(&0.0));
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn a_search_field_takes_the_place_of_the_buttons() {
    let sought = Signal::new(String::new());
    let search = sought.clone();
    let mut app = shown(ToolbarDynamic::new("Files", [named("Tag")], move |text| {
        search.set(text);
    }));
    app.click(Role::Button, "Search");
    app.settle();
    assert_eq!(app.focused(), Some("Search"));
    assert!(app.find(Role::Image, "Tag").is_none());
    app.text("ab");
    assert_eq!(sought.get_untracked(), "ab");
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::Image, "Tag").is_some());
    assert!(app.find(Role::TextField, "Search").is_none());
    assert_eq!(app.focused(), Some("Search"));
}

#[test]
fn a_card_opens_into_a_dialog_and_closes() {
    let open = Signal::new(false);
    let mut app = shown(MorphingDialog::new(
        "Lamp",
        "Brass",
        open.clone(),
        || SizedBox::expand().into(),
        || named("Details"),
    ));
    assert!(app.find(Role::Image, "Details").is_none());
    app.click(Role::Button, "Lamp");
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Image, "Details").is_some());
    app.click(Role::Button, "Close");
    app.advance(Duration::from_secs(1));
    assert!(!open.get_untracked());
    assert!(app.find(Role::Image, "Details").is_none());
}

#[test]
fn what_is_below_comes_when_it_is_scrolled_to() {
    let far = SizedBox::new().height(1200.0);
    let page = Column::new([
        Widget::from(far),
        InView::new(named("Late")).into(),
        SizedBox::new().height(200.0).into(),
    ])
    .main_axis_size(MainAxisSize::Min);
    let mut app = shown(ScrollArea::new(page));
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Image, "Late").is_none());
    app.wheel(Offset::new(320.0, 240.0), 2000.0);
    app.advance(Duration::from_secs(1));
    app.settle();
    assert!(app.find(Role::Image, "Late").is_some());
}

#[test]
fn a_face_shows_what_it_said() {
    let said = [("One", "Ada"), ("Two", "Bo"), ("Three", "Cy")];
    let said = said.map(|(quote, name)| Testimonial::new(quote, name, "Reader"));
    let mut app = shown(TestimonialSlider::new("Readers", said));
    let quote = |app: &Harness, text: &str| app.find(Role::Text, text).is_some();
    assert!(quote(&app, "“One”"));
    app.click(Role::Button, "Cy");
    app.advance(Duration::from_secs(1));
    assert!(quote(&app, "“Three”"));
    // Not while the pointer is on it.
    app.advance(Duration::from_secs(20));
    assert!(quote(&app, "“Three”"));
    app.move_to(Offset::new(1.0, 1.0));
    app.advance(Duration::from_secs(6));
    app.settle();
    assert!(quote(&app, "“One”"));
}

#[test]
fn a_box_goes_round_both_ways() {
    let sides = ["North", "East", "South"].map(|name| (name.to_owned(), named(name)));
    let mut app = shown(BoxCarousel::new("Winds", Size::new(100.0, 100.0), sides));
    assert!(app.find(Role::Image, "North").is_some());
    app.click(Role::Button, "Previous");
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Image, "South").is_some());
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Next");
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Image, "East").is_some());
}

#[test]
fn things_are_moved_by_hand_and_by_key() {
    let things = [
        ("Pen".to_owned(), Offset::new(20.0, 20.0), named("pen")),
        ("Cup".to_owned(), Offset::new(120.0, 20.0), named("cup")),
    ];
    let mut app = shown(DragElements::new(Size::new(300.0, 200.0), things));
    let start = middle(&app, Role::Group, "Pen");
    app.drag(start, Offset::new(start.x + 60.0, start.y + 50.0));
    let moved = middle(&app, Role::Group, "Pen");
    assert!(moved.x > start.x + 30.0 && moved.y > start.y + 30.0);
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    let pen = middle(&app, Role::Group, "Pen");
    let cup = middle(&app, Role::Group, "Cup");
    let moved = [
        (pen.x - moved.x).abs() > 1.0,
        (cup.x - start.x - 100.0).abs() > 1.0,
    ];
    assert!(moved[0] != moved[1], "one of them moves");
}

#[test]
fn things_fall_and_do_not_lie_in_each_other() {
    let bodies = [("a", 40.0), ("b", 62.0), ("c", 90.0)];
    let bodies = bodies.map(|(name, x)| Body::new(20.0, Offset::new(x, 30.0), named(name)));
    let mut app = shown(Gravity::new(Size::new(130.0, 200.0), bodies));
    let start = middle(&app, Role::Image, "a");
    for _ in 0..300 {
        app.advance(Duration::from_millis(16));
    }
    app.settle();
    let places = ["a", "b", "c"].map(|name| middle(&app, Role::Image, name));
    assert!(
        places[0].y > start.y && places.iter().any(|at| at.y > 315.0),
        "from {start:?} to {places:?}"
    );
    for (one, two) in [(0, 1), (1, 2), (0, 2)] {
        let far = (places[one].x - places[two].x).hypot(places[one].y - places[two].y);
        assert!(far > 38.0, "{one} and {two} are {far} apart");
    }
}

#[test]
fn pictures_follow_the_pointer_and_go() {
    let area = SizedBox::new().width(400.0).height(300.0);
    let picture = Container::new()
        .width(40.0)
        .height(40.0)
        .color(Color::BLACK);
    let mut app = shown(ImageTrail::new(area, [picture]));
    let mut renderer = renderer();
    let mut drawn = |app: &mut Harness| capture(app, &mut renderer, 1.0).pixels().to_vec();
    let before = drawn(&mut app);
    app.move_to(Offset::new(200.0, 200.0));
    app.move_to(Offset::new(320.0, 200.0));
    app.advance(Duration::from_millis(100));
    assert!(drawn(&mut app) != before);
    app.advance(Duration::from_secs(3));
    app.settle();
    assert!(drawn(&mut app) == before);
}

#[test]
fn a_slider_slows_down_under_the_pointer() {
    let slider = InfiniteSlider::new([named("One"), named("Two"), named("Three")]).gap(400.0);
    let mut app = shown(slider.period(Duration::from_secs(20)));
    let passed = |app: &mut Harness| {
        let before = middle(app, Role::Image, "Two").x;
        app.advance(Duration::from_millis(500));
        before - middle(app, Role::Image, "Two").x
    };
    let fast = passed(&mut app);
    let place = middle(&app, Role::Image, "Two");
    app.hover_at(place);
    let slow = passed(&mut app);
    assert!(fast > 5.0, "{fast}");
    assert!(slow > 0.0 && slow < fast * 0.5, "{slow} of {fast}");
}

#[test]
fn escape_turns_a_panel_back_into_its_button() {
    let popover = MorphingPopover::new("Rename", |_, _| named("Panel"));
    let mut app = shown(popover);
    app.click(Role::Button, "Rename");
    app.settle();
    assert!(app.find(Role::Image, "Panel").is_some());
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::Image, "Panel").is_none());
    assert_eq!(app.focused(), Some("Rename"));
}

#[test]
fn a_box_is_turned_with_keys_and_by_dragging() {
    let view = Signal::new(Offset::ZERO);
    let side = || Container::new().color(Color::BLACK).into();
    let sides = [side(), side(), side(), side(), side(), side()];
    let size = Size::new(120.0, 100.0);
    let mut app = shown(Box3d::new("Parcel", size, 80.0, sides, view.clone()));
    let value = |app: &Harness| app.node(Role::Image, "Parcel").value.clone();
    assert_eq!(value(&app).as_deref(), Some("Front"));
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    app.key(Code::ArrowRight);
    app.settle();
    assert_eq!(view.get(), BoxSide::Left.view());
    assert_eq!(value(&app).as_deref(), Some("Left"));
    let from = middle(&app, Role::Image, "Parcel");
    app.drag(from, Offset::new(from.x, from.y + 160.0));
    app.settle();
    assert_eq!(value(&app).as_deref(), Some("Top"));
}

#[test]
fn moving_texts_are_read_once_and_whole() {
    let near = Widget::from(ProximityText::new("Come closer"));
    let rolled = ScrollSwap::new("Roll over", ScrollController::new(), 0.0, 90.0).into();
    let app = shown(Column::new([near, rolled]).main_axis_size(MainAxisSize::Min));
    for text in ["Come closer", "Roll over"] {
        let read = app
            .nodes()
            .filter(|node| node.label.as_deref() == Some(text));
        assert_eq!(read.count(), 1, "{text}");
    }
}
