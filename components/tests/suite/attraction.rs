//! Cloth, rain, things that turn, and what else moves under the hand.

use crate::support::{Harness, center};
use incular::prelude::*;
use incular_registry_components::ui::{
    cult::{
        checkpoint::Checkpoint,
        collab_avatar::CollabAvatar,
        fluted_glass::FlutedGlass,
        hover_video::HoverVideo,
        illustrated_tabs::{IllustratedTab, IllustratedTabs},
        ring_nav::RingNav,
    },
    fancy::gravity::{Body, Gravity},
    kokonutui::{
        curtain::Curtain,
        model_studio::ModelStudio,
        rain_window::RainWindow,
        turned_model::{ModelSpec, TurnedModel, stl},
    },
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

fn show(widget: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), widget)
}

fn cup() -> ModelSpec {
    ModelSpec {
        height: 10.0,
        profile: vec![4.0, 5.0, 4.5],
        ribs: 0,
        rib_depth: 0.0,
        twist: 0.0,
        glaze: Color::rgba(180, 90, 40, 255),
    }
}

/// The corners of the triangles of an STL file, in millimetres.
fn corners(file: &[u8]) -> Vec<[f32; 3]> {
    let (triangles, _) = file[84..].as_chunks::<50>();
    let corners = triangles
        .iter()
        .flat_map(|triangle| triangle[12..48].as_chunks::<4>().0.as_chunks::<3>().0);
    corners
        .map(|corner| corner.map(f32::from_le_bytes))
        .collect()
}

#[test]
fn a_model_becomes_a_file_for_a_printer() {
    let file = stl(&cup());
    let count = u32::from_le_bytes([file[80], file[81], file[82], file[83]]);
    assert!(count > 1000);
    assert_eq!(
        u32::try_from(file.len()).expect("a small file"),
        84 + 50 * count
    );
    let corners = corners(&file);
    let high = corners.iter().map(|corner| corner[2]).fold(0.0, f32::max);
    // Ten centimetres and the round rim.
    assert!((100.0..104.0).contains(&high), "{high}");
    let wide = corners.iter().map(|corner| corner[0]).fold(0.0, f32::max);
    assert!((50.0..52.0).contains(&wide), "{wide}");
}

#[test]
fn every_edge_of_the_file_is_shared_so_that_it_is_solid() {
    let spec = ModelSpec {
        ribs: 9,
        rib_depth: 0.1,
        twist: 0.4,
        ..cup()
    };
    let corners = corners(&stl(&spec));
    let mut edges = std::collections::HashMap::new();
    for triangle in corners.as_chunks::<3>().0 {
        for side in 0..3 {
            let key = |corner: [f32; 3]| corner.map(|at| format!("{:.3}", at + 0.0));
            let ends = [key(triangle[side]), key(triangle[(side + 1) % 3])];
            *edges.entry(ends).or_insert(0) += 1;
        }
    }
    for ([from, to], count) in &edges {
        let back = edges.get(&[to.clone(), from.clone()]);
        assert_eq!(back, Some(count), "{from:?} to {to:?}");
    }
}

#[test]
fn a_model_says_how_tall_it_is() {
    let app = show(TurnedModel::new("A cup", cup()));
    let model = app.node(SemanticRole::Image, "A cup");
    assert_eq!(model.description.as_deref(), Some("10 cm tall"));
}

#[test]
fn a_studio_takes_words_and_makes_a_file() {
    let (asked, made) = (Rc::new(RefCell::new(Vec::new())), Rc::new(Cell::new(0)));
    let (ask, make) = (asked.clone(), made.clone());
    let studio = ModelStudio::new("A cup", Some(cup()), move |words| {
        ask.borrow_mut().push(words);
    })
    .suggestions(["Add ribs"])
    .on_export(move |file| make.set(file.len()));
    let mut app = show(studio);
    app.click(SemanticRole::Button, "Add ribs");
    app.click(SemanticRole::Button, "STL");
    assert_eq!(*asked.borrow(), ["Add ribs"]);
    assert!(made.get() > 84);
}

#[test]
fn a_studio_waits_for_its_model() {
    let asked = Rc::new(Cell::new(0));
    let ask = asked.clone();
    let studio = ModelStudio::new("A cup", None, move |_| ask.set(ask.get() + 1));
    let mut app = show(studio.suggestions(["Add ribs"]));
    app.click(SemanticRole::Button, "Add ribs");
    assert_eq!(asked.get(), 0);
}

