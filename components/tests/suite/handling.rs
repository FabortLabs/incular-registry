//! What a hand can do to any component, done to every example.

use crate::{rendering::examples, support::Harness};
use incular::prelude::*;
use incular_registry_components::{previews::Example, ui::theme::Theme};
use std::time::Duration;

const WINDOW: [u16; 2] = [960, 640];

fn shown(example: &Example) -> Harness {
    let content = Center::new((example.build)());
    Harness::sized(Theme::light(), WINDOW, content)
}

/// Points at places all over the window, drags across it, turns the wheel and
/// types.
fn handle(app: &mut Harness) {
    let [width, height] = WINDOW.map(f32::from);
    let at = |x: u8, y: u8| Offset::new(width * f32::from(x) / 12.0, height * f32::from(y) / 12.0);
    for place in 1..12 {
        app.move_to(at(place, place));
        app.move_to(at(place, 6));
    }
    app.drag(at(6, 6), at(8, 5));
    app.wheel(at(6, 6), 120.0);
    for code in [
        Code::Tab,
        Code::Enter,
        Code::ArrowDown,
        Code::ArrowRight,
        Code::Escape,
    ] {
        app.key(code);
    }
    app.advance(Duration::from_secs(1));
    app.move_to(at(0, 0));
    app.advance(Duration::from_secs(5));
}

#[test]
fn every_example_can_be_handled() {
    for (name, example) in examples() {
        eprintln!("{name}");
        handle(&mut shown(example));
    }
}

#[test]
fn every_example_can_be_handled_with_reduced_motion() {
    for (name, example) in examples() {
        eprintln!("{name}");
        let mut app = shown(example);
        app.reduce_motion();
        handle(&mut app);
    }
}
