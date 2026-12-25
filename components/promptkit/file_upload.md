# File upload

An area that takes files, dropped on it or chosen in a dialog.

```sh
cargo incular add promptkit/file_upload
```

- Works with incular 0.1.6
- Also adds: marks, pressable, theme

## Usage

```rust
use crate::ui::promptkit::file_upload::FileUpload;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Open your app's file dialog in the second callback.
    let upload = FileUpload::new(|_files| {}, || {}).hint("PDF or text, up to 10 MB");
    SizedBox::new().width(360.0).child(upload).into()
}
```

## ui/promptkit/file_upload.rs

```rust
//! An area that takes files, dropped on it or chosen in a dialog.

use super::super::{
    marks::{Mark, mark},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    platform::{ExternalDragEvent, TransferData, TransferFormat, TransferOperation},
    prelude::*,
    widgets::extensions::ExternalDropTarget,
};
use std::{path::PathBuf, rc::Rc};

#[derive(Clone)]
pub struct FileUpload {
    label: String,
    hint: String,
    enabled: bool,
    on_files: Rc<dyn Fn(Vec<PathBuf>)>,
    on_browse: Rc<dyn Fn()>,
}

impl FileUpload {
    /// `on_files` is given the files dropped here. `on_browse` is called on a
    /// press, for the app to open its file dialog.
    #[must_use]
    pub fn new(on_files: impl Fn(Vec<PathBuf>) + 'static, on_browse: impl Fn() + 'static) -> Self {
        Self {
            label: "Choose files or drop them here".into(),
            hint: String::new(),
            enabled: true,
            on_files: Rc::new(on_files),
            on_browse: Rc::new(on_browse),
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// A second line, such as which files it takes.
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn build(&self, over: &Signal<bool>) -> Widget {
        let dragging = over.get() && self.enabled;
        let (label, hint) = (self.label.clone(), self.hint.clone());
        let name = [label.as_str(), hint.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let on_browse = self.on_browse.clone();
        let area = Pressable::new(name, move |theme, state| {
            let (fill, line, width) = if dragging {
                (theme.accent, theme.ring, 2.0)
            } else if state.hovered {
                (theme.accent, theme.input, 1.0)
            } else {
                (theme.background, theme.input, 1.0)
            };
            let mut lines = vec![
                mark(Mark::Upload, 24.0, theme.muted_foreground),
                Text::new(label.clone())
                    .style(Theme::label(theme.foreground))
                    .align(TextAlign::Center)
                    .into(),
            ];
            if !hint.is_empty() {
                lines.push(
                    Text::new(hint.clone())
                        .style(Theme::small(theme.muted_foreground))
                        .align(TextAlign::Center)
                        .into(),
                );
            }
            let content = Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            let area = Container::new()
                .padding(EdgeInsets::symmetric(24.0, 28.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(width, line))
                        .border_radius(BorderRadius::circular(theme.radius + 4.0)),
                )
                .child(Row::new([Expanded::new(content)]));
            Opacity::new(if state.enabled { 1.0 } else { 0.5 }, area).into()
        })
        .enabled(self.enabled)
        .on_press(move || on_browse());

        let enabled = self.enabled;
        let on_files = self.on_files.clone();
        let (enter, leave, cancel, dropped) =
            (over.clone(), over.clone(), over.clone(), over.clone());
        ExternalDropTarget::new(area)
            .on_will_accept(move |event| {
                (enabled && files(event).is_some()).then_some(TransferOperation::Copy)
            })
            .on_enter(move |_, _| {
                enter.set(true);
            })
            .on_leave(move |_| {
                leave.set(false);
            })
            .on_cancel(move |_| {
                cancel.set(false);
            })
            .on_drop(move |event, _| {
                dropped.set(false);
                if let Some(files) = files(event) {
                    on_files(files);
                }
            })
            .into()
    }
}

/// The files in a drag, or `None` when it has none.
fn files(event: &ExternalDragEvent) -> Option<Vec<PathBuf>> {
    match event.transfer.materialize(&TransferFormat::Files) {
        Ok(Some(TransferData::Files(files))) if !files.is_empty() => Some(files.to_vec()),
        _ => None,
    }
}

impl From<FileUpload> for Widget {
    fn from(value: FileUpload) -> Self {
        Self::with_mounted_value(|| Signal::new(false), move |over, _| value.build(over))
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
