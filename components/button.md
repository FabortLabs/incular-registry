# Button

Buttons in six variants and four sizes.

```sh
cargo incular add button
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::button::Button;
use incular::prelude::*;

pub fn preview() -> Widget {
    let presses = Signal::new(0_u32);
    Builder::new(move |_| {
        let pressed = presses.clone();
        Button::new(format!("Pressed {} times", presses.get()))
            .on_press(move || pressed.update(|count| *count += 1))
            .into()
    })
    .into()
}
```

## Examples

### Secondary

For the actions beside the main one.

```rust
use crate::ui::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn secondary() -> Widget {
    Button::new("Secondary")
        .variant(ButtonVariant::Secondary)
        .into()
}
```

### Outline

```rust
use crate::ui::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn outline() -> Widget {
    Button::new("Outline")
        .variant(ButtonVariant::Outline)
        .into()
}
```

### Ghost

No box until the pointer is on it, for toolbars and lists.

```rust
use crate::ui::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn ghost() -> Widget {
    Button::new("Ghost").variant(ButtonVariant::Ghost).into()
}
```

### Destructive

For actions that delete or cannot be undone.

```rust
use crate::ui::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn destructive() -> Widget {
    Button::new("Delete")
        .variant(ButtonVariant::Destructive)
        .into()
}
```

### Link

```rust
use crate::ui::button::{Button, ButtonVariant};
use incular::prelude::*;

pub fn link() -> Widget {
    Button::new("Read more").variant(ButtonVariant::Link).into()
}
```

### Sizes

```rust
use crate::ui::button::{Button, ButtonSize};
use incular::prelude::*;

pub fn sizes() -> Widget {
    Row::new([
        Button::new("Small").size(ButtonSize::Small),
        Button::new("Medium"),
        Button::new("Large").size(ButtonSize::Large),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

### Icon

Only an icon. The label is still what screen readers say.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
};
use incular::prelude::*;

pub fn icon_only() -> Widget {
    Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
        .variant(ButtonVariant::Outline)
        .into()
}
```

### With an icon

`leading` puts it before the label and `trailing` after it.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
};
use incular::prelude::*;

