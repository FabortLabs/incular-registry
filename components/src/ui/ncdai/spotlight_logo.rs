//! A logo as solid blocks, whose edges light up near the pointer and which
//! can be pressed down.

use super::super::{
    drawing::{drawing, fade, stroke},
    motion::glide,
    pointer::following,
    theme::{Theme, mix},
};
use incular::{
    painting::{GradientStops, RadialGradient},
    prelude::*,
};
use std::{rc::Rc, sync::Arc, time::Duration};

/// One block: the corners of its top, clockwise, in the room of the logo.
pub type Block = Vec<Offset>;

/// As wide as its parent, which must bound it.
#[derive(Clone, Debug)]
pub struct SpotlightLogo {
    label: String,
    room: Size,
    blocks: Rc<[Block]>,
    depth: f32,
}

impl SpotlightLogo {
    /// `label` is what the logo is of. `room` holds the `blocks`, which are
    /// given from back to front, and their `depth` below them.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        room: Size,
        depth: f32,
        blocks: impl IntoIterator<Item = Block>,
    ) -> Self {
        Self {
            label: label.into(),
            room,
            blocks: blocks.into_iter().collect(),
            depth,
        }
    }

    fn build(&self, down: &Signal<bool>, wide: f32, theme: &Theme) -> Widget {
        let scale = wide / self.room.width;
        let size = Size::new(wide, self.room.height * scale);
        let (blocks, depth) = (Rc::clone(&self.blocks), self.depth);
        let pressed = if down.get() { 1.0 } else { 0.0 };
        let theme = *theme;
        let logo = following(move |pointer| {
            let blocks = Rc::clone(&blocks);
            glide(
                pressed,
                pressed,
                Duration::from_millis(160),
                move |pressed: f32| {
                    let solid = Solid {
                        blocks: Rc::clone(&blocks),
                        depth,
                        pressed,
                        scale,
                        pointer,
                        colors: [
                            theme.background,
                            mix(theme.background, theme.foreground, 12),
                            mix(theme.background, theme.foreground, 18),
                            theme.foreground,
                        ],
                    };
                    drawing(size, solid, draw)
                },
            )
        });
        let (press, up, cancel) = (down.clone(), down.clone(), down.clone());
        let logo = GestureDetector::new(logo)
            .exclude_from_semantics(true)
            .on_tap_down(move |_| {
                press.set(true);
            })
            .on_tap_up(move |_| {
                up.set(false);
            })
            .on_tap_cancel(move || {
                cancel.set(false);
            });
        Semantics::new(logo)
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .into()
    }
}

#[derive(PartialEq)]
struct Solid {
    blocks: Rc<[Block]>,
    depth: f32,
    /// From 0 to 1.
    pressed: f32,
    scale: f32,
    pointer: Option<Offset>,
    /// The fill, the hatching, the edges and the light.
    colors: [Color; 4],
}

fn draw(solid: &Solid, canvas: &mut Canvas, size: Size) {
    let [fill, hatching, edge, light] = solid.colors;
    let sink = solid.depth * solid.pressed * 0.5;
    let at = |corner: Offset, lower: f32| {
        Offset::new(corner.x * solid.scale, (corner.y + lower) * solid.scale)
    };
    let shape = |corners: &[Offset]| {
        let mut shape = Path::builder();
        shape.add_polygon(corners, true);
        Arc::new(shape.build())
    };
    let mut edges = vec![stroke(edge, 1.0)];
    edges.extend(solid.pointer.map(|pointer| {
        let glow = [fade(light, 0.9), fade(light, 0.0)];
        let reach = size.width * 0.3;
        stroke(light, 1.0).brush(RadialGradient::new(
            pointer,
            reach,
            GradientStops::even(&glow),
        ))
    }));
    for block in solid.blocks.iter() {
        let next = block.iter().cycle().skip(1);
        for (&from, &to) in block.iter().zip(next) {
            // The others look away.
            if to.x >= from.x {
                continue;
            }
            let side = shape(&[
                at(from, sink),
                at(to, sink),
                at(to, solid.depth),
                at(from, solid.depth),
            ]);
            let filled = Paint::new().color(fill);
            canvas.draw_path(Arc::clone(&side), &filled, FillRule::NonZero);
            for edge in &edges {
                canvas.draw_path(Arc::clone(&side), edge, FillRule::NonZero);
            }
        }
        let corners: Vec<_> = block.iter().map(|&corner| at(corner, sink)).collect();
        let top = shape(&corners);
        canvas.draw_path(
            Arc::clone(&top),
            &Paint::new().color(fill),
            FillRule::NonZero,
        );
        canvas.save();
        canvas.clip_path(Arc::clone(&top), true);
        hatch(canvas, size, sink * solid.scale, hatching);
        canvas.restore();
        for edge in &edges {
            canvas.draw_path(Arc::clone(&top), edge, FillRule::NonZero);
        }
    }
}

/// Slanted lines everywhere, `lower` than usual.
fn hatch(canvas: &mut Canvas, size: Size, lower: f32, color: Color) {
    const GAP: f32 = 7.0;
    let paint = stroke(color, 1.0);
    let lines = std::iter::successors(Some(0.0f32), |x| Some(x + GAP));
    for x in lines.take_while(|&x| x < size.width + size.height) {
        canvas.draw_line(
            Offset::new(x, lower),
            Offset::new(x - size.height, size.height + lower),
            &paint,
        );
    }
}

impl From<SpotlightLogo> for Widget {
    fn from(value: SpotlightLogo) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |down, context| {
                let (value, down) = (value.clone(), down.clone());
                let theme = Theme::of(context);
                LayoutBuilder::new(move |_, room| value.build(&down, room.max_width(), &theme))
                    .into()
            },
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
