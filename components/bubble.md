# Bubble

What someone said, in a box as wide as the words.

```sh
cargo incular add bubble
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::bubble::{Bubble, BubbleSide, BubbleVariant, bubbles};
use incular::prelude::*;

pub fn preview() -> Widget {
    bubbles([
        Bubble::new("Is the new build out?").variant(BubbleVariant::Secondary),
        Bubble::new("It went out an hour ago. Two people have already found the hidden level.")
            .side(BubbleSide::End),
        Bubble::new("Only two?").variant(BubbleVariant::Secondary),
    ])
}
```

## Examples

### Secondary

```rust
use crate::ui::bubble::{Bubble, BubbleVariant};
use incular::prelude::*;

pub fn secondary() -> Widget {
    Bubble::new("The usual look of what others say.")
        .variant(BubbleVariant::Secondary)
        .into()
}
```

### Tinted

```rust
use crate::ui::bubble::{Bubble, BubbleVariant};
use incular::prelude::*;

pub fn tinted() -> Widget {
    Bubble::new("The primary colour, but quiet.")
        .variant(BubbleVariant::Tinted)
        .into()
}
```

### Outline

```rust
use crate::ui::bubble::{Bubble, BubbleVariant};
use incular::prelude::*;

pub fn outline() -> Widget {
    Bubble::new("Only a line around it.")
        .variant(BubbleVariant::Outline)
        .into()
}
```

### Ghost

No box, and all the width, for long answers.

```rust
use crate::ui::bubble::{Bubble, BubbleVariant};
use incular::prelude::*;

pub fn ghost() -> Widget {
    Bubble::new(
        "There are two ways to do this. The first keeps the old files and adds \
         the new ones beside them, so nothing can break while you try it.",
    )
    .variant(BubbleVariant::Ghost)
    .into()
}
```

### Destructive

For a message that did not arrive.

```rust
use crate::ui::bubble::{Bubble, BubbleSide, BubbleVariant};
use incular::prelude::*;

pub fn destructive() -> Widget {
    Bubble::new("Not sent. Check your connection.")
        .variant(BubbleVariant::Destructive)
        .side(BubbleSide::End)
        .into()
}
```

### Reactions

```rust
use crate::ui::{
    bubble::{Bubble, BubbleVariant, reactions},
    icons::lucide, theme::hex, vector::vector,
};
use incular::prelude::*;

pub fn with_reactions() -> Widget {
    let heart = vector(lucide::HEART, 14.0, hex(0xe1_1d_48));
    let star = vector(lucide::STAR, 14.0, hex(0xd9_77_06));
    Bubble::new("We are going to the lake on Saturday!")
        .variant(BubbleVariant::Secondary)
        .reactions(reactions(
            "A heart from Ada, a star from Alan",
            [heart, star],
        ))
        .into()
}
```

Its icons: `cargo incular add icons/lucide/heart icons/lucide/star`

### Suggested replies

Pressing one could send it.

```rust
use crate::ui::bubble::{Bubble, BubbleSide, BubbleVariant, bubbles};
use incular::prelude::*;

pub fn suggestions() -> Widget {
    let replies = ["Sounds good", "What time?", "I cannot make it"];
    bubbles(replies.map(|reply| {
        Bubble::new(reply)
            .variant(BubbleVariant::Outline)
            .side(BubbleSide::End)
            .on_press(|| {})
    }))
}
```

## ui/bubble.rs

