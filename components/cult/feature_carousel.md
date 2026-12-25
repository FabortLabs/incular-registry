# Feature carousel

Steps beside a picture of the one that is shown, which go on by themselves.

```sh
cargo incular add cult/feature_carousel
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme, timer

## Usage

```rust
use crate::ui::{
    cult::feature_carousel::{Feature, FeatureCarousel},
    icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let features = [
        ("Write", "Pages that link to each other", lucide::BOOK_OPEN),
        ("Plan", "Dates that everyone sees", lucide::CALENDAR),
        ("Ship", "One button, and it is out", lucide::ROCKET),
    ];
    let features = features.map(|(title, text, icon)| {
        let picture = Builder::new(move |context| vector(icon, 96.0, Theme::of(context).primary));
        Feature::new(title, text, picture)
    });
    FeatureCarousel::new("What it does", features).into()
}
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/calendar icons/lucide/rocket`

## ui/cult/feature_carousel.rs

```rust
//! Steps beside a picture of the one that is shown, which go on by themselves.

use super::super::{motion::glide, pressable::Pressable, theme::Theme, timer::every};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, MouseRegion},
};
use std::{rc::Rc, time::Duration};

/// A step of a [`FeatureCarousel`].
#[derive(Clone)]
pub struct Feature {
    title: String,
    text: String,
    picture: Widget,
}

impl Feature {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        picture: impl Into<Widget>,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            picture: picture.into(),
        }
    }
}

/// It waits while the pointer is on it. As wide as its parent, which must
/// bound it.
#[derive(Clone)]
pub struct FeatureCarousel {
    label: String,
    features: Rc<[Feature]>,
    period: Duration,
    height: f32,
}

#[derive(Clone)]
struct Local {
    shown: Signal<usize>,
    running: Signal<bool>,
}

impl FeatureCarousel {
    #[must_use]
    pub fn new(label: impl Into<String>, features: impl IntoIterator<Item = Feature>) -> Self {
        Self {
            label: label.into(),
            features: features.into_iter().collect(),
            period: Duration::from_secs(4),
            height: 220.0,
        }
    }

    /// How long a step is shown. Defaults to 4 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The height of the picture. Defaults to 220.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn step(&self, index: usize, local: &Local) -> Widget {
        let Some(feature) = self.features.get(index).cloned() else {
            return SizedBox::shrink().into();
        };
        let shown = local.shown.get() == index;
        let choose = local.shown.clone();
        let text = feature.text.clone();
        Pressable::new(feature.title.clone(), move |theme, state| {
            let color = if shown || state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let texts = Column::new([
                Text::new(feature.title.clone()).style(Theme::label(color)),
                Text::new(feature.text.clone()).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(2.0);
            let line = if shown { theme.primary } else { theme.border };
            Container::new()
                .padding(EdgeInsets::only(12.0, 6.0, 4.0, 6.0))
                .decoration(BoxDecoration::new().border(Border {
                    left: BorderSide::solid(line, 2.0),
                    ..Border::default()
                }))
                .child(texts)
                .into()
        })
        .semantics(move |semantics| semantics.selected(shown).description(text.clone()))
        .on_press(move || {
            choose.set(index);
        })
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let shown = local.shown.get();
        let steps = (0..self.features.len()).map(|index| self.step(index, local));
        let steps = Column::new(steps)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let picture = self.features.get(shown).map(|feature| {
            let picture = Center::new(feature.picture.clone());
            let coming = glide(0.0, 1.0, Duration::from_millis(350), move |part: f32| {
                let below = Offset::new(0.0, (1.0 - part) * 24.0);
                Opacity::new(part, Transform::translation(below, picture.clone())).into()
            });
            KeyedSubtree::new(ValueKey::new(shown), coming)
        });
        let picture = Container::new()
            .height(self.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(ClipRRect::new(
                theme.radius * 1.5,
                Stack::new(picture).alignment(Alignment::CENTER),
            ));
        let row =
            Row::new([Expanded::new(steps).flex(2), Expanded::new(picture).flex(3)]).spacing(16.0);
        let (enter, leave) = (local.running.clone(), local.running.clone());
        let row = MouseRegion::new(row)
            .on_enter(move |_| {
                enter.set(false);
            })
            .on_exit(move |_| {
                leave.set(true);
            });
        Semantics::new(row)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<FeatureCarousel> for Widget {
    fn from(value: FeatureCarousel) -> Self {
        let local = || Local {
            shown: Signal::new(0),
            running: Signal::new(true),
        };
        Self::with_mounted_value(local, move |local, _| {
            let (own, state) = (value.clone(), local.clone());
            let shown = Builder::new(move |context| own.build(&state, &Theme::of(context)));
            let (next, count) = (local.shown.clone(), value.features.len().max(1));
            let tick = move || next.update(|shown| *shown = (*shown + 1) % count);
            every(value.period, local.running.clone(), tick, shown)
        })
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
