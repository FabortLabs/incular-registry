# Slider

A slider for one number or a range, by pointer and keyboard.

```sh
cargo incular add slider
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::slider::Slider;
use incular::prelude::*;

pub fn preview() -> Widget {
    Slider::new("Volume", Signal::new(40.0))
        .say(|value| format!("{value}%"))
        .into()
}
```

## Examples

### Range

Two handles, for the lowest and the highest.

```rust
use crate::ui::slider::Slider;
use incular::prelude::*;

pub fn range() -> Widget {
    let price = Signal::new((20.0, 75.0));
    Slider::range("Lowest price", "Highest price", price).into()
}
```

### Scale

The lowest and the highest value, and the steps between them.

```rust
use crate::ui::{slider::Slider, theme::Theme};
use incular::prelude::*;

pub fn scale() -> Widget {
    let stars = Signal::new(3.0);
    Column::new([
        Widget::from(Slider::new("Stars", stars.clone()).scale(1.0, 5.0, 1.0)),
        Builder::new(move |context| {
            Text::new(format!("{} of 5", stars.get()))
                .style(Theme::text(Theme::of(context).foreground))
                .into()
        })
        .into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(8.0)
    .into()
}
```

### Disabled

```rust
use crate::ui::slider::Slider;
use incular::prelude::*;

pub fn disabled() -> Widget {
    Slider::new("Balance", Signal::new(50.0))
        .enabled(false)
        .into()
}
```

## ui/slider.rs

