# Family drawer

A drawer with several views, which grows and shrinks as you go from one to the other.

```sh
cargo incular add cult/family_drawer
```

- Works with incular 0.1.6
- Also adds: button, drawer, icon, motionprimitives/transition_panel

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    cult::family_drawer::FamilyDrawer, theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

fn stacked(parts: impl IntoIterator<Item = Widget>) -> Widget {
    Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0)
        .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let press = open.clone();
    let button = Button::new("Wallet").on_press(move || {
        press.set(true);
    });
    let drawer = FamilyDrawer::new("Wallet", open)
        .view(|views| {
            let (key, remove) = (views.clone(), views.clone());
            stacked([
                Button::new("Show the private key")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || key.show(1))
                    .into(),
                Button::new("Remove the wallet")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || remove.show(2))
                    .into(),
            ])
        })
        .view(|_| {
            text("Whoever has the key has the wallet. Nobody who helps you will ever ask for it.")
        })
        .view(|views| {
            let views = views.clone();
            stacked([
                text("You can add it again with its key."),
                Button::new("Remove")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || views.close())
                    .into(),
            ])
        });
    Stack::new([Widget::from(button), drawer.into()]).into()
}
```

## ui/cult/family_drawer.rs

```rust
//! A drawer with several views, which grows and shrinks as you go from one to
//! the other.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawer::Drawer,
    icon::{Glyph, icon},
    motionprimitives::transition_panel::TransitionPanel,
};
use incular::prelude::*;
use std::rc::Rc;

type View = Rc<dyn Fn(&DrawerViews) -> Widget>;

/// Goes from view to view of a [`FamilyDrawer`].
#[derive(Clone)]
pub struct DrawerViews {
    view: Signal<usize>,
    open: Signal<bool>,
}

impl DrawerViews {
    /// Shows the view with this number, counted from 0.
    pub fn show(&self, view: usize) {
        self.view.set(view);
    }

    pub fn close(&self) {
        self.open.set(false);
    }
}

/// It opens with the first view. The others have a button back to it.
#[derive(Clone)]
pub struct FamilyDrawer {
    title: String,
    open: Signal<bool>,
    views: Vec<View>,
}

impl FamilyDrawer {
    #[must_use]
    pub fn new(title: impl Into<String>, open: Signal<bool>) -> Self {
        Self {
            title: title.into(),
            open,
            views: Vec::new(),
        }
    }

    #[must_use]
    pub fn view(mut self, view: impl Fn(&DrawerViews) -> Widget + 'static) -> Self {
        self.views.push(Rc::new(view));
        self
    }
}

impl From<FamilyDrawer> for Widget {
    fn from(value: FamilyDrawer) -> Self {
        let (views, open): (Rc<[View]>, _) = (value.views.into(), value.open.clone());
        Drawer::new(value.title, value.open, move |_| {
            let (views, open) = (views.clone(), open.clone());
            // Opening it again starts with the first view.
            Self::with_mounted_value(
                || Signal::new(0),
                move |view, _| {
                    let handle = DrawerViews {
                        view: view.clone(),
                        open: open.clone(),
                    };
                    let views = views.clone();
                    TransitionPanel::new(view.clone(), move |index| {
                        let shown = views.get(index).map(|view| view(&handle));
                        let shown = shown.unwrap_or_else(|| SizedBox::shrink().into());
                        if index == 0 {
                            return shown;
                        }
                        let back = handle.clone();
                        let back = Button::new("Back")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .leading(|color| icon(Glyph::ChevronLeft, 14.0, color))
                            .on_press(move || back.show(0));
                        let back = Align::new(Alignment::CENTER_LEFT, back).height_factor(1.0);
                        Column::new([back.into(), shown])
                            .main_axis_size(MainAxisSize::Min)
                            .cross_axis_alignment(CrossAxisAlignment::Stretch)
                            .spacing(8.0)
                            .into()
                    })
                    .into()
                },
            )
        })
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
