//! A model in three dimensions that changes as it is asked to.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        input::Input,
        marks::{Mark, mark},
        theme::Theme,
    },
    turned_model::{ModelSpec, TurnedModel, stl},
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// Give the words to a language model, and what it answers to the studio, as
/// a new `spec`.
#[derive(Clone)]
pub struct ModelStudio {
    said: String,
    spec: Option<ModelSpec>,
    on_prompt: Rc<dyn Fn(String)>,
    on_export: Option<Rc<dyn Fn(Vec<u8>)>>,
    suggestions: Vec<String>,
    note: Option<String>,
    busy: bool,
}

impl ModelStudio {
    /// `said` is what was asked for last. There is no `spec` until the first
    /// answer.
    #[must_use]
    pub fn new(
        said: impl Into<String>,
        spec: Option<ModelSpec>,
        on_prompt: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            said: said.into(),
            spec,
            on_prompt: Rc::new(on_prompt),
            on_export: None,
            suggestions: Vec::new(),
            note: None,
            busy: false,
        }
    }

    /// Adds a button that makes a file for a 3D printer.
    #[must_use]
    pub fn on_export(mut self, callback: impl Fn(Vec<u8>) + 'static) -> Self {
        self.on_export = Some(Rc::new(callback));
        self
    }

    #[must_use]
    pub fn suggestions(mut self, suggestions: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.suggestions = suggestions.into_iter().map(Into::into).collect();
        self
    }

    /// Says what went wrong with the last prompt.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Nothing can be asked for while it is.
    #[must_use]
    pub const fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    fn send(&self, text: &TextEditingController) {
        let words = text.text().trim().to_owned();
        if self.ready() && !words.is_empty() {
            text.clear();
            (self.on_prompt)(words);
        }
    }

    const fn ready(&self) -> bool {
        self.spec.is_some() && !self.busy
    }

    fn stage(&self, theme: &Theme) -> Widget {
        let model: Widget = self.spec.clone().map_or_else(
            || {
                let words = Text::new("Making a model…").style(Theme::text(theme.muted_foreground));
                Center::new(Semantics::new(words).live_region(true)).into()
            },
            |spec| TurnedModel::new(self.said.clone(), spec).ruler(true).into(),
        );
        let export = self.on_export.clone().zip(self.spec.clone());
        let export: Option<Widget> = export.map(|(on_export, spec)| {
            let button = Button::new("STL")
                .leading(|color| mark(Mark::ArrowDown, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_press(move || on_export(stl(&spec)));
            Positioned::new(button).left(12.0).top(12.0).into()
        });
        let layers = std::iter::once(Positioned::fill(model).into()).chain(export);
        SizedBox::new()
            .height(330.0)
            .child(Stack::new(layers))
            .into()
    }

    fn build(&self, text: &TextEditingController, theme: &Theme) -> Widget {
        let said = Container::new()
            .padding(EdgeInsets::symmetric(14.0, 8.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(18.0)),
            )
            .child(Text::new(self.said.clone()).style(Theme::text(theme.foreground)));
        let said = Align::new(
            Alignment::CENTER_RIGHT,
            KeyedSubtree::new(ValueKey::new(self.said.clone()), said),
        )
        .height_factor(1.0);
        let chips = self.suggestions.iter().map(|words| {
            let (on_prompt, prompt) = (self.on_prompt.clone(), words.clone());
            Button::new(words.clone())
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .enabled(self.ready())
                .on_press(move || on_prompt(prompt.clone()))
        });
        let chips = Wrap::new(chips).spacing(6.0).run_spacing(6.0);
        let (submit, press) = (self.clone(), self.clone());
        let (typed, sent) = (text.clone(), text.clone());
        let field = Input::new("Change the model", text.clone())
            .placeholder("Change anything")
            .on_submit(move |_| submit.send(&typed));
        let send = Button::icon("Send", |color| mark(Mark::ArrowUp, 16.0, color))
            .enabled(self.ready())
            .on_press(move || press.send(&sent));
        let field = Row::new([Widget::from(Expanded::new(field)), send.into()]).spacing(8.0);
        let note = self.note.as_ref().map(|note| {
            let note = Text::new(note.clone()).style(Theme::small(theme.muted_foreground));
            Semantics::new(note).live_region(true).into()
        });
        let below = Column::new(
            std::iter::once(Widget::from(chips))
                .chain(note)
                .chain([field.into()]),
        )
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(10.0);
        let below = Padding::new(EdgeInsets::only(12.0, 0.0, 12.0, 12.0), below);
        let card = Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 2.0)),
            )
            .child(
                Column::new([self.stage(theme), below.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch),
            );
        Column::new([Widget::from(said), card.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0)
            .into()
    }
}

impl From<ModelStudio> for Widget {
    fn from(value: ModelStudio) -> Self {
        Self::with_mounted_value(TextEditingController::new, move |text, context| {
            value.build(text, &Theme::of(context))
        })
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
