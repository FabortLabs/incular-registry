# Vector

Drawings as code: icons and logos that stay sharp at any size. `cargo incular add icons/lucide/house` writes them, from any icon library.

```sh
cargo incular add vector
```

- Works with incular 0.1.6
- Also adds: drawing, path_data

## Usage

```rust
use crate::ui::{theme::Theme, vector::{Line, Part, Vector, vector}};
use incular::prelude::*;

/// A house in the app's colour. `cargo incular add icons/lucide/house` writes
/// one like it to `ui/icons/lucide.rs`.
const HOUSE: Vector = Vector::new(
    24.0,
    24.0,
    &[Part::Line(
        Line::new(
            "M9 21v-7h6v7M3 10l9-7 9 7v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
            2.0,
        )
        .round(),
    )],
);

pub fn preview() -> Widget {
    Builder::new(|context| vector(HOUSE, 48.0, Theme::of(context).foreground)).into()
}
```

## Examples

### Sizes

Drawings stay sharp at any size.

```rust
use crate::ui::{theme::Theme, vector::{Line, Part, Vector, vector}};
use incular::prelude::*;

/// A house in the app's colour. `cargo incular add icons/lucide/house` writes
/// one like it to `ui/icons/lucide.rs`.
const HOUSE: Vector = Vector::new(
    24.0,
    24.0,
    &[Part::Line(
        Line::new(
            "M9 21v-7h6v7M3 10l9-7 9 7v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
            2.0,
        )
        .round(),
    )],
);

pub fn sizes() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).foreground;
        Row::new([16.0, 24.0, 48.0, 96.0].map(|size| vector(HOUSE, size, color)))
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
    })
    .into()
}
```

### Colours of its own

The colour you give is only for the parts without one.

```rust
use crate::ui::{
    theme::Theme, vector::{Fill, Ink, Line, Linear, Part, Tint, Vector, vector},
};
use incular::{prelude::*, rendering::TileMode};

/// A drop with colours of its own.
const DROP: Vector = Vector::new(
    24.0,
    24.0,
    &[
        Part::Fill(
            Fill::new("M12 2c4 5 7 8 7 12a7 7 0 0 1-14 0c0-4 3-7 7-12z").ink(Ink::Linear(Linear {
                from: (5.0, 2.0),
                to: (19.0, 21.0),
                stops: &[
                    (0.0, Tint::Color(0x22_D3_EE_FF)),
                    (1.0, Tint::Color(0x25_63_EB_FF)),
                ],
                spread: TileMode::Clamp,
            })),
        ),
        Part::Line(
            Line::new("M8.5 14a3.5 3.5 0 0 0 3.5 3.5", 1.5)
                .round()
                .tint(Tint::Color(0xFF_FF_FF_B3)),
        ),
    ],
);

pub fn colorful() -> Widget {
    Builder::new(|context| vector(DROP, 72.0, Theme::of(context).foreground)).into()
}
```

## ui/vector.rs

```rust
//! Drawings as code: icons and logos that stay sharp at any size. `cargo
//! incular add icons/lucide/house` writes them, from any icon library.

use super::{
    drawing::{drawing, fade},
    path_data::path,
};
use incular::{
    prelude::*,
    rendering::{
        BlendMode, CanvasLayerPaint, ClipCoverage, ColorFilter, FillRule, GradientStop,
        GradientStops, LinearGradient, RadialGradient,
    },
};
use std::sync::Arc;

pub use incular::{
    prelude::{LineCap, LineJoin},
    rendering::TileMode,
};

/// Shows `vector` this many pixels high, and as wide as it is then. Its
/// colour is `color` wherever it has none of its own.
///
/// It says nothing to a screen reader: name the control it is in.
#[must_use]
pub fn vector(vector: Vector, height: f32, color: Color) -> Widget {
    let width = vector.width * height / vector.height.max(f32::MIN_POSITIVE);
    drawing(Size::new(width, height), (vector, color), paint)
}

/// A drawing on a grid of `width` by `height`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vector {
    pub width: f32,
    pub height: f32,
    /// From back to front.
    pub parts: &'static [Part],
}

