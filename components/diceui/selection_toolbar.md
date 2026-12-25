# Selection toolbar

Actions that appear over text when it is selected.

```sh
cargo incular add diceui/selection_toolbar
```

- Works with incular 0.1.6
- Also adds: button, theme

## Usage

```rust
use crate::ui::{
    diceui::selection_toolbar::{SelectionAction, SelectionToolbar},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let done = Signal::new(String::new());
    let action = |name: &'static str| {
        let done = done.clone();
        SelectionAction::new(name, move |text| {
            done.set(format!("{name}: {text}"));
        })
    };
    let actions = [action("Quote"), action("Comment"), action("Translate")];
    let text = Builder::new(|context| {
        let text = "The Analytical Engine has no pretensions whatever to originate anything. \
                    It can do whatever we know how to order it to perform.";
        let style = Theme::text(Theme::of(context).foreground);
        Text::new(text).style(style).into()
    });
    let result = Builder::new(move |context| {
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(done.get()).style(style).into()
    });
    let toolbar = SelectionToolbar::new(
        Padding::new(EdgeInsets::only(0.0, 48.0, 0.0, 0.0), text),
        actions,
    );
    let parts = [Widget::from(toolbar), result.into()];
    let parts = Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0);
    SizedBox::new().width(360.0).child(parts).into()
}
```

## ui/diceui/selection_toolbar.rs

```rust
//! Actions that appear over text when it is selected.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    theme::Theme,
};
use incular::{
    animation::add_post_frame_callback,
    prelude::*,
    widgets::{HitTestBehavior, SelectionAreaController},
};
use std::rc::Rc;

/// Something to do with the selected text.
#[derive(Clone)]
pub struct SelectionAction {
    label: String,
    on_press: Rc<dyn Fn(String)>,
}

impl SelectionAction {
    #[must_use]
    pub fn new(label: impl Into<String>, on_press: impl Fn(String) + 'static) -> Self {
        Self {
            label: label.into(),
            on_press: Rc::new(on_press),
        }
    }
}

/// Makes the text in its child selectable, with the actions over what is
/// selected. They go once one is pressed, until something else is selected.
#[derive(Clone)]
pub struct SelectionToolbar {
    child: Widget,
    actions: Rc<[SelectionAction]>,
}

/// What is selected, and where in the child.
#[derive(Clone, Debug, Default, PartialEq)]
struct Selected {
    text: String,
    at: Rect,
}

#[derive(Clone)]
struct Local {
    area: SelectionAreaController,
    selected: Signal<Selected>,
}

impl Local {
    fn new() -> Self {
        let local = Self {
            area: SelectionAreaController::new(),
            selected: Signal::new(Selected::default()),
        };
        let (area, selected) = (local.area.clone(), local.selected.clone());
        local.area.add_listener(move || {
            // The selection can change while the page is laid out.
            let (area, selected) = (area.clone(), selected.clone());
            add_post_frame_callback(move |_| {
                let rects = area.selection_geometry().selection_rects;
                let at = rects.first().copied().unwrap_or_default();
                let text = area.selected_text();
                selected.set(Selected { text, at });
            });
        });
        local
    }
}

/// Puts the bar over this part of the text.
#[derive(Clone, Copy, PartialEq)]
struct Place(Rect);

impl SingleChildLayoutDelegate for Place {
    fn get_constraints_for_child(&self, room: Constraints) -> Constraints {
        room.loosen()
    }

    /// Under the part where there is no room over it, and never past an edge.
    fn get_position_for_child(&self, room: Size, bar: Size) -> Offset {
        /// The space between the bar and the text.
        const GAP: f32 = 8.0;
        let Rect { origin, size } = self.0;
        let over = origin.y - GAP - bar.height;
        let y = if over < 0.0 {
            origin.y + size.height + GAP
        } else {
            over
        };
        let most = (room.width - bar.width).max(0.0);
        Offset::new(origin.x.clamp(0.0, most), y)
    }

    fn should_relayout(&self, old: &Self) -> bool {
        self != old
    }
}

impl SelectionToolbar {
    #[must_use]
    pub fn new(
        child: impl Into<Widget>,
        actions: impl IntoIterator<Item = SelectionAction>,
    ) -> Self {
        Self {
            child: child.into(),
            actions: actions.into_iter().collect(),
        }
    }

    fn bar(&self, local: &Local, theme: &Theme) -> Widget {
        let actions = self.actions.iter().map(|action| {
            let (local, press) = (local.clone(), action.on_press.clone());
            Button::new(action.label.clone())
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    press(local.area.selected_text());
                    // The bar goes; the text stays selected.
                    local.selected.set(Selected::default());
                })
        });
        let row = Row::new(actions.collect::<Vec<Button>>()).main_axis_size(MainAxisSize::Min);
        let bar = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(theme.popover_decoration())
            .child(row);
        Listener::new(bar).behavior(HitTestBehavior::Opaque).into()
    }
}

impl From<SelectionToolbar> for Widget {
    fn from(value: SelectionToolbar) -> Self {
        Self::with_mounted_value(Local::new, move |local, context| {
            let theme = Theme::of(context);
            let area = Self::selection_area(local.area.clone(), value.child.clone());
            let (own, local) = (value.clone(), local.clone());
            // Its own part of the tree, so that the text stays as it is.
            let bar = Builder::new(move |_| {
                let selected = local.selected.get();
                if selected.text.is_empty() {
                    return SizedBox::shrink().into();
                }
                let place = Place(selected.at);
                CustomSingleChildLayout::new(place, own.bar(&local, &theme)).into()
            });
            Stack::new([area, Positioned::fill(bar).into()]).into()
        })
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
