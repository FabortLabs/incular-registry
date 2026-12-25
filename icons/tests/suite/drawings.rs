//! What SVG becomes as a drawing.

use incular_registry_icons::{
    icon::{Cap, Icon, Join, Layer, Paint, Part, Spread, Tint},
    import::{ImportError, import},
    svg::Frame,
};

const FRAME: Frame = Frame {
    left: 0.0,
    top: 0.0,
    width: 24.0,
    height: 24.0,
};
const CURRENT: Paint = Paint::Tint(Tint::Current(1.0));

/// The drawing of `body`, which must look like it.
fn drawn(body: &str) -> Icon {
    let imported = import(body, FRAME).expect("a drawing");
    assert!(
        imported.difference < 0.01,
        "{body} differs by {}",
        imported.difference
    );
    imported.icon
}

/// The only part of the drawing of `body`.
fn part(body: &str) -> Part {
    let mut parts = drawn(body).parts;
    assert_eq!(parts.len(), 1, "{parts:?}");
    parts.remove(0)
}

fn layer(body: &str) -> Layer {
    match part(body) {
        Part::Layer(layer) => layer,
        other => panic!("{other:?} is not a layer"),
    }
}

#[test]
fn a_shape_is_filled_with_the_current_color_or_its_own() {
    let Part::Fill(fill) = part("<path fill=\"currentColor\" d=\"M2 2h20v20H2z\"/>") else {
        panic!("not a fill");
    };
    assert_eq!(fill.path, "m2 2h20v20h-20z");
    assert_eq!((fill.even_odd, fill.paint), (false, CURRENT));

    let Part::Fill(fill) = part(
        "<path fill=\"#f08\" fill-opacity=\".5\" fill-rule=\"evenodd\" d=\"M2 2h20v20H2zM8 8h8v8H8z\"/>",
    ) else {
        panic!("not a fill");
    };
    assert!(fill.even_odd);
    assert_eq!(fill.paint, Paint::Tint(Tint::Color(0xFF00_8880)));
}

#[test]
fn a_line_keeps_how_it_ends_and_turns() {
    let Part::Stroke(stroke) = part(
        "<path fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\" d=\"M3 10l9-7 9 7\"/>",
    ) else {
        panic!("not a line");
    };
    assert_eq!(
        (stroke.cap, stroke.join, stroke.paint),
        (Cap::Round, Join::Round, CURRENT)
    );
    assert!((stroke.width - 2.0).abs() < f32::EPSILON);
}

#[test]
fn transforms_are_worked_into_the_numbers() {
    let Part::Stroke(stroke) = part(
        "<g transform=\"translate(2 2) scale(2)\"><path fill=\"none\" stroke=\"currentColor\" \
         d=\"M0 0h10\"/></g>",
    ) else {
        panic!("not a line");
    };
    assert_eq!(stroke.path, "m2 2h20");
    assert!((stroke.width - 2.0).abs() < f32::EPSILON);
}

#[test]
fn the_frame_starts_at_its_corner() {
    let frame = Frame {
        left: -4.0,
        top: 10.0,
        ..FRAME
    };
    let icon = import("<path d=\"M0 14h8v8H0z\"/>", frame)
        .expect("a drawing")
        .icon;
    let [Part::Fill(fill)] = icon.parts.as_slice() else {
        panic!("not one fill");
    };
    assert_eq!(fill.path, "m4 4h8v8h-8z");
}

#[test]
fn gradients_stay_gradients() {
    let gradient = |attributes: &str| {
        format!(
            "<linearGradient id=\"a\" gradientUnits=\"userSpaceOnUse\" x1=\"2\" x2=\"22\" \
             {attributes}><stop stop-color=\"red\"/><stop offset=\"1\" stop-color=\"#00f\"/>\
             </linearGradient><path fill=\"url(#a)\" d=\"M2 2h20v20H2z\"/>"
        )
    };
    let Part::Fill(fill) = part(&gradient("spreadMethod=\"reflect\"")) else {
        panic!("not a fill");
    };
    let Paint::Linear(linear) = fill.paint else {
        panic!("not a linear gradient");
    };
    assert_eq!(linear.spread, Spread::Reflect);
    assert_eq!(
        linear.stops,
        [
            (0.0, Tint::Color(0xFF00_00FF)),
            (1.0, Tint::Color(0x0000_FFFF))
        ]
    );
    let icon = drawn(
        "<radialGradient id=\"a\"><stop stop-color=\"red\"/><stop offset=\"1\" \
         stop-color=\"#00f\"/></radialGradient><path fill=\"url(#a)\" d=\"M2 8h20v8H2z\"/>",
    );
    // An ellipse, which takes a grid of its own.
    let json = serde_json::to_string(&icon).expect("JSON");
    assert!(
        json.contains("radial") && json.contains("transform"),
        "{json}"
    );
}

