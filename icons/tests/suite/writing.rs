//! Numbers, paths and poses.

use incular_registry_icons::{
    number::Precision,
    path,
    svg::{self, Pose, is_animated, posed},
};
use resvg::tiny_skia::PathBuilder;

#[test]
fn numbers_are_as_fine_as_the_drawing_needs() {
    for (side, expected) in [
        (1.0, "1.2346"),
        (24.0, "1.235"),
        (512.0, "1.23"),
        (1024.0, "1.2"),
        (10_000.0, "1"),
    ] {
        assert_eq!(Precision::of(side, 1.0).write(1.234_567), expected);
        assert_eq!(Precision::of(1.0, side).write(1.234_567), expected);
    }
}

#[test]
fn numbers_have_no_needless_zeros() {
    let precision = Precision::of(24.0, 24.0);
    for (number, expected) in [
        (0.0, "0"),
        (-0.0001, "0"),
        (0.5, ".5"),
        (-0.25, "-.25"),
        (10.0, "10"),
        (100.1, "100.1"),
        (-3.0, "-3"),
    ] {
        assert_eq!(precision.write(number), expected);
    }
}

#[test]
fn paths_are_relative_and_short() {
    let mut builder = PathBuilder::new();
    builder.move_to(1.0, 2.0);
    builder.line_to(4.0, 2.0);
    builder.line_to(4.0, 6.5);
    builder.line_to(4.5, 7.0);
    builder.line_to(4.0, 6.5);
    builder.close();
    builder.move_to(0.5, 0.5);
    builder.quad_to(1.0, 0.0, 1.5, 0.5);
    builder.cubic_to(2.0, 1.0, 1.0, 2.0, 0.5, 0.5);
    let shape = builder.finish().expect("a path");
    assert_eq!(
        path::write(&shape, Precision::of(24.0, 24.0)),
        "m1 2h3v4.5l.5.5-.5-.5zm-.5-1.5q.5-.5 1 0c.5.5-.5 1.5-1 0"
    );
}

#[test]
fn rounding_does_not_add_up() {
    let mut builder = PathBuilder::new();
    builder.move_to(0.0, 0.0);
    for step in 1..=30_u8 {
        builder.line_to(f32::from(step) * 0.3, f32::from(step) * 0.7);
    }
    let shape = builder.finish().expect("a path");
    // Whole numbers.
    let text = path::write(&shape, Precision::of(10_000.0, 1.0));
    let document = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 9 21\"><path \
         stroke=\"red\" d=\"{text}\"/></svg>"
    );
    let shape = svg::read(&document).expect("an SVG");
    let end = shape.root().bounding_box().expect("a line");
    assert_eq!([end.right(), end.bottom()], [9.0, 21.0], "{text}");
}

#[test]
fn a_pose_is_the_animation_at_one_moment() {
    let pose = |body: &str, pose| {
        assert!(is_animated(body));
        let document = format!("<svg xmlns=\"http://www.w3.org/2000/svg\">{body}</svg>");
        posed(&document, pose).expect("XML")
    };
    let grows =
        "<path r=\"1\"><animate attributeName=\"r\" values=\"1;5\" fill=\"freeze\"/></path>";
    assert!(pose(grows, Pose::Start).contains("r=\"1\""));
    assert!(pose(grows, Pose::Middle).contains("r=\"3\""));
    assert!(pose(grows, Pose::End).contains("r=\"5\""));
    // What repeats goes back, unless it was hidden until then.
    let blinks = "<path opacity=\"0\"><animate attributeName=\"opacity\" values=\"0;1;0\" \
                  repeatCount=\"indefinite\"/></path>";
    assert!(pose(blinks, Pose::End).contains("opacity=\"1\""));
    let spins = "<g><animateTransform type=\"rotate\" values=\"0 12 12;360 12 12\" \
                 repeatCount=\"indefinite\"/></g>";
    assert!(!pose(spins, Pose::End).contains("transform"));
    assert!(pose(spins, Pose::Middle).contains("transform=\"rotate(180 12 12)\""));
    assert!(!pose(spins, Pose::End).contains("animate"));
}

#[test]
fn a_pose_keeps_the_rest_of_the_document() {
    let document = "<svg xmlns=\"http://www.w3.org/2000/svg\" \
                    xmlns:xlink=\"http://www.w3.org/1999/xlink\"><style>g &gt; .a</style>\
                    <use xlink:href=\"#a\" class=\"a &amp; &quot;b\"/></svg>";
    let still = posed(document, Pose::End).expect("XML");
    assert!(still.contains("g > .a</style>"), "{still}");
    assert!(still.contains("xlink:href=\"#a\""), "{still}");
    assert!(still.contains("a &amp; &quot;b"), "{still}");
}
