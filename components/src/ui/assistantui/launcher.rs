//! A button in a corner of the app that opens its assistant.

use super::super::{
    button::{Button, ButtonVariant},
    drawing::{drawing, stroke},
    popover::Popover,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{Clip, ExcludeSemantics},
};
use std::rc::Rc;

/// Put it where it belongs, such as at the bottom right of a `Stack`.
#[derive(Clone)]
pub struct Launcher {
    greeting: String,
    prompts: Rc<[String]>,
    unread: u16,
    on_ask: Rc<dyn Fn(String)>,
}

impl Launcher {
    /// `on_ask` gets the prompt that was chosen.
    #[must_use]
    pub fn new(
        greeting: impl Into<String>,
        prompts: impl IntoIterator<Item = impl Into<String>>,
        on_ask: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            greeting: greeting.into(),
            prompts: prompts.into_iter().map(Into::into).collect(),
            unread: 0,
            on_ask: Rc::new(on_ask),
        }
    }

    /// How many answers were not seen yet.
    #[must_use]
    pub const fn unread(mut self, unread: u16) -> Self {
        self.unread = unread;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let label = match self.unread {
            0 => "Open the assistant".to_owned(),
            unread => format!("Open the assistant, {unread} unread"),
        };
        let trigger = Button::icon(label, |color| {
            drawing(Size::new(20.0, 20.0), color, |color, canvas, size| {
                bubble(*color, canvas, size);
            })
        })
        .variant(ButtonVariant::Primary);
        let value = self.clone();
        let popover = Popover::new(trigger, move |context, handle| {
            let theme = Theme::of(context);
            let greeting: Widget = Text::new(value.greeting.clone())
                .style(Theme::title(theme.popover_foreground))
                .into();
            let prompts = value.prompts.iter().map(|prompt| {
                let (handle, prompt) = (handle.clone(), prompt.clone());
                let on_ask = Rc::clone(&value.on_ask);
                Button::new(prompt.clone())
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        handle.close();
                        on_ask(prompt.clone());
                    })
                    .into()
            });
            let parts = Column::new(std::iter::once(greeting).chain(prompts))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(10.0);
            SizedBox::new().width(280.0).child(parts).into()
        });
        let badge: Option<Widget> = (self.unread > 0).then(|| {
            let count = Text::new(self.unread.to_string()).style(
                Theme::small(Color::WHITE)
                    .font_size(11.0)
                    .line_height(Some(1.0)),
            );
            let count = Container::new()
                .width(18.0)
                .height(18.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.destructive)
                        .border_radius(BorderRadius::circular(9.0)),
                )
                .child(count);
            let count = IgnorePointer::new(ExcludeSemantics::new(count));
            Positioned::new(count).right(-6.0).top(-6.0).into()
        });
        Stack::new(std::iter::once(popover.into()).chain(badge))
            .clip_behavior(Clip::None)
            .into()
    }
}

/// A speech bubble with three dots.
fn bubble(color: Color, canvas: &mut Canvas, size: Size) {
    let at = |x: f32, y: f32| Offset::new(x * size.width, y * size.height);
    let mut path = Path::builder();
    path.move_to(at(0.2, 0.12));
    for [side, corner, end] in [
        [at(0.8, 0.12), at(0.92, 0.12), at(0.92, 0.24)],
        [at(0.92, 0.6), at(0.92, 0.72), at(0.8, 0.72)],
    ] {
        path.line_to(side);
        path.quadratic_to(corner, end);
    }
    for tail in [at(0.46, 0.72), at(0.24, 0.92), at(0.24, 0.72)] {
        path.line_to(tail);
    }
    path.line_to(at(0.2, 0.72));
    path.quadratic_to(at(0.08, 0.72), at(0.08, 0.6));
    path.line_to(at(0.08, 0.24));
    path.quadratic_to(at(0.08, 0.12), at(0.2, 0.12));
    path.close();
    let line = stroke(color, 1.6);
    canvas.draw_path(path.build().into(), &line, FillRule::NonZero);
    for x in [0.32, 0.5, 0.68] {
        canvas.draw_circle(at(x, 0.42), 1.1, &Paint::new().color(color));
    }
}

impl From<Launcher> for Widget {
    fn from(value: Launcher) -> Self {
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
