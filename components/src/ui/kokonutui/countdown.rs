//! Something that takes a set time and then calls back.

use incular::{prelude::*, widgets::TweenAnimationBuilder};
use std::time::Duration;

/// Builds with the part that is over, from 0 to 1, and calls `on_end` once
/// at 1.
///
/// It takes the whole `duration` even when the system asks for less motion:
/// somebody is meant to use that time.
#[must_use]
pub fn countdown(
    duration: Duration,
    on_end: impl Fn() + Clone + 'static,
    build: impl Fn(f32) -> Widget + Clone + 'static,
) -> Widget {
    /// How much faster animations run when the system asks for less motion.
    const HURRY: u32 = 20;
    Builder::new(move |context| {
        let duration = if context.disable_animations() {
            duration.saturating_mul(HURRY)
        } else {
            duration
        };
        let build = build.clone();
        TweenAnimationBuilder::new(1.0, duration, move |_, part, _| build(part))
            .begin(0.0)
            .curve(Curve::Linear)
            .on_end(on_end.clone())
            .into()
    })
    .into()
}

/// Shows `child` for `duration`, then calls `on_end`.
#[must_use]
pub fn pause(
    duration: Duration,
    child: impl Into<Widget>,
    on_end: impl Fn() + Clone + 'static,
) -> Widget {
    let child = child.into();
    countdown(duration, on_end, move |_| child.clone())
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
