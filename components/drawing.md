# Drawing

Painting on a canvas, repainted only when the value it shows changes.

```sh
cargo incular add drawing
```

- Works with incular 0.1.6

## ui/drawing.rs

```rust
//! Painting on a canvas, repainted only when the value it shows changes.

use incular::{prelude::*, widgets::ExcludeSemantics};

/// Paints a `T` on a canvas of a size.
type Draw<T> = fn(&T, &mut Canvas, Size);

struct Drawing<T> {
    value: T,
    draw: Draw<T>,
}

impl<T: PartialEq> CustomPainter for Drawing<T> {
    fn paint(&self, size: Size) -> DisplayList {
        let mut canvas = Canvas::default();
        (self.draw)(&self.value, &mut canvas, size);
        canvas.finish()
    }

    fn should_repaint(&self, old: &Self) -> bool {
        self.value != old.value
    }

    fn hit_test(&self, _: Offset) -> Option<bool> {
        Some(false)
    }
}

/// A drawing of a fixed size. Say what it shows with `Semantics`: a drawing
/// has none of its own.
#[must_use]
pub fn drawing<T: PartialEq + 'static>(size: Size, value: T, draw: Draw<T>) -> Widget {
    ExcludeSemantics::new(CustomPaint::from_painter(size, Drawing { value, draw })).into()
}

/// A drawing as large as its parent allows, which must be bounded.
#[must_use]
pub fn filling<T: PartialEq + 'static>(value: T, draw: Draw<T>) -> Widget {
    ExcludeSemantics::new(CustomPaint::from_painter_filling(Drawing { value, draw })).into()
}

/// Draws behind `child`.
#[must_use]
pub fn behind<T: PartialEq + 'static>(child: impl Into<Widget>, value: T, draw: Draw<T>) -> Widget {
    CustomPaint::from_painter(Size::ZERO, Drawing { value, draw })
        .child(child)
        .into()
}

/// Draws over `child`.
#[must_use]
pub fn over<T: PartialEq + 'static>(child: impl Into<Widget>, value: T, draw: Draw<T>) -> Widget {
    CustomPaint::new(Size::ZERO, DisplayList::default())
        .foreground_painter(Drawing { value, draw })
        .child(child)
        .into()
}

/// The box from the top left corner to `size`, less `inset` on every side.
#[must_use]
pub fn bounds(size: Size, inset: f32) -> Rect {
    Rect::from_origin_size(
        Offset::new(inset, inset),
        Size::new(
            2.0f32.mul_add(-inset, size.width).max(0.0),
            2.0f32.mul_add(-inset, size.height).max(0.0),
        ),
    )
}

/// The middles of the pieces of `length` that are `gap` long.
pub fn middles(length: f32, gap: f32) -> impl Iterator<Item = f32> {
    let middles = (0_u16..=u16::MAX).map(move |at| (f32::from(at) + 0.5) * gap);
    middles.take_while(move |at| *at < length)
}

/// The box around a circle.
#[must_use]
pub fn square(center: Offset, radius: f32) -> Rect {
    Rect::from_origin_size(
        Offset::new(center.x - radius, center.y - radius),
        Size::new(radius * 2.0, radius * 2.0),
    )
}

#[must_use]
pub fn center(size: Size) -> Offset {
    Offset::new(size.width / 2.0, size.height / 2.0)
}

/// `color` at `opacity`, from 0 to 1.
#[must_use]
pub fn fade(color: Color, opacity: f32) -> Color {
    Color::rgba(color.red, color.green, color.blue, 0).lerp_unclamped(
        Color::rgba(color.red, color.green, color.blue, color.alpha),
        opacity.clamp(0.0, 1.0),
    )
}

/// A round-ended stroke.
#[must_use]
pub fn stroke(color: Color, width: f32) -> Paint {
    Paint::new().color(color).stroke().stroke_settings(Stroke {
        width,
        cap: LineCap::Round,
        join: LineJoin::Round,
        ..Stroke::default()
    })
}

/// Cuts a line through `points` into dashes `on` long and `off` apart, each
/// from where to where. Give round-ended strokes some more space.
#[must_use]
pub fn dashes(points: &[Offset], on: f32, off: f32) -> Vec<[Offset; 2]> {
    let mut dashes = Vec::new();
    let round = on + off;
    // How much of the current dash and the space after it is behind.
    let mut done = 0.0_f32;
    for pair in points.windows(2) {
        let [from, to] = pair else { continue };
        let length = (to.x - from.x).hypot(to.y - from.y);
        if length <= 0.0 || round <= 0.0 {
            continue;
        }
        let at = |distance: f32| from.lerp(to, distance / length);
        let starts = (0_u16..).map(|dash| f32::from(dash).mul_add(round, -done));
        let mut latest = -done;
        for start in starts.take_while(|start| *start < length) {
            let (first, last) = (start.max(0.0), (start + on).min(length));
            if last > first {
                dashes.push([at(first), at(last)]);
            }
            latest = start;
        }
        done = length - latest;
    }
    dashes
}

/// Black or white, whichever stands out more on `color`.
#[must_use]
pub fn readable(color: Color) -> Color {
    let linear = |channel: u8| (f32::from(channel) / 255.0).powf(2.2);
    let light = linear(color.blue).mul_add(
        0.072,
        linear(color.red).mul_add(0.213, linear(color.green) * 0.715),
    );
    if light > 0.18 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

/// A number from 0 to 1 that looks random but is always the same for `seed`.
#[must_use]
pub fn scatter(seed: u16) -> f32 {
    ((f32::from(seed) + 1.0) * 12.989_8)
        .sin()
        .mul_add(43_758.547, 0.0)
        .rem_euclid(1.0)
}
```
