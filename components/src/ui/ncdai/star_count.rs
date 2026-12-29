//! How many stars a repository has, shortened, with the exact number on hover.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    figures::grouped,
    icon::{Glyph, icon},
    tooltip::Tooltip,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct StarCount {
    repository: String,
    stars: u32,
    open: Rc<dyn Fn()>,
}

impl StarCount {
    /// `open` should show the page of the `repository`.
    #[must_use]
    pub fn new(repository: impl Into<String>, stars: u32, open: impl Fn() + 'static) -> Self {
        Self {
            repository: repository.into(),
            stars,
            open: Rc::new(open),
        }
    }
}

/// `12345` as `12k` and `1234` as `1.2k`.
#[must_use]
pub fn shortened(number: u32) -> String {
    /// From where on each unit is used, as what rounds to a thousand of one is
    /// one of the next; how large it is, and its letter.
    const UNITS: [(f64, f64, &str); 3] = [
        (999_500_000.0, 1e9, "b"),
        (999_500.0, 1e6, "m"),
        (1e3, 1e3, "k"),
    ];
    let number = f64::from(number);
    let unit = UNITS.into_iter().find(|&(from, _, _)| number >= from);
    let Some((_, size, letter)) = unit else {
        return format!("{number}");
    };
    let share = number / size;
    if share < 9.95 {
        let short = format!("{share:.1}");
        format!("{}{letter}", short.trim_end_matches(".0"))
    } else {
        format!("{share:.0}{letter}")
    }
}

impl From<StarCount> for Widget {
    fn from(value: StarCount) -> Self {
        let exact = format!("{} stars", grouped(f64::from(value.stars), 0));
        let said = format!("{}, {exact}", value.repository);
        let open = value.open;
        let button = Button::new(shortened(value.stars))
            .leading(|color| icon(Glyph::Star, 15.0, color))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_press(move || open())
            .into_pressable()
            .semantics(move |semantics| {
                semantics.role(SemanticRole::Link).description(said.clone())
            });
        Tooltip::new(exact, button).into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