```rust
//! What someone said, in a box as wide as the words.

use super::{
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::{config::Clip, prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// The side of a conversation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleSide {
    /// The left, or the right in right-to-left text: what others said.
    #[default]
    Start,
    /// The other side: what the user said.
    End,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BubbleVariant {
    #[default]
    Primary,
    Secondary,
    /// The primary colour, thinned.
    Tinted,
    Outline,
    /// No box, for long answers.
    Ghost,
    /// For a message that failed.
    Destructive,
}

#[derive(Clone)]
enum Content {
    Text(String),
    /// Something else, with its accessible name.
    Rich(String, Widget),
}

/// The widest is four fifths of the room it has.
#[derive(Clone)]
pub struct Bubble {
    content: Content,
    variant: BubbleVariant,
    side: BubbleSide,
    reactions: Option<Widget>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Bubble {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self::with(Content::Text(text.into()))
    }

    /// A bubble with more than text in it. `label` is its name where it can be
    /// pressed.
    #[must_use]
    pub fn rich(label: impl Into<String>, content: impl Into<Widget>) -> Self {
        Self::with(Content::Rich(label.into(), content.into()))
    }

    fn with(content: Content) -> Self {
        Self {
            content,
            variant: BubbleVariant::default(),
            side: BubbleSide::default(),
            reactions: None,
            on_press: None,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn side(mut self, side: BubbleSide) -> Self {
        self.side = side;
        self
    }

    /// A small widget over the lower edge, usually [`reactions`].
    #[must_use]
    pub fn reactions(mut self, reactions: impl Into<Widget>) -> Self {
        self.reactions = Some(reactions.into());
        self
    }

    /// Makes the bubble a button, for a suggested reply.
    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let (fill, text, border) = self.colors(theme);
        let fill = if state.hovered || state.pressed {
            mix(fill, theme.foreground, 8)
        } else {
            fill
        };
        let content: Widget = match &self.content {
            Content::Text(body) => Text::new(body.clone()).style(Theme::text(text)).into(),
            Content::Rich(_, content) => content.clone(),
        };
        let padding = if self.variant == BubbleVariant::Ghost {
            EdgeInsets::all(0.0)
        } else {
            EdgeInsets::symmetric(12.0, 8.0)
        };
        Container::new()
            .padding(padding)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(content)
            .into()
    }

    fn colors(&self, theme: &Theme) -> (Color, Color, Color) {
        let none = Color::TRANSPARENT;
        match self.variant {
            BubbleVariant::Primary => (theme.primary, theme.primary_foreground, none),
            BubbleVariant::Secondary => (theme.secondary, theme.secondary_foreground, none),
            BubbleVariant::Tinted => {
                let fill = mix(theme.background, theme.primary, 14);
                (fill, theme.foreground, none)
            }
            BubbleVariant::Outline => (theme.background, theme.foreground, theme.border),
            BubbleVariant::Ghost => (none, theme.foreground, none),
            BubbleVariant::Destructive => {
                let fill = mix(theme.background, theme.destructive, 10);
                (fill, theme.destructive_text(), none)
            }
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut bubble = self.on_press.clone().map_or_else(
            || self.draw(theme, Interaction::default()),
            |on_press| {
                let drawn = self.clone();
                let (Content::Text(label) | Content::Rich(label, _)) = &self.content;
                Pressable::new(label.clone(), move |theme, state| drawn.draw(theme, state))
                    .radius(theme.radius + 4.0)
                    .on_press(move || on_press())
                    .into()
            },
        );
        if let Some(reactions) = self.reactions.clone() {
            let reactions = PositionedDirectional::new(reactions).bottom(-16.0);
            let reactions = match self.side {
                BubbleSide::Start => reactions.end(12.0),
                BubbleSide::End => reactions.start(12.0),
            };
            let over = Stack::new([bubble, reactions.into()]).clip_behavior(Clip::None);
            // Room for what hangs over the edge.
            bubble = Padding::new(EdgeInsets::only(0.0, 0.0, 0.0, 16.0), over).into();
        }
        if self.variant == BubbleVariant::Ghost {
            return Row::new([Flexible::new(bubble)]).into();
        }
        let bubble = Flexible::new(bubble).flex(4).into();
        let rest: Widget = Expanded::new(SizedBox::shrink()).into();
        match self.side {
            BubbleSide::Start => Row::new([bubble, rest]),
            BubbleSide::End => Row::new([rest, bubble]).main_axis_alignment(MainAxisAlignment::End),
        }
        .into()
    }
}

impl From<Bubble> for Widget {
    fn from(value: Bubble) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

/// A pill for the edge of a [`Bubble`], with an icon or short text for each
/// reaction. `label` says who reacted and how.
#[must_use]
pub fn reactions(
    label: impl Into<String>,
    marks: impl IntoIterator<Item = impl Into<Widget>>,
) -> Widget {
    let (label, marks): (String, Vec<Widget>) =
        (label.into(), marks.into_iter().map(Into::into).collect());
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let row = Row::new(marks.iter().cloned())
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
        let pill = Container::new()
            .height(26.0)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    // Cuts it out of the bubble.
                    .border(Border::new(2.0, theme.background))
                    .border_radius(BorderRadius::circular(13.0)),
            )
            .child(row);
        Semantics::new(ExcludeSemantics::new(pill))
            .role(SemanticRole::Image)
            .label(label.clone())
            .into()
    })
    .into()
}

/// Bubbles that belong together, one under the other.
#[must_use]
pub fn bubbles(bubbles: impl IntoIterator<Item = Bubble>) -> Widget {
    Column::new(bubbles)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(6.0)
        .into()
}
```