#[test]
fn cloth_and_rain_take_the_hand_and_go_on() {
    let cloth = Curtain::new(Text::new("Behind")).wind(2.0);
    let scene = |canvas: &mut Canvas, size: Size| {
        let all = Rect::from_origin_size(Offset::ZERO, size);
        canvas.draw_rect(all, &Paint::new().color(Color::BLACK));
    };
    let rain = RainWindow::new(scene, Text::new("Outside")).rain(1.0);
    for widget in [Widget::from(cloth), rain.into()] {
        let mut app = show(widget);
        app.move_to(Offset::new(200.0, 200.0));
        app.drag(Offset::new(220.0, 200.0), Offset::new(420.0, 320.0));
        for _ in 0..30 {
            app.advance(Duration::from_millis(50));
        }
    }
}

#[test]
fn glass_shows_its_picture_once_to_who_cannot_see_it() {
    let glass = FlutedGlass::new(Center::new(Text::new("Behind"))).ribs(9);
    let app = show(SizedBox::new().width(300.0).height(200.0).child(glass));
    let seen = app
        .nodes()
        .filter(|node| node.label.as_deref() == Some("Behind"));
    assert_eq!(seen.count(), 1);
}

#[test]
fn an_avatar_is_named_after_its_person() {
    let app = show(CollabAvatar::new("Ada Lovelace", Color::BLACK));
    app.node(SemanticRole::Image, "Ada Lovelace");
}

#[test]
fn the_ring_follows_the_arrow_keys() {
    let chosen = Signal::new(0);
    let blank = |_, size| SizedBox::new().width(size).height(size).into();
    let nav = RingNav::new("Pages", chosen.clone())
        .item("One", blank)
        .item("Two", blank);
    let mut app = show(nav);
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    assert_eq!(chosen.get(), 1);
    app.click(SemanticRole::Radio, "One");
    assert_eq!(chosen.get(), 0);
}

#[test]
fn tabs_show_the_picture_of_the_chosen_one() {
    let chosen = Signal::new(0);
    let tab = |name: &'static str| {
        IllustratedTab::new(name, "What it does", move || {
            Text::new(format!("Picture of {name}")).into()
        })
    };
    let tabs = IllustratedTabs::new("Kinds", chosen.clone(), [tab("One"), tab("Two")]);
    let mut app = show(tabs);
    app.click(SemanticRole::Tab, "Two");
    app.settle();
    assert_eq!(chosen.get(), 1);
    assert!(app.dump().contains("Picture of Two"));
    assert!(!app.dump().contains("Picture of One"));
}

#[test]
fn a_video_plays_while_the_pointer_stays() {
    let (playing, stopped) = (Signal::new(false), Rc::new(Cell::new(0)));
    let stop = stopped.clone();
    let video = HoverVideo::new(
        "Hills",
        SizedBox::shrink(),
        SizedBox::shrink(),
        playing.clone(),
    )
    .on_stop(move || stop.set(stop.get() + 1));
    let mut app = show(SizedBox::new().width(200.0).height(120.0).child(video));
    let middle = center(app.node(SemanticRole::Button, "Hills").bounds);
    app.move_to(middle);
    assert!(!playing.get());
    app.advance(Duration::from_millis(400));
    app.settle();
    assert!(playing.get());
    app.move_to(Offset::new(5.0, 5.0));
    assert!(!playing.get());
    assert_eq!(stopped.get(), 1);
}

#[test]
fn a_checkpoint_says_what_it_does() {
    let app = show(Checkpoint::new("Checking", "The packages").lines([true, false]));
    assert!(app.dump().contains("Checking") && app.dump().contains("The packages"));
}

#[test]
fn things_fall_towards_what_attracts_them() {
    let look = Semantics::new(SizedBox::new().width(20.0).height(20.0))
        .role(SemanticRole::Image)
        .label("ball");
    let ball = Body::new(10.0, Offset::new(30.0, 100.0), look);
    let world = Gravity::new(Size::new(400.0, 200.0), [ball])
        .pull(Offset::ZERO)
        .attractor(Offset::new(300.0, 100.0), 4000.0);
    let mut app = show(world);
    // It swings to and fro at first.
    for _ in 0..400 {
        app.advance(Duration::from_millis(16));
    }
    // The world is in the middle of the window.
    let left = (640.0 - 400.0) / 2.0;
    let place = center(app.node(SemanticRole::Image, "ball").bounds).x - left;
    assert!((place - 300.0).abs() < 2.0, "it came to {place}");
}
