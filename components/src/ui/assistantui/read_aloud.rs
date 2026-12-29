//! An answer that is read aloud, with the spoken word marked.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    elapsed::elapsed,
    evilcharts::chart::float,
    icon::{Glyph, icon},
    progress::Progress,
    theme::Theme,
    timer::every,
    toolui::panel::{panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{cmp::Ordering, rc::Rc, time::Duration};

/// How fast it can go.
const RATES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

/// It marks the words at the pace of a voice. Let your app speak them, and
/// set `spoken` as it does, for one that fits exactly.
#[derive(Clone)]
pub struct ReadAloud {
    words: Rc<[String]>,
    spoken: Signal<usize>,
    playing: Signal<bool>,
}

/// How long a word takes, at the usual speed.
const WORD: Duration = Duration::from_millis(340);

impl ReadAloud {
    /// `spoken` is the word that is read now, from 0.
    #[must_use]
    pub fn new(text: &str, spoken: Signal<usize>, playing: Signal<bool>) -> Self {
        Self {
            words: text.split_whitespace().map(str::to_owned).collect(),
            spoken,
            playing,
        }
    }

    fn text(&self, theme: &Theme) -> Widget {
        let now = self.spoken.get();
        let words = self.words.iter().enumerate().map(|(index, word)| {
            let (ink, fill) = match index.cmp(&now) {
                Ordering::Equal => (theme.primary_foreground, theme.primary),
                Ordering::Less => (theme.muted_foreground, Color::TRANSPARENT),
                Ordering::Greater => (theme.card_foreground, Color::TRANSPARENT),
            };
            Container::new()
                .padding(EdgeInsets::symmetric(2.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(Text::new(word.clone()).style(Theme::text(ink)))
        });
        let words = Wrap::new(words).run_spacing(4.0);
        Semantics::new(ExcludeSemantics::new(words))
            .label(self.words.join(" "))
            .into()
    }

    fn build(&self, rate: &Signal<usize>, theme: &Theme) -> Widget {
        let (now, count) = (self.spoken.get(), self.words.len());
        let playing = self.playing.get();
        let speed = speed(rate.get());
        let (label, glyph) = if playing {
            ("Pause", Glyph::Pause)
        } else {
            ("Play", Glyph::Play)
        };
        let (toggle, spoken) = (self.playing.clone(), self.spoken.clone());
        let play = Button::icon(label, move |color| icon(glyph, 14.0, color))
            .variant(ButtonVariant::Outline)
            .enabled(count > 0)
            .on_press(move || {
                if now + 1 >= count && !playing {
                    spoken.set(0);
                }
                toggle.set(!playing);
            });
        let time = |words: usize| elapsed(WORD.mul_f32(float(words) / speed));
        let time = format!("{} / {}", time(now), time(count));
        let time = Text::new(time).style(Theme::small(theme.muted_foreground));
        let done = float(now + 1) / float(count).max(1.0);
        let rate = rate.clone();
        let faster = Button::new(format!("{speed}×"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_press(move || rate.update(|rate| *rate = (*rate + 1) % RATES.len()));
        let foot = Row::new([
            play.into(),
            Widget::from(Expanded::new(Progress::new("Read", done.min(1.0)))),
            time.into(),
            faster.into(),
        ])
        .spacing(10.0);
        panel(
            theme,
            "Read aloud",
            stack([self.text(theme), foot.into()], 16.0),
        )
    }
}

fn speed(rate: usize) -> f32 {
    RATES.get(rate).copied().unwrap_or(1.0)
}

impl From<ReadAloud> for Widget {
    fn from(value: ReadAloud) -> Self {
        Self::with_mounted_value(
            || Signal::new(0_usize),
            move |rate, context| {
                let period = WORD.div_f32(speed(rate.get()));
                let shown = value.build(rate, &Theme::of(context));
                let (spoken, playing) = (value.spoken.clone(), value.playing.clone());
                let last = value.words.len().saturating_sub(1);
                let tick = move || {
                    if spoken.get_untracked() >= last {
                        playing.set(false);
                    } else {
                        spoken.update(|spoken| *spoken += 1);
                    }
                };
                every(period, value.playing.clone(), tick, shown)
            },
        )
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
