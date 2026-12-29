//! Writes formatted text, with Markdown under it.

use super::{
    super::{
        button::{Button, ButtonSize, ButtonVariant},
        input::Input,
        menu::{Menu, MenuItem},
        option_list::{ListOption, OptionList, OptionListState},
        popup::Popup,
        promptkit::markdown::Markdown,
        theme::Theme,
    },
    markup::{self, Block, Edit, Style},
};
use incular::{
    prelude::*,
    text::{TextEditingValue, TextSelection},
    widgets::BuildContext,
};
use std::ops::Range;

/// What a line can be, by the menu or by typing `/` where it begins.
const BLOCKS: [(&str, Block); 10] = [
    ("Text", Block::Text),
    ("Heading 1", Block::Heading(1)),
    ("Heading 2", Block::Heading(2)),
    ("Heading 3", Block::Heading(3)),
    ("Bullet list", Block::Bullets),
    ("Numbered list", Block::Numbers),
    ("To-do list", Block::Tasks),
    ("Quote", Block::Quote),
    ("Code block", Block::Code),
    ("Table", Block::Table),
];

/// The names of the styles, and what stands for them.
const STYLES: [(&str, &str, Style); 5] = [
    ("Bold", "B", Style::Bold),
    ("Italic", "I", Style::Italic),
    ("Strike through", "S", Style::Strike),
    ("Code", "<>", Style::Code),
    ("Link", "Link", Style::Link),
];

/// The text is Markdown, in a controller you own. Control or Command with B,
/// I, E or K styles what is selected; Enter goes on with a list.
#[derive(Clone)]
pub struct Editor {
    label: String,
    text: TextEditingController,
    placeholder: String,
    lines: (usize, usize),
}

#[derive(Clone)]
struct Local {
    popup: MenuController,
    list: OptionListState,
    /// The command that is being typed, with its slash.
    typed: Signal<Option<Range<usize>>>,
    reading: Signal<bool>,
    /// Counts the changes, so that what depends on the text is built again.
    changes: Signal<u64>,
    focus: FocusNode,
}

