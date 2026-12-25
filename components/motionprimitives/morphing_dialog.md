# Morphing dialog

A card that grows out of its place into a dialog.

```sh
cargo incular add motionprimitives/morphing_dialog
```

- Works with incular 0.1.6
- Also adds: button, icon, modal, motion, pressable, theme

## Usage

```rust
use crate::ui::{motionprimitives::morphing_dialog::MorphingDialog, theme::{Theme, hex}};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*, widgets::BuildContext,
};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(false),
        |open, _| {
            MorphingDialog::new("Angle lamp", "Brass, 1960s", open.clone(), picture, || {
                Builder::new(|context: &BuildContext<'_>| {
                    Text::new(
                        "It holds any pose that you give it, and has been \
                         rewired for the bulbs of today.",
                    )
                    .style(Theme::text(Theme::of(context).muted_foreground))
                    .into()
                })
                .into()
            })
            .into()
        },
    )
}

fn picture() -> Widget {
    Container::new()
        .background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(300.0, 180.0),
            GradientStops::even(&[hex(0x00b4_5309), hex(0x00fd_e68a)]),
        ))
        .child(SizedBox::expand())
        .into()
}
```

## ui/motionprimitives/morphing_dialog.rs

```rust
//! A card that grows out of its place into a dialog.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    modal::Modal,
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct MorphingDialog {
    title: String,
    subtitle: String,
    picture: Rc<dyn Fn() -> Widget>,
    content: Rc<dyn Fn() -> Widget>,
    open: Signal<bool>,
}

impl MorphingDialog {
    /// `picture` is on the card and, larger, in the dialog. `content` is only
    /// in the dialog.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        subtitle: impl Into<String>,
        open: Signal<bool>,
        picture: impl Fn() -> Widget + 'static,
        content: impl Fn() -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            picture: Rc::new(picture),
            content: Rc::new(content),
            open,
        }
    }

    fn words(&self, theme: &Theme) -> Widget {
        Column::new([
            Text::new(self.title.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(self.subtitle.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0)
        .into()
    }

    fn card(&self) -> Widget {
        let (own, open) = (self.clone(), self.open.clone());
        Pressable::new(self.title.clone(), move |theme, state| {
            let picture = SizedBox::new()
                .width(CARD)
                .height(120.0)
                .child((own.picture)());
            let words = Padding::new(EdgeInsets::all(12.0), own.words(theme));
            let card = Column::new([Widget::from(picture), words.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start);
            let edge = if state.hovered {
                theme.input
            } else {
                theme.border
            };
            frame(theme, CARD, edge, card)
        })
        .radius(12.0)
        .on_press(move || {
            open.set(true);
        })
        .into()
    }

    fn dialog(&self, theme: &Theme, window: Size) -> Widget {
        let width = 420.0_f32.min(window.width - 32.0);
        let open = self.open.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Secondary)
            .on_press(move || {
                open.set(false);
            });
        let (own, theme) = (self.clone(), *theme);
        let content = (self.content)();
        glide(0.0, 1.0, Duration::from_millis(300), move |grown: f32| {
            let part = |small: f32, large: f32| (large - small).mul_add(grown, small);
            let picture = Stack::new([
                Widget::from(Positioned::fill((own.picture)())),
                Positioned::new(close.clone()).right(8.0).top(8.0).into(),
            ]);
            let picture = SizedBox::new()
                .width(width)
                .height(part(120.0, 180.0))
                .child(picture);
            let words = Padding::new(EdgeInsets::all(16.0), own.words(&theme));
            // What the card does not have comes in below.
            let more = Container::new()
                .padding(EdgeInsets::only(16.0, 0.0, 16.0, 16.0))
                .child(Opacity::new(grown, content.clone()));
            let all = Column::new([Widget::from(picture), words.into(), more.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start);
            frame(&theme, part(CARD, width), theme.border, all)
        })
    }
}

/// The width of the card.
const CARD: f32 = 220.0;

fn frame(theme: &Theme, width: f32, edge: Color, child: impl Into<Widget>) -> Widget {
    let radius = BorderRadius::circular(12.0);
    Container::new()
        .width(width)
        .clip_behavior(Clip::AntiAlias)
        .decoration(
            BoxDecoration::new()
                .color(theme.card)
                .border_radius(radius)
                .box_shadow(Theme::elevation()),
        )
        .foreground_decoration(
            BoxDecoration::new()
                .border(Border::new(1.0, edge))
                .border_radius(radius),
        )
        .child(child)
        .into()
}

impl From<MorphingDialog> for Widget {
    fn from(value: MorphingDialog) -> Self {
        let (title, open) = (value.title.clone(), value.open.clone());
        let card = value.card();
        let dialog = Modal::new(title, open, move |context, window| {
            value.dialog(&Theme::of(context), window)
        });
        Stack::new([card, dialog.into()]).into()
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
