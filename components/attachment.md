# Attachment

A file that goes with a message, while it uploads and after.

```sh
cargo incular add attachment
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, marks, pressable, scroll_area, spinner, theme

## Usage

```rust
use crate::ui::{
    attachment::{Attachment, AttachmentState},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let files = [
        Attachment::new("quarterly-report.pdf")
            .detail("PDF, 2.4 MB")
            .icon(|color| vector(lucide::FILE_TEXT, 16.0, color))
            .on_open(|| {})
            .on_remove(|| {}),
        Attachment::new("site-visit.mp4")
            .detail("Uploading, 62%")
            .icon(|color| vector(lucide::VIDEO, 16.0, color))
            .state(AttachmentState::Uploading)
            .on_remove(|| {}),
        Attachment::new("notes.txt")
            .detail("The connection was lost")
            .icon(|color| vector(lucide::FILE, 16.0, color))
            .state(AttachmentState::Failed)
            .on_retry(|| {})
            .on_remove(|| {}),
    ];
    Column::new(files)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/file icons/lucide/file-text icons/lucide/video`

## Examples

### Small

```rust
use crate::ui::{
    attachment::{Attachment, AttachmentSize},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

fn drawing(size: AttachmentSize) -> Attachment {
    Attachment::new("drawing.svg")
        .detail("Image, 18 KB")
        .icon(|color| vector(lucide::IMAGE, 16.0, color))
        .size(size)
}

pub fn small() -> Widget {
    drawing(AttachmentSize::Small).into()
}
```

Its icons: `cargo incular add icons/lucide/image`

### Extra small

```rust
use crate::ui::{
    attachment::{Attachment, AttachmentSize},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

fn drawing(size: AttachmentSize) -> Attachment {
    Attachment::new("drawing.svg")
        .detail("Image, 18 KB")
        .icon(|color| vector(lucide::IMAGE, 16.0, color))
        .size(size)
}

pub fn extra_small() -> Widget {
    drawing(AttachmentSize::ExtraSmall).into()
}
```

Its icons: `cargo incular add icons/lucide/image`

### Row of tiles

It scrolls when there is no room for all.

```rust
use crate::ui::{
    attachment::{Attachment, attachments},
    theme::hex,
};
use incular::prelude::*;

pub fn tiles() -> Widget {
    let photo = |name: &str, light: Color, dark: Color| {
        let sky = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 100.0),
            GradientStops::even(&[light, dark]),
        );
        let picture = Container::new().background(sky);
        Attachment::new(name)
            .detail("Photo")
            .picture(picture)
            .vertical()
            .on_open(|| {})
    };
    attachments(
        "Photos",
        [
            photo("dawn.jpg", hex(0xfb_92_3c), hex(0xbe_18_5d)),
            photo("lake.jpg", hex(0x38_bd_f8), hex(0x1e_40_af)),
            photo("forest.jpg", hex(0xa3_e6_35), hex(0x06_5f_46)),
            photo("dunes.jpg", hex(0xfd_e6_8a), hex(0xb4_53_09)),
        ],
    )
}
```

## ui/attachment.rs

```rust
//! A file that goes with a message, while it uploads and after.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::shimmer,
    marks::{Mark, mark},
    pressable::Pressable,
    scroll_area::ScrollArea,
    spinner::Spinner,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{ClipRRect, ExcludeSemantics},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentState {
    /// Chosen, but not sent anywhere yet.
    Idle,
    Uploading,
    /// Something works on it after the upload.
    Processing,
    Failed,
    #[default]
    Done,
}

impl AttachmentState {
    const fn busy(self) -> bool {
        matches!(self, Self::Uploading | Self::Processing)
    }

    const fn spoken(self) -> Option<&'static str> {
        match self {
            Self::Idle | Self::Done => None,
            Self::Uploading => Some("uploading"),
            Self::Processing => Some("processing"),
            Self::Failed => Some("failed"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AttachmentSize {
    ExtraSmall,
    Small,
    #[default]
    Medium,
}

impl AttachmentSize {
    const fn media(self) -> f32 {
        match self {
            Self::ExtraSmall => 28.0,
            Self::Small => 32.0,
            Self::Medium => 40.0,
        }
    }

    const fn padding(self) -> f32 {
        match self {
            Self::ExtraSmall => 4.0,
            Self::Small => 6.0,
            Self::Medium => 8.0,
        }
    }
}

#[derive(Clone)]
enum Media {
    Icon(Rc<dyn Fn(Color) -> Widget>),
    Picture(Widget),
}

/// A card beside or under a picture of the file.
#[derive(Clone)]
pub struct Attachment {
    name: String,
    detail: Option<String>,
    media: Option<Media>,
    state: AttachmentState,
    size: AttachmentSize,
    vertical: bool,
    on_open: Option<Rc<dyn Fn()>>,
    on_retry: Option<Rc<dyn Fn()>>,
    on_remove: Option<Rc<dyn Fn()>>,
}

impl Attachment {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            detail: None,
            media: None,
            state: AttachmentState::default(),
            size: AttachmentSize::default(),
            vertical: false,
            on_open: None,
            on_retry: None,
            on_remove: None,
        }
    }

    /// A line under the name: the kind and size, or what went wrong.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// An icon for the kind of file, 16 wide. A spinner takes its place while
    /// the file is busy.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.media = Some(Media::Icon(Rc::new(icon)));
        self
    }

    /// The picture itself, which fills its square.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.media = Some(Media::Picture(picture.into()));
        self
    }

    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    #[must_use]
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    /// Puts the name under the picture, for a row of tiles.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Makes the card a button that shows the file.
    #[must_use]
    pub fn on_open(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_open = Some(Rc::new(callback));
        self
    }

    /// Shows a button to try again once the file has failed.
    #[must_use]
    pub fn on_retry(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_retry = Some(Rc::new(callback));
        self
    }

    /// Shows a button to take the file away.
    #[must_use]
    pub fn on_remove(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_remove = Some(Rc::new(callback));
        self
    }

    fn media(&self, theme: &Theme) -> Option<Widget> {
        let media = self.media.as_ref()?;
        let size = if self.vertical {
            2.0_f32.mul_add(-self.size.padding(), WIDTH - 2.0)
        } else {
            self.size.media()
        };
        let failed = self.state == AttachmentState::Failed;
        let (fill, color) = if failed {
            let fill = mix(theme.card, theme.destructive, 10);
            (fill, theme.destructive_text())
        } else {
            (theme.muted, theme.foreground)
        };
        let content: Widget = match media {
            _ if self.state.busy() => Spinner::new("Working").size(16.0).into(),
            Media::Icon(icon) => icon(color),
            Media::Picture(picture) => SizedBox::new()
                .width(size)
                .height(size)
                .child(picture.clone())
                .into(),
        };
        let radius = BorderRadius::circular(theme.radius - 2.0);
        let square = Container::new()
            .width(size)
            .height(size)
            .alignment(Alignment::CENTER)
            .color(fill)
            .child(content);
        Some(ClipRRect::new(radius, square).into())
    }

    fn text(&self, theme: &Theme) -> Widget {
        let style = if self.size == AttachmentSize::Medium {
            Theme::label(theme.card_foreground)
        } else {
            Theme::small(theme.card_foreground).font_weight(FontWeight::MEDIUM)
        };
        let name: Widget = if self.state.busy() {
            let style = style.color(theme.muted_foreground);
            let period = Duration::from_secs(2);
            shimmer(&self.name, &style, theme.foreground, period)
        } else {
            Text::new(self.name.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        };
        let color = if self.state == AttachmentState::Failed {
            theme.destructive_text()
        } else {
            theme.muted_foreground
        };
        let detail = self.detail.clone().map(|detail| {
            Text::new(detail)
                .style(Theme::small(color))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into()
        });
        Column::new(std::iter::once(name).chain(detail))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .into()
    }

    fn spoken(&self) -> String {
        let state = self.state.spoken().map(str::to_owned);
        let parts = [Some(self.name.clone()), self.detail.clone(), state];
        parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }

    /// The buttons at the end.
    fn actions(&self) -> Vec<Widget> {
        let failed = self.state == AttachmentState::Failed;
        let retry = self.on_retry.clone().filter(|_| failed).map(|on_retry| {
            Button::icon(format!("Try {} again", self.name), |color| {
                mark(Mark::Retry, 14.0, color)
            })
            .variant(ButtonVariant::Ghost)
            .on_press(move || on_retry())
            .into()
        });
        let remove = self.on_remove.clone().map(|on_remove| {
            Button::icon(format!("Remove {}", self.name), |color| {
                icon(Glyph::Close, 14.0, color)
            })
            .variant(ButtonVariant::Ghost)
            .on_press(move || on_remove())
            .into()
        });
        retry.into_iter().chain(remove).collect()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (text, media) = (self.text(theme), self.media(theme));
        let content: Widget = if self.vertical {
            let parts = media.into_iter().chain([text]);
            Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0)
                .into()
        } else {
            let text = Flexible::new(text).into();
            Row::new(media.into_iter().chain([text]))
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0)
                .into()
        };
        let label = self.spoken();
        let content: Widget = match self.on_open.clone() {
            None => Semantics::new(ExcludeSemantics::new(content))
                .role(SemanticRole::Group)
                .label(label)
                .busy(self.state.busy())
                .into(),
            Some(on_open) => Pressable::new(label, move |_, _| content.clone())
                .on_press(move || on_open())
                .into(),
        };
        let actions = self.actions();
        let padding = EdgeInsets::all(self.size.padding());
        let (content, width): (Widget, f32) = if self.vertical {
            let actions = Row::new(actions).main_axis_size(MainAxisSize::Min);
            let over = PositionedDirectional::new(actions).top(0.0).end(0.0);
            (Stack::new([content, over.into()]).into(), WIDTH)
        } else {
            let content = std::iter::once(Flexible::new(content).into());
            let row = Row::new(content.chain(actions))
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            (row.into(), 320.0)
        };
        let border = if self.state == AttachmentState::Failed {
            mix(theme.card, theme.destructive, 30)
        } else {
            theme.border
        };
        Container::new()
            .constraints(Constraints::new(0.0, width, 0.0, f32::INFINITY))
            .padding(padding)
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius + 2.0)),
            )
            .child(content)
            .into()
    }
}

/// The width of a vertical one.
const WIDTH: f32 = 120.0;

impl From<Attachment> for Widget {
    fn from(value: Attachment) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

/// Attachments side by side, which scroll when there is no room for all.
#[must_use]
pub fn attachments(
    label: impl Into<String>,
    attachments: impl IntoIterator<Item = Attachment>,
) -> Widget {
    let row = Row::new(attachments)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(12.0);
    // Below them there is room for the scrollbar.
    let row = Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 12.0), row);
    Semantics::new(ScrollArea::new(row).horizontal())
        .role(SemanticRole::Group)
        .label(label.into())
        .container(true)
        .explicit_child_nodes(true)
        .into()
}
```
