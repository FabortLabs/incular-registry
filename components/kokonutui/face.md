# Face

Faces drawn from a name: the same name has the same face everywhere.

```sh
cargo incular add kokonutui/face
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## ui/kokonutui/face.rs

```rust
//! Faces drawn from a name: the same name has the same face everywhere.

use super::super::drawing::{drawing, fade, square, stroke};
use super::super::theme::hex;
use incular::{core::Lerp, prelude::*, rendering::FillRule};
use std::sync::Arc;

/// Every feature is a number, so that one face can turn into another.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    features: [f32; 22],
    colors: [Color; 4],
    pub description: String,
}

/// The places of the features, and the least and the most of each.
const HEAD_WIDTH: usize = 0;
const HEAD_HEIGHT: usize = 1;
const SQUARE: usize = 2;
const CHIN: usize = 3;
const HAIR_VOLUME: usize = 4;
const HAIR_FRINGE: usize = 5;
const HAIR_PART: usize = 6;
const HAIR_LENGTH: usize = 7;
const EYE_GAP: usize = 8;
const EYE_LEVEL: usize = 9;
const EYE_WIDTH: usize = 10;
const EYE_HEIGHT: usize = 11;
const BROW_TILT: usize = 12;
const BROW_LIFT: usize = 13;
const BROW_WEIGHT: usize = 14;
const MOUTH_WIDTH: usize = 15;
const MOUTH_CURVE: usize = 16;
const MOUTH_OPEN: usize = 17;
const NOSE: usize = 18;
const GLASSES: usize = 19;
const CHEEKS: usize = 20;
const SHOULDERS: usize = 21;

const RANGES: [(f32, f32); 22] = [
    (18.0, 23.0),
    (22.0, 26.0),
    (0.0, 1.0),
    (0.75, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (0.0, 1.0),
    (7.5, 10.5),
    (-2.0, 2.0),
    (1.7, 2.6),
    (1.9, 3.3),
    // Brows that go down to the nose look angry.
    (-0.4, 2.0),
    (4.2, 6.2),
    (1.3, 2.1),
    (3.5, 6.5),
    (0.0, 4.5),
    (0.6, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
];

/// How many faces in a hundred have brows, an open mouth and glasses.
const SOME: [(usize, f32); 3] = [(BROW_WEIGHT, 0.65), (MOUTH_OPEN, 0.3), (GLASSES, 0.25)];

const BACKGROUNDS: [(&str, Color); 6] = [
    ("gray", hex(0x00e4_e4e7)),
    ("sand", hex(0x00e9_e2d6)),
    ("sage", hex(0x00d9_e1d5)),
    ("slate", hex(0x00da_e1e9)),
    ("clay", hex(0x00eb_ddd6)),
    ("mist", hex(0x00e2_dfe9)),
];
const SKINS: [Color; 5] = [
    hex(0x00f6_e9de),
    hex(0x00ec_d2bb),
    hex(0x00d6_b08e),
    hex(0x00b0_8060),
    hex(0x0080_5842),
];
const HAIRS: [Color; 5] = [
    hex(0x0027_272a),
    hex(0x003f_2d24),
    hex(0x0071_543e),
    hex(0x00a1_a1aa),
    hex(0x0052_525b),
];
const SHIRTS: [Color; 4] = [
    hex(0x0027_272a),
    hex(0x0052_525b),
    hex(0x0071_717a),
    hex(0x00f4_f4f5),
];
const INK: Color = hex(0x0018_181b);

/// Numbers from 0 to 1 that follow from a name.
struct Chance(u32);

impl Chance {
    fn new(name: &str) -> Self {
        let hash = name.bytes().fold(2_166_136_261_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
        });
        Self(hash)
    }

    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut mixed = (self.0 ^ (self.0 >> 15)).wrapping_mul(self.0 | 1);
        mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 0x3d));
        let [high, low, ..] = (mixed ^ (mixed >> 14)).to_be_bytes();
        f32::from(u16::from_be_bytes([high, low])) / 65_536.0
    }

    fn pick<T: Copy>(&mut self, all: &[T], usual: T) -> T {
        let wanted = self.next() * f32::from(u8::try_from(all.len()).unwrap_or(u8::MAX));
        let found = all.iter().zip(1_u8..);
        let mut found = found.filter(|(_, end)| f32::from(*end) > wanted);
        found.next().map_or(usual, |(one, _)| *one)
    }
}

