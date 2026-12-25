//! Path data and the drawings made of it.

use crate::{
    rendering::{capture, renderer},
    support::Harness,
};
use incular::{
    prelude::*,
    rendering::{FillRule, TileMode},
};
use incular_registry_components::ui::{
    path_data::path,
    theme::Theme,
    vector::{
        Clip, Fill, Ink, Layer, Line, LineCap, LineJoin, Linear, Mask, Part, Radial, Tint, Vector,
        vector,
    },
};

/// Left, top, right and bottom of the outline.
fn edges(data: &str) -> [f32; 4] {
    let bounds = path(data).tight_bounds().expect("the path has an outline");
    [
        bounds.origin.x,
        bounds.origin.y,
        bounds.origin.x + bounds.size.width,
        bounds.origin.y + bounds.size.height,
    ]
}

fn assert_edges(data: &str, expected: [f32; 4]) {
    let edges = edges(data);
    let close = edges
        .iter()
        .zip(expected)
        .all(|(edge, expected)| (edge - expected).abs() < 0.01);
    assert!(close, "{data}: {edges:?} is not {expected:?}");
}

#[test]
fn every_command_draws_absolutely_and_relatively() {
    for (data, expected) in [
        ("M1 2L5 9", [1.0, 2.0, 5.0, 9.0]),
        ("m1 2l4 7", [1.0, 2.0, 5.0, 9.0]),
        ("M1 2H5V9H1z", [1.0, 2.0, 5.0, 9.0]),
        ("M1 2h4v7h-4z", [1.0, 2.0, 5.0, 9.0]),
        ("M0 0C0 4 8 4 8 0", [0.0, 0.0, 8.0, 3.0]),
        ("M1 1c0 4 8 4 8 0", [1.0, 1.0, 9.0, 4.0]),
        ("M0 0Q4 8 8 0", [0.0, 0.0, 8.0, 4.0]),
        ("M1 1q4 8 8 0", [1.0, 1.0, 9.0, 5.0]),
        ("M0 5A5 5 0 0 1 10 5", [0.0, 0.0, 10.0, 5.0]),
        ("M0 5a5 5 0 0 0 10 0", [0.0, 5.0, 10.0, 10.0]),
        // Smooth curves mirror the last control point, and only of a curve
        // of their kind.
        ("M0 0C0 4 8 4 8 0S16-4 16 0", [0.0, -3.0, 16.0, 3.0]),
        ("M0 0c0 4 8 4 8 0s8-4 8 0", [0.0, -3.0, 16.0, 3.0]),
        ("M0 0Q4 8 8 0T16 0", [0.0, -4.0, 16.0, 4.0]),
        ("M0 0q4 8 8 0t8 0", [0.0, -4.0, 16.0, 4.0]),
        ("M0 0H8T16 0", [0.0, 0.0, 16.0, 0.0]),
        ("M0 0Q4 8 8 0S16 0 16 0", [0.0, 0.0, 16.0, 4.0]),
    ] {
        assert_edges(data, expected);
    }
}

#[test]
fn numbers_need_nothing_between_them() {
    assert_edges("M.5.5-1-1", [-1.0, -1.0, 0.5, 0.5]);
    assert_edges(" M 1e1 , +2 \n 1.5E+1,20e-1 ", [10.0, 2.0, 15.0, 2.0]);
    // The flags of an arc are one digit each.
    assert_edges("M0 5a5 5 0 0110 0", [0.0, 0.0, 10.0, 5.0]);
}

#[test]
fn commands_repeat_and_moves_go_on_as_lines() {
    assert_edges("M0 0 4 0 4 6", [0.0, 0.0, 4.0, 6.0]);
    assert_edges("m1 1 4 0 0 6", [1.0, 1.0, 5.0, 7.0]);
    assert_edges("M0 0l1 1 1 1 1 1", [0.0, 0.0, 3.0, 3.0]);
}

#[test]
fn what_follows_a_closed_outline_begins_where_it_did() {
    let shape = path("M2 2h4v4h-4zl-2 0v-2z");
    assert!(shape.contains(Offset::new(4.0, 4.0), FillRule::NonZero));
    assert!(shape.contains(Offset::new(0.5, 1.0), FillRule::NonZero));
    assert_edges("M2 2h4v4zm-1-1h1", [1.0, 1.0, 6.0, 6.0]);
}

