//! A text field for several lines that grows with its text.

use super::{input::Input, theme::Theme};
use incular::{prelude::*, text::TextEditingValue};

/// A multi-line text field that edits a [`TextEditingController`] you own.
#[derive(Clone)]
pub struct Textarea {
    input: Input,
    controller: TextEditingController,
    lines: (usize, usize),
    limit: Option<usize>,
}

impl Textarea {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, controller: TextEditingController) -> Self {
        Self {
            input: Input::new(label, controller.clone()),
            controller,
            lines: (3, 8),
            limit: None,
        }
    }

    /// Changes the field itself, such as its placeholder or whether it is
    /// enabled.
    #[must_use]
    pub fn input(mut self, change: impl FnOnce(Input) -> Input) -> Self {
        self.input = change(self.input);
        self
    }

    /// The height grows from `min` to `max` lines; more text scrolls.
    #[must_use]
    pub const fn lines(mut self, min: usize, max: usize) -> Self {
        self.lines = (min, max);
        self
    }

    /// Stops the user from typing more than `limit` characters, and shows
    /// the count under the field.
    #[must_use]
    pub const fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// The edit from `old` to `new`, cut to `limit` characters. Text that was
/// already too long can still be shortened.
#[must_use]
pub fn limit_edit(
    old: &TextEditingValue,
    new: &TextEditingValue,
    limit: usize,
) -> TextEditingValue {
    let most = limit.max(old.text.chars().count());
    if new.text.chars().count() <= most {
        return new.clone();
    }
    if old.text.chars().count() >= limit {
        return old.clone();
    }
    let text: String = new.text.chars().take(limit).collect();
    let selection = new.selection.clamp_to(&text);
    TextEditingValue::new(text).with_selection(selection)
}

impl From<Textarea> for Widget {
    fn from(value: Textarea) -> Self {
        let (min, max) = value.lines;
        let input = value.input.lines(min, max);
        let Some(limit) = value.limit else {
            return input.into();
        };
        let input = input.edit_transform(move |old, new| limit_edit(old, new, limit));
        let controller = value.controller;
        let count = Builder::new(move |context| {
            let used = controller.with_value(|value| value.text.chars().count());
            let color = Theme::of(context).muted_foreground;
            Text::new(format!("{used} / {limit}"))
                .style(Theme::small(color))
                .semantics_label(format!("{used} of {limit} characters used"))
                .into()
        });
        Column::new([Self::from(input), count.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(4.0)
            .into()
    }
}