impl Face {
    #[must_use]
    pub fn new(name: &str) -> Self {
        let mut chance = Chance::new(name);
        let (background, color) = chance.pick(&BACKGROUNDS, BACKGROUNDS[0]);
        let mut features = RANGES.map(|(least, most)| (most - least).mul_add(chance.next(), least));
        // Most hair is short.
        features[HAIR_LENGTH] = features[HAIR_LENGTH].powf(1.6);
        for (feature, share) in SOME {
            if chance.next() > share {
                features[feature] = 0.0;
            } else if feature == GLASSES {
                features[feature] = 1.0;
            }
        }
        let colors = [
            color,
            chance.pick(&SKINS, SKINS[0]),
            chance.pick(&HAIRS, HAIRS[0]),
            chance.pick(&SHIRTS, SHIRTS[0]),
        ];
        let description = describe(&features, background);
        Self {
            features,
            colors,
            description,
        }
    }
}

fn describe(features: &[f32; 22], background: &str) -> String {
    let head = if features[SQUARE] > 0.55 {
        "Square face"
    } else {
        "Round face"
    };
    let hair = if features[HAIR_LENGTH] > 0.62 {
        "long hair"
    } else if features[HAIR_VOLUME] < 0.22 {
        "cropped hair"
    } else {
        "short hair"
    };
    let glasses = if features[GLASSES] > 0.5 {
        ", glasses"
    } else {
        ""
    };
    let mouth = if features[MOUTH_OPEN] > 0.5 {
        "an open smile"
    } else if features[MOUTH_CURVE] > 3.2 {
        "a wide smile"
    } else if features[MOUTH_CURVE] < 1.0 {
        "a calm expression"
    } else {
        "a slight smile"
    };
    format!("{head}, {hair}{glasses}, {mouth}, on {background}")
}

impl Lerp for Face {
    fn lerp(&self, end: &Self, t: f32) -> Self {
        let mut features = self.features;
        for (from, to) in features.iter_mut().zip(end.features) {
            *from = (to - *from).mul_add(t, *from);
        }
        let mut colors = self.colors;
        for (from, to) in colors.iter_mut().zip(end.colors) {
            *from = from.lerp_unclamped(to, t.clamp(0.0, 1.0));
        }
        Self {
            features,
            colors,
            description: end.description.clone(),
        }
    }
}

/// `face` in a square of `size`.
#[must_use]
pub fn face(face: Face, size: f32) -> Widget {
    drawing(Size::new(size, size), face, draw)
}

/// Draws in units: 76 of them are the width, and the middle of the head is at
/// (0, 0).
fn draw(face: &Face, canvas: &mut Canvas, size: Size) {
    let unit = size.width / 76.0;
    canvas.save();
    canvas.clip_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        incular::rendering::ClipOp::Intersect,
        true,
    );
    let pen = Pen {
        unit,
        middle: Offset::new(38.0 * unit, 36.0 * unit),
    };
    let [background, ..] = face.colors;
    canvas.draw_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        &Paint::new().color(background),
    );
    pen.body(face, canvas);
    pen.eyes(face, canvas);
    pen.mouth(face, canvas);
    canvas.restore();
}

struct Pen {
    unit: f32,
    middle: Offset,
}

impl Pen {
    fn at(&self, x: f32, y: f32) -> Offset {
        Offset::new(
            x.mul_add(self.unit, self.middle.x),
            y.mul_add(self.unit, self.middle.y),
        )
    }

    fn fill(&self, path: Path, color: Color, canvas: &mut Canvas) {
        let _ = self;
        canvas.draw_path(
            Arc::new(path),
            &Paint::new().color(color),
            FillRule::NonZero,
        );
    }