impl Editor {
    #[must_use]
    pub fn new(label: impl Into<String>, text: TextEditingController) -> Self {
        Self {
            label: label.into(),
            text,
            placeholder: "Write, or type / for more".to_owned(),
            lines: (8, 16),
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The height grows from `min` to `max` lines; more text scrolls.
    #[must_use]
    pub const fn lines(mut self, min: usize, max: usize) -> Self {
        self.lines = (min, max);
        self
    }

    fn put(&self, local: &Local, edit: Edit) {
        let selection = TextSelection {
            base: edit.selected.start,
            extent: edit.selected.end,
        };
        let value = TextEditingValue::new(edit.text).with_selection(selection);
        self.text.set_value(value);
        local.changes.update(|changes| *changes += 1);
        local.focus.request_focus();
    }

    fn style(&self, local: &Local, style: Style) {
        let selected = self.text.selection().range().as_range();
        self.put(local, markup::style(&self.text.text(), selected, style));
    }

    fn block(&self, local: &Local, block: Block) {
        let selected = self.text.selection().range().as_range();
        self.put(local, markup::block(&self.text.text(), &selected, block));
    }

    fn options(&self, local: &Local) -> OptionList {
        let typed = local.typed.get();
        let text = self.text.text();
        let query = typed
            .and_then(|typed| text.get(typed.start + 1..typed.end))
            .unwrap_or_default();
        let options = BLOCKS.map(|(name, block)| {
            let (own, local) = (self.clone(), local.clone());
            ListOption::new(name, move || own.take(&local, block))
        });
        OptionList::new(options, query, local.list.clone()).empty("No such command")
    }

    /// Puts a `block` in place of the command that was typed.
    fn take(&self, local: &Local, block: Block) {
        if let Some(typed) = local.typed.get_untracked() {
            let mut text = self.text.text();
            if text.get(typed.clone()).is_some() {
                let start = typed.start;
                text.replace_range(typed, "");
                self.put(local, markup::block(&text, &(start..start), block));
            }
        }
        local.typed.set(None);
        local.popup.close();
    }

    fn changed(&self, local: &Local) {
        local.changes.update(|changes| *changes += 1);
        let caret = self.text.selection().extent;
        let typed = markup::command(&self.text.text(), caret);
        if typed.is_some() {
            local.list.highlight(Some(0));
            if !local.popup.is_open() {
                local.popup.open(None);
            }
        } else if local.popup.is_open() {
            local.popup.close();
        }
        local.typed.set(typed);
    }

    /// Returns whether it used the key.
    fn key(&self, local: &Local, event: &KeyboardEvent) -> bool {
        if local.popup.is_open() {
            if event.code == Code::Escape {
                local.popup.close();
                return true;
            }
            return self.options(local).on_key(event);
        }
        if !event.state.is_down() {
            return false;
        }
        if event
            .modifiers
            .intersects(Modifiers::CONTROL | Modifiers::META)
        {
            let style = match event.code {
                Code::KeyB => Style::Bold,
                Code::KeyI => Style::Italic,
                Code::KeyE => Style::Code,
                Code::KeyK => Style::Link,
                _ => return false,
            };
            self.style(local, style);
            return true;
        }
        let selection = self.text.selection();
        let plain = event.modifiers.is_empty() && selection.is_collapsed();
        if event.code != Code::Enter || !plain {
            return false;
        }
        let edit = markup::enter(&self.text.text(), selection.extent);
        let used = edit.is_some();
        if let Some(edit) = edit {
            self.put(local, edit);
        }
        used
    }

    fn toolbar(&self, local: &Local) -> Widget {
        let reading = local.reading.get();
        let blocks = BLOCKS.map(|(name, block)| {
            let (own, local) = (self.clone(), local.clone());
            MenuItem::new(name, move || own.block(&local, block))
        });
        let button = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
        };
        let blocks = Menu::new(button("Turn into").enabled(!reading), blocks);
        let styles = STYLES.map(|(name, sign, style)| -> Widget {
            let (own, local) = (self.clone(), local.clone());
            Button::icon(name, move |color| {
                let text = Theme::label(color);
                let text = match style {
                    Style::Bold => text.font_weight(FontWeight::BOLD),
                    Style::Italic => text.font_style(FontStyle::Italic),
                    Style::Strike => text.decoration(TextDecoration::LINE_THROUGH),
                    Style::Code | Style::Link => text,
                };
                FittedBox::new(Text::new(sign).style(text))
                    .fit(BoxFit::ScaleDown)
                    .into()
            })
            .variant(ButtonVariant::Ghost)
            .enabled(!reading)
            .on_press(move || own.style(&local, style))
            .into()
        });
        let signal = local.reading.clone();
        let read = button(if reading { "Write" } else { "Read" }).on_press(move || {
            signal.set(!reading);
        });
        let left = std::iter::once(blocks.into()).chain(styles);
        let left = Wrap::new(left)
            .spacing(2.0)
            .cross_axis_alignment(WrapCrossAlignment::Center);
        let bar = Row::new([Widget::from(Expanded::new(left)), read.into()]);
        bar.into()
    }

    fn field(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let (change, keys, list) = (self.clone(), self.clone(), self.clone());
        let (seen, own, shown) = (local.clone(), local.clone(), local.clone());
        let input = Input::new(self.label.clone(), self.text.clone())
            .placeholder(self.placeholder.clone())
            .lines(self.lines.0, self.lines.1)
            .focus_node(local.focus.clone())
            .on_change(move |_| change.changed(&seen))
            .on_key(move |event| keys.key(&own, event));
        let closed = local.typed.clone();
        Popup::new(local.popup.clone(), input, move |context| {
            let theme = Theme::of(context);
            let (own, local) = (list.clone(), shown.clone());
            let blocks = Builder::new(move |_| own.options(&local).view("Commands", &theme));
            Container::new()
                .width(220.0)
                .decoration(theme.popover_decoration())
                .child(blocks)
                .into()
        })
        .on_close(move || {
            closed.set(None);
        })
        .build(context)
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        local.changes.get();
        let text = self.text.text();
        let body = if local.reading.get() {
            // As high as the field, so that nothing jumps.
            Container::new()
                .padding(EdgeInsets::symmetric(12.0, 8.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .constraints(Constraints::new(0.0, f32::INFINITY, 160.0, f32::INFINITY))
                .child(Markdown::new(&text))
                .into()
        } else {
            self.field(local, context)
        };
        let count = format!(
            "{} words, {} characters",
            markup::words(&text),
            text.chars().count()
        );
        let count = Text::new(count).style(Theme::small(theme.muted_foreground));
        let count = Padding::new(EdgeInsets::symmetric(12.0, 0.0), count);
        Column::new([self.toolbar(local), body, count.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

impl From<Editor> for Widget {
    fn from(value: Editor) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                popup: MenuController::new(),
                list: OptionListState::default(),
                typed: Signal::new(None),
                reading: Signal::new(false),
                changes: Signal::new(0),
                focus: FocusNode::new(),
            },
            move |local, context| value.build(local, context),
            |local| local.popup.close(),
        )
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