pub fn with_icon() -> Widget {
    Row::new([
        Button::new("New project").leading(|color| icon(Glyph::Plus, 16.0, color)),
        Button::new("Next")
            .variant(ButtonVariant::Outline)
            .trailing(|color| icon(Glyph::ChevronRight, 16.0, color)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}
```

### Loading

A spinner in place of the icon, while the button is off.

```rust
use crate::ui::{button::Button, spinner::Spinner};
use incular::prelude::*;

pub fn loading() -> Widget {
    Button::new("Saving")
        .leading(|color| Spinner::new("Saving").size(16.0).color(color).into())
        .enabled(false)
        .into()
}
```

### Disabled

```rust
use crate::ui::button::Button;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Button::new("Not yet").enabled(false).into()
}
```

## ui/button.rs

```rust
//! Buttons in six variants and four sizes.

use super::{
    pressable::{Interaction, Pressable},
    theme::{Theme, mix},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    /// No box until hovered.
    Ghost,
    /// For actions that delete or cannot be undone.
    Destructive,
    /// Looks like a text link.
    Link,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
    /// A square for a single icon.
    Icon,
}

impl ButtonSize {
    const fn height(self) -> f32 {
        match self {
            Self::Small => 32.0,
            Self::Medium | Self::Icon => 36.0,
            Self::Large => 40.0,
        }
    }

    const fn padding(self) -> f32 {
        match self {
            Self::Small => 12.0,
            Self::Medium => 16.0,
            Self::Large => 24.0,
            Self::Icon => 0.0,
        }
    }
}

/// The fill, content colour and outline of a button.
struct Look {
    fill: Color,
    content: Color,
    border: Color,
}

fn look(theme: &Theme, variant: ButtonVariant, state: Interaction) -> Look {
    let solid = |fill: Color, content: Color| {
        let shade = match (state.pressed, state.hovered) {
            (true, _) => 20,
            (false, true) => 10,
            (false, false) => 0,
        };
        Look {
            fill: mix(fill, theme.background, shade),
            content,
            border: Color::TRANSPARENT,
        }
    };
    let quiet = |border: Color| {
        let active = state.hovered || state.pressed;
        Look {
            fill: if active {
                theme.accent
            } else {
                Color::TRANSPARENT
            },
            content: if active {
                theme.accent_foreground
            } else {
                theme.foreground
            },
            border,
        }
    };
    match variant {
        ButtonVariant::Primary => solid(theme.primary, theme.primary_foreground),
        ButtonVariant::Secondary => solid(theme.secondary, theme.secondary_foreground),
        ButtonVariant::Destructive => solid(theme.destructive, theme.destructive_foreground),
        ButtonVariant::Outline => quiet(theme.input),
        ButtonVariant::Ghost => quiet(Color::TRANSPARENT),
        ButtonVariant::Link => Look {
            fill: Color::TRANSPARENT,
            content: theme.foreground,
            border: Color::TRANSPARENT,
        },
    }
}

/// Builds an icon in the button's content colour.
type IconBuilder = Rc<dyn Fn(Color) -> Widget>;

/// A button with a label, an icon or both.
#[derive(Clone)]
pub struct Button {
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    enabled: bool,
    leading: Option<IconBuilder>,
    trailing: Option<IconBuilder>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Button {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            enabled: true,
            leading: None,
            trailing: None,
            on_press: None,
        }
    }

    /// A square button showing only an icon. `label` is its accessible name.
    #[must_use]
    pub fn icon(label: impl Into<String>, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        Self::new(label).size(ButtonSize::Icon).leading(icon)
    }

    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// An icon before the label, built in the label's colour.
    #[must_use]
    pub fn leading(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.leading = Some(Rc::new(icon));
        self
    }

    /// An icon after the label, built in the label's colour.
    #[must_use]
    pub fn trailing(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.trailing = Some(Rc::new(icon));
        self
    }

    #[must_use]
    pub fn on_press(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(callback));
        self
    }

    /// The unstyled control under the button, for setting its focus node, key
    /// handling or semantics.
    #[must_use]
    pub fn into_pressable(self) -> Pressable {
        let drawn = self.clone();
        let mut pressable =
            Pressable::new(self.label, move |theme, state| drawn.draw(theme, state))
                .enabled(self.enabled);
        if let Some(on_press) = self.on_press {
            pressable = pressable.on_press(move || on_press());
        }
        pressable
    }

    fn draw(&self, theme: &Theme, state: Interaction) -> Widget {
        let look = look(theme, self.variant, state);
        let mut children: Vec<Widget> = Vec::new();
        children.extend(self.leading.as_ref().map(|icon| icon(look.content)));
        if self.size != ButtonSize::Icon {
            let mut style = Theme::label(look.content);
            if self.variant == ButtonVariant::Link && state.hovered {
                style = style.decoration(TextDecoration::UNDERLINE);
            }
            children.push(
                Text::new(self.label.clone())
                    .style(style)
                    .max_lines(Some(1))
                    .into(),
            );
        }
        children.extend(self.trailing.as_ref().map(|icon| icon(look.content)));

        let row = Row::new(children)
            .main_axis_size(MainAxisSize::Min)
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(8.0);
        let mut container = Container::new()
            .height(self.size.height())
            .padding(EdgeInsets::symmetric(self.size.padding(), 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(look.fill)
                    .border(Border::new(1.0, look.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(row);
        if self.size == ButtonSize::Icon {
            container = container.width(self.size.height());
        }
        Opacity::new(if state.enabled { 1.0 } else { 0.5 }, container).into()
    }
}

impl From<Button> for Widget {
    fn from(value: Button) -> Self {
        value.into_pressable().into()
    }
}
```
