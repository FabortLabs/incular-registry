# Parameter slider

Sliders for a few numbers that are applied together.

```sh
cargo incular add toolui/parameter_slider
```

- Works with incular 0.1.6
- Also adds: button, slider, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::parameter_slider::{Parameter, ParameterSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    let parameters = [
        Parameter::new("Bass", 3.0, -12.0, 12.0)
            .step(0.5)
            .unit(" dB"),
        Parameter::new("Treble", -2.0, -12.0, 12.0)
            .step(0.5)
            .unit(" dB"),
    ];
    let card = ParameterSlider::new("Equalizer", parameters, |_values| {});
    SizedBox::new().width(400.0).child(card).into()
}
```

## ui/toolui/parameter_slider.rs

```rust
//! Sliders for a few numbers that are applied together.

use super::{
    super::{
        button::{Button, ButtonVariant},
        slider::Slider,
        theme::Theme,
    },
    panel::{actions, heading, panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Parameter {
    label: String,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    unit: String,
}

impl Parameter {
    /// Starts at `value`, and goes back there on reset.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f64, min: f64, max: f64) -> Self {
        Self {
            label: label.into(),
            value,
            min,
            max,
            step: 1.0,
            unit: String::new(),
        }
    }

    #[must_use]
    pub const fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// What follows the number, such as " dB".
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// The number with as many decimals as its step has.
    fn say(&self, value: f64) -> String {
        let step = self.step.to_string();
        let decimals = step.split_once('.').map_or(0, |(_, part)| part.len());
        format!("{value:.decimals$}{}", self.unit)
    }

    fn build(&self, theme: &Theme, value: &Signal<f64>) -> Widget {
        let (parameter, shown, theme) = (self.clone(), value.clone(), *theme);
        // The slider says both of these itself.
        let labels = Builder::new(move |_| {
            Row::new([
                Widget::from(Expanded::new(
                    Text::new(parameter.label.clone()).style(Theme::label(theme.card_foreground)),
                )),
                Text::new(parameter.say(shown.get()))
                    .style(Theme::text(theme.muted_foreground))
                    .into(),
            ])
            .into()
        });
        let spoken = self.clone();
        let slider = Slider::new(self.label.clone(), value.clone())
            .scale(self.min, self.max, self.step)
            .say(move |value| spoken.say(value));
        stack([ExcludeSemantics::new(labels).into(), slider.into()], 4.0)
    }
}

type OnApply = Rc<dyn Fn(&[f64])>;

/// Nothing happens until people press Apply.
#[derive(Clone)]
pub struct ParameterSlider {
    title: String,
    parameters: Rc<[Parameter]>,
    on_apply: OnApply,
}

impl ParameterSlider {
    /// `on_apply` gets the numbers in the order of `parameters`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        parameters: impl IntoIterator<Item = Parameter>,
        on_apply: impl Fn(&[f64]) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            parameters: parameters.into_iter().collect(),
            on_apply: Rc::new(on_apply),
        }
    }

    fn build(&self, theme: &Theme, values: &Rc<[Signal<f64>]>) -> Widget {
        let sliders = self.parameters.iter().zip(&**values);
        let sliders = sliders.map(|(parameter, value)| parameter.build(theme, value));
        let (apply, reset) = (self.clone(), self.clone());
        let (applied, restored) = (values.clone(), values.clone());
        let parts = [
            heading(theme, &self.title, None),
            stack(sliders, 12.0),
            actions([
                Button::new("Reset")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        for (parameter, value) in reset.parameters.iter().zip(&*restored) {
                            value.set(parameter.value);
                        }
                    })
                    .into(),
                Button::new("Apply")
                    .on_press(move || {
                        let values: Vec<f64> = applied.iter().map(Signal::get_untracked).collect();
                        (apply.on_apply)(&values);
                    })
                    .into(),
            ]),
        ];
        panel(theme, &self.title, stack(parts, 16.0))
    }
}

impl From<ParameterSlider> for Widget {
    fn from(value: ParameterSlider) -> Self {
        let parameters = value.parameters.clone();
        Self::with_mounted_value(
            move || -> Rc<[Signal<f64>]> {
                let values = parameters.iter().map(|parameter| parameter.value);
                values.map(Signal::new).collect()
            },
            move |values, context| value.build(&Theme::of(context), values),
        )
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
