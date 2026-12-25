//! Something that comes in once you scroll to it.

use super::{super::motion::glide, animated_group::Entrance};
use incular::{animation::add_post_frame_callback, prelude::*, widgets::IgnorePointer};
use std::time::Duration;

/// It keeps its room before it is seen, and stays once it was.
#[derive(Clone)]
pub struct InView {
    child: Widget,
    entrance: Entrance,
    margin: f32,
}

impl InView {
    #[must_use]
    pub fn new(child: impl Into<Widget>) -> Self {
        Self {
            child: child.into(),
            entrance: Entrance::Rise,
            margin: 40.0,
        }
    }

    /// Defaults to rising from below.
    #[must_use]
    pub fn entrance(mut self, entrance: Entrance) -> Self {
        self.entrance = entrance;
        self
    }

    /// How much of it must be in the window before it comes. Defaults to 40.
    #[must_use]
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = margin;
        self
    }

    fn build(&self, seen: &Signal<bool>) -> Widget {
        let shown = seen.get();
        let target = if shown { 1.0 } else { 0.0 };
        let (entrance, child) = (self.entrance, self.child.clone());
        let child = glide(target, target, Duration::from_millis(500), move |part| {
            entrance.at(part, child.clone())
        });
        let (signal, margin) = (seen.clone(), self.margin);
        // A layer over the window knows where in it the child is.
        OverlayPortal::new(child)
            .show(!shown)
            .root_overlay(true)
            .overlay_child_layout_builder(move |_, layout| {
                let (part, window) = (layout.anchor_rect, layout.overlay_size);
                let margin = margin.min(part.size.height / 2.0);
                let above = part.origin.y + margin <= window.height;
                let below = part.origin.y + part.size.height >= margin;
                if above && below {
                    let seen = signal.clone();
                    add_post_frame_callback(move |_| {
                        seen.set(true);
                    });
                }
                IgnorePointer::new(SizedBox::shrink()).into()
            })
            .into()
    }
}

impl From<InView> for Widget {
    fn from(value: InView) -> Self {
        Self::with_mounted_value(|| Signal::new(false), move |seen, _| value.build(seen))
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
