# Avatar picker

Picks a face for a profile, drawn from a name or at random.

```sh
cargo incular add kokonutui/avatar_picker
```

- Works with incular 0.1.6
- Also adds: button, kokonutui/face, marks, motion, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::kokonutui::avatar_picker::AvatarPicker;
use incular::prelude::*;

pub fn preview() -> Widget {
    let seeds = ["Ada", "Linus", "Grace", "Edsger", "Barbara"];
    AvatarPicker::new(Signal::new("Grace".into()), seeds).into()
}
```

## Examples

### The face alone

```rust
use crate::ui::kokonutui::face::{Face, face};
use incular::prelude::*;

pub fn alone() -> Widget {
    let names = ["Maya Chen", "Tomás Rivera", "Ines Haddad", "Jun Park"];
    let faces = names.map(|name| ClipRRect::new(16.0, face(Face::new(name), 72.0)));
    Row::new(faces)
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
```

## ui/kokonutui/avatar_picker.rs

```rust
//! Picks a face for a profile, drawn from a name or at random.

use super::{
    super::{
        button::{Button, ButtonVariant},
        marks::{Mark, mark},
        motion::glide,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    face::{Face, face},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{cell::Cell, rc::Rc, time::Duration};

type Changed = Rc<dyn Fn(&str)>;

/// The picked face is a signal you own: the seed that [`Face::new`] draws it
/// from, which is all you have to store.
#[derive(Clone)]
pub struct AvatarPicker {
    seed: Signal<String>,
    seeds: Rc<[String]>,
    on_change: Option<Changed>,
}

impl AvatarPicker {
    /// `seeds` are the faces to choose from, such as the user's name and some
    /// others.
    #[must_use]
    pub fn new(seed: Signal<String>, seeds: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            seed,
            seeds: seeds.into_iter().map(Into::into).collect(),
            on_change: None,
        }
    }

    /// Called with the seed that the user picks.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(&str) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn pick(&self, seed: &str) {
        if self.seed.set(seed.to_owned())
            && let Some(on_change) = &self.on_change
        {
            on_change(seed);
        }
    }

    fn choices(&self, theme: &Theme, seed: &str) -> Widget {
        const SIZE: f32 = 44.0;
        let choices = self.seeds.iter().map(|own| {
            let (picker, own) = (self.clone(), own.clone());
            let shown = Face::new(&own);
            let ring = if own == seed {
                theme.foreground
            } else {
                Color::TRANSPARENT
            };
            let look = Container::new()
                .padding(EdgeInsets::all(3.0))
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(2.0, ring))
                        .border_radius(BorderRadius::circular(SIZE / 2.0 + 5.0)),
                )
                .child(ClipOval::new(face(shown.clone(), SIZE)));
            Choice {
                enabled: true,
                control: Rc::new(move |selected| {
                    let look = look.clone();
                    Pressable::new(shown.description.clone(), move |_, _| look.clone().into())
                        .radius(SIZE / 2.0 + 5.0)
                        .semantics(move |face| face.role(SemanticRole::Radio).checked(selected))
                }),
                on_select: Rc::new(move || picker.pick(&own)),
            }
        });
        let selected = self.seeds.iter().position(|own| own == seed);
        let group = RovingGroup::new(Direction::Horizontal, choices, selected, |faces| {
            Wrap::new(faces).spacing(4.0).run_spacing(4.0).into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("Faces")
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, turn: &Rc<Cell<u32>>, theme: &Theme) -> Widget {
        const SIZE: f32 = 128.0;
        let seed = self.seed.get();
        let goal = Face::new(&seed);
        let description = goal.description.clone();
        let shown = glide(goal.clone(), goal, Duration::from_millis(420), |shown| {
            ClipOval::new(face(shown, SIZE)).into()
        });
        let shown = Semantics::new(ExcludeSemantics::new(shown))
            .role(SemanticRole::Image)
            .label(description)
            .live_region(true);
        let (picker, turn) = (self.clone(), turn.clone());
        let another = Button::new("Another face")
            .variant(ButtonVariant::Outline)
            .leading(|color| mark(Mark::Retry, 16.0, color))
            .on_press(move || {
                turn.set(turn.get().wrapping_add(1));
                picker.pick(&format!("{seed} {}", turn.get()));
            });
        Column::new([
            Widget::from(shown),
            self.choices(theme, &self.seed.get()),
            another.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
    }
}

impl From<AvatarPicker> for Widget {
    fn from(value: AvatarPicker) -> Self {
        Self::with_mounted_value(Rc::default, move |turn, context| {
            value.build(turn, &Theme::of(context))
        })
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
