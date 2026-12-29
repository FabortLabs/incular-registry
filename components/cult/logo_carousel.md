# Logo carousel

Columns of logos that change one after the other.

```sh
cargo incular add cult/logo_carousel
```

- Works with incular 0.1.6
- Also adds: letters, motion

## Usage

```rust
use crate::ui::{
    cult::logo_carousel::LogoCarousel, icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let logos = [
            (lucide::ROCKET, "Launch"),
            (lucide::MAP, "Atlas"),
            (lucide::PALETTE, "Tint"),
            (lucide::BOT, "Robo"),
            (lucide::CLOCK, "Tick"),
            (lucide::BOOK_OPEN, "Folio"),
        ];
        let logos = logos.map(|(icon, name)| {
            Row::new([
                vector(icon, 20.0, theme.muted_foreground),
                Text::new(name)
                    .style(Theme::label(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
        });
        LogoCarousel::new("Used by Launch, Atlas, Tint, Robo, Tick and Folio", logos).into()
    })
    .into()
}
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/clock icons/lucide/map icons/lucide/palette icons/lucide/rocket`

## ui/cult/logo_carousel.rs

```rust
//! Columns of logos that change one after the other.

use super::super::{
    letters::position,
    motion::{Looping, step},
};
use incular::{config::Clip, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Shows a few logos at a time. Each column shows its own, in turn.
#[derive(Clone)]
pub struct LogoCarousel {
    label: String,
    logos: Rc<[Widget]>,
    columns: u16,
    cell: Size,
    period: Duration,
}

impl LogoCarousel {
    /// `label` names all of the logos, for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        logos: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            label: label.into(),
            logos: logos.into_iter().map(Into::into).collect(),
            columns: 3,
            cell: Size::new(96.0, 56.0),
            period: Duration::from_secs(3),
        }
    }

    /// Defaults to 3.
    #[must_use]
    pub fn columns(mut self, columns: u16) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The room for each logo. Defaults to 96 by 56.
    #[must_use]
    pub fn cell(mut self, width: f32, height: f32) -> Self {
        self.cell = Size::new(width, height);
        self
    }

    /// How long a logo stays. Defaults to 3 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// Every logo of a column is as many places after the last as there are
    /// columns, so that none is shown twice at once.
    fn column(&self, column: u16) -> Vec<Widget> {
        let logos = self.logos.iter().skip(column.into());
        logos.step_by(self.columns.into()).cloned().collect()
    }

    fn cell_at(&self, logos: &[Widget], phase: f32) -> Widget {
        /// The share of its time in which a logo comes in.
        const MOVE: f32 = 0.2;
        let (index, part) = step(phase, logos.len());
        let Some(now) = logos.get(index) else {
            return SizedBox::shrink().into();
        };
        let height = self.cell.height;
        let place = |logo: &Widget, y: f32, light: f32| {
            let logo = Center::new(logo.clone());
            let logo = Opacity::new(light, Transform::translation(Offset::new(0.0, y), logo));
            Widget::from(Positioned::fill(logo))
        };
        let moved = (part / MOVE).min(1.0);
        // It slows down as it comes.
        let moved = 1.0 - (1.0 - moved).powi(3);
        let mut layers = vec![place(now, (1.0 - moved) * height, moved)];
        let before = index.checked_sub(1).unwrap_or(logos.len() - 1);
        if let Some(before) = logos.get(before)
            && moved < 1.0
        {
            layers.push(place(before, -moved * height, 1.0 - moved));
        }
        Stack::new(layers).clip_behavior(Clip::HardEdge).into()
    }
}

impl From<LogoCarousel> for Widget {
    fn from(value: LogoCarousel) -> Self {
        let label = value.label.clone();
        let columns = (0..value.columns).map(|column| {
            let (logos, own) = (value.column(column), value.clone());
            let count = u32::try_from(logos.len()).unwrap_or(u32::MAX);
            let period = value.period.saturating_mul(count.max(1));
            // It starts with every logo in its place, and each column changes
            // a little after the one before it.
            let late = 0.4 * f32::from(column) / f32::from(value.columns);
            let start = (0.6 - late) / position(logos.len().max(1));
            let cell: Self = if logos.len() > 1 {
                Looping::new(period, move |phase| {
                    own.cell_at(&logos, (phase + start).fract())
                })
                .into()
            } else {
                let logo = logos.into_iter().next();
                Center::new(logo.unwrap_or_else(|| SizedBox::shrink().into())).into()
            };
            SizedBox::new()
                .width(value.cell.width)
                .height(value.cell.height)
                .child(cell)
        });
        let row = Row::new(columns).main_axis_size(MainAxisSize::Min);
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::Image)
            .label(label)
            .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
