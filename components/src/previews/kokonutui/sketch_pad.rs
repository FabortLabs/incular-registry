use crate::ui::kokonutui::{
    sketch::{Link, Shape, ShapeKind, Sketch},
    sketch_pad::SketchPad,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(sign_up()), Signal::new(String::new())),
        |(sketch, said), _| {
            let sent = said.clone();
            let pad = SketchPad::new("Diagram", sketch.clone(), move |sketch: Sketch| {
                sent.set(format!("Sent {} shapes", sketch.shapes.len()));
            })
            .caption(said.get());
            SizedBox::new().width(480.0).child(pad).into()
        },
    )
}

/// A drawing to begin with. Cross things out, or add to it.
fn sign_up() -> Sketch {
    let shape = |id, kind, label: &str, x: f32, y: f32, width: f32, height: f32| Shape {
        id,
        kind,
        frame: Rect::from_origin_size(
            Offset::new(x - width / 2.0, y - height / 2.0),
            Size::new(width, height),
        ),
        label: label.into(),
    };
    let link = |id, from, to| Link { id, from, to };
    Sketch {
        shapes: vec![
            shape(0, ShapeKind::Box, "Sign up", 74.0, 92.0, 104.0, 64.0),
            shape(1, ShapeKind::Diamond, "Paid?", 214.0, 92.0, 104.0, 104.0),
            shape(2, ShapeKind::Circle, "Welcome", 354.0, 92.0, 88.0, 88.0),
            shape(3, ShapeKind::Box, "Remind", 214.0, 236.0, 104.0, 64.0),
        ],
        links: vec![link(4, 0, 1), link(5, 1, 2), link(6, 1, 3)],
        ink: Vec::new(),
    }
}
