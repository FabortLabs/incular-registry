# Inline completion

A text field that shows how the text could go on, after what is written.

```sh
cargo incular add kokonutui/inline_completion
```

- Works with incular 0.1.6
- Also adds: countdown, kbd, pressable, theme

## Usage

```rust
use crate::ui::{
    kokonutui::inline_completion::{Completion, InlineCompletion},
    theme::Theme,
};
use incular::prelude::*;

/// What this one knows how to write. An app would ask a model.
const LETTER: [&str; 5] = [
    "Hi Maya,\n\n",
    "Thanks for the update on the launch timeline. ",
    "Thursday works for me, so let's move the review to 3pm. ",
    "I'll share the updated deck with the team before then. ",
    "Let me know if anything changes on your side.",
];

/// The rest of the sentence that `text` is in.
fn rest_of(text: &str) -> Option<String> {
    let letter = LETTER.concat();
    let written = letter.starts_with(text).then_some(text.len())?;
    let mut end = 0;
    for sentence in LETTER {
        end += sentence.len();
        if end > written {
            return Some(letter[written..end].to_owned());
        }
    }
    None
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let start = "Hi Maya,\n\nThanks for the update on the ";
            let completion = Completion::offering(rest_of(start).unwrap_or_default());
            (TextEditingController::with_text(start), completion)
        },
        |(text, completion), context| {
            let theme = Theme::of(context);
            let answer = completion.clone();
            let field = InlineCompletion::new(
                "Reply to Maya",
                text.clone(),
                completion.clone(),
                move |text| answer.offer(rest_of(&text).unwrap_or_default()),
            )
            .placeholder("Start with “Hi Maya,”");
            Container::new()
                .width(420.0)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius * 1.5)),
                )
                .child(field)
                .into()
        },
    )
}
```

## ui/kokonutui/inline_completion.rs

