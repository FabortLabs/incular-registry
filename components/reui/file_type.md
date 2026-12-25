# File type

A page with the kind of a file on it, for lists of files.

```sh
cargo incular add reui/file_type
```

- Works with incular 0.1.6
- Also adds: drawing, path_data, theme

## Usage

```rust
use crate::ui::reui::file_type::FileType;
use incular::prelude::*;

const FILES: [&str; 12] = [
    "report.pdf",
    "letter.docx",
    "budget.xlsx",
    "talk.pptx",
    "pier.jpg",
    "logo.svg",
    "tour.mp4",
    "song.mp3",
    "main.rs",
    "app.js",
    "site.css",
    "photos.zip",
];

fn show(change: impl Fn(FileType) -> FileType) -> Widget {
    let files = FILES.map(|name| change(FileType::new(name).size(48.0)));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}

pub fn preview() -> Widget {
    show(|file| file)
}
```

## Examples

### Solid

```rust
use crate::ui::reui::file_type::{FileLook, FileType};
use incular::prelude::*;

const FILES: [&str; 12] = [
    "report.pdf",
    "letter.docx",
    "budget.xlsx",
    "talk.pptx",
    "pier.jpg",
    "logo.svg",
    "tour.mp4",
    "song.mp3",
    "main.rs",
    "app.js",
    "site.css",
    "photos.zip",
];

fn show(change: impl Fn(FileType) -> FileType) -> Widget {
    let files = FILES.map(|name| change(FileType::new(name).size(48.0)));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}

pub fn solid() -> Widget {
    show(|file| file.look(FileLook::Solid))
}
```

### Quiet

For lists where colour means something else.

```rust
use crate::ui::reui::file_type::{FileLook, FileType};
use incular::prelude::*;

const FILES: [&str; 12] = [
    "report.pdf",
    "letter.docx",
    "budget.xlsx",
    "talk.pptx",
    "pier.jpg",
    "logo.svg",
    "tour.mp4",
    "song.mp3",
    "main.rs",
    "app.js",
    "site.css",
    "photos.zip",
];

fn show(change: impl Fn(FileType) -> FileType) -> Widget {
    let files = FILES.map(|name| change(FileType::new(name).size(48.0)));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}

pub fn quiet() -> Widget {
    show(|file| file.look(FileLook::Quiet))
}
```

### Signs

What a file is, whatever its format.

```rust
use crate::ui::reui::file_type::FileType;
use incular::prelude::*;

pub fn signs() -> Widget {
    let files = [
        "report.pdf",
        "budget.xlsx",
        "talk.pptx",
        "pier.jpg",
        "tour.mp4",
        "song.mp3",
        "main.rs",
        "photos.zip",
        "logo.fig",
        "setup.exe",
        "inter.ttf",
        "plans/",
    ];
    let files = files.map(|name| FileType::new(name).size(48.0).sign(true));
    let files = Wrap::new(files).spacing(16.0).run_spacing(16.0);
    SizedBox::new().width(368.0).child(files).into()
}
```

## ui/reui/file_type.rs

