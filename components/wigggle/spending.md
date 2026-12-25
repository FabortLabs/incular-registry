# Spending

What the money went to, as one bar in parts.

```sh
cargo incular add wigggle/spending
```

- Works with incular 0.1.6
- Also adds: drawing, theme, wigggle/hues, wigggle/tile

## Usage

```rust
use crate::ui::wigggle::spending::Spending;
use incular::prelude::*;

pub fn preview() -> Widget {
    Spending::new(
        "Spent in March",
        "€2,140",
        [
            ("Rent", 1_150.0),
            ("Food", 420.0),
            ("Travel", 260.0),
            ("Fun", 190.0),
            ("Gifts", 120.0),
        ],
    )
    .into()
}
```

## ui/wigggle/spending.rs

```rust
//! What the money went to, as one bar in parts.

use super::{
    super::{drawing::filling, theme::Theme},
    hues::hue,
    tile::{Shape, digits, tile},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

/// Shows the largest parts first, four at most, and the rest as one.
#[derive(Clone, Debug)]
pub struct Spending {
    title: String,
    total: String,
    parts: Vec<(String, f32)>,
}

impl Spending {
    /// `total` is shown as given, such as `€1,240`. The parts are amounts in
    /// any unit.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        total: impl Into<String>,
        parts: impl IntoIterator<Item = (impl Into<String>, f32)>,
    ) -> Self {
        let parts = parts.into_iter();
        let mut parts: Vec<(String, f32)> = parts
            .map(|(name, amount)| (name.into(), amount.max(0.0)))
            .collect();
        parts.sort_by(|one, other| other.1.total_cmp(&one.1));
        if parts.len() > 4 {
            let rest = parts.drain(3..).map(|(_, amount)| amount).sum();
            parts.push(("Other".to_owned(), rest));
        }
        Self {
            title: title.into(),
            total: total.into(),
            parts,
        }
    }

    /// Each part with its share, from 0 to 1.
    fn shares(&self) -> Vec<(&str, f32)> {
        let whole: f32 = self.parts.iter().map(|(_, amount)| amount).sum();
        let parts = self.parts.iter();
        parts
            .map(|(name, amount)| (name.as_str(), amount / whole.max(f32::MIN_POSITIVE)))
            .collect()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let shares = self.shares();
        let bar = shares.iter().map(|(_, share)| *share).collect();
        let bar = SizedBox::new()
            .height(14.0)
            .child(filling(Parts(bar), draw));
        let names = shares.iter().enumerate().map(|(index, (name, share))| {
            let dot = Container::new().width(8.0).height(8.0).decoration(
                BoxDecoration::new()
                    .color(hue(index))
                    .border_radius(BorderRadius::circular(2.0)),
            );
            let name = Text::new((*name).to_owned())
                .style(Theme::small(theme.card_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let share = Text::new(format!("{:.0} %", share * 100.0))
                .style(Theme::small(theme.muted_foreground));
            let row = Row::new([dot.into(), Widget::from(Expanded::new(name)), share.into()])
                .spacing(6.0);
            SizedBox::new().width(158.0).child(row).into()
        });
        let names: Vec<Widget> = names.collect();
        let content = Column::new([
            Text::new(self.title.clone())
                .style(Theme::small(theme.muted_foreground))
                .into(),
            Text::new(self.total.clone())
                .style(digits(theme.card_foreground, 28.0))
                .into(),
            Widget::from(Spacer::new()),
            bar.into(),
            SizedBox::new().height(12.0).into(),
            Wrap::new(names).spacing(16.0).run_spacing(6.0).into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let said = shares
            .iter()
            .map(|(name, share)| format!("{name} {:.0} %", share * 100.0));
        let said: Vec<String> = said.collect();
        Semantics::new(ExcludeSemantics::new(tile(theme, Shape::Wide, content)))
            .role(SemanticRole::Image)
            .label(format!("{}, {}", self.title, self.total))
            .value(said.join(", "))
            .into()
    }
}

#[derive(PartialEq)]
struct Parts(Vec<f32>);

fn draw(shares: &Parts, canvas: &mut Canvas, size: Size) {
    const GAP: f32 = 3.0;
    let mut left = 0.0;
    for (index, share) in shares.0.iter().enumerate() {
        let wide = share * size.width;
        let part = Rect::from_origin_size(
            Offset::new(left, 0.0),
            Size::new((wide - GAP).max(1.0), size.height),
        );
        canvas.draw_rrect(
            RRect::new(part, incular::painting::CornerRadii::uniform(4.0)),
            &Paint::new().color(hue(index)),
        );
        left += wide;
    }
}

impl From<Spending> for Widget {
    fn from(value: Spending) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