impl Vector {
    #[must_use]
    pub const fn new(width: f32, height: f32, parts: &'static [Part]) -> Self {
        Self {
            width,
            height,
            parts,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Fill(Fill),
    Line(Line),
    Layer(Layer),
}

/// The inside of a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    /// SVG path data.
    pub path: &'static str,
    /// Whether a hole is where outlines overlap, rather than where they turn
    /// the other way.
    pub even_odd: bool,
    pub ink: Ink,
}

impl Fill {
    #[must_use]
    pub const fn new(path: &'static str) -> Self {
        Self {
            path,
            even_odd: false,
            ink: Ink::Tint(Tint::CURRENT),
        }
    }

    #[must_use]
    pub const fn even_odd(mut self) -> Self {
        self.even_odd = true;
        self
    }

    #[must_use]
    pub const fn tint(mut self, tint: Tint) -> Self {
        self.ink = Ink::Tint(tint);
        self
    }

    #[must_use]
    pub const fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }
}

/// A line along a shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// SVG path data.
    pub path: &'static str,
    pub width: f32,
    pub cap: LineCap,
    pub join: LineJoin,
    /// How many times its width a sharp corner may stick out.
    pub miter: f32,
    pub ink: Ink,
}

impl Line {
    #[must_use]
    pub const fn new(path: &'static str, width: f32) -> Self {
        Self {
            path,
            width,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
            miter: 4.0,
            ink: Ink::Tint(Tint::CURRENT),
        }
    }

    /// Rounds its ends and corners.
    #[must_use]
    pub const fn round(self) -> Self {
        self.cap(LineCap::Round).join(LineJoin::Round)
    }

    #[must_use]
    pub const fn cap(mut self, cap: LineCap) -> Self {
        self.cap = cap;
        self
    }

    #[must_use]
    pub const fn join(mut self, join: LineJoin) -> Self {
        self.join = join;
        self
    }

    #[must_use]
    pub const fn miter(mut self, miter: f32) -> Self {
        self.miter = miter;
        self
    }

    #[must_use]
    pub const fn tint(mut self, tint: Tint) -> Self {
        self.ink = Ink::Tint(tint);
        self
    }

    #[must_use]
    pub const fn ink(mut self, ink: Ink) -> Self {
        self.ink = ink;
        self
    }
}

/// Parts that are drawn as one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub parts: &'static [Part],
    pub opacity: f32,
    /// Moves the parts, but not the clip or the mask: `[a, b, c, d, e, f]` as
    /// in SVG's `matrix()`.
    pub transform: Option<[f32; 6]>,
    /// The parts show only inside this.
    pub clip: Option<Clip>,
    /// The parts show only where this is.
    pub mask: Option<Mask>,
}

impl Layer {
    #[must_use]
    pub const fn new(parts: &'static [Part]) -> Self {
        Self {
            parts,
            opacity: 1.0,
            transform: None,
            clip: None,
            mask: None,
        }
    }

    #[must_use]
    pub const fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    #[must_use]
    pub const fn transform(mut self, transform: [f32; 6]) -> Self {
        self.transform = Some(transform);
        self
    }

    #[must_use]
    pub const fn clip(mut self, clip: Clip) -> Self {
        self.clip = Some(clip);
        self
    }

    #[must_use]
    pub const fn mask(mut self, mask: Mask) -> Self {
        self.mask = Some(mask);
        self
    }
}

/// The inside of a shape, to cut parts out with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Clip {
    /// SVG path data.
    pub path: &'static str,
    pub even_odd: bool,
}

/// A drawing, to cut parts out with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mask {
    /// Shows the parts where the drawing is opaque.
    Opaque(&'static [Part]),
    /// Shows the parts where the drawing is light.
    Light(&'static [Part]),
}

/// What a shape is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    Tint(Tint),
    Linear(Linear),
    Radial(Radial),
}

/// One colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tint {
    /// The colour the drawing is given, at this opacity.
    Current(f32),
    /// `0xRR_GG_BB_AA`.
    Color(u32),
}

impl Tint {
    pub const CURRENT: Self = Self::Current(1.0);

    fn color(self, current: Color) -> Color {
        match self {
            Self::Current(opacity) => fade(current, opacity),
            Self::Color(color) => {
                let [red, green, blue, alpha] = color.to_be_bytes();
                Color::rgba(red, green, blue, alpha)
            }
        }
    }
}

/// Colours from one point to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Linear {
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// Colours and where they are, from 0 to 1.
    pub stops: &'static [(f32, Tint)],
    pub spread: TileMode,
}

