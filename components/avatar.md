# Avatar

A person's picture, with their initials until there is one.

```sh
cargo incular add avatar
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::avatar::Avatar;
use incular::prelude::*;

pub fn preview() -> Widget {
    // `.image(Image::network(url))` or `Image::asset(path)` adds a picture.
    Avatar::new("Ada Lovelace").size(56.0).into()
}
```

## Examples

### Sizes

```rust
use crate::ui::avatar::Avatar;
use incular::prelude::*;

pub fn sizes() -> Widget {
    Row::new([
        Avatar::new("Grace Hopper").size(24.0),
        Avatar::new("Grace Hopper"),
        Avatar::new("Grace Hopper").size(56.0),
        Avatar::new("Grace Hopper").size(72.0),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(16.0)
    .into()
}
```

### Stack

People who belong together.

```rust
use crate::ui::avatar::{Avatar, AvatarStack};
use incular::prelude::*;

pub fn stack() -> Widget {
    let team = ["Ada Lovelace", "Grace Hopper", "Alan Turing"];
    AvatarStack::new(team.map(Avatar::new)).into()
}
```

### Stack with a limit

Past `most`, the rest are a number.

```rust
use crate::ui::avatar::{Avatar, AvatarStack};
use incular::prelude::*;

pub fn limited_stack() -> Widget {
    let team = [
        "Ada Lovelace",
        "Grace Hopper",
        "Alan Turing",
        "Katherine Johnson",
        "Edsger Dijkstra",
        "Barbara Liskov",
    ];
    AvatarStack::new(team.map(Avatar::new))
        .most(3)
        .size(48.0)
        .into()
}
```

## ui/avatar.rs

```rust
//! A person's picture, with their initials until there is one.

use super::theme::Theme;
use incular::{
    prelude::*,
    widgets::{BoxFit, ClipOval, ExcludeSemantics, ProviderImage},
};

/// The part of a disc the next one covers.
const OVERLAP: f32 = 0.25;
const RING: f32 = 2.0;

/// A round picture of someone.
#[derive(Clone)]
pub struct Avatar {
    name: String,
    size: f32,
    image: Option<ProviderImage>,
}

impl Avatar {
    /// `name` is the accessible name and gives the initials.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: 40.0,
            image: None,
        }
    }

    /// The picture, such as `Image::network(url)` or `Image::asset(path)`.
    /// The initials show while it loads and if it fails to.
    #[must_use]
    pub fn image(mut self, image: ProviderImage) -> Self {
        self.image = Some(image);
        self
    }

    /// The width and height. Defaults to 40.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let text = disc(theme, &initials(&self.name), self.size);
        let content = match self.image.clone() {
            None => text,
            Some(image) => {
                let (loading, failed) = (text.clone(), text);
                ClipOval::new(
                    image
                        .width(self.size)
                        .height(self.size)
                        .fit(BoxFit::Cover)
                        .exclude_from_semantics(true)
                        .frame_builder(move |_, image, frame, _| match frame {
                            Some(_) => image,
                            None => loading.clone(),
                        })
                        .error_builder(move |_, _| failed.clone()),
                )
                .into()
            }
        };
        named(&self.name, content)
    }
}

impl From<Avatar> for Widget {
    fn from(value: Avatar) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

/// Overlapping avatars of a group of people.
#[derive(Clone)]
pub struct AvatarStack {
    avatars: Vec<Avatar>,
    size: f32,
    most: usize,
}

impl AvatarStack {
    #[must_use]
    pub fn new(avatars: impl IntoIterator<Item = Avatar>) -> Self {
        Self {
            avatars: avatars.into_iter().collect(),
            size: 40.0,
            most: 4,
        }
    }

    /// The width and height of every avatar. Defaults to 40.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// How many avatars show before the rest become a count. Defaults to 4.
    #[must_use]
    pub fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut discs: Vec<Widget> = self
            .avatars
            .iter()
            .take(self.most)
            .map(|avatar| avatar.clone().size(self.size).into())
            .collect();
        let rest = self.avatars.len().saturating_sub(self.most);
        if rest > 0 {
            let count = format!("+{rest}");
            discs.push(named(&count, disc(theme, &count, self.size)));
        }
        let ringed = |disc: Widget| {
            Container::new()
                .padding(EdgeInsets::all(RING))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border_radius(BorderRadius::circular(self.size / 2.0 + RING)),
                )
                .child(disc)
        };
        let last = discs.len().saturating_sub(1);
        let overlapping = discs.into_iter().enumerate().map(|(index, disc)| {
            let width = if index == last { 1.0 } else { 1.0 - OVERLAP };
            // Narrower than the disc it holds, so the next one covers it.
            Align::new(AlignmentDirectional::CENTER_START, ringed(disc))
                .width_factor(width)
                .height_factor(1.0)
        });
        Row::new(overlapping)
            .main_axis_size(MainAxisSize::Min)
            .into()
    }
}

impl From<AvatarStack> for Widget {
    fn from(value: AvatarStack) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

fn disc(theme: &Theme, text: &str, size: f32) -> Widget {
    let style = Theme::label(theme.secondary_foreground)
        .font_size(size * 0.36)
        .line_height_absolute(size * 0.5);
    Container::new()
        .width(size)
        .height(size)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.secondary)
                .border_radius(BorderRadius::circular(size / 2.0)),
        )
        .child(Text::new(text).style(style).max_lines(Some(1)))
        .into()
}

fn named(name: &str, content: Widget) -> Widget {
    Semantics::new(ExcludeSemantics::new(content))
        .role(SemanticRole::Image)
        .label(name)
        .into()
}

/// The first letters of the first and last word of `name`, in capitals.
#[must_use]
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    let last = words.next_back();
    first
        .into_iter()
        .chain(last)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}
```