    fn oval(&self, x: f32, y: f32, width: f32, height: f32, color: Color, canvas: &mut Canvas) {
        let area = Rect::from_origin_size(
            self.at(x - width, y - height),
            Size::new(width * 2.0 * self.unit, height * 2.0 * self.unit),
        );
        canvas.draw_oval(area, &Paint::new().color(color));
    }

    /// Something between an ellipse and a square with round corners.
    fn blob(&self, y: f32, width: f32, [top, bottom]: [f32; 2], [square, chin]: [f32; 2]) -> Path {
        let round = square.mul_add(0.28, 0.552);
        let low = round * chin;
        let at = |x: f32, down: f32| self.at(x, y + down);
        let mut path = Path::builder();
        path.move_to(at(0.0, -top))
            .cubic_to(
                at(round * width, -top),
                at(width, -round * top),
                at(width, 0.0),
            )
            .cubic_to(
                at(width, low * bottom),
                at(low * width, bottom),
                at(0.0, bottom),
            )
            .cubic_to(
                at(-low * width, bottom),
                at(-width, low * bottom),
                at(-width, 0.0),
            )
            .cubic_to(
                at(-width, -round * top),
                at(-round * width, -top),
                at(0.0, -top),
            )
            .close();
        path.build()
    }

    /// Everything but what is in the face.
    fn body(&self, face: &Face, canvas: &mut Canvas) {
        let feature = |place: usize| face.features[place];
        let [_, skin, hair, shirt] = face.colors;
        let darker = |color: Color, by: f32| color.lerp_unclamped(Color::BLACK, by);
        let (width, height) = (feature(HEAD_WIDTH), feature(HEAD_HEIGHT));
        let (volume, round) = (feature(HAIR_VOLUME), feature(SQUARE));
        // Long hair is behind the head.
        let ends = [
            volume.mul_add(4.0, height * 0.85),
            feature(HAIR_LENGTH).mul_add(height + 14.0, height * 0.15),
        ];
        let behind = volume.mul_add(2.5, width + 1.0);
        let back = self.blob(-height * 0.15, behind, ends, [round * 0.6, 1.0]);
        self.fill(back, darker(hair, 0.1), canvas);
        let shoulders = feature(SHOULDERS).mul_add(8.0, 30.0);
        let top = height + 3.0;
        let mut path = Path::builder();
        path.move_to(self.at(-shoulders, 60.0))
            .cubic_to(
                self.at(-shoulders, top + 6.0),
                self.at(-shoulders * 0.55, top),
                self.at(0.0, top),
            )
            .cubic_to(
                self.at(shoulders * 0.55, top),
                self.at(shoulders, top + 6.0),
                self.at(shoulders, 60.0),
            )
            .close();
        self.fill(path.build(), shirt, canvas);
        let neck = Rect::from_origin_size(
            self.at(-6.0, height - 6.0),
            Size::new(12.0 * self.unit, 12.0 * self.unit),
        );
        let neck = RRect::uniform(neck, 3.0 * self.unit);
        canvas.draw_rrect(neck, &Paint::new().color(darker(skin, 0.1)));
        for side in [-width, width] {
            self.oval(side, 2.0, 3.0, 4.5, darker(skin, 0.05), canvas);
        }
        let head = self.blob(0.0, width, [height, height], [round, feature(CHIN)]);
        self.fill(head, skin, canvas);
        self.fill(self.hair(face), hair, canvas);
    }

