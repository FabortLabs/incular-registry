//! A card that tips towards the pointer.

use super::super::{
    motion::{glide, turned},
    pointer::leaning,
};
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone)]
pub struct Tilt {
    child: Widget,
    degrees: f32,
    away: bool,
}

impl Tilt {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            degrees: 14.0,
            away: false,
        }
    }

    /// How far it tips at an edge. Defaults to 14.
    #[must_use]
    pub fn degrees(mut self, degrees: f32) -> Self {
        self.degrees = degrees;
        self
    }

    /// Whether the edge under the pointer goes back instead of coming up.
    #[must_use]
    pub fn away(mut self, away: bool) -> Self {
        self.away = away;
        self
    }
}

impl From<Tilt> for Widget {
    fn from(value: Tilt) -> Self {
        leaning(move |pointed| {
            let side = if value.away { -1.0 } else { 1.0 };
            let goal = pointed.map_or(Offset::ZERO, |pointed| {
                let share = pointed.share();
                let turn = value.degrees.to_radians() * side;
                Offset::new(share.x * turn, share.y * turn)
            });
            let child = value.child.clone();
            glide(
                goal,
                goal,
                Duration::from_millis(200),
                move |turn: Offset| turned(child.clone(), -turn.x, turn.y),
            )
        })
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
