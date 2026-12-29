# Voice picker

Picks a voice by listening to it first.

```sh
cargo incular add elevenlabs/voice_picker
```

- Works with incular 0.1.6
- Also adds: elevenlabs/orb, field_popover, icon, input, pressable, theme

## Usage

```rust
use crate::ui::elevenlabs::voice_picker::{Voice, VoicePicker};
use incular::prelude::*;

pub fn preview() -> Widget {
    VoicePicker::new(
        [
            Voice::new("Carys", "Welsh, warm, for stories"),
            Voice::new("Milo", "Young, quick, for games"),
            Voice::new("Odette", "Older, calm, for the news"),
            Voice::new("Sam", "Deep and slow"),
        ],
        Signal::new(Some(0)),
        Signal::new(None),
    )
    .into()
}
```

## ui/elevenlabs/voice_picker.rs

```rust
//! Picks a voice by listening to it first.

use super::{
    super::{
        field_popover::FieldPopover,
        icon::{Glyph, icon},
        input::Input,
        pressable::Pressable,
        theme::{Theme, hex},
    },
    orb::Orb,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Voice {
    pub name: String,
    /// What it sounds like, such as `Welsh, older`.
    pub about: String,
}

impl Voice {
    #[must_use]
    pub fn new(name: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
        }
    }
}

/// The chosen voice, and the one that is being played, are signals you own.
/// They count from 0. Play what `playing` says with your audio code.
#[derive(Clone)]
pub struct VoicePicker {
    voices: Rc<[Voice]>,
    chosen: Signal<Option<usize>>,
    playing: Signal<Option<usize>>,
}

impl VoicePicker {
    #[must_use]
    pub fn new(
        voices: impl IntoIterator<Item = Voice>,
        chosen: Signal<Option<usize>>,
        playing: Signal<Option<usize>>,
    ) -> Self {
        Self {
            voices: voices.into_iter().collect(),
            chosen,
            playing,
        }
    }

    /// Each voice has its own colours.
    fn orb(&self, index: usize, size: f32) -> Widget {
        const COLORS: [(u32, u32); 5] = [
            (0xca_dc_fc, 0x5b_8d_ef),
            (0xfb_cf_e8, 0xdb_27_77),
            (0xbb_f7_d0, 0x05_96_69),
            (0xfd_e6_8a, 0xea_58_0c),
            (0xdd_d6_fe, 0x6d_28_d9),
        ];
        let loud = if self.playing.get() == Some(index) {
            0.7
        } else {
            0.0
        };
        let (light, deep) = COLORS[index % COLORS.len()];
        let name = self.voices[index].name.clone();
        let orb = Orb::new(name, Signal::new(loud)).colors(hex(light), hex(deep));
        SizedBox::new()
            .width(size)
            .height(size)
            .child(ExcludeSemantics::new(orb))
            .into()
    }

    fn listen(&self, index: usize) -> Widget {
        let on = self.playing.get() == Some(index);
        let (playing, orb) = (self.playing.clone(), self.orb(index, 32.0));
        let word = if on { "Stop" } else { "Listen to" };
        let label = format!("{word} {}", self.voices[index].name);
        Pressable::new(label, move |_, state| {
            let mut layers = vec![orb.clone()];
            if on || state.hovered || state.focus_visible {
                let glyph = if on { Glyph::Pause } else { Glyph::Play };
                let mark = Container::new()
                    .alignment(Alignment::CENTER)
                    .decoration(
                        BoxDecoration::new()
                            .color(Color::rgba(0, 0, 0, 110))
                            .border_radius(BorderRadius::circular(16.0)),
                    )
                    .child(icon(glyph, 14.0, Color::WHITE));
                layers.push(Positioned::fill(mark).into());
            }
            Stack::new(layers).into()
        })
        .radius(16.0)
        .on_press(move || {
            playing.set((!on).then_some(index));
        })
        .into()
    }

    fn row(&self, index: usize, close: &Rc<dyn Fn()>) -> Widget {
        let voice = self.voices[index].clone();
        let on = self.chosen.get() == Some(index);
        let (chosen, close, about) = (self.chosen.clone(), close.clone(), voice.about.clone());
        let choose = Pressable::new(voice.name.clone(), move |theme, state| {
            let back = if state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let words = Column::new([
                Text::new(voice.name.clone()).style(Theme::label(theme.popover_foreground)),
                Text::new(voice.about.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
            let mut parts = vec![Widget::from(Expanded::new(words))];
            if on {
                parts.push(icon(Glyph::Check, 16.0, theme.popover_foreground));
            }
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(back)
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .child(Row::new(parts))
                .into()
        })
        .radius(6.0)
        .semantics(move |semantics| {
            semantics
                .role(SemanticRole::Radio)
                .checked(on)
                .description(about.clone())
        })
        .on_press(move || {
            chosen.set(Some(index));
            close();
        });
        Row::new([self.listen(index), Expanded::new(choose).into()])
            .spacing(8.0)
            .into()
    }

    fn panel(&self, find: &TextEditingController, close: &Rc<dyn Fn()>, theme: &Theme) -> Widget {
        let words = find.text().to_lowercase();
        let found: Vec<Widget> = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, voice)| {
                let known = format!("{} {}", voice.name, voice.about).to_lowercase();
                words.split_whitespace().all(|word| known.contains(word))
            })
            .map(|(index, _)| self.row(index, close))
            .collect();
        let mut parts: Vec<Widget> = vec![
            Input::new("Search voices", find.clone())
                .placeholder("Search voices")
                .into(),
            SizedBox::new().height(8.0).into(),
        ];
        if found.is_empty() {
            let none = Text::new("No voice found").style(Theme::text(theme.muted_foreground));
            parts.push(Padding::new(EdgeInsets::all(8.0), none).into());
        }
        parts.extend(found);
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(2.0);
        SizedBox::new().width(260.0).child(parts).into()
    }

    fn build(&self, find: &TextEditingController) -> Widget {
        let (own, find) = (self.clone(), find.clone());
        let chosen = self.chosen.get().filter(|index| *index < self.voices.len());
        let name = chosen.map(|index| self.voices[index].name.clone());
        let mut field = FieldPopover::new("Voice", name, move |_, panel| {
            let (own, find, panel) = (own.clone(), find.clone(), panel.clone());
            let close: Rc<dyn Fn()> = Rc::new(move || panel.close());
            Builder::new(move |context| own.panel(&find, &close, &Theme::of(context))).into()
        })
        .placeholder("Choose a voice")
        .padding(8.0);
        if let Some(index) = chosen {
            let orb = self.orb(index, 20.0);
            field = field.leading(Padding::new(EdgeInsets::only(0.0, 0.0, 8.0, 0.0), orb));
        }
        SizedBox::new().width(276.0).child(field).into()
    }
}

impl From<VoicePicker> for Widget {
    fn from(value: VoicePicker) -> Self {
        Self::with_mounted_value(TextEditingController::new, move |find, _| value.build(find))
    }
}

// Adapted from ElevenLabs UI, <https://github.com/elevenlabs/ui>, under the MIT License:
//
// Copyright (c) 2025 Eleven Labs Inc.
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
