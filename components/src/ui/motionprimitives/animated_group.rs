//! Things that come in one after the other when they are first shown.

use super::super::letters::{Stagger, run};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// How each thing comes in.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Entrance {
    #[default]
    Fade,
    /// From below.
    Rise,
    /// From half its size.
    Grow,
    /// Turned to the side.
    Swing,
}

impl Entrance {
    /// `child` when `part` of the way in, from 0 to 1.
    #[must_use]
    pub fn at(self, part: f32, child: Widget) -> Widget {
        let away = 1.0 - part;
        let moved: Widget = match self {
            Self::Fade => child,
            Self::Rise => Transform::translation(Offset::new(0.0, away * 24.0), child).into(),
            Self::Grow => Transform::scale(0.5_f32.mul_add(part, 0.5), child).into(),
            Self::Swing => Transform::rotation(away * -0.4, child).into(),
        };
        Opacity::new(part, moved).into()
    }
}

/// The parent lays the things out with `arrange`, such as in a row.
#[derive(Clone)]
pub struct AnimatedGroup {
    children: Rc<[Widget]>,
    arrange: Rc<dyn Fn(Vec<Widget>) -> Widget>,
    entrance: Entrance,
    each: Duration,
}

impl AnimatedGroup {
    #[must_use]
    pub fn new(
        children: impl IntoIterator<Item = impl Into<Widget>>,
        arrange: impl Fn(Vec<Widget>) -> Widget + 'static,
    ) -> Self {
        Self {
            children: children.into_iter().map(Into::into).collect(),
            arrange: Rc::new(arrange),
            entrance: Entrance::default(),
            each: Duration::from_millis(100),
        }
    }

    #[must_use]
    pub fn entrance(mut self, entrance: Entrance) -> Self {
        self.entrance = entrance;
        self
    }

    /// How long after its neighbour each starts. Defaults to 100 ms.
    #[must_use]
    pub fn each(mut self, delay: Duration) -> Self {
        self.each = delay;
        self
    }
}

impl From<AnimatedGroup> for Widget {
    fn from(value: AnimatedGroup) -> Self {
        let stagger = Stagger {
            each: value.each,
            own: Duration::from_millis(400),
            count: value.children.len(),
        };
        run(1.0, stagger.total(), move |phase| {
            let children = value.children.iter().enumerate();
            let children = children.map(|(index, child)| {
                let part = stagger.at(phase, index);
                value.entrance.at(part, child.clone())
            });
            (value.arrange)(children.collect())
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