```rust
//! A text field that shows how the text could go on, after what is written.

use super::super::{countdown::pause, kbd::Kbd, pressable::Pressable, theme::Theme};
use incular::{
    controls::text_context_menu::default_text_context_menu_builder,
    prelude::*,
    text::{RichText, TextEditingValue, TextRange, TextSpan},
    widgets::{EditableText, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

/// How the text could go on, which your app puts in when it knows. Clones are
/// the same one.
#[derive(Clone)]
pub struct Completion {
    rest: Signal<String>,
}

impl Default for Completion {
    fn default() -> Self {
        Self::new()
    }
}

impl Completion {
    #[must_use]
    pub fn new() -> Self {
        Self::offering("")
    }

    /// With something to offer from the start.
    #[must_use]
    pub fn offering(rest: impl Into<String>) -> Self {
        Self {
            rest: Signal::new(rest.into()),
        }
    }

    /// Offers `rest`, with the space before it if it needs one.
    pub fn offer(&self, rest: impl Into<String>) {
        self.rest.set(rest.into());
    }

    pub fn clear(&self) {
        self.offer("");
    }

    /// What is offered now, or nothing.
    #[must_use]
    pub fn get(&self) -> String {
        self.rest.get_untracked()
    }
}

/// Tab takes all of it, the right arrow key a word, and Escape waves it off.
/// Typing the same letters keeps it.
#[derive(Clone)]
pub struct InlineCompletion {
    label: String,
    controller: TextEditingController,
    completion: Completion,
    placeholder: String,
    delay: Duration,
    on_ask: Rc<dyn Fn(String)>,
}

struct Local {
    /// The text as it was at the last change.
    before: Rc<RefCell<String>>,
    /// Goes up when there is a new text to ask about.
    asking: Signal<u32>,
    focus: FocusNode,
}

impl InlineCompletion {
    /// `on_ask` is given the text once typing pauses with the caret at its
    /// end. Answer with [`Completion::offer`], if the text is still the same.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        controller: TextEditingController,
        completion: Completion,
        on_ask: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            controller,
            completion,
            placeholder: String::new(),
            delay: Duration::from_millis(400),
            on_ask: Rc::new(on_ask),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// How long typing has to pause. Defaults to 0.4 seconds.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Typing what is offered eats into it; anything else drops it.
    fn changed(&self, local: &Local) {
        let text = self.controller.text();
        let before = local.before.replace(text.clone());
        if before == text {
            return;
        }
        let offered = self.completion.get();
        let added = text.strip_prefix(&before).filter(|added| !added.is_empty());
        let rest = added.and_then(|added| offered.strip_prefix(added));
        let rest = rest.unwrap_or_default().to_owned();
        if rest.is_empty() {
            local
                .asking
                .update(|asking| *asking = asking.wrapping_add(1));
        }
        if rest != offered {
            self.completion.offer(rest);
        }
    }

    fn accept(&self, part: &str) {
        let end = self.controller.text().len();
        let value = self.controller.value();
        self.controller
            .set_value(value.replace(TextRange { start: end, end }, part));
    }

    fn field(&self, local: &Local, theme: &Theme) -> Widget {
        let style = Theme::text(theme.foreground);
        let padding = EdgeInsets::symmetric(16.0, 12.0);
        let shown = self.shown();
        let mut spans = vec![
            TextSpan::new(self.controller.text()).style(style.clone().color(Color::TRANSPARENT)),
        ];
        // A line of its own, so that the box is never without height.
        let rest = shown.clone().unwrap_or_else(|| "\u{200b}".to_owned());
        spans.push(TextSpan::new(rest).style(style.clone().color(theme.muted_foreground)));
        let mirror = RichText::new(TextSpan::empty().style(style.clone()).children(spans));
        let mirror = Container::new()
            .padding(padding)
            .constraints(Constraints::new(0.0, f32::INFINITY, 112.0, f32::INFINITY))
            .child(Align::new(Alignment::TOP_LEFT, mirror));
        let field = EditableText::new(self.controller.clone())
            .focus_node(local.focus.clone())
            .placeholder(self.placeholder.clone())
            .placeholder_color(theme.muted_foreground)
            .style(style)
            .cursor_color(theme.foreground)
            .selection_color(theme.selection())
            .content_padding(padding)
            .platform_tap_selection(true)
            .context_menu_builder_rc(Some(default_text_context_menu_builder()))
            .multiline(true)
            .max_lines(None);
        let mut named = Semantics::new(field).label(self.label.clone());
        if let Some(shown) = &shown {
            named = named.hint(format!("Tab accepts: {}", shown.trim()));
        }
        Stack::new([
            Widget::from(ExcludeSemantics::new(mirror)),
            Positioned::fill(named).into(),
        ])
        .into()
    }

    /// What is offered, while the caret is at the end.
    fn shown(&self) -> Option<String> {
        let rest = self.completion.rest.get();
        let at_end = self.controller.with_value(is_at_end);
        (at_end && !rest.is_empty()).then_some(rest)
    }

    fn press(&self, event: &KeyboardEvent) -> bool {
        let Some(rest) = self.shown() else {
            return false;
        };
        let held = Modifiers::CONTROL | Modifiers::ALT | Modifiers::META | Modifiers::SHIFT;
        if !event.state.is_down() || event.modifiers.intersects(held) || event.is_composing {
            return false;
        }
        match event.code {
            Code::Tab => self.accept(&rest),
            Code::ArrowRight => self.accept(first_word(&rest)),
            Code::Escape => self.completion.clear(),
            _ => return false,
        }
        true
    }

    /// The same two for those without a Tab key.
    fn bar(&self, local: &Local, theme: &Theme) -> Widget {
        let there = self.shown().is_some();
        let action = |name: &str, key: &str, word: bool| {
            let (value, focus) = (self.clone(), local.focus.clone());
            let (label, key) = (name.to_owned(), key.to_owned());
            Pressable::new(name, move |theme, state| {
                let color = if state.hovered {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                let label = Text::new(label.clone()).style(Theme::small(color));
                let parts = [Kbd::new([key.as_str()]).into(), Widget::from(label)];
                Padding::new(
                    EdgeInsets::symmetric(4.0, 2.0),
                    Row::new(parts)
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(6.0),
                )
                .into()
            })
            .enabled(there)
            .skip_traversal(true)
            .on_press(move || {
                let rest = value.completion.get();
                value.accept(if word { first_word(&rest) } else { &rest });
                focus.request_focus();
            })
        };
        let dismiss = Text::new("Dismiss").style(Theme::small(theme.muted_foreground));
        let dismiss = Row::new([Kbd::new(["Esc"]).into(), Widget::from(dismiss)])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let dismiss = Padding::new(EdgeInsets::symmetric(4.0, 2.0), dismiss);
        let parts = [
            action("Accept", "Tab", false).into(),
            action("One word", "→", true).into(),
            Widget::from(ExcludeSemantics::new(dismiss)),
        ];
        let bar = Wrap::new(parts).spacing(12.0).run_spacing(4.0);
        let bar = Padding::new(EdgeInsets::only(12.0, 0.0, 12.0, 12.0), bar);
        Opacity::new(if there { 1.0 } else { 0.0 }, bar).into()
    }

    /// Nothing to see: asks when typing has paused.
    fn timer(&self, local: &Local) -> Widget {
        let asking = local.asking.get();
        let value = self.clone();
        let timer = pause(self.delay, SizedBox::shrink(), move || {
            let text = value.controller.text();
            let wanted = value.completion.get().is_empty()
                && !text.trim().is_empty()
                && value.controller.with_value(is_at_end);
            if wanted {
                (value.on_ask)(text);
            }
        });
        let timer = KeyedSubtree::new(ValueKey::new(asking), timer);
        Positioned::new(timer).left(0.0).top(0.0).into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let value = self.clone();
        let field = Focus::new(self.field(local, theme))
            .can_request_focus(false)
            .skip_traversal(true)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                if value.press(&event) {
                    KeyEventResult::Handled
                } else {
                    KeyEventResult::Ignored
                }
            });
        let all = Column::new([Widget::from(field), self.bar(local, theme)])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Stack::new([Widget::from(all), self.timer(local)]).into()
    }
}

fn is_at_end(value: &TextEditingValue) -> bool {
    let selection = value.selection;
    selection.is_collapsed() && selection.extent == value.text.len()
}

/// The next word, with the space around it.
fn first_word(rest: &str) -> &str {
    let word = rest.len() - rest.trim_start().len();
    let after = rest[word..].find(char::is_whitespace);
    let end = after.map_or(rest.len(), |after| {
        let space = rest[word + after..]
            .chars()
            .next()
            .map_or(0, char::len_utf8);
        word + after + space
    });
    &rest[..end]
}

impl From<InlineCompletion> for Widget {
    fn from(value: InlineCompletion) -> Self {
        let watched = value.clone();
        Self::with_mounted_value(
            move || {
                let local = Local {
                    before: Rc::new(RefCell::new(watched.controller.text())),
                    asking: Signal::new(0),
                    focus: FocusNode::new(),
                };
                let seen = Local {
                    before: local.before.clone(),
                    asking: local.asking.clone(),
                    focus: local.focus.clone(),
                };
                let own = watched.clone();
                let controller = &watched.controller;
                let listening = controller.observe(move |_| own.changed(&seen));
                (local, listening)
            },
            move |(local, _), context| value.build(local, &Theme::of(context)),
        )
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