```rust
//! A slider for one number or a range, by pointer and keyboard.

use super::{pressable::Pressable, theme::Theme};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{BuildContext, HitTestBehavior},
};
use std::{cell::Cell, rc::Rc};

/// The square a thumb can be pressed in.
const TARGET: f32 = 24.0;
const THUMB: f32 = 16.0;
const TRACK: f32 = 6.0;
/// Page Up and Page Down move this many steps.
const PAGE: f64 = 10.0;

/// The numbers a slider or number field can take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    min: f64,
    max: f64,
    step: f64,
}

impl Scale {
    /// The ends of the scale and the distance between its values. A step of
    /// zero or less counts as 1.
    #[must_use]
    pub const fn new(min: f64, max: f64, step: f64) -> Self {
        Self {
            min,
            max: max.max(min),
            step: if step > 0.0 { step } else { 1.0 },
        }
    }

    #[must_use]
    pub const fn min(&self) -> f64 {
        self.min
    }

    #[must_use]
    pub const fn max(&self) -> f64 {
        self.max
    }

    #[must_use]
    pub const fn step(&self) -> f64 {
        self.step
    }

    /// `value` with as many decimals as the step has.
    #[must_use]
    pub fn text(&self, value: f64) -> String {
        let step = self.step.to_string();
        let decimals = step
            .split_once('.')
            .map_or(0, |(_, decimals)| decimals.len());
        format!("{value:.decimals$}")
    }

    /// The multiple of the step from the minimum nearest to `value`, or an
    /// end of the scale.
    #[must_use]
    pub fn snap(&self, value: f64) -> f64 {
        if value.is_nan() || value <= self.min {
            return self.min;
        }
        if value >= self.max {
            return self.max;
        }
        let steps = ((value - self.min) / self.step).round();
        steps.mul_add(self.step, self.min).min(self.max)
    }

    /// Where `value` is, from 0 to 1.
    #[must_use]
    pub fn fraction(&self, value: f64) -> f32 {
        let length = self.max - self.min;
        if length <= 0.0 {
            return 0.0;
        }
        #[expect(clippy::cast_possible_truncation, reason = "a pixel needs no more")]
        let fraction = ((value - self.min) / length) as f32;
        fraction.clamp(0.0, 1.0)
    }

    /// The value `key` moves to from `value`, before it is snapped.
    #[must_use]
    pub fn key(&self, key: Code, value: f64, text: TextDirection) -> Option<f64> {
        let forward = if text == TextDirection::Rtl {
            -1.0
        } else {
            1.0
        };
        let steps = match key {
            Code::ArrowUp => 1.0,
            Code::ArrowDown => -1.0,
            Code::ArrowRight => forward,
            Code::ArrowLeft => -forward,
            Code::PageUp => PAGE,
            Code::PageDown => -PAGE,
            Code::Home => return Some(self.min),
            Code::End => return Some(self.max),
            _ => return None,
        };
        Some(self.step.mul_add(steps, value))
    }
}

/// The value or values a slider is bound to.
#[derive(Clone)]
enum Values {
    One(Signal<f64>, Option<Rc<dyn Fn(f64)>>),
    Range(Signal<(f64, f64)>, Option<RangeCallback>),
}

type RangeCallback = Rc<dyn Fn((f64, f64))>;
type Say = Rc<dyn Fn(f64) -> String>;
type Track = Rc<dyn Fn(f32) -> LinearGradient>;

/// A slider bound to a signal you own.
#[derive(Clone)]
pub struct Slider {
    labels: Vec<String>,
    values: Values,
    scale: Scale,
    enabled: bool,
    say: Say,
    track: Option<Track>,
}

/// The state one mounted slider keeps between builds.
#[derive(Clone, Default)]
struct Local {
    nodes: [FocusNode; 2],
    /// The thumb being dragged.
    dragged: Rc<Cell<usize>>,
}

impl Slider {
    /// Picks one number, from 0 to 100 in steps of 1 at first. `label` is the
    /// accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Signal<f64>) -> Self {
        Self::with(vec![label.into()], Values::One(value, None))
    }

    /// Picks a lowest and a highest number, each with its own accessible
    /// name.
    #[must_use]
    pub fn range(
        lowest: impl Into<String>,
        highest: impl Into<String>,
        values: Signal<(f64, f64)>,
    ) -> Self {
        Self::with(
            vec![lowest.into(), highest.into()],
            Values::Range(values, None),
        )
    }

    fn with(labels: Vec<String>, values: Values) -> Self {
        Self {
            labels,
            values,
            scale: Scale::new(0.0, 100.0, 1.0),
            enabled: true,
            say: Rc::new(|value| value.to_string()),
            track: None,
        }
    }

    /// The ends of the scale and the distance between its values. A step of
    /// zero or less counts as 1.
    #[must_use]
    pub fn scale(mut self, min: f64, max: f64, step: f64) -> Self {
        self.scale = Scale::new(min, max, step);
        self
    }

    /// How assistive technology reads a value, such as with its unit.
    #[must_use]
    pub fn say(mut self, say: impl Fn(f64) -> String + 'static) -> Self {
        self.say = Rc::new(say);
        self
    }

    /// Paints the track with a gradient made for its width.
    #[must_use]
    pub fn track(mut self, track: impl Fn(f32) -> LinearGradient + 'static) -> Self {
        self.track = Some(Rc::new(track));
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the new number after the user changes it. It does nothing
    /// for a range.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(f64) + 'static) -> Self {
        if let Values::One(_, on_change) = &mut self.values {
            *on_change = Some(Rc::new(callback));
        }
        self
    }

    /// Called with the new range after the user changes it. It does nothing
    /// for a single number.
    #[must_use]
    pub fn on_range_change(mut self, callback: impl Fn((f64, f64)) + 'static) -> Self {
        if let Values::Range(_, on_change) = &mut self.values {
            *on_change = Some(Rc::new(callback));
        }
        self
    }

    /// The value of each thumb.
    fn read(&self) -> Vec<f64> {
        match &self.values {
            Values::One(value, _) => vec![value.get()],
            Values::Range(values, _) => {
                let (low, high) = values.get();
                vec![low, high]
            }
        }
    }

    /// Moves a thumb, which stops at the other one.
    fn set(&self, thumb: usize, value: f64) {
        let value = self.scale.snap(value);
        match &self.values {
            Values::One(signal, on_change) => {
                if signal.get_untracked().to_bits() != value.to_bits() {
                    signal.set(value);
                    if let Some(on_change) = on_change {
                        on_change(value);
                    }
                }
            }
            Values::Range(signal, on_change) => {
                let old = signal.get_untracked();
                let new = if thumb == 0 {
                    (value.min(old.1), old.1)
                } else {
                    (old.0, value.max(old.0))
                };
                if new != old {
                    signal.set(new);
                    if let Some(on_change) = on_change {
                        on_change(new);
                    }
                }
            }
        }
    }

    /// The value under `x` on a slider `width` wide.
    fn value_at(&self, x: f32, width: f32, text: TextDirection) -> f64 {
        let part = ((x - TARGET / 2.0) / (width - TARGET).max(1.0)).clamp(0.0, 1.0);
        let part = if text == TextDirection::Rtl {
            1.0 - part
        } else {
            part
        };
        f64::from(part).mul_add(self.scale.max - self.scale.min, self.scale.min)
    }

    fn nearest(&self, value: f64) -> usize {
        match self.read()[..] {
            // Between equal thumbs, the one that can move there.
            [low, high] if value > low && (value - low) >= (high - value) => 1,
            _ => 0,
        }
    }

    fn thumb(&self, local: &Local, index: usize, value: f64, text: TextDirection) -> Widget {
        let (key, up, down) = (self.clone(), self.clone(), self.clone());
        let (scale, spoken, enabled) = (self.scale, (self.say)(value), self.enabled);
        Pressable::new(self.labels[index].clone(), |theme, _| {
            let dot = Container::new().width(THUMB).height(THUMB).decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(2.0, theme.primary))
                    .border_radius(BorderRadius::circular(THUMB / 2.0)),
            );
            SizedBox::new()
                .width(TARGET)
                .height(TARGET)
                .child(Center::new(dot))
                .into()
        })
        .enabled(self.enabled)
        .radius(TARGET / 2.0)
        .focus_node(local.nodes[index].clone())
        .on_key(move |event| {
            let next = key.scale.key(event.code, value, text);
            if let Some(next) = next {
                key.set(index, next);
            }
            next.is_some()
        })
        .semantics(move |semantics| {
            let semantics = semantics
                .role(SemanticRole::Slider)
                .value(spoken.clone())
                .numeric_range(scale.min, scale.max)
                .numeric_value(value)
                .numeric_step(scale.step);
            if !enabled {
                return semantics;
            }
            let (up, down) = (up.clone(), down.clone());
            semantics
                .on_increase(move || up.set(index, value + scale.step))
                .on_decrease(move || down.set(index, value - scale.step))
        })
        .into()
    }

    fn lay_out(&self, local: &Local, theme: &Theme, width: f32, text: TextDirection) -> Widget {
        let values = self.read();
        let room = (width - TARGET).max(0.0);
        let at = |value: f64| {
            let part = self.scale.fraction(value);
            room * if text == TextDirection::Rtl {
                1.0 - part
            } else {
                part
            }
        };
        let bar = |from: f32, to: f32, decoration: BoxDecoration| {
            let rounded = decoration.border_radius(BorderRadius::circular(TRACK / 2.0));
            Positioned::new(Container::new().decoration(rounded))
                .left(from.min(to))
                .top((TARGET - TRACK) / 2.0)
                .width((to - from).abs())
                .height(TRACK)
                .into()
        };
        let track = self.track.as_ref().map_or_else(
            || BoxDecoration::new().color(theme.input),
            |track| BoxDecoration::new().gradient(track(width)),
        );
        let mut layers: Vec<Widget> = vec![bar(0.0, width, track)];
        if self.track.is_none() {
            let (from, to) = match values[..] {
                [low, high] => (at(low) + TARGET / 2.0, at(high) + TARGET / 2.0),
                _ => (
                    at(self.scale.min) * width / room.max(1.0),
                    at(values[0]) + TARGET / 2.0,
                ),
            };
            layers.push(bar(from, to, BoxDecoration::new().color(theme.primary)));
        }
        layers.extend(values.iter().enumerate().map(|(index, &value)| {
            Positioned::new(self.thumb(local, index, value, text))
                .left(at(value))
                .top(0.0)
                .into()
        }));
        let mut gesture = GestureDetector::new(
            SizedBox::new()
                .width(width)
                .height(TARGET)
                .child(Stack::new(layers).clip_behavior(Clip::None)),
        )
        .behavior(HitTestBehavior::Opaque)
        .exclude_from_semantics(true);
        if self.enabled {
            let (press, pressed) = (self.clone(), local.clone());
            let (drag, dragged) = (self.clone(), local.dragged.clone());
            gesture = gesture
                .on_pan_down(move |details| {
                    let value = press.value_at(details.local_position.x, width, text);
                    let thumb = press.nearest(value);
                    pressed.dragged.set(thumb);
                    pressed.nodes[thumb].request_focus();
                    press.set(thumb, value);
                })
                .on_pan_update(move |details| {
                    let value = drag.value_at(details.local_position.x, width, text);
                    drag.set(dragged.get(), value);
                });
        }
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, gesture).into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let (slider, local) = (self.clone(), local.clone());
        LayoutBuilder::new(move |_, constraints| {
            let (slider, local) = (slider.clone(), local.clone());
            let width = constraints.max_width();
            Builder::new(move |_| slider.lay_out(&local, &theme, width, text)).into()
        })
        .into()
    }
}

impl From<Slider> for Widget {
    fn from(value: Slider) -> Self {
        Self::with_mounted_value_and_deactivate(
            Local::default,
            move |local, context| value.build(local, context),
            |_| {},
        )
    }
}
```