#[test]
fn a_mistake_ends_the_shape() {
    for data in [
        "M0 0L4 4x9 9",
        "M0 0L4 4L9",
        "M0 0L4 4 9 -",
        "M0 0L4 4 é",
        "M0 0L4 4A1 1 0 2 0 9 9",
    ] {
        assert_edges(data, [0.0, 0.0, 4.0, 4.0]);
    }
    for data in ["", "L4 4", "4 4", "M", "z"] {
        assert!(path(data).tight_bounds().is_none(), "{data}");
    }
}

const GRID: f32 = 8.0;
const ALL: &str = "M0 0h8v8h-8z";
const RED: Tint = Tint::Color(0xFF_00_00_FF);
const BLUE: Tint = Tint::Color(0x00_00_FF_FF);

/// The colours at these points of the 8 by 8 grid of `parts`, over white,
/// where the current colour is green.
fn colors<const PARTS: usize, const COUNT: usize>(
    parts: [Part; PARTS],
    points: [(u32, u32); COUNT],
) -> [[u8; 3]; COUNT] {
    // Ten pixels to a unit.
    let content = Container::new().color(Color::WHITE).child(vector(
        Vector::new(GRID, GRID, Box::leak(Box::new(parts))),
        80.0,
        Color::rgba(0, 255, 0, 255),
    ));
    let mut app = Harness::sized(Theme::light(), [80, 80], content);
    let image = capture(&mut app, &mut renderer(), 1.0);
    points.map(|(x, y)| {
        let at = usize::try_from((y * image.width() + x) * 4).expect("a small image");
        let pixel = &image.pixels()[at..at + 3];
        [pixel[0], pixel[1], pixel[2]]
    })
}

const IS_WHITE: [u8; 3] = [255, 255, 255];
const IS_RED: [u8; 3] = [255, 0, 0];
const IS_GREEN: [u8; 3] = [0, 255, 0];

fn assert_close(color: [u8; 3], expected: [u8; 3]) {
    let close = color
        .iter()
        .zip(expected)
        .all(|(color, expected)| color.abs_diff(expected) <= 4);
    assert!(close, "{color:?} is not {expected:?}");
}

#[test]
fn shapes_have_their_color_or_the_one_given() {
    let [current, tinted, faint, outside] = colors(
        [
            Part::Fill(Fill::new("M0 0h2v8h-2z")),
            Part::Fill(Fill::new("M2 0h2v8h-2z").tint(RED)),
            Part::Fill(Fill::new("M4 0h2v8h-2z").tint(Tint::Current(0.5))),
        ],
        [(10, 40), (30, 40), (50, 40), (70, 40)],
    );
    assert_eq!([current, tinted, outside], [IS_GREEN, IS_RED, IS_WHITE]);
    assert_close(faint, [128, 255, 128]);
}

#[test]
fn holes_follow_the_rule_of_the_shape() {
    const RINGS: &str = "M0 0h8v8h-8zM2 2h4v4h-4z";
    let center = [(40, 40)];
    assert_eq!(colors([Part::Fill(Fill::new(RINGS))], center), [IS_GREEN]);
    assert_eq!(
        colors([Part::Fill(Fill::new(RINGS).even_odd())], center),
        [IS_WHITE]
    );
}

#[test]
fn lines_end_and_turn_as_they_say() {
    const CORNER: &str = "M2 6v-4h4";
    // Beyond the end of a line, and beyond the corner of another.
    let points = [(16, 20), (11, 11)];
    let end = "M2 2h4";
    assert_eq!(
        colors([Part::Line(Line::new(end, 2.0))], points)[0],
        IS_WHITE
    );
    for cap in [LineCap::Round, LineCap::Square] {
        assert_eq!(
            colors([Part::Line(Line::new(end, 2.0).cap(cap))], points)[0],
            IS_GREEN
        );
    }
    let [_, miter] = colors([Part::Line(Line::new(CORNER, 2.0))], points);
    assert_eq!(miter, IS_GREEN);
    let [_, limited] = colors([Part::Line(Line::new(CORNER, 2.0).miter(1.0))], points);
    assert_eq!(limited, IS_WHITE);
    let [_, round] = colors([Part::Line(Line::new(CORNER, 2.0).round())], points);
    assert_eq!(round, IS_WHITE);
    let [_, bevel] = colors(
        [Part::Line(Line::new(CORNER, 2.0).join(LineJoin::Bevel))],
        points,
    );
    assert_eq!(bevel, IS_WHITE);
}

