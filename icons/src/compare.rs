//! Whether a drawing looks like the SVG it was made from.

use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::Tree,
};

/// How large icons are drawn to compare them.
const SIDE: u16 = 64;

/// An icon in pixels, on nothing.
#[must_use]
pub fn draw(tree: &Tree) -> Option<Pixmap> {
    let size = tree.size();
    let scale = f32::from(SIDE) / size.width().max(size.height());
    // What is outside an icon is not shown.
    let sides = size.scale_by(scale)?.to_int_size();
    let mut pixels = Pixmap::new(sides.width(), sides.height())?;
    resvg::render(
        tree,
        Transform::from_scale(scale, scale),
        &mut pixels.as_mut(),
    );
    Some(pixels)
}

/// How much of the picture has something on it, from 0 to 1.
#[must_use]
pub fn ink(pixels: &Pixmap) -> f32 {
    mean(pixels.pixels().iter().map(|pixel| pixel.alpha()))
}

/// How different two pictures are, from 0 to 1.
#[must_use]
pub fn difference(one: &Pixmap, other: &Pixmap) -> f32 {
    mean(
        one.data()
            .iter()
            .zip(other.data())
            .map(|(one, other)| one.abs_diff(*other)),
    )
}

fn mean(values: impl Iterator<Item = u8>) -> f32 {
    let (sum, count) = values.fold((0.0, 0.0), |(sum, count), value| {
        (sum + f64::from(value), count + 1.0)
    });
    #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
    let mean = (sum / f64::max(count, 1.0) / 255.0) as f32;
    mean
}
