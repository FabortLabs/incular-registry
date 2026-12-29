//! Kokonut UI's sketch pad: what strokes are read as, and drawing them.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    kokonutui::{
        sketch::{ShapeKind, Sketch, outline, resample},
        sketch_pad::SketchPad,
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

fn frame(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_origin_size(Offset::new(x, y), Size::new(width, height))
}

/// A shape as an unsteady hand draws it.
fn drawn(kind: ShapeKind, frame: Rect) -> Vec<Offset> {
    let points = resample(&outline(kind, frame), 80);
    let hand = points.into_iter().zip(0_u8..).map(|(at, index)| {
        let turn = f32::from(index) * 0.19;
        Offset::new(turn.sin().mul_add(3.0, at.x), turn.cos().mul_add(3.0, at.y))
    });
    hand.collect()
}

fn line(from: (f32, f32), to: (f32, f32)) -> Vec<Offset> {
    resample(&[Offset::new(from.0, from.1), Offset::new(to.0, to.1)], 40)
}

/// A box, an arrow, and a circle.
fn flow() -> Sketch {
    let mut sketch = Sketch::default();
    sketch.add(&drawn(ShapeKind::Box, frame(20.0, 40.0, 112.0, 64.0)));
    sketch.add(&drawn(ShapeKind::Circle, frame(240.0, 35.0, 80.0, 80.0)));
    sketch.add(&line((136.0, 74.0), (234.0, 76.0)));
    sketch
}

#[test]
fn every_shape_is_recognized() {
    for kind in ShapeKind::ALL {
        let mut sketch = Sketch::default();
        let id = sketch.add(&drawn(kind, frame(20.0, 20.0, 96.0, 90.0)));
        let shape = id.and_then(|id| sketch.shape(id).cloned());
        assert_eq!(shape.map(|shape| shape.kind), Some(kind));
    }
}

#[test]
fn shapes_line_up_and_a_line_between_them_is_an_arrow() {
    let mut sketch = flow();
    let [first, second] = sketch.shapes.as_slice() else {
        panic!("not two shapes: {sketch:?}");
    };
    assert_eq!(center(first.frame).y, center(second.frame).y);
    assert_eq!(sketch.links.len(), 1);
    assert_eq!(sketch.describe(), "The box → the circle");
    // The same arrow again is no other one, and its head is no ink.
    let before = sketch.clone();
    assert_eq!(sketch.add(&line((134.0, 70.0), (236.0, 72.0))), None);
    let tip = sketch.ends(sketch.links[0]).map(|[_, tip]| tip);
    let tip = tip.unwrap_or(Offset::ZERO);
    let head = [
        Offset::new(tip.x - 10.0, tip.y - 8.0),
        tip,
        Offset::new(tip.x - 10.0, tip.y + 8.0),
    ];
    assert_eq!(sketch.add(&head), None);
    assert_eq!(sketch, before);
}

#[test]
fn a_scribble_erases_a_shape_and_its_arrows() {
    let mut sketch = flow();
    let zigzag: Vec<_> = (0_u8..14)
        .map(|turn| {
            let x = if turn % 2 == 0 { 30.0 } else { 122.0 };
            Offset::new(x, f32::from(turn).mul_add(4.0, 46.0))
        })
        .collect();
    assert_eq!(sketch.add(&zigzag), None);
    assert_eq!(sketch.shapes.len(), 1);
    assert!(sketch.links.is_empty() && sketch.ink.is_empty());
    assert_eq!(sketch.describe(), "1 circle");
}

#[test]
fn a_flow_that_comes_back_on_itself_ends() {
    let mut sketch = flow();
    sketch.add(&line((280.0, 118.0), (280.0, 200.0)));
    let (from, to) = (sketch.links[0].to, sketch.links[0].from);
    sketch.links[0].id = 90;
    let back = incular_registry_components::ui::kokonutui::sketch::Link { id: 91, from, to };
    sketch.links.push(back);
    assert_eq!(sketch.describe(), "The box → the circle → the box");
}

#[test]
fn the_pad_takes_a_stroke_names_a_shape_and_goes_back() {
    let sketch = Signal::new(flow());
    let sent = Rc::new(RefCell::new(None));
    let told = sent.clone();
    let pad = SketchPad::new("Diagram", sketch.clone(), move |sketch| {
        told.replace(Some(sketch));
    });
    let mut harness = Harness::new(Theme::light(), pad);
    let corner = harness.node(Role::Image, "Diagram").bounds.origin;
    let at = |x: f32, y: f32| Offset::new(corner.x + x, corner.y + y);
    harness.drag(at(30.0, 220.0), at(200.0, 224.0));
    harness.settle();
    assert_eq!(sketch.get_untracked().ink.len(), 1);
    harness.click(Role::Button, "Undo");
    assert_eq!(sketch.get_untracked(), flow());
    harness.click_at(at(76.0, 72.0));
    harness.settle();
    harness.text("Sign up");
    harness.key(Code::Enter);
    harness.settle();
    assert_eq!(sketch.get_untracked().describe(), "Sign up → the circle");
    harness.click(Role::Button, "Build it");
    assert_eq!(sent.take(), Some(sketch.get_untracked()));
    harness.click(Role::Button, "Clear");
    assert!(sketch.get_untracked().is_empty());
}