```rust
//! A page with the kind of a file on it, for lists of files.

use super::super::{
    drawing::{drawing, fade, stroke},
    path_data::path,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule};

const PAGE: &str = "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h7.586a2 2 0 0 1 1.414.586l4.414 4.414\
    A2 2 0 0 1 20 8.414V20a2 2 0 0 1-2 2Z";
const FOLD: &str = "M14 2v5a1 1 0 0 0 1 1h5";

/// What files are, whatever their format.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileKind {
    Archive,
    Audio,
    Code,
    Design,
    Document,
    Executable,
    Folder,
    Font,
    Image,
    Presentation,
    Spreadsheet,
    Video,
    Other,
}

impl FileKind {
    /// Of a name or path. One that ends with a slash is a folder.
    #[must_use]
    pub fn of(name: &str) -> Self {
        if name.ends_with(['/', '\\']) {
            return Self::Folder;
        }
        match extension(name).as_str() {
            "zip" | "rar" | "7z" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "jar" => {
                Self::Archive
            }
            "mp3" | "wav" | "aac" | "flac" | "ogg" | "m4a" | "aiff" | "opus" => Self::Audio,
            "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "html" | "htm" | "css" | "scss"
            | "json" | "xml" | "yaml" | "yml" | "toml" | "ini" | "env" | "lock" | "sql" | "py"
            | "java" | "php" | "rb" | "go" | "rs" | "c" | "cc" | "cpp" | "h" | "hpp" | "cs"
            | "sh" | "bash" | "zsh" | "ps1" | "bat" | "vue" | "svelte" | "graphql" | "wasm"
            | "kt" | "swift" | "dart" | "lua" | "r" | "scala" | "ex" | "exs" | "tf" | "proto"
            | "diff" | "patch" | "ipynb" => Self::Code,
            "fig" | "sketch" | "psd" | "ai" | "eps" | "indd" | "xd" => Self::Design,
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "pages" | "txt" | "md" | "mdx" | "log"
            | "eml" | "srt" | "vtt" => Self::Document,
            "exe" | "msi" | "dmg" | "apk" | "deb" | "rpm" | "iso" | "app" | "pkg" | "ipa" => {
                Self::Executable
            }
            "ttf" | "otf" | "woff" | "woff2" => Self::Font,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "heic" | "bmp" | "tif" | "tiff"
            | "ico" | "raw" | "svg" | "jxl" => Self::Image,
            "ppt" | "pptx" | "odp" | "key" => Self::Presentation,
            "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" | "numbers" | "parquet" | "sqlite"
            | "db" => Self::Spreadsheet,
            "mp4" | "mov" | "avi" | "mkv" | "webm" | "mpeg" | "mpg" | "wmv" => Self::Video,
            _ => Self::Other,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Archive => "Archive",
            Self::Audio => "Audio file",
            Self::Code => "Code file",
            Self::Design => "Design file",
            Self::Document => "Document",
            Self::Executable => "Application",
            Self::Folder => "Folder",
            Self::Font => "Font file",
            Self::Image => "Image",
            Self::Presentation => "Presentation",
            Self::Spreadsheet => "Spreadsheet",
            Self::Video => "Video",
            Self::Other => "File",
        }
    }

    const fn color(self) -> u32 {
        match self {
            Self::Audio => 0xdb_27_77,
            Self::Code | Self::Document | Self::Video => 0x25_63_eb,
            Self::Design => 0x93_33_ea,
            Self::Folder | Self::Image => 0x7c_3a_ed,
            Self::Presentation => 0xdc_26_26,
            Self::Spreadsheet => 0x15_80_3d,
            Self::Archive | Self::Executable | Self::Font | Self::Other => 0x71_71_7a,
        }
    }

    /// Drawn on the page, in a grid of 24.
    const fn sign(self) -> &'static str {
        match self {
            Self::Archive => "M7 11h10v3H7Z M8 14v4.5a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V14 M11 16.5h2",
            Self::Audio => "M12.5 18v-7l3 1.5 M9 18a1.75 1.75 0 1 0 3.5 0a1.75 1.75 0 1 0-3.5 0",
            Self::Code => "m10 12-3 3 3 3m4-6 3 3-3 3",
            Self::Design => "M8 13a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0 M12 14.5h5v5h-5Z",
            Self::Document => "M8 12h8M8 15h5.5M8 18h7",
            Self::Executable => {
                "M7.5 10.75H11v3.5H7.5Z M13 10.75h3.5v3.5H13Z \
                 M7.5 16.25H11v3.5H7.5Z M13 16.25h3.5v3.5H13Z"
            }
            Self::Folder => {
                "M7 12a1 1 0 0 1 1-1h2.25a1 1 0 0 1 .8.4l.9 1.1H16a1 1 0 0 1 1 1V18\
                 a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1Z"
            }
            Self::Font => "M8.5 12.5V11h7v1.5M12 11v8m-1.5 0h3",
            Self::Image => {
                "m7 19.5 3.5-5.5 2.75 3.75 1.25-1.75 2.5 3.5Z \
                 M13 12a1.25 1.25 0 1 0 2.5 0a1.25 1.25 0 1 0-2.5 0"
            }
            Self::Presentation => "M7 11h10v5.5H7Z m2.5 8.5 2.5-3 2.5 3",
            Self::Spreadsheet => "M7.5 11h9v8h-9Z M7.5 14.5h9M11 11v8",
            Self::Video => "M9.5 11v8l7-4Z",
            Self::Other => "",
        }
    }
}

/// In small letters; empty if the name has none.
fn extension(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    extension.unwrap_or_default().to_lowercase()
}

/// The colour that people know a format by, where its kind has another.
fn known_color(extension: &str) -> Option<u32> {
    Some(match extension {
        "pdf" | "html" | "htm" | "rs" | "java" | "svelte" | "ai" => 0xc2_41_0c,
        "js" | "jsx" | "mjs" | "cjs" | "svg" | "png" => 0xa1_62_07,
        "rb" | "swift" => 0xdc_26_26,
        "css" | "cs" | "tf" => 0x93_33_ea,
        "vue" | "sh" | "bash" | "zsh" | "apk" => 0x15_80_3d,
        "go" | "psd" | "sqlite" => 0x03_69_a1,
        "json" | "yaml" | "yml" | "toml" | "txt" | "md" | "log" | "lock" | "env" => 0x71_71_7a,
        _ => return None,
    })
}

/// How the page looks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FileLook {
    #[default]
    Outline,
    /// The whole page is coloured.
    Solid,
    /// In grey, for lists where colour means something else.
    Quiet,
}

#[derive(Clone, Debug)]
pub struct FileType {
    kind: FileKind,
    extension: String,
    size: f32,
    look: FileLook,
    sign: bool,
}

impl FileType {
    /// `name` is that of the file, with its extension.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            kind: FileKind::of(name),
            extension: extension(name),
            size: 40.0,
            look: FileLook::default(),
            sign: false,
        }
    }

    /// Defaults to 40.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn look(mut self, look: FileLook) -> Self {
        self.look = look;
        self
    }

    /// Shows a sign for its kind in place of its extension.
    #[must_use]
    pub const fn sign(mut self, sign: bool) -> Self {
        self.sign = sign;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let own = known_color(&self.extension).unwrap_or_else(|| self.kind.color());
        let color = if self.look == FileLook::Quiet {
            theme.muted_foreground
        } else {
            hex(own)
        };
        let solid = self.look == FileLook::Solid;
        let letters: String = self.extension.chars().take(4).collect();
        let sign = self.sign || letters.is_empty() || self.kind == FileKind::Folder;
        let shapes = (solid, color, theme.muted_foreground, theme.background);
        let picture = if sign { self.kind.sign() } else { "" };
        let page = drawing(
            Size::new(self.size, self.size),
            (shapes, picture),
            |((solid, color, line, paper), picture), canvas, size| {
                canvas.save();
                let scale = size.width / 24.0;
                canvas.scale(scale);
                // The lines are as thick at every size.
                let wide = (size.width / 40.0).max(1.0) / scale;
                let (fill, edge, fold, ink) = if *solid {
                    let white = fade(Color::WHITE, 0.6);
                    (*color, *color, white, Color::WHITE)
                } else {
                    (*paper, fade(*line, 0.6), fade(*line, 0.6), *color)
                };
                let page = path(PAGE);
                let paint = Paint::new().color(fill);
                canvas.draw_path(page.clone().into(), &paint, FillRule::NonZero);
                canvas.draw_path(page.into(), &stroke(edge, wide), FillRule::NonZero);
                let corner = path(FOLD);
                canvas.draw_path(corner.into(), &stroke(fold, wide), FillRule::NonZero);
                let sign = path(picture);
                canvas.draw_path(sign.into(), &stroke(ink, wide * 1.2), FillRule::NonZero);
                canvas.restore();
            },
        );
        let mut layers = vec![page];
        if !sign {
            layers.push(self.band(&letters.to_uppercase(), color, theme));
        }
        let name = if self.extension.is_empty() || self.kind == FileKind::Folder {
            self.kind.name().to_string()
        } else {
            format!("{} file", self.extension.to_uppercase())
        };
        Semantics::new(Stack::new(layers))
            .role(SemanticRole::Image)
            .label(name)
            .exclude_semantics(true)
            .container(true)
            .into()
    }

    /// The extension, over the left edge of the page.
    fn band(&self, letters: &str, color: Color, theme: &Theme) -> Widget {
        let long = letters.chars().count() > 3;
        let size = self.size * if long { 0.19 } else { 0.23 };
        let (back, ink) = match self.look {
            FileLook::Outline => (color, Color::WHITE),
            FileLook::Solid => (Color::TRANSPARENT, Color::WHITE),
            FileLook::Quiet => (color, theme.background),
        };
        let text = Text::new(letters.to_string())
            .style(
                Theme::text(ink)
                    .font_size(size)
                    .font_weight(FontWeight::W700)
                    .line_height(Some(1.0)),
            )
            .max_lines(Some(1));
        let band = Container::new()
            .height(self.size * 0.33)
            .padding(EdgeInsets::symmetric(self.size * 0.07, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(self.size * 0.09)),
            )
            .child(Center::new(text).width_factor(1.0));
        let left = if self.look == FileLook::Solid {
            self.size * 0.16
        } else {
            self.size * 0.04
        };
        Positioned::new(band)
            .left(left)
            .top(self.size * 0.47)
            .into()
    }
}

impl From<FileType> for Widget {
    fn from(value: FileType) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