#[test]
fn clips_masks_and_opacity_are_layers() {
    let faded =
        layer("<g opacity=\".5\"><path d=\"M2 2h12v12H2z\"/><path d=\"M8 8h12v12H8z\"/></g>");
    assert!((faded.opacity - 0.5).abs() < f32::EPSILON);
    assert_eq!(faded.parts.len(), 2);

    let clipped = layer(
        "<clipPath id=\"a\"><path d=\"M4 4h16v16H4z\"/></clipPath><g clip-path=\"url(#a)\">\
         <circle cx=\"12\" cy=\"12\" r=\"10\"/></g>",
    );
    assert_eq!(clipped.clip.expect("a clip").path, "m4 4h16v16h-16z");

    let masked = layer(
        "<mask id=\"a\"><path fill=\"#fff\" d=\"M0 0h24v24H0z\"/><circle cx=\"12\" cy=\"12\" \
         r=\"4\"/></mask><path mask=\"url(#a)\" d=\"M2 2h20v20H2z\"/>",
    );
    assert!(masked.mask.expect("a mask").luminance);
}

#[test]
fn a_pattern_is_its_tiles_up_to_a_limit() {
    let dots = |step: &str| {
        format!(
            "<pattern id=\"a\" width=\"{step}\" height=\"{step}\" patternUnits=\"userSpaceOnUse\">\
             <path d=\"M0 0h.1v.1H0z\"/></pattern><path fill=\"url(#a)\" d=\"M0 0h24v24H0z\"/>"
        )
    };
    assert_eq!(layer(&dots("8")).parts.len(), 9);
    let error = import(&dots(".5"), FRAME).expect_err("too many");
    assert!(matches!(error, ImportError::Unsupported(_)), "{error}");
}

#[test]
fn a_shadow_is_drawn_without_a_filter() {
    let imported = import(
        "<filter id=\"a\"><feGaussianBlur stdDeviation=\"1\"/></filter>\
         <path filter=\"url(#a)\" d=\"M6 6h12v12H6z\"/>",
        FRAME,
    )
    .expect("a drawing");
    assert!(imported.difference < 0.04, "{}", imported.difference);
}

#[test]
fn an_animated_icon_is_drawn_when_it_is_done() {
    let Part::Stroke(stroke) = part(
        "<path fill=\"none\" stroke=\"currentColor\" stroke-dasharray=\"20\" \
         stroke-dashoffset=\"20\" d=\"M2 12h20\"><animate fill=\"freeze\" \
         attributeName=\"stroke-dashoffset\" values=\"20;0\"/></path>",
    ) else {
        panic!("not a line");
    };
    assert!(stroke.path.starts_with("m2 12h"), "{}", stroke.path);
}

#[test]
fn mistakes_are_named() {
    let error = |body: &str| import(body, FRAME).expect_err("no drawing");
    assert!(matches!(error(""), ImportError::Blank));
    assert!(matches!(
        error("<path fill=\"none\" d=\"M0 0h9v9z\"/>"),
        ImportError::Blank
    ));
    assert!(matches!(error("<path"), ImportError::Svg(_)));
    assert!(matches!(error("<animate"), ImportError::Xml(_)));
}

#[test]
fn a_drawing_survives_json_without_what_is_usual() {
    let icon = drawn("<path fill=\"currentColor\" d=\"M2 2h20v20H2z\"/>");
    let json = serde_json::to_string(&icon).expect("JSON");
    assert_eq!(
        json,
        "{\"width\":24.0,\"height\":24.0,\"parts\":[{\"fill\":{\"path\":\"m2 2h20v20h-20z\"}}]}"
    );
    assert_eq!(serde_json::from_str::<Icon>(&json).expect("an icon"), icon);
}