    /// The hair on the head and over the forehead.
    fn hair(&self, face: &Face) -> Path {
        let feature = |place: usize| face.features[place];
        let (width, height) = (feature(HEAD_WIDTH), feature(HEAD_HEIGHT));
        let (volume, part) = (feature(HAIR_VOLUME), feature(HAIR_PART));
        let temple = -height * 0.12;
        let crown = volume.mul_add(-4.0, -height - 1.5);
        let side = volume.mul_add(2.5, width + 1.5);
        let round = feature(SQUARE).mul_add(0.28, 0.552);
        let fringe = -height * feature(HAIR_FRINGE).mul_add(-0.36, 0.66);
        let high = volume.mul_add(-3.0, -height * round);
        let mut path = Path::builder();
        path.move_to(self.at(-side, temple))
            .cubic_to(
                self.at(-side, high),
                self.at(-round * side, crown),
                self.at(0.0, crown),
            )
            .cubic_to(
                self.at(round * side, crown),
                self.at(side, high),
                self.at(side, temple),
            )
            .line_to(self.at(width - 1.0, temple))
            .quadratic_to(
                self.at(width * 0.75, part.mul_add(-5.0, fringe + 1.0)),
                self.at(part * width * 0.55, fringe - 2.5),
            )
            .quadratic_to(
                self.at(-width * 0.75, part.mul_add(5.0, fringe + 1.0)),
                self.at(1.0 - width, temple),
            )
            .close();
        path.build()
    }

    /// Cheeks, brows, eyes and glasses.
    fn eyes(&self, face: &Face, canvas: &mut Canvas) {
        let feature = |place: usize| face.features[place];
        let ink = |opacity: f32| fade(INK, opacity);
        let (gap, level) = (feature(EYE_GAP), feature(EYE_LEVEL));
        let lens = feature(EYE_WIDTH).max(feature(EYE_HEIGHT)) + 3.2;
        let line = |width: f32, opacity: f32| stroke(ink(opacity), width * self.unit);
        for side in [-1.0_f32, 1.0] {
            let x = side * gap;
            let cheek = 0.045 * feature(CHEEKS);
            self.oval(
                side.mul_add(3.0, x),
                level + 7.0,
                3.4,
                3.4,
                ink(cheek),
                canvas,
            );
            if feature(BROW_WEIGHT) > 0.05 {
                let brow = level - feature(BROW_LIFT);
                let tilt = side * feature(BROW_TILT);
                canvas.draw_line(
                    self.at(x - 3.2, brow - tilt),
                    self.at(x + 3.2, brow + tilt),
                    &line(feature(BROW_WEIGHT), 0.85),
                );
            }
            self.oval(
                x,
                level,
                feature(EYE_WIDTH),
                feature(EYE_HEIGHT),
                INK,
                canvas,
            );
            if feature(GLASSES) > 0.02 {
                let paint = line(1.2, feature(GLASSES).min(1.0));
                canvas.draw_oval(square(self.at(x, level), lens * self.unit), &paint);
            }
        }
        if feature(GLASSES) > 0.02 {
            let mut path = Path::builder();
            path.move_to(self.at(lens - gap, level))
                .quadratic_to(self.at(0.0, level - 2.0), self.at(gap - lens, level));
            let paint = line(1.2, feature(GLASSES).min(1.0));
            canvas.draw_path(Arc::new(path.build()), &paint, FillRule::NonZero);
        }
    }

    fn mouth(&self, face: &Face, canvas: &mut Canvas) {
        let feature = |place: usize| face.features[place];
        let (level, nose) = (feature(EYE_LEVEL), feature(NOSE));
        let down = nose.mul_add(1.5, level + 8.0);
        let mut path = Path::builder();
        path.move_to(self.at(-1.5 - nose, down))
            .quadratic_to(self.at(0.0, down + 1.5), self.at(1.5 + nose, down));
        let faint = stroke(fade(INK, 0.35), 1.2 * self.unit);
        canvas.draw_path(Arc::new(path.build()), &faint, FillRule::NonZero);

        let (width, y) = (feature(MOUTH_WIDTH), feature(HEAD_HEIGHT) * 0.5);
        let curve = feature(MOUTH_CURVE).mul_add(2.0, y);
        let open = feature(MOUTH_OPEN).mul_add(5.0, curve);
        let mut path = Path::builder();
        path.move_to(self.at(-width, y))
            .quadratic_to(self.at(0.0, curve), self.at(width, y))
            .quadratic_to(self.at(0.0, open), self.at(-width, y))
            .close();
        let path = Arc::new(path.build());
        canvas.draw_path(path.clone(), &Paint::new().color(INK), FillRule::NonZero);
        canvas.draw_path(path, &stroke(INK, 1.6 * self.unit), FillRule::NonZero);
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
```
