# Chapter intro

The start of a chapter: its number, its name, and its story letter by letter.

```sh
cargo incular add eightbit/chapter_intro
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, letters, theme

## Usage

```rust
use crate::ui::eightbit::chapter_intro::ChapterIntro;
use incular::prelude::*;

pub fn preview() -> Widget {
    let intro = ChapterIntro::new(
        "Chapter 2",
        "The Salt Road",
        "The sea left long ago. Its ships are still here, and so is what sank them.",
    );
    SizedBox::new().height(260.0).child(intro).into()
}
```

## ui/eightbit/chapter_intro.rs

```rust
//! The start of a chapter: its number, its name, and its story letter by
//! letter.

use super::{
    super::{
        letters::{letters, position, run, spoken},
        theme::hex,
    },
    pixel::words,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::time::Duration;

/// It fills its parent, and is always dark.
#[derive(Clone, Debug)]
pub struct ChapterIntro {
    chapter: String,
    title: String,
    story: String,
}

impl ChapterIntro {
    #[must_use]
    pub fn new(
        chapter: impl Into<String>,
        title: impl Into<String>,
        story: impl Into<String>,
    ) -> Self {
        Self {
            chapter: chapter.into(),
            title: title.into(),
            story: story.into(),
        }
    }
}

impl From<ChapterIntro> for Widget {
    fn from(value: ChapterIntro) -> Self {
        let story = letters(&value.story);
        let count = position(story.len());
        // Its name comes first, and then the letters.
        let start = Duration::from_millis(900);
        let time = start + Duration::from_millis(35).mul_f32(count);
        let share = start.as_secs_f32() / time.as_secs_f32();
        let (white, soft) = (hex(0x00fa_fafa), hex(0x00a1_a1aa));
        let (chapter, title) = (value.chapter.clone(), value.title.clone());
        let intro = run(1.0, time, move |phase| {
            let shown = ((phase - share) / (1.0 - share)).max(0.0) * count;
            let story = story.iter().enumerate();
            let story = story.filter(|(index, _)| position(*index) < shown.round());
            let story: String = story.map(|(_, letter)| letter.as_str()).collect();
            let story = words(story, soft, 13.0).align(TextAlign::Center);
            // It becomes bright in four steps.
            let light = (phase / share * 4.0).floor().min(4.0) / 4.0;
            let title = Column::new([
                words(chapter.clone(), hex(0x00fa_cc15), 13.0),
                words(title.clone(), white, 24.0).align(TextAlign::Center),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
            let story = SizedBox::new().width(320.0).height(80.0).child(story);
            let all = Column::new([Self::from(Opacity::new(light, title)), story.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(18.0);
            ExcludeSemantics::new(all).into()
        });
        let all = Container::new()
            .color(hex(0x0009_090b))
            .child(Center::new(intro));
        let said = format!("{}: {}. {}", value.chapter, value.title, value.story);
        spoken(said, all)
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
```
