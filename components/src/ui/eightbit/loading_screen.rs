//! What is shown while a level loads: how far it is, and hints to read.

use super::{
    super::{
        motion::{Looping, step},
        theme::Theme,
    },
    pixel::words,
    progress::Progress,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A new hint comes every four seconds.
#[derive(Clone, Debug)]
pub struct LoadingScreen {
    title: String,
    share: f32,
    hints: Rc<[String]>,
}

impl LoadingScreen {
    /// `share` is from 0 to 1.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        share: f32,
        hints: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            title: title.into(),
            share,
            hints: hints.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<LoadingScreen> for Widget {
    fn from(value: LoadingScreen) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let title = value.title.clone();
            let title = Looping::new(Duration::from_millis(1600), move |phase| {
                let (dots, _) = step(phase, 4);
                let dots = ".".repeat(dots);
                // The dots that are not there yet keep their place.
                let line = format!("{title}{dots:<3}");
                words(line, theme.foreground, 18.0).into()
            });
            let share = value.share.clamp(0.0, 1.0);
            let percent = words(format!("{:.0} %", share * 100.0), theme.foreground, 13.0);
            let mut parts = vec![
                Self::from(title),
                Progress::new(value.title.clone(), share).into(),
                percent.into(),
            ];
            if !value.hints.is_empty() {
                let count = u32::try_from(value.hints.len()).unwrap_or(1);
                let hints = value.hints.clone();
                let hint = Looping::new(Duration::from_secs(4) * count, move |phase| {
                    let (hint, _) = step(phase, hints.len());
                    let hint = hints.get(hint).cloned().unwrap_or_default();
                    words(format!("Hint: {hint}"), theme.muted_foreground, 12.0)
                        .align(TextAlign::Center)
                        .into()
                });
                parts.push(SizedBox::new().height(44.0).child(hint).into());
            }
            Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0)
                .into()
        })
        .into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
