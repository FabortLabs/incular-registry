# Sheet

A panel that covers one edge of the window, for a task or details beside the page.

```sh
cargo incular add sheet
```

- Works with incular 0.1.6
- Also adds: button, focus_panel, icon, modal, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    input::Input, sheet::Sheet,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, save) = (open.clone(), open.clone());
    let name = TextEditingController::with_text("Ada Lovelace");
    let sheet = Sheet::new("Edit profile", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Others see this name.")
    .extent(300.0)
    .actions(move || {
        let save = save.clone();
        vec![
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    });
    Row::new([
        Widget::from(
            Button::new("Edit profile")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        sheet.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## Examples

### Sides

From any edge of the window.

```rust
use crate::ui::{
    badge::Badge, button::{Button, ButtonVariant},
    sheet::{Sheet, SheetSide},
};
use incular::prelude::*;

pub fn sides() -> Widget {
    let sheet =
        |label: &str, side| {
            let open = Signal::new(false);
            let show = open.clone();
            let sheet = Sheet::new(label, open, |_| Badge::new("From this side").into())
                .side(side)
                .extent(180.0);
            Row::new([
                Widget::from(Button::new(label).variant(ButtonVariant::Outline).on_press(
                    move || {
                        show.set(true);
                    },
                )),
                sheet.into(),
            ])
            .main_axis_size(MainAxisSize::Min)
        };
    Wrap::new([
        sheet("Start", SheetSide::Start),
        sheet("End", SheetSide::End),
        sheet("Top", SheetSide::Top),
        sheet("Bottom", SheetSide::Bottom),
    ])
    .spacing(12.0)
    .run_spacing(12.0)
    .into()
}
```

## ui/sheet.rs

```rust
//! A panel that covers one edge of the window, for a task or details beside
//! the page.

use super::{
    button::{Button, ButtonVariant},
    focus_panel::focused_last,
    icon::{Glyph, icon},
    modal::{Modal, footer, heading, stacked},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// The edge a [`Sheet`] is attached to.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SheetSide {
    /// The left, or the right in right-to-left text.
    Start,
    /// The right, or the left in right-to-left text.
    #[default]
    End,
    Top,
    Bottom,
}

type Content = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// A modal panel at an edge of the window, bound to a signal you own.
///
/// Put it anywhere in the tree: it takes no space, and covers the window
/// while the signal is true. Escape, a click outside and its close button
/// close it.
#[derive(Clone)]
pub struct Sheet {
    title: String,
    open: Signal<bool>,
    description: Option<String>,
    content: Content,
    actions: Option<Rc<dyn Fn() -> Vec<Widget>>>,
    side: SheetSide,
    extent: f32,
}

impl Sheet {
    /// `content` is built when the sheet opens, and scrolls when it is taller
    /// than the sheet.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            description: None,
            content: Rc::new(content),
            actions: None,
            side: SheetSide::default(),
            extent: 360.0,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Buttons at the bottom.
    #[must_use]
    pub fn actions(mut self, actions: impl Fn() -> Vec<Widget> + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    #[must_use]
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// The width of a sheet at the start or end, or the height of one at the
    /// top or bottom. It never covers the whole window.
    #[must_use]
    pub fn extent(mut self, extent: f32) -> Self {
        self.extent = extent;
        self
    }

    fn panel(&self, context: &BuildContext<'_>, window: Size) -> Widget {
        /// How much of the page stays visible, to click on to close.
        const REST: f32 = 48.0;
        let theme = Theme::of(context);
        let (width, height) = match self.side {
            SheetSide::Start | SheetSide::End => {
                (self.extent.min(window.width - REST).max(0.0), window.height)
            }
            SheetSide::Top | SheetSide::Bottom => {
                (window.width, self.extent.min(window.height - REST).max(0.0))
            }
        };
        let mut sections = vec![
            heading(&theme, &self.title, self.description.as_deref()),
            Expanded::new(SingleChildScrollView::new((self.content)(context))).into(),
        ];
        sections.extend(self.actions.as_ref().map(|actions| footer(actions())));
        let body = Container::new()
            .width(width)
            .height(height)
            .padding(EdgeInsets::all(24.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.popover)
                    .border(Border::new(1.0, theme.border))
                    .box_shadow(Theme::elevation()),
            )
            .child(stacked(sections, 20.0));
        let open = self.open.clone();
        let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || {
                open.set(false);
            });
        Stack::new([
            Widget::from(body),
            Positioned::new(focused_last(close.into_pressable()))
                .top(12.0)
                .right(12.0)
                .into(),
        ])
        .into()
    }
}

impl From<Sheet> for Widget {
    fn from(value: Sheet) -> Self {
        Builder::new(move |context| {
            let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
            let alignment = match value.side {
                SheetSide::Top => Alignment::TOP_CENTER,
                SheetSide::Bottom => Alignment::BOTTOM_CENTER,
                SheetSide::Start if !rtl => Alignment::CENTER_LEFT,
                SheetSide::End if rtl => Alignment::CENTER_LEFT,
                SheetSide::Start | SheetSide::End => Alignment::CENTER_RIGHT,
            };
            let sheet = value.clone();
            Modal::new(
                value.title.clone(),
                value.open.clone(),
                move |context, window| sheet.panel(context, window),
            )
            .alignment(alignment)
            .into()
        })
        .into()
    }
}
```
