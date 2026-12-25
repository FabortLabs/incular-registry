# Connect app

Asks to connect another app, with what may be done there.

```sh
cargo incular add kokonutui/connect_app
```

- Works with incular 0.1.6
- Also adds: button, card, marks, spinner, switch, theme

## Usage

```rust
use crate::ui::{
    kokonutui::connect_app::{ConnectApp, ConnectState, Permission},
    theme::{Theme, hex},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn logo() -> Widget {
    let letter = Text::new("K").style(Theme::label(Color::WHITE));
    Container::new()
        .width(36.0)
        .height(36.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(hex(0x0043_38ca))
                .border_radius(BorderRadius::circular(8.0)),
        )
        .child(letter)
        .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new(ConnectState::Asking),
                Signal::new(false),
                [Signal::new(true), Signal::new(false)],
            )
        },
        |(state, busy, [write, delete]), _| {
            let (ask, start) = (state.clone(), busy.clone());
            let permissions = [
                Permission::needed("See your calendars"),
                Permission::optional("Add events", write.clone()),
                Permission::optional("Delete events", delete.clone()),
            ];
            let card = ConnectApp::new("Kalender", logo(), permissions, move || {
                ask.set(ConnectState::Connecting);
                start.set(true);
            });
            let card = card.state(state.get()).on_decline(|| {});
            let card = SizedBox::new().width(340.0).child(card);
            // Stands in for signing in there.
            let (done, stop) = (state.clone(), busy.clone());
            let tick = move || {
                stop.set(false);
                done.set(ConnectState::Connected);
            };
            every(Duration::from_millis(1500), busy.clone(), tick, card)
        },
    )
}
```

## ui/kokonutui/connect_app.rs

```rust
//! Asks to connect another app, with what may be done there.

use super::super::{
    button::{Button, ButtonVariant},
    card::Card,
    marks::{Mark, mark},
    spinner::Spinner,
    switch::Switch,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Something the app may be allowed.
#[derive(Clone)]
pub struct Permission {
    label: String,
    on: Option<Signal<bool>>,
}

impl Permission {
    /// It cannot work without this one.
    #[must_use]
    pub fn needed(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            on: None,
        }
    }

    #[must_use]
    pub fn optional(label: impl Into<String>, on: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            on: Some(on),
        }
    }
}

/// How far the connection is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ConnectState {
    #[default]
    Asking,
    Connecting,
    Connected,
}

type OnPress = Rc<dyn Fn()>;

#[derive(Clone)]
pub struct ConnectApp {
    app: String,
    logo: Widget,
    permissions: Vec<Permission>,
    state: ConnectState,
    on_connect: OnPress,
    on_decline: Option<OnPress>,
}

impl ConnectApp {
    #[must_use]
    pub fn new(
        app: impl Into<String>,
        logo: impl Into<Widget>,
        permissions: impl IntoIterator<Item = Permission>,
        on_connect: impl Fn() + 'static,
    ) -> Self {
        Self {
            app: app.into(),
            logo: logo.into(),
            permissions: permissions.into_iter().collect(),
            state: ConnectState::default(),
            on_connect: Rc::new(on_connect),
            on_decline: None,
        }
    }

    #[must_use]
    pub const fn state(mut self, state: ConnectState) -> Self {
        self.state = state;
        self
    }

    /// Adds a button to go on without the app.
    #[must_use]
    pub fn on_decline(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_decline = Some(Rc::new(callback));
        self
    }

    fn permission(&self, permission: &Permission, theme: &Theme) -> Widget {
        let label = Text::new(permission.label.clone()).style(Theme::text(theme.card_foreground));
        let asking = self.state == ConnectState::Asking;
        let needed = || {
            let needed = Text::new("Needed").style(Theme::small(theme.muted_foreground));
            Widget::from(needed)
        };
        let end = permission.on.as_ref().map_or_else(needed, |on| {
            let switch = Switch::new(permission.label.clone(), on.clone());
            switch.enabled(asking).into()
        });
        let row = Row::new([Expanded::new(label).into(), end]).spacing(12.0);
        SizedBox::new().height(32.0).child(row).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let title = match self.state {
            ConnectState::Connected => format!("{} is connected", self.app),
            _ => format!("Connect {}", self.app),
        };
        let title = Text::new(title).style(Theme::title(theme.card_foreground));
        let title = Semantics::new(title).live_region(true);
        let sign = match self.state {
            ConnectState::Asking => None,
            ConnectState::Connecting => Some(Spinner::new("Connecting").size(18.0).into()),
            ConnectState::Connected => Some(mark(Mark::Done, 20.0, theme.primary)),
        };
        let head = [self.logo.clone(), Expanded::new(title).into()];
        let head = Row::new(head.into_iter().chain(sign)).spacing(12.0);
        let mut content: Vec<Widget> = vec![head.into()];
        let rows = self.permissions.iter();
        // Once it is connected, only what was allowed.
        let rows = rows.filter(|permission| {
            self.state != ConnectState::Connected || permission.on.as_ref().is_none_or(Signal::get)
        });
        let rows = rows.map(|permission| self.permission(permission, theme));
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(4.0);
        content.push(rows.into());
        if self.state != ConnectState::Connected {
            let asking = self.state == ConnectState::Asking;
            let connect = self.on_connect.clone();
            let connect = Button::new("Connect")
                .enabled(asking)
                .on_press(move || connect());
            let decline = self.on_decline.clone().map(|decline| {
                Button::new("Not now")
                    .variant(ButtonVariant::Ghost)
                    .enabled(asking)
                    .on_press(move || decline())
            });
            let buttons = Row::new(decline.into_iter().chain(std::iter::once(connect)))
                .main_axis_alignment(MainAxisAlignment::End)
                .spacing(8.0);
            content.push(buttons.into());
        }
        let content = Column::new(content)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0);
        Card::new().child(content).into()
    }
}

impl From<ConnectApp> for Widget {
    fn from(value: ConnectApp) -> Self {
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
