# Letters

Text in pieces that move one after the other: what animated text shares.

```sh
cargo incular add letters
```

- Works with incular 0.1.6
- Also adds: drawing, motion

## ui/letters.rs

```rust
//! Text in pieces that move one after the other: what animated text shares.

use super::{
    drawing::scatter,
    motion::{Looping, step},
};
use incular::{
    painting::{BlendMode, LinearGradient},
    prelude::*,
    text::{RichText, TextAffinity, TextPainter, TextSpan},
    widgets::{ExcludeSemantics, ShaderMask, TweenAnimationBuilder},
};
use std::time::Duration;

/// What an animation moves at a time.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Split {
    #[default]
    Letters,
    /// Whole words. Scripts whose letters connect always move by word.
    Words,
}

/// Whether `text` is in a script written from right to left.
#[must_use]
pub fn right_to_left(text: &str) -> bool {
    text.chars().any(|letter| {
        matches!(letter, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
    })
}

/// The letters of `text`, each with the accents and joiners that follow it.
#[must_use]
pub fn letters(text: &str) -> Vec<String> {
    let mut letters: Vec<String> = Vec::new();
    let mut joined = false;
    for letter in text.chars() {
        let mark = matches!(letter,
            '\u{300}'..='\u{36f}' | '\u{200d}' | '\u{20d0}'..='\u{20ff}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}');
        match letters.last_mut() {
            Some(last) if mark || joined => last.push(letter),
            _ => letters.push(letter.into()),
        }
        joined = letter == '\u{200d}';
    }
    letters
}

/// The pieces of every word.
fn pieces(text: &str, split: Split) -> Vec<Vec<String>> {
    let whole = split == Split::Words || right_to_left(text);
    text.split_whitespace()
        .map(|word| {
            if whole {
                vec![word.to_owned()]
            } else {
                letters(word)
            }
        })
        .collect()
}

/// How many pieces `text` has.
#[must_use]
pub fn count(text: &str, split: Split) -> usize {
    pieces(text, split).iter().map(Vec::len).sum()
}

/// Lays out `text` in pieces, which `place` moves given the number of each.
/// Lines break between words.
#[must_use]
pub fn lay_out(
    text: &str,
    split: Split,
    style: &TextStyle,
    mut place: impl FnMut(usize, Text) -> Widget,
) -> Widget {
    let mut index = 0;
    let words = pieces(text, split).into_iter().map(|word| {
        let mut parts: Vec<Widget> = Vec::new();
        for piece in word {
            let piece = Text::new(piece).style(style.clone()).max_lines(Some(1));
            parts.push(place(index, piece));
            index += 1;
        }
        // A plain space at the end of a text has no width.
        parts.push(Text::new("\u{a0}").style(style.clone()).into());
        Row::new(parts).main_axis_size(MainAxisSize::Min)
    });
    let direction = if right_to_left(text) {
        TextDirection::Rtl
    } else {
        TextDirection::Ltr
    };
    Directionality::new(direction, Wrap::new(words)).into()
}

/// `drawn`, which assistive technology reads as `text`, once and whole.
#[must_use]
pub fn spoken(text: impl Into<String>, drawn: impl Into<Widget>) -> Widget {
    Semantics::new(ExcludeSemantics::new(drawn))
        .label(text)
        .into()
}

/// The timing of pieces that start one after the other.
#[derive(Clone, Copy, Debug)]
pub struct Stagger {
    /// How long after its neighbour each piece starts.
    pub each: Duration,
    /// How long a piece moves.
    pub own: Duration,
    pub count: usize,
}

impl Stagger {
    #[must_use]
    pub fn total(&self) -> Duration {
        let after = u32::try_from(self.count.saturating_sub(1)).unwrap_or(u32::MAX);
        // An animation needs some time, however short.
        (self.each.saturating_mul(after) + self.own).max(Duration::from_millis(1))
    }

    /// How far piece `index` is, from 0 to 1, once `phase` of the total time
    /// is over.
    #[must_use]
    pub fn at(&self, phase: f32, index: usize) -> f32 {
        let start = self
            .each
            .saturating_mul(u32::try_from(index).unwrap_or(u32::MAX));
        let since = phase.mul_add(self.total().as_secs_f32(), -start.as_secs_f32());
        let part = since / self.own.as_secs_f32().max(0.001);
        Curve::EaseOutCubic.transform(part.clamp(0.0, 1.0))
    }
}

/// Moves a phase from 0 to `target` in `duration`, and on to every later
/// target.
#[must_use]
pub fn run(target: f32, duration: Duration, build: impl Fn(f32) -> Widget + 'static) -> Widget {
    TweenAnimationBuilder::new(target, duration, move |_, phase, _| build(phase))
        .begin(0.0)
        .curve(Curve::Linear)
        .into()
}

/// `text` with a band of `light` that passes over it again and again.
#[must_use]
pub fn shimmer(text: &str, style: &TextStyle, light: Color, period: Duration) -> Widget {
    /// How many letters the band reaches on either side.
    const REACH: f32 = 4.0;
    let (letters, style) = (letters(text), style.clone());
    let base = style.color;
    let length = position(letters.len());
    let sweep = Looping::new(period, move |phase| {
        let band = phase.mul_add(2.0f32.mul_add(REACH, length), -REACH);
        let spans = letters.iter().enumerate().map(|(index, letter)| {
            let near = 1.0 - (position(index) - band).abs() / REACH;
            let color = base.lerp_unclamped(light, near.clamp(0.0, 1.0));
            TextSpan::new(letter.clone()).style(style.clone().color(color))
        });
        RichText::new(TextSpan::empty().style(style.clone()).children(spans)).into()
    })
    .still(0.5);
    spoken(text, sweep)
}

/// `index` as a coordinate.
#[must_use]
pub fn position(index: usize) -> f32 {
    f32::from(u16::try_from(index).unwrap_or(u16::MAX))
}

/// Letters and digits for a jumble.
pub const JUMBLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// `text` with all but the first `settled` part of it, from 0 to 1, replaced
/// by letters of `jumble` that differ at every `turn`. Spaces stay.
#[must_use]
pub fn scrambled(text: &str, jumble: &str, settled: f32, turn: usize) -> String {
    let (letters, jumble) = (self::letters(text), self::letters(jumble));
    let settled = settled * position(letters.len());
    let shown = letters.iter().enumerate().map(|(index, letter)| {
        if position(index) < settled || letter.trim().is_empty() || jumble.is_empty() {
            return letter.as_str();
        }
        let seed = u16::try_from(turn * 131 + index).unwrap_or(u16::MAX);
        let (picked, _) = step(scatter(seed), jumble.len());
        jumble[picked].as_str()
    });
    shown.collect()
}

/// `child`, usually text, in the colours of a gradient. `shader` is given the
/// size of the child.
#[must_use]
pub fn tinted(
    child: impl Into<Widget>,
    shader: impl Fn(Size) -> LinearGradient + 'static,
) -> Widget {
    ShaderMask::new(move |bounds: Rect| shader(bounds.size).into(), child)
        .blend_mode(BlendMode::SrcIn)
        .into()
}

/// Where each of the letters of a line of text starts, and where the last
/// one ends.
#[must_use]
pub fn places(letters: &[String], size: f32, style: &TextStyle) -> Vec<f32> {
    let text = TextSpan::new(letters.concat()).style(style.clone().font_size(size));
    let mut line = TextPainter::with_span(text, TextDirection::Ltr);
    let ready = line.layout(0.0, f32::INFINITY).is_ok();
    let mut end = 0;
    let ends = letters.iter().map(|letter| {
        end += letter.len();
        end
    });
    std::iter::once(0)
        .chain(ends)
        .enumerate()
        .map(|(index, byte)| {
            let caret = ready.then(|| line.caret_offset(byte, TextAffinity::Downstream, 0.0).ok());
            // Nearly right, should the text not be measured.
            let guess = position(index) * size * 0.55;
            caret.flatten().map_or(guess, |caret| caret.x)
        })
        .collect()
}
```
