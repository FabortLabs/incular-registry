# Image trail

Pictures that appear along the way of the pointer.

```sh
cargo incular add fancy/image_trail
```

- Works with incular 0.1.6
- Also adds: fancy/trail

## Usage

```rust
use crate::ui::{fancy::image_trail::ImageTrail, theme::{Theme, hex}};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    let cards = [0x00fb_7185, 0x0038_bdf8, 0x00a3_e635, 0x00fb_bf24];
    let cards = cards.map(|color| {
        Container::new().width(72.0).height(96.0).decoration(
            BoxDecoration::new()
                .color(hex(color))
                .border_radius(BorderRadius::circular(10.0))
                .box_shadow(Theme::elevation()),
        )
    });
    let area = Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        Container::new()
            .width(400.0)
            .height(240.0)
            .alignment(Alignment::CENTER)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(Text::new("Wander about").style(Theme::text(theme.muted_foreground)))
            .into()
    });
    ImageTrail::new(area, cards).into()
}
```

## ui/fancy/image_trail.rs

```rust
//! Pictures that appear along the way of the pointer.

use super::trail::trail;
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// They come in turn, and each is gone after a second.
#[derive(Clone)]
pub struct ImageTrail {
    area: Widget,
    pictures: Rc<[Widget]>,
    apart: f32,
    life: Duration,
}

impl ImageTrail {
    #[must_use]
    pub fn new(
        area: impl Into<Widget>,
        pictures: impl IntoIterator<Item = impl Into<Widget>>,
    ) -> Self {
        Self {
            area: area.into(),
            pictures: pictures.into_iter().map(Into::into).collect(),
            apart: 60.0,
            life: Duration::from_secs(1),
        }
    }

    /// How far the pointer goes between two pictures. Defaults to 60.
    #[must_use]
    pub fn apart(mut self, distance: f32) -> Self {
        self.apart = distance;
        self
    }

    /// How long a picture is there. Defaults to 1 second.
    #[must_use]
    pub fn life(mut self, life: Duration) -> Self {
        self.life = life;
        self
    }
}

impl From<ImageTrail> for Widget {
    fn from(value: ImageTrail) -> Self {
        let (pictures, apart) = (value.pictures, value.apart);
        trail(
            value.area,
            value.life,
            move |last, at| {
                let far = last.is_none_or(|last| (at.x - last.x).hypot(at.y - last.y) >= apart);
                far.then_some(at)
            },
            move |number, phase| {
                let turn = usize::try_from(number).unwrap_or_default();
                let picture = pictures.get(turn % pictures.len().max(1)).cloned();
                // Quickly in, a while there, and slowly out.
                let grown = Curve::EaseOutBack.transform((phase * 5.0).min(1.0));
                let light = ((1.0 - phase) * 3.0).min(1.0);
                let picture = picture.unwrap_or_else(|| SizedBox::shrink().into());
                let picture = Transform::scale(grown.max(0.01), Opacity::new(light, picture));
                FractionalTranslation::new(Offset::new(-0.5, -0.5), picture).into()
            },
        )
    }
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
