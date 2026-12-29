//! Who you are about to talk to, and what it can do.

use super::super::{
    badge::{Badge, BadgeVariant},
    button::Button,
    theme::Theme,
    toolui::panel::{fact, panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone)]
pub struct AgentCard {
    name: String,
    maker: String,
    text: String,
    version: Option<String>,
    skills: Vec<(String, String)>,
    facts: Vec<(String, String)>,
    connected: Signal<bool>,
}

impl AgentCard {
    /// `maker` is who offers it. The button sets `connected`.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        maker: impl Into<String>,
        text: impl Into<String>,
        connected: Signal<bool>,
    ) -> Self {
        Self {
            name: name.into(),
            maker: maker.into(),
            text: text.into(),
            version: None,
            skills: Vec::new(),
            facts: Vec::new(),
            connected,
        }
    }

    #[must_use]
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    #[must_use]
    pub fn skill(mut self, name: impl Into<String>, text: impl Into<String>) -> Self {
        self.skills.push((name.into(), text.into()));
        self
    }

    /// Such as its model, or where it runs.
    #[must_use]
    pub fn fact(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.facts.push((name.into(), value.into()));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const FACE: f32 = 40.0;
        let gray = Theme::small(theme.muted_foreground);
        let letter = self.name.chars().take(1).collect::<String>();
        let face = Container::new()
            .width(FACE)
            .height(FACE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(letter).style(Theme::title(theme.primary_foreground)));
        let face = ExcludeSemantics::new(face);
        let version = self.version.as_ref();
        let version = version.map(|version| {
            Badge::new(version.clone())
                .variant(BadgeVariant::Outline)
                .into()
        });
        let words = stack(
            [
                Text::new(self.name.clone())
                    .style(Theme::label(theme.card_foreground))
                    .into(),
                Text::new(self.maker.clone()).style(gray.clone()).into(),
            ],
            2.0,
        );
        let head = [Widget::from(face), Expanded::new(words).into()];
        let head = Row::new(head.into_iter().chain(version)).spacing(12.0);
        let skills = self.skills.iter().map(|(name, text)| {
            stack(
                [
                    Text::new(name.clone())
                        .style(Theme::label(theme.card_foreground))
                        .into(),
                    Text::new(text.clone()).style(gray.clone()).into(),
                ],
                2.0,
            )
        });
        let facts = self
            .facts
            .iter()
            .map(|(name, value)| fact(theme, name, value));
        let (there, signal) = (self.connected.get(), self.connected.clone());
        let button = Button::new(if there { "Connected" } else { "Connect" })
            .enabled(!there)
            .on_press(move || {
                signal.set(true);
            });
        let text = Text::new(self.text.clone()).style(Theme::text(theme.muted_foreground));
        let parts = [
            head.into(),
            text.into(),
            stack(skills, 10.0),
            stack(facts, 6.0),
            button.into(),
        ];
        panel(theme, &self.name, stack(parts, 16.0))
    }
}

impl From<AgentCard> for Widget {
    fn from(value: AgentCard) -> Self {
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
