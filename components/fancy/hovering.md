# Hovering

Counts how often the pointer came and went, which animations follow.

```sh
cargo incular add fancy/hovering
```

- Works with incular 0.1.6

## ui/fancy/hovering.rs

```rust
//! Counts how often the pointer came and went, which animations follow.

use incular::prelude::*;

/// Builds with a count that goes up when the pointer comes and again when it
/// leaves. It is odd while the pointer is here.
#[must_use]
pub fn hovering(build: impl Fn(usize) -> Widget + 'static) -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0_usize),
        move |changes, _| {
            let (enter, exit) = (changes.clone(), changes.clone());
            MouseRegion::new(build(changes.get()))
                .on_enter(move |_| enter.update(|changes| *changes += 1))
                .on_exit(move |_| exit.update(|changes| *changes += 1))
                .into()
        },
    )
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
