# Page flip

A book whose pages turn over.

```sh
cargo incular add kokonutui/page_flip
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, motion, theme

## Usage

```rust
use crate::ui::{kokonutui::page_flip::PageFlip, theme::{Theme, hex}};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |open, context: &BuildContext<'_>| {
            let theme = Theme::of(context);
            let page = |title: &str, text: &str, color: Color| {
                let square = Container::new().height(70.0).decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border_radius(BorderRadius::circular(6.0)),
                );
                let words = Column::new([
                    square.into(),
                    Widget::from(Text::new(title).style(Theme::label(theme.card_foreground))),
                    Text::new(text)
                        .style(Theme::small(theme.muted_foreground))
                        .into(),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(8.0);
                Container::new().padding(EdgeInsets::all(16.0)).child(words)
            };
            let pages = [
                page(
                    "Spring",
                    "Seeds go out as soon as the frost is gone.",
                    hex(0x0086_efac),
                ),
                page(
                    "Peas",
                    "They climb whatever you give them.",
                    hex(0x0022_c55e),
                ),
                page(
                    "Summer",
                    "Water early, or late, never at noon.",
                    hex(0x00fd_e047),
                ),
                page("Tomatoes", "Pinch out the side shoots.", hex(0x00ef_4444)),
                page(
                    "Autumn",
                    "Leave the leaves where they fall.",
                    hex(0x00fb_923c),
                ),
                page(
                    "Garlic",
                    "One clove now is a bulb in July.",
                    hex(0x00d8_b4fe),
                ),
            ];
            PageFlip::new("Garden book", Size::new(190.0, 220.0), open.clone(), pages).into()
        },
    )
}
```

## ui/kokonutui/page_flip.rs

```rust
//! A book whose pages turn over.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    motion::{glide, turned},
    theme::Theme,
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
    widgets::HitTestBehavior,
};
use std::{f32::consts::PI, rc::Rc, time::Duration};

/// Pages are turned by the buttons, by the arrow keys on them, or by a press
/// on the page. Two pages lie open at a time.
#[derive(Clone)]
pub struct PageFlip {
    label: String,
    page: Size,
    pages: Rc<[Widget]>,
    open: Signal<usize>,
}

impl PageFlip {
    /// `page` is the size of one page. `open` counts the pairs of pages.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        page: Size,
        open: Signal<usize>,
        pages: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            page,
            pages: pages.into_iter().map(Into::into).collect(),
            open,
        }
    }

    fn last(&self) -> usize {
        self.pages.len().div_ceil(2).saturating_sub(1)
    }

    /// Page `index` on its half of the book, which may be empty.
    fn half(&self, index: usize, theme: &Theme) -> Widget {
        let left = index.is_multiple_of(2);
        let radius = Radius::circular(8.0);
        let corners = if left {
            BorderRadius::horizontal(radius, Radius::ZERO)
        } else {
            BorderRadius::horizontal(Radius::ZERO, radius)
        };
        let page = self.pages.get(index).cloned();
        let page = page.unwrap_or_else(|| Container::new().color(theme.muted).into());
        // It is darker towards the fold.
        let (dark, clear) = (Color::rgba(0, 0, 0, 30), Color::rgba(0, 0, 0, 0));
        let colors = if left { [clear, dark] } else { [dark, clear] };
        let from = if left { 0.75 } else { 0.0 };
        let shade = LinearGradient::new(
            Offset::new(from * self.page.width, 0.0),
            Offset::new((from + 0.25) * self.page.width, 0.0),
            GradientStops::even(&colors),
        );
        let shade = IgnorePointer::new(Container::new().background(shade));
        let page = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(corners),
            )
            .child(page);
        let page = Stack::new([Positioned::fill(page), Positioned::fill(shade)]);
        SizedBox::new()
            .width(self.page.width)
            .height(self.page.height)
            .child(ClipRRect::new(corners, page))
            .into()
    }

    /// The book with the pages turned up to `at`, which may be in between.
    fn book(&self, at: f32, theme: &Theme) -> Widget {
        let wide = self.page.width;
        let place =
            |page: Widget, left: f32| Widget::from(Positioned::new(page).left(left).top(0.0));
        let mut pairs = (0..=self.last()).rev();
        let under = pairs.find(|pair| position(*pair) <= at).unwrap_or(0);
        let part = at - position(under);
        let left = self.half(under * 2, theme);
        let mut layers = vec![place(left, 0.0)];
        if part <= 0.0 {
            layers.push(place(self.half(under * 2 + 1, theme), wide));
        } else {
            layers.push(place(self.half(under * 2 + 3, theme), wide));
            // The sheet that is in the air: first its front, then its back.
            let (page, side, angle) = if part < 0.5 {
                (under * 2 + 1, Alignment::CENTER_RIGHT, -part * PI)
            } else {
                (under * 2 + 2, Alignment::CENTER_LEFT, (1.0 - part) * PI)
            };
            // Turned around the fold: the sheet lies on one side of a box
            // twice as wide, whose middle is the fold.
            let sheet = Align::new(side, self.half(page, theme));
            let sheet = SizedBox::new()
                .width(wide * 2.0)
                .height(self.page.height)
                .child(sheet);
            layers.push(place(turned(sheet.into(), angle, 0.0), 0.0));
        }
        SizedBox::new()
            .width(wide * 2.0)
            .height(self.page.height)
            .child(Stack::new(layers))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.last();
        let open = self.open.get().min(last);
        let goal = position(open);
        let (value, look) = (self.clone(), *theme);
        let book = glide(goal, goal, Duration::from_millis(700), move |at| {
            value.book(at, &look)
        });
        let (press, wide) = (self.open.clone(), self.page.width);
        let book = GestureDetector::new(book)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_tap_up(move |event| {
                if event.local_position.x > wide {
                    press.set((open + 1).min(last));
                } else {
                    press.set(open.saturating_sub(1));
                }
            });
        let step = |label: &str, glyph: Glyph, to: Option<usize>| {
            let open = self.open.clone();
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Outline)
                .enabled(to.is_some())
                .on_press(move || {
                    if let Some(to) = to {
                        open.set(to);
                    }
                })
        };
        let count = Text::new(format!("{} of {}", open + 1, last + 1))
            .style(Theme::small(theme.muted_foreground));
        let count = Semantics::new(count).live_region(true);
        let steps = Row::new([
            step("Page back", Glyph::ChevronLeft, open.checked_sub(1)).into(),
            Widget::from(count),
            step(
                "Page on",
                Glyph::ChevronRight,
                (open < last).then_some(open + 1),
            )
            .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(14.0);
        let all = Column::new([Widget::from(book), steps.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<PageFlip> for Widget {
    fn from(value: PageFlip) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
