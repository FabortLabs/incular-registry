# Bare slider

A slider without a look of its own: what the styled groups draw their tracks and thumbs with.

```sh
cargo incular add bare_slider
```

- Works with incular 0.1.6
- Also adds: pressable, slider, theme

## ui/bare_slider.rs

```rust
//! A slider without a look of its own: what the styled groups draw their
//! tracks and thumbs with.

use super::{pressable::Pressable, slider::Scale, theme::Theme};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{cell::Cell, rc::Rc};

type DrawTrack = Rc<dyn Fn(&Theme, f32) -> Widget>;
type Say = Rc<dyn Fn(f64) -> String>;

/// Bound to a signal you own.
#[derive(Clone)]
pub struct BareSlider {
    label: String,
    value: Signal<f64>,
    scale: Scale,
    enabled: bool,
    thumb: f32,
    say: Option<Say>,
    /// How far to pull it for the whole scale, if it is pulled.
    pull: Option<f32>,
    draw: DrawTrack,
}

impl BareSlider {
    /// `draw` makes the whole slider for a share from 0 to 1. `thumb` is how
    /// wide what the pointer holds is, for the ends of the track.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        value: Signal<f64>,
        thumb: f32,
        draw: impl Fn(&Theme, f32) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            value,
            scale: Scale::new(0.0, 100.0, 1.0),
            enabled: true,
            thumb,
            say: None,
            pull: None,
            draw: Rc::new(draw),
        }
    }

    /// Defaults to 0 to 100, in steps of 1.
    #[must_use]
    pub const fn scale(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    /// How a value is read out. Defaults to the number.
    #[must_use]
    pub fn say(mut self, say: impl Fn(f64) -> String + 'static) -> Self {
        self.say = Some(Rc::new(say));
        self
    }

    /// What is drawn moves under a fixed mark, as a tape does: dragging it by
    /// `length` to the left goes from the least to the most.
    #[must_use]
    pub const fn pull(mut self, length: f32) -> Self {
        self.pull = Some(length);
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn set(&self, value: f64) {
        self.value.set(self.scale.snap(value));
    }

    fn build(&self, focus: &FocusNode) -> Widget {
        let value = self.value.get();
        let scale = self.scale;
        let share = scale.fraction(value);
        let draw = self.draw.clone();
        let (keys, up, down) = (self.clone(), self.clone(), self.clone());
        let enabled = self.enabled;
        let said = self.say.as_ref();
        let said = said.map_or_else(|| scale.text(value), |say| say(value));
        let slider = Pressable::new(self.label.clone(), move |theme, state| {
            let light = if state.enabled { 1.0 } else { 0.5 };
            Opacity::new(light, ExcludeSemantics::new(draw(theme, share))).into()
        })
        .enabled(enabled)
        .radius(4.0)
        .focus_node(focus.clone())
        .on_key(move |event| {
            let next = keys.scale.key(event.code, value, TextDirection::Ltr);
            if let Some(next) = next {
                keys.set(next);
            }
            next.is_some()
        })
        .semantics(move |semantics| {
            let semantics = semantics
                .role(SemanticRole::Slider)
                .value(said.clone())
                .numeric_range(scale.min(), scale.max())
                .numeric_value(value)
                .numeric_step(scale.step());
            if !enabled {
                return semantics;
            }
            let (up, down) = (up.clone(), down.clone());
            semantics
                .on_increase(move || up.set(value + scale.step()))
                .on_decrease(move || down.set(value - scale.step()))
        });
        let slider = Widget::from(slider);
        if !enabled {
            return slider;
        }
        let (own, focus) = (self.clone(), focus.clone());
        if let Some(length) = self.pull {
            return pulled(own, length, focus, slider);
        }
        LayoutBuilder::new(move |_, room| {
            let wide = room.max_width();
            let (own, focus) = (own.clone(), focus.clone());
            let to = Rc::new(move |x: f32| {
                let room = (wide - own.thumb).max(1.0);
                let share = ((x - own.thumb / 2.0) / room).clamp(0.0, 1.0);
                let length = own.scale.max() - own.scale.min();
                own.set(f64::from(share).mul_add(length, own.scale.min()));
            });
            let drag = to.clone();
            GestureDetector::new(slider.clone())
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true)
                .on_horizontal_drag_down(move |event| {
                    focus.request_focus();
                    to(event.local_position.x);
                })
                .on_horizontal_drag_update(move |event| drag(event.local_position.x))
                .into()
        })
        .into()
    }
}

fn pulled(own: BareSlider, length: f32, focus: FocusNode, slider: Widget) -> Widget {
    // Where the drag began, and the value then.
    let start = Rc::new(Cell::new((0.0, 0.0)));
    let (began, value) = (start.clone(), own.value.clone());
    GestureDetector::new(slider)
        .behavior(HitTestBehavior::Opaque)
        .exclude_from_semantics(true)
        .on_horizontal_drag_down(move |event| {
            focus.request_focus();
            began.set((event.local_position.x, value.get_untracked()));
        })
        .on_horizontal_drag_update(move |event| {
            let (from, value) = start.get();
            let part = f64::from((from - event.local_position.x) / length.max(1.0));
            let whole = own.scale.max() - own.scale.min();
            own.set(part.mul_add(whole, value));
        })
        .into()
}

impl From<BareSlider> for Widget {
    fn from(value: BareSlider) -> Self {
        Self::with_mounted_value(FocusNode::new, move |focus, _| value.build(focus))
    }
}
```
