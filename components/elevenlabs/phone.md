# Phone

A telephone, for the buttons that call.

```sh
cargo incular add elevenlabs/phone
```

- Works with incular 0.1.6
- Also adds: drawing, path_data

## ui/elevenlabs/phone.rs

```rust
//! A telephone, for the buttons that call.

use super::super::{
    drawing::{drawing, stroke},
    path_data::path,
};
use incular::{prelude::*, rendering::FillRule};

/// With a line through it when it is to `hang_up`.
#[must_use]
pub fn phone(size: f32, color: Color, hang_up: bool) -> Widget {
    drawing(
        Size::new(size, size),
        (color, hang_up),
        |&(color, hang_up), canvas, size| {
            let shape = "M4 5a1 1 0 0 1 1-1h3.5l1.8 4.6-2.2 1.6a12 12 0 0 0 5.7 5.7\
                     l1.6-2.2 4.6 1.8V19a1 1 0 0 1-1 1A15 15 0 0 1 4 5Z";
            canvas.save();
            canvas.scale(size.width / 24.0);
            let paint = stroke(color, 2.0);
            canvas.draw_path(path(shape).into(), &paint, FillRule::NonZero);
            if hang_up {
                let line = path("M21 3L3 21");
                canvas.draw_path(line.into(), &paint, FillRule::NonZero);
            }
            canvas.restore();
        },
    )
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
