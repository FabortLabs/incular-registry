//! One thing that is planned, with notes that can be changed.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        icon::{Glyph, icon},
        marks::{Mark, mark},
        textarea::Textarea,
        theme::Theme,
    },
    tile::{Shape, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Event {
    day: String,
    title: String,
    time: String,
    place: String,
    notes: Signal<String>,
    on_save: Rc<dyn Fn(String)>,
}

impl Event {
    /// `on_save` gets the new notes, which `notes` then holds, too.
    #[must_use]
    pub fn new(
        day: impl Into<String>,
        title: impl Into<String>,
        time: impl Into<String>,
        place: impl Into<String>,
        notes: Signal<String>,
        on_save: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            day: day.into(),
            title: title.into(),
            time: time.into(),
            place: place.into(),
            notes,
            on_save: Rc::new(on_save),
        }
    }

    fn toggle(&self, local: &Local) -> Widget {
        let editing = local.editing.get();
        let (signal, text) = (local.editing.clone(), local.text.clone());
        let (notes, on_save) = (self.notes.clone(), Rc::clone(&self.on_save));
        Button::new(if editing { "Save" } else { "Edit" })
            .leading(move |color| {
                if editing {
                    icon(Glyph::Check, 14.0, color)
                } else {
                    mark(Mark::Pencil, 14.0, color)
                }
            })
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                if editing {
                    let words = text.text();
                    notes.set(words.clone());
                    on_save(words);
                } else {
                    text.set_text(notes.get_untracked());
                }
                signal.set(!editing);
            })
            .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let day = Theme::title(theme.destructive_text());
        let head = Row::new([
            Widget::from(Expanded::new(Text::new(self.day.clone()).style(day))),
            self.toggle(local),
        ]);
        let title = Text::new(self.title.clone()).style(Theme::title(theme.card_foreground));
        let gray = theme.muted_foreground;
        let row = |name: &str, text: &str| -> Widget {
            let name = Text::new(name).style(Theme::text(gray));
            let text = Text::new(text).style(Theme::text(theme.card_foreground));
            Row::new([
                Widget::from(SizedBox::new().width(52.0).child(name)),
                Expanded::new(text).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
            .into()
        };
        let notes = if local.editing.get() {
            Textarea::new("Notes", local.text.clone())
                .lines(5, 5)
                .into()
        } else {
            row("Notes", &self.notes.get())
        };
        let parts = [
            head.into(),
            title.into(),
            row("When", &self.time),
            row("Where", &self.place),
            notes,
        ];
        let content = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(14.0);
        tile(theme, Shape::Large, SingleChildScrollView::new(content))
    }
}

struct Local {
    editing: Signal<bool>,
    text: TextEditingController,
}

impl From<Event> for Widget {
    fn from(value: Event) -> Self {
        let local = || Local {
            editing: Signal::new(false),
            text: TextEditingController::new(),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
