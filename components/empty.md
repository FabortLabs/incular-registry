# Empty

What a page or list says while it has nothing to show, and what to do about it.

```sh
cargo incular add empty
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    empty::Empty, icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let actions = Wrap::new([
        Button::new("Create a project").on_press(|| {}),
        Button::new("Import one")
            .variant(ButtonVariant::Outline)
            .on_press(|| {}),
    ])
    .spacing(8.0)
    .run_spacing(8.0);
    Empty::new("No projects yet")
        .description("Projects keep the files, people and plans of one thing together.")
        .icon(|color| vector(lucide::FOLDER, 20.0, color))
        .actions(actions)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/folder`

## Examples

### Outline

For a list that will have a frame too.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    empty::{Empty, EmptyFrame},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn outline() -> Widget {
    Empty::new("Nothing in the cloud")
        .description("Upload files to open them from anywhere.")
        .icon(|color| vector(lucide::CLOUD_UPLOAD, 20.0, color))
        .frame(EmptyFrame::Outline)
        .actions(Button::new("Upload files").variant(ButtonVariant::Outline))
        .into()
}
```

Its icons: `cargo incular add icons/lucide/cloud-upload`

### Background

```rust
use crate::ui::{
    empty::{Empty, EmptyFrame},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

pub fn background() -> Widget {
    Empty::new("You are all caught up")
        .description("New notifications will show up here.")
        .icon(|color| vector(lucide::BELL, 20.0, color))
        .frame(EmptyFrame::Fill)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/bell`

### With avatars

Anything can be above the title.

```rust
use crate::ui::{
    avatar::{Avatar, AvatarStack},
    button::Button, empty::Empty,
};
use incular::prelude::*;

pub fn avatars() -> Widget {
    let team = ["Ada Lovelace", "Alan Turing", "Grace Hopper"].map(Avatar::new);
    Empty::new("No one is here")
        .description("Invite people to work on this together.")
        .media(AvatarStack::new(team))
        .actions(Button::new("Invite people"))
        .into()
}
```

### With a search field

```rust
use crate::ui::{empty::Empty, input::Input};
use incular::prelude::*;

pub fn search() -> Widget {
    let query = TextEditingController::new();
    let field = Input::new("Search", query).placeholder("Search for pages");
    Empty::new("There is no such page")
        .description("It may have moved. Try to find it by name.")
        .actions(SizedBox::new().width(260.0).child(field))
        .into()
}
```

## ui/empty.rs

```rust
//! What a page or list says while it has nothing to show, and what to do
//! about it.

use super::theme::Theme;
use incular::prelude::*;
use std::rc::Rc;

/// The most room a line of the text gets.
const WIDTH: f32 = 384.0;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EmptyFrame {
    #[default]
    None,
    /// A border, for a list that will have one too.
    Outline,
    /// A quiet background.
    Fill,
}

type Media = Rc<dyn Fn(&Theme) -> Widget>;

/// Fills the width it is given, and centres in the height if that is bounded.
#[derive(Clone)]
pub struct Empty {
    title: String,
    description: Option<String>,
    media: Option<Media>,
    actions: Option<Widget>,
    frame: EmptyFrame,
}

impl Empty {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            actions: None,
            frame: EmptyFrame::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon in a rounded box above the title.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        const SIZE: f32 = 40.0;
        self.media = Some(Rc::new(move |theme| {
            Container::new()
                .width(SIZE)
                .height(SIZE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius + 2.0)),
                )
                .child(icon(theme.foreground))
                .into()
        }));
        self
    }

    /// Something else above the title, such as avatars or a picture.
    #[must_use]
    pub fn media(mut self, media: impl Into<Widget>) -> Self {
        let media = media.into();
        self.media = Some(Rc::new(move |_| media.clone()));
        self
    }

    /// What people can do now, usually buttons or a search field.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    #[must_use]
    pub fn frame(mut self, frame: EmptyFrame) -> Self {
        self.frame = frame;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut lines: Vec<Widget> = Vec::new();
        lines.extend(
            self.media.as_ref().map(|media| {
                Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 8.0), media(theme)).into()
            }),
        );
        lines.push(
            Semantics::new(
                Text::new(self.title.clone())
                    .style(Theme::title(theme.foreground))
                    .align(TextAlign::Center),
            )
            .header(true)
            .into(),
        );
        lines.extend(self.description.clone().map(|description| {
            Text::new(description)
                .style(Theme::text(theme.muted_foreground))
                .align(TextAlign::Center)
                .into()
        }));
        lines.extend(
            self.actions
                .clone()
                .map(|actions| Padding::new(EdgeInsets::only(0.0, 12.0, 0.0, 0.0), actions).into()),
        );
        let column = Column::new(lines)
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let column = Container::new()
            .constraints(Constraints::new(0.0, WIDTH, 0.0, f32::INFINITY))
            .child(column);
        let (fill, border) = match self.frame {
            EmptyFrame::None => (Color::TRANSPARENT, Color::TRANSPARENT),
            EmptyFrame::Outline => (Color::TRANSPARENT, theme.border),
            EmptyFrame::Fill => (theme.muted, Color::TRANSPARENT),
        };
        Container::new()
            .padding(EdgeInsets::symmetric(24.0, 40.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(Center::new(column).height_factor(1.0))
            .into()
    }
}

impl From<Empty> for Widget {
    fn from(value: Empty) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
