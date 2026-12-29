# Microphone

A microphone, for the buttons that listen.

```sh
cargo incular add elevenlabs/microphone
```

- Works with incular 0.1.6
- Also adds: drawing, path_data

## ui/elevenlabs/microphone.rs

```rust
//! A microphone, for the buttons that listen.

use super::super::{
    drawing::{drawing, stroke},
    path_data::path,
};
use incular::{prelude::*, rendering::FillRule};

/// With a line through it when it is `off`.
#[must_use]
pub fn microphone(size: f32, color: Color, off: bool) -> Widget {
    drawing(
        Size::new(size, size),
        (color, off),
        |value, canvas, size| {
            let &(color, off) = value;
            let shape = "M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3Z \
                     M6 11a6 6 0 0 0 12 0 M12 17v4 M9 21h6";
            let scale = size.width / 24.0;
            canvas.save();
            canvas.scale(scale);
            let paint = stroke(color, 2.0);
            canvas.draw_path(path(shape).into(), &paint, FillRule::NonZero);
            if off {
                let line = path("M4 4L20 20");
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
