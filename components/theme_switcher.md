# Theme switcher

A choice between the light theme, the dark one and the system's.

```sh
cargo incular add theme_switcher
```

- Works with incular 0.1.6
- Also adds: icon, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::{card::Card, theme_switcher::{ThemeChoice, ThemeSwitcher}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let choice = Signal::new(ThemeChoice::System);
    // An app does this once, around everything.
    Builder::new(move |context| {
        let theme = choice.get().theme(context);
        theme.scope(
            Card::new()
                .title("Appearance")
                .description("How the app looks on this device.")
                .child(ThemeSwitcher::new(choice.clone())),
        )
    })
    .into()
}
```

## ui/theme_switcher.rs

```rust
//! A choice between the light theme, the dark one and the system's.

use super::{
    icon::{Glyph, icon},
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// The theme the user wants.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemeChoice {
    Light,
    Dark,
    /// Whichever the operating system uses, now and when it changes.
    #[default]
    System,
}

impl ThemeChoice {
    /// The theme to give [`Theme::scope`]. The caller rebuilds when the
    /// system changes between light and dark.
    #[must_use]
    pub fn theme(self, context: &BuildContext<'_>) -> Theme {
        self.theme_on(
            MediaQuery::maybe_platform_brightness_of(context).unwrap_or(Brightness::Light),
        )
    }

    /// The theme on a system that is set to `system`.
    #[must_use]
    pub const fn theme_on(self, system: Brightness) -> Theme {
        match (self, system) {
            (Self::Light, _) | (Self::System, Brightness::Light) => Theme::light(),
            (Self::Dark, _) | (Self::System, Brightness::Dark) => Theme::dark(),
        }
    }
}

/// Three icon buttons bound to a signal you own.
///
/// It only sets the signal: read it where the app calls [`Theme::scope`],
/// with [`ThemeChoice::theme`].
#[derive(Clone)]
pub struct ThemeSwitcher {
    choice: Signal<ThemeChoice>,
    on_change: Option<Rc<dyn Fn(ThemeChoice)>>,
}

impl ThemeSwitcher {
    #[must_use]
    pub fn new(choice: Signal<ThemeChoice>) -> Self {
        Self {
            choice,
            on_change: None,
        }
    }

    /// Called after the user picks a theme, to save it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(ThemeChoice) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const OPTIONS: [(ThemeChoice, &str, Glyph); 3] = [
            (ThemeChoice::Light, "Light", Glyph::Sun),
            (ThemeChoice::Dark, "Dark", Glyph::Moon),
            (ThemeChoice::System, "System", Glyph::Monitor),
        ];
        let current = self.choice.get();
        let selected = OPTIONS.iter().position(|(choice, ..)| *choice == current);
        let choices = OPTIONS.map(|(choice, label, glyph)| {
            let (signal, on_change) = (self.choice.clone(), self.on_change.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |selected| control(label, glyph, selected)),
                on_select: Rc::new(move || {
                    signal.set(choice);
                    if let Some(on_change) = &on_change {
                        on_change(choice);
                    }
                }),
            }
        });
        let decoration = BoxDecoration::new()
            .border(Border::new(1.0, theme.border))
            .border_radius(BorderRadius::circular(18.0));
        let group = RovingGroup::new(Direction::Horizontal, choices, selected, move |controls| {
            Container::new()
                .padding(EdgeInsets::all(3.0))
                .decoration(decoration.clone())
                .child(
                    Row::new(controls)
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(2.0),
                )
                .into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("Theme")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(label: &str, glyph: Glyph, selected: bool) -> Pressable {
    const SIZE: f32 = 28.0;
    Pressable::new(label, move |theme, state| {
        let color = if selected || state.hovered {
            theme.accent_foreground
        } else {
            theme.muted_foreground
        };
        let (fill, border) = if selected {
            (theme.accent, theme.input)
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT)
        };
        Container::new()
            .width(SIZE)
            .height(SIZE)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, border))
                    .border_radius(BorderRadius::circular(SIZE / 2.0)),
            )
            .child(icon(glyph, 16.0, color))
            .into()
    })
    .radius(SIZE / 2.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

impl From<ThemeSwitcher> for Widget {
    fn from(value: ThemeSwitcher) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
```
