//! A window around a page: its address, and buttons to load and open it.

use super::super::{
    button::{Button, ButtonVariant},
    marks::{Mark, mark},
    spinner::Spinner,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// Shows whatever you put into it. It loads nothing itself.
#[derive(Clone)]
pub struct PageFrame {
    address: String,
    page: Widget,
    loading: bool,
    on_reload: Option<Rc<dyn Fn()>>,
    on_open: Option<Rc<dyn Fn()>>,
}

impl PageFrame {
    #[must_use]
    pub fn new(address: impl Into<String>, page: impl Into<Widget>) -> Self {
        Self {
            address: address.into(),
            page: page.into(),
            loading: false,
            on_reload: None,
            on_open: None,
        }
    }

    /// Shows a wheel in place of the page.
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Adds a button that loads the page again.
    #[must_use]
    pub fn on_reload(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_reload = Some(Rc::new(callback));
        self
    }

    /// Adds a button that opens the page outside.
    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let button = |label: &str, sign: Mark, action: &Rc<dyn Fn()>| {
            let action = Rc::clone(action);
            Button::icon(label, move |color| mark(sign, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || action())
                .into()
        };
        let reload = self.on_reload.as_ref();
        let reload = reload.map(|action| button("Load again", Mark::Retry, action));
        let open = self.on_open.as_ref();
        let open = open.map(|action| button("Open outside", Mark::ArrowRight, action));
        let address = Text::new(self.address.clone())
            .style(Theme::small(theme.muted_foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
            .align(TextAlign::Center);
        let address = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(address);
        let address: Widget = Expanded::new(address).into();
        let bar = reload.into_iter().chain([address]).chain(open);
        let bar = Padding::new(EdgeInsets::all(6.0), Row::new(bar).spacing(6.0));
        let page = if self.loading {
            Center::new(Spinner::new("Loading").size(24.0)).into()
        } else {
            self.page.clone()
        };
        let line = Container::new().height(1.0).color(theme.border);
        let window = Column::new([Widget::from(bar), line.into(), Expanded::new(page).into()])
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        let window = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(ClipRRect::new(theme.radius * 1.5, window));
        Semantics::new(window)
            .role(SemanticRole::Group)
            .label(self.address.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<PageFrame> for Widget {
    fn from(value: PageFrame) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