/// Colours from a point outwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radial {
    pub center: (f32, f32),
    pub radius: f32,
    /// Where the first colour is, if that is not the centre.
    pub focus: Option<(f32, f32)>,
    /// Colours and where they are, from 0 to 1.
    pub stops: &'static [(f32, Tint)],
    pub spread: TileMode,
}

fn paint((vector, color): &(Vector, Color), canvas: &mut Canvas, size: Size) {
    canvas.save_transform(AffineTransform::scale_non_uniform(
        size.width / vector.width.max(f32::MIN_POSITIVE),
        size.height / vector.height.max(f32::MIN_POSITIVE),
    ));
    draw(vector.parts, canvas, *color);
    canvas.restore();
}

fn draw(parts: &[Part], canvas: &mut Canvas, color: Color) {
    for part in parts {
        match part {
            Part::Fill(fill) => {
                let paint = inked(fill.ink, color).fill();
                canvas.draw_path(Arc::new(path(fill.path)), &paint, rule(fill.even_odd));
            }
            Part::Line(line) => {
                let paint = inked(line.ink, color).stroke().stroke_settings(Stroke {
                    width: line.width,
                    cap: line.cap,
                    join: line.join,
                    miter_limit: line.miter,
                });
                canvas.draw_path(Arc::new(path(line.path)), &paint, FillRule::NonZero);
            }
            Part::Layer(layer) => draw_layer(layer, canvas, color),
        }
    }
}

fn draw_layer(layer: &Layer, canvas: &mut Canvas, color: Color) {
    let before = canvas.save_count();
    if let Some(clip) = layer.clip {
        canvas.save_clip_path_with_coverage(
            Arc::new(path(clip.path)),
            rule(clip.even_odd),
            ClipCoverage::AntiAlias,
        );
    }
    if layer.mask.is_some() || layer.opacity < 1.0 {
        canvas.save_opacity_layer(None, layer.opacity);
    }
    if let Some(transform) = layer.transform {
        canvas.save_transform(AffineTransform::from_coefficients(transform.map(f64::from)));
        draw(layer.parts, canvas, color);
        canvas.restore();
    } else {
        draw(layer.parts, canvas, color);
    }
    if let Some(mask) = layer.mask {
        // Leaves of the parts what is under the mask.
        canvas.save_layer(
            None,
            CanvasLayerPaint {
                blend_mode: BlendMode::DstIn,
                color_filter: match mask {
                    Mask::Opaque(_) => None,
                    Mask::Light(_) => Some(ColorFilter::matrix(LIGHT_TO_OPAQUE)),
                },
                ..CanvasLayerPaint::default()
            },
        );
        match mask {
            Mask::Opaque(parts) => draw(parts, canvas, color),
            Mask::Light(parts) => {
                // Where nothing is, it is dark.
                canvas.draw_color(Color::BLACK, BlendMode::SrcOver);
                draw(parts, canvas, color);
            }
        }
    }
    canvas.restore_to_count(before);
}

/// Black at the opacity of how light a colour is.
const LIGHT_TO_OPAQUE: [f32; 20] = {
    let mut matrix = [0.0; 20];
    matrix[15] = 0.212_6;
    matrix[16] = 0.715_2;
    matrix[17] = 0.072_2;
    matrix
};

const fn rule(even_odd: bool) -> FillRule {
    if even_odd {
        FillRule::EvenOdd
    } else {
        FillRule::NonZero
    }
}

fn inked(ink: Ink, color: Color) -> Paint {
    let point = |(x, y)| Offset::new(x, y);
    let stops = |stops: &[(f32, Tint)]| {
        GradientStops::new(
            stops
                .iter()
                .map(|(offset, tint)| GradientStop {
                    offset: *offset,
                    color: tint.color(color),
                })
                .collect(),
        )
    };
    match ink {
        Ink::Tint(tint) => Paint::new().color(tint.color(color)),
        Ink::Linear(linear) => Paint::new().shader(LinearGradient {
            tile_mode: linear.spread,
            ..LinearGradient::new(point(linear.from), point(linear.to), stops(linear.stops))
        }),
        Ink::Radial(radial) => Paint::new().shader(RadialGradient {
            tile_mode: radial.spread,
            focal: radial.focus.map(point),
            ..RadialGradient::new(point(radial.center), radial.radius, stops(radial.stops))
        }),
    }
}
```
