# Time

A time of day. The standard library knows no time zones, so your app says what time it is.

```sh
cargo incular add wigggle/time
```

- Works with incular 0.1.6

## ui/wigggle/time.rs

```rust
//! A time of day. The standard library knows no time zones, so your app says
//! what time it is.

/// Orders from midnight on.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Time {
    hour: u8,
    minute: u8,
    second: u8,
}

impl Time {
    /// `None` past 23:59:59.
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        if hour < 24 && minute < 60 && second < 60 {
            Some(Self {
                hour,
                minute,
                second,
            })
        } else {
            None
        }
    }

    /// The time this many seconds after midnight. Whole days are dropped, so
    /// this takes the seconds since 1970 plus the offset of a time zone.
    #[must_use]
    pub fn from_seconds(seconds: i64) -> Self {
        let part = |size: i64, count: i64| {
            u8::try_from(seconds.div_euclid(size).rem_euclid(count)).unwrap_or_default()
        };
        Self {
            hour: part(3600, 24),
            minute: part(60, 60),
            second: part(1, 60),
        }
    }

    /// How many seconds after midnight it is.
    #[must_use]
    pub const fn seconds(self) -> i64 {
        self.hour as i64 * 3600 + self.minute as i64 * 60 + self.second as i64
    }

    /// `14:05`.
    #[must_use]
    pub fn hours_24(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    /// `2:05`, and `AM` or `PM`.
    #[must_use]
    pub fn hours_12(self) -> (String, &'static str) {
        let hour = match self.hour % 12 {
            0 => 12,
            hour => hour,
        };
        let half = if self.hour < 12 { "AM" } else { "PM" };
        (format!("{hour}:{:02}", self.minute), half)
    }

    /// How far around the dial the hour, minute and second hands are, from 0
    /// to 1.
    #[must_use]
    pub fn hands(self) -> [f32; 3] {
        let second = f32::from(self.second) / 60.0;
        let minute = (f32::from(self.minute) + second) / 60.0;
        let hour = (f32::from(self.hour % 12) + minute) / 12.0;
        [hour, minute, second]
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
