# File thumbnail

A small square that stands for a file: its picture, or its kind.

```sh
cargo incular add fluid/file_thumbnail
```

- Works with incular 0.1.6
- Also adds: drawing, theme

## Usage

```rust
use crate::ui::fluid::file_thumbnail::FileThumbnail;
use incular::prelude::*;

pub fn preview() -> Widget {
    FileThumbnail::new("Report.pdf").into()
}
```

## Examples

### Kinds

The colour and the text follow the end of the name.

```rust
use crate::ui::fluid::file_thumbnail::FileThumbnail;
use incular::prelude::*;

pub fn kinds() -> Widget {
    Row::new(["Budget.xlsx", "main.rs", "Song.mp3", "README"].map(FileThumbnail::new))
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

### Picture

```rust
use crate::ui::{fluid::file_thumbnail::FileThumbnail, theme::hex};
use incular::prelude::*;

pub fn picture() -> Widget {
    // Your picture goes here.
    let picture = Container::new().color(hex(0x4d_7c_a8));
    FileThumbnail::new("Lake.jpg")
        .picture(picture)
        .size(96.0)
        .into()
}
```

## ui/fluid/file_thumbnail.rs

```rust
//! A small square that stands for a file: its picture, or its kind.

use super::super::{
    drawing::drawing,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};

/// Good beside a message or in a list of attachments.
#[derive(Clone)]
pub struct FileThumbnail {
    name: String,
    size: f32,
    picture: Option<Widget>,
}

impl FileThumbnail {
    /// `name` is that of the file, with its ending.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: 64.0,
            picture: None,
        }
    }

    /// Shows this in place of the kind.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    /// The default is 64.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The ending of the name in capitals, when it has a short one.
    fn kind(&self) -> Option<String> {
        let (name, ending) = self.name.rsplit_once('.')?;
        let short = (1..=4).contains(&ending.chars().count());
        (short && !name.is_empty()).then(|| ending.to_uppercase())
    }

    fn page(&self, theme: &Theme) -> Widget {
        let kind = self.kind();
        let accent = kind.as_deref().map_or(theme.muted_foreground, color);
        let page = drawing(
            Size::new(self.size * 0.56, self.size * 0.7),
            Page {
                fill: theme.background,
                line: theme.input,
            },
            draw,
        );
        let mut layers = vec![page];
        layers.extend(kind.map(|kind| {
            Container::new()
                .padding(EdgeInsets::symmetric(self.size * 0.06, self.size * 0.02))
                .decoration(
                    BoxDecoration::new()
                        .color(accent)
                        .border_radius(BorderRadius::circular(self.size * 0.05)),
                )
                .child(
                    Text::new(kind)
                        .style(Theme::label(Color::WHITE).font_size(self.size * 0.15))
                        .max_lines(Some(1)),
                )
                .into()
        }));
        Center::new(Stack::new(layers).alignment(Alignment::CENTER)).into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let content = self.picture.clone().unwrap_or_else(|| self.page(theme));
        let radius = theme.radius;
        let square = Container::new()
            .width(self.size)
            .height(self.size)
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(ClipRRect::new(
                radius,
                ColoredBox::new(theme.muted, content),
            ));
        Semantics::new(ExcludeSemantics::new(square))
            .role(SemanticRole::Image)
            .label(self.name.clone())
            .into()
    }
}

/// White text is easy to read on each of these.
fn color(kind: &str) -> Color {
    match kind {
        "PDF" => hex(0xb9_1c_1c),
        "DOC" | "DOCX" | "ODT" | "MD" | "TXT" => hex(0x1d_4e_d8),
        "XLS" | "XLSX" | "ODS" | "CSV" => hex(0x15_80_3d),
        "PPT" | "PPTX" | "ODP" => hex(0xc2_41_0c),
        "ZIP" | "GZ" | "TAR" | "7Z" => hex(0xa1_62_07),
        "MP3" | "WAV" | "OGG" | "FLAC" | "MP4" | "MOV" => hex(0x7e_22_ce),
        _ => hex(0x52_52_5b),
    }
}

#[derive(PartialEq)]
struct Page {
    fill: Color,
    line: Color,
}

/// A page with a folded corner.
fn draw(page: &Page, canvas: &mut Canvas, size: Size) {
    let fold = size.width * 0.3;
    let inset = 1.0;
    let (right, bottom) = (size.width - inset, size.height - inset);
    let mut outline = Path::builder();
    outline.move_to(Offset::new(inset, inset));
    outline.line_to(Offset::new(right - fold, inset));
    outline.line_to(Offset::new(right, inset + fold));
    outline.line_to(Offset::new(right, bottom));
    outline.line_to(Offset::new(inset, bottom));
    outline.close();
    let outline = std::sync::Arc::new(outline.build());
    canvas.draw_path(
        outline.clone(),
        &Paint::new().color(page.fill),
        FillRule::NonZero,
    );
    let pen = Paint::new().color(page.line).stroke().stroke_width(1.5);
    canvas.draw_path(outline, &pen, FillRule::NonZero);
    let mut corner = Path::builder();
    corner.move_to(Offset::new(right - fold, inset));
    corner.line_to(Offset::new(right - fold, inset + fold));
    corner.line_to(Offset::new(right, inset + fold));
    corner.close();
    let shade = Paint::new().color(mix(page.fill, page.line, 60));
    canvas.draw_path(corner.build().into(), &shade, FillRule::NonZero);
}

impl From<FileThumbnail> for Widget {
    fn from(value: FileThumbnail) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