#[test]
fn gradients_go_from_color_to_color() {
    const STOPS: &[(f32, Tint)] = &[(0.0, RED), (1.0, BLUE)];
    let [start, end] = colors(
        [Part::Fill(Fill::new(ALL).ink(Ink::Linear(Linear {
            from: (2.0, 0.0),
            to: (6.0, 0.0),
            stops: STOPS,
            spread: TileMode::Clamp,
        })))],
        [(5, 40), (75, 40)],
    );
    assert_close(start, IS_RED);
    assert_close(end, [0, 0, 255]);
    let [center, edge] = colors(
        [Part::Fill(Fill::new(ALL).ink(Ink::Radial(Radial {
            center: (4.0, 4.0),
            radius: 3.0,
            focus: None,
            stops: STOPS,
            spread: TileMode::Clamp,
        })))],
        [(40, 40), (5, 40)],
    );
    assert!(center[0] > 240 && center[2] < 15, "{center:?}");
    assert_close(edge, [0, 0, 255]);
}

#[test]
fn a_layer_is_faded_moved_and_cut_as_one() {
    const TOP: Clip = Clip {
        path: "M0 0h8v4h-8z",
        even_odd: false,
    };
    const SQUARE: Part = Part::Fill(Fill::new("M0 0h4v8h-4z").tint(RED));
    // The two overlap, but do not add up.
    let [faded] = colors(
        [Part::Layer(Layer::new(&[SQUARE, SQUARE]).opacity(0.5))],
        [(20, 40)],
    );
    assert_close(faded, [255, 128, 128]);
    let points = [(20, 20), (60, 20), (60, 60)];
    // The clip stays where it is.
    assert_eq!(
        colors(
            [Part::Layer(
                Layer::new(&[SQUARE])
                    .transform([1.0, 0.0, 0.0, 1.0, 4.0, 0.0])
                    .clip(TOP)
            )],
            points
        ),
        [IS_WHITE, IS_RED, IS_WHITE]
    );
}

#[test]
fn a_mask_shows_what_is_opaque_or_light_in_it() {
    const RED_ALL: Part = Part::Fill(Fill::new(ALL).tint(RED));
    const MASK: &[Part] = &[
        Part::Fill(Fill::new("M0 0h3v8h-3z").tint(Tint::Color(0xFF_FF_FF_FF))),
        Part::Fill(Fill::new("M3 0h3v8h-3z").tint(Tint::Color(0x00_00_00_FF))),
    ];
    let points = [(15, 40), (45, 40), (75, 40)];
    assert_eq!(
        colors(
            [Part::Layer(Layer::new(&[RED_ALL]).mask(Mask::Opaque(MASK)))],
            points
        ),
        [IS_RED, IS_RED, IS_WHITE]
    );
    let [light, dark, nothing] = colors(
        [Part::Layer(Layer::new(&[RED_ALL]).mask(Mask::Light(MASK)))],
        points,
    );
    assert_close(light, IS_RED);
    assert_eq!([dark, nothing], [IS_WHITE, IS_WHITE]);
}

#[test]
fn a_drawing_keeps_its_shape_and_says_nothing() {
    const WIDE: Vector = Vector::new(48.0, 24.0, &[Part::Fill(Fill::new("M0 0h48v24h-48z"))]);
    let wide = vector(WIDE, 20.0, Color::BLACK);
    let mut app = Harness::sized(
        Theme::light(),
        [100, 40],
        Container::new()
            .color(Color::WHITE)
            .child(Align::new(Alignment::TOP_LEFT, wide)),
    );
    assert_eq!(app.nodes().filter(|node| node.label.is_some()).count(), 0);
    let image = capture(&mut app, &mut renderer(), 1.0);
    let dark = |x: usize, y: usize| image.pixels()[(y * 100 + x) * 4] == 0;
    assert!(dark(38, 18) && !dark(42, 18) && !dark(38, 22));
}
