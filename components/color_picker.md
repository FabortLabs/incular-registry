# Color picker

A field that opens a colour square, a hue slider and swatches.

```sh
cargo incular add color_picker
```

- Works with incular 0.1.6
- Also adds: field_popover, input, pressable, slider, theme

## Usage

```rust
use crate::ui::{color_picker::ColorPicker, theme::hex};
use incular::prelude::*;

pub fn preview() -> Widget {
    let accent = Signal::new(hex(0x25_63_eb));
    let picker = ColorPicker::new("Accent colour", accent).swatches([
        hex(0xdc_26_26),
        hex(0xd9_77_06),
        hex(0x16_a3_4a),
        hex(0x25_63_eb),
        hex(0x93_33_ea),
    ]);
    SizedBox::new().width(200.0).child(picker).into()
}
```

## Examples

### Without swatches

```rust
use crate::ui::{color_picker::ColorPicker, theme::hex};
use incular::prelude::*;

pub fn plain() -> Widget {
    let color = Signal::new(hex(0x16_a3_4a));
    let picker = ColorPicker::new("Label colour", color);
    SizedBox::new().width(200.0).child(picker).into()
}
```

### Disabled

```rust
use crate::ui::{color_picker::ColorPicker, theme::hex};
use incular::prelude::*;

pub fn disabled() -> Widget {
    let color = Signal::new(hex(0x93_33_ea));
    let picker = ColorPicker::new("Brand colour", color).enabled(false);
    SizedBox::new().width(200.0).child(picker).into()
}
```

## ui/color_picker.rs

```rust
//! A field that opens a colour square, a hue slider and swatches.

use super::{
    field_popover::FieldPopover,
    input::Input,
    pressable::{Pressable, focus_ring},
    slider::Slider,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior},
};
use std::rc::Rc;

const WIDTH: f32 = 220.0;
const HEIGHT: f32 = 140.0;
const THUMB: f32 = 16.0;
const SWATCH: f32 = 24.0;

/// Hue from 0 to 360, saturation and value from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

impl Hsv {
    /// The hue of a grey is 0.
    #[must_use]
    pub fn from_color(color: Color) -> Self {
        let [red, green, blue] =
            [color.red, color.green, color.blue].map(|channel| f32::from(channel) / 255.0);
        let most = red.max(green).max(blue);
        let spread = most - red.min(green).min(blue);
        let sixth = if spread <= 0.0 {
            0.0
        } else if most <= red {
            ((green - blue) / spread).rem_euclid(6.0)
        } else if most <= green {
            (blue - red) / spread + 2.0
        } else {
            (red - green) / spread + 4.0
        };
        Self {
            hue: sixth * 60.0,
            saturation: if most <= 0.0 { 0.0 } else { spread / most },
            value: most,
        }
    }

    #[must_use]
    pub fn color(self) -> Color {
        let channel = |offset: f32| {
            let sixth = (offset + self.hue / 60.0).rem_euclid(6.0);
            let less = sixth.min(4.0 - sixth).clamp(0.0, 1.0);
            let part = (self.value * self.saturation).mul_add(-less, self.value);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is clamped to a byte"
            )]
            let byte = (part * 255.0).round().clamp(0.0, 255.0) as u8;
            byte
        };
        Color::rgba(channel(5.0), channel(3.0), channel(1.0), u8::MAX)
    }
}

/// Writes `color` as `#rrggbb`.
#[must_use]
pub fn write_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
}

/// Reads `#rrggbb` or `rrggbb`.
#[must_use]
pub fn read_hex(text: &str) -> Option<Color> {
    let digits = text.trim().trim_start_matches('#');
    let valid = digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    let rgb = u32::from_str_radix(digits, 16).ok()?;
    valid.then(|| hex(rgb))
}

/// A colour field bound to a signal you own. Colours are opaque.
#[derive(Clone)]
pub struct ColorPicker {
    label: String,
    color: Signal<Color>,
    swatches: Rc<[Color]>,
    enabled: bool,
    on_change: Option<Rc<dyn Fn(Color)>>,
}

/// The state of one open panel.
#[derive(Clone)]
struct Local {
    /// Kept apart from the colour, because a grey has no hue of its own.
    hsv: Signal<Hsv>,
    hue: Signal<f64>,
    hex: TextEditingController,
    square: FocusNode,
}

impl ColorPicker {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(label: impl Into<String>, color: Signal<Color>) -> Self {
        Self {
            label: label.into(),
            color,
            swatches: Rc::default(),
            enabled: true,
            on_change: None,
        }
    }

    /// Colours to pick with one press.
    #[must_use]
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = Color>) -> Self {
        self.swatches = swatches.into_iter().collect();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with each new colour the user picks.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(Color) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn report(&self, color: Color) {
        self.color.set(color);
        if let Some(on_change) = &self.on_change {
            on_change(color);
        }
    }

    /// Picks from the square or the hue slider.
    fn pick(&self, local: &Local, hsv: Hsv) {
        local.hsv.set(hsv);
        local.hue.set(f64::from(hsv.hue));
        local.hex.set_text(write_hex(hsv.color()));
        self.report(hsv.color());
    }

    /// The square: saturation from left to right, value from bottom to top.
    fn square(&self, local: &Local) -> Widget {
        let hsv = local.hsv.get();
        let pure = Hsv {
            saturation: 1.0,
            value: 1.0,
            ..hsv
        };
        let color = hsv.color();
        let spoken = format!(
            "{}, saturation {:.0}%, brightness {:.0}%",
            write_hex(color),
            hsv.saturation * 100.0,
            hsv.value * 100.0
        );
        let (key, key_local) = (self.clone(), local.clone());
        let square = Pressable::new("Saturation and brightness", move |_, _| {
            let ring = |size: f32, width: f32, color: Color| {
                BoxDecoration::new()
                    .border(Border::new(width, color))
                    .border_radius(BorderRadius::circular(size / 2.0))
            };
            // Light in dark, so that it shows on every colour.
            let thumb = Container::new()
                .width(THUMB)
                .height(THUMB)
                .decoration(ring(THUMB, 3.0, Color::BLACK).color(color))
                .child(Container::new().decoration(ring(THUMB, 2.0, Color::WHITE)));
            Stack::new([
                gradient(Offset::new(WIDTH, 0.0), Color::WHITE, pure.color()),
                gradient(
                    Offset::new(0.0, HEIGHT),
                    Color::rgba(0, 0, 0, 0),
                    Color::BLACK,
                ),
                Positioned::new(thumb)
                    .left((WIDTH - THUMB) * hsv.saturation)
                    .top((HEIGHT - THUMB) * (1.0 - hsv.value))
                    .into(),
            ])
            .into()
        })
        .radius(0.0)
        .focus_node(local.square.clone())
        .semantics(move |semantics| semantics.role(SemanticRole::Group).value(spoken.clone()))
        .on_key(move |event| {
            let far = if event.modifiers.contains(Modifiers::SHIFT) {
                0.1
            } else {
                0.01
            };
            let (saturation, value) = match event.code {
                Code::ArrowRight => (far, 0.0),
                Code::ArrowLeft => (-far, 0.0),
                Code::ArrowUp => (0.0, far),
                Code::ArrowDown => (0.0, -far),
                _ => return false,
            };
            let hsv = key_local.hsv.get_untracked();
            key.pick(
                &key_local,
                Hsv {
                    hue: hsv.hue,
                    saturation: (hsv.saturation + saturation).clamp(0.0, 1.0),
                    value: (hsv.value + value).clamp(0.0, 1.0),
                },
            );
            true
        });
        let (press, press_local) = (self.clone(), local.clone());
        let (drag, drag_local) = (self.clone(), local.clone());
        GestureDetector::new(square)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |details| {
                press_local.square.request_focus();
                press.pick(&press_local, at(&press_local, details.local_position));
            })
            .on_pan_update(move |details| {
                drag.pick(&drag_local, at(&drag_local, details.local_position));
            })
            .into()
    }

    fn swatch(&self, local: &Local, color: Color) -> Widget {
        let (picker, local) = (self.clone(), local.clone());
        let chosen = self.color.get() == color;
        Pressable::new(write_hex(color), move |theme, _| {
            let dot = Container::new().width(SWATCH).height(SWATCH).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(SWATCH / 2.0)),
            );
            focus_ring(theme, SWATCH / 2.0, chosen, dot)
        })
        .radius(SWATCH / 2.0)
        .semantics(move |semantics| semantics.selected(chosen))
        .on_press(move || picker.pick(&local, Hsv::from_color(color)))
        .into()
    }

    fn panel(&self, local: &Local) -> Widget {
        let (turn, turned) = (self.clone(), local.clone());
        let hue = Slider::new("Hue", local.hue.clone())
            .scale(0.0, 359.0, 1.0)
            .say(|hue| format!("{hue:.0} degrees"))
            .track(|width| {
                let stops = (0..=6u8).map(|sixth| GradientStop {
                    offset: f32::from(sixth) / 6.0,
                    color: Hsv {
                        hue: f32::from(sixth) * 60.0,
                        saturation: 1.0,
                        value: 1.0,
                    }
                    .color(),
                });
                let stops = GradientStops::new(stops.collect());
                LinearGradient::new(Offset::new(0.0, 0.0), Offset::new(width, 0.0), stops)
            })
            .on_change(move |hue| {
                #[expect(clippy::cast_possible_truncation, reason = "a hue is small")]
                let hue = hue as f32;
                let hsv = turned.hsv.get_untracked();
                turn.pick(&turned, Hsv { hue, ..hsv });
            });
        // Only the picture is left to right: the square is not mirrored.
        let hue = Directionality::new(TextDirection::Ltr, hue);
        let (typed, typed_local) = (self.clone(), local.clone());
        let invalid = read_hex(&local.hex.text()).is_none();
        let code = Input::new("Hex code", local.hex.clone())
            .invalid(invalid)
            .on_change(move |text| {
                if let Some(color) = read_hex(&text) {
                    let hsv = Hsv::from_color(color);
                    typed_local.hsv.set(hsv);
                    typed_local.hue.set(f64::from(hsv.hue));
                    typed.report(color);
                }
            });
        let mut children = vec![self.square(local), hue.into(), code.into()];
        if !self.swatches.is_empty() {
            let swatches = self.swatches.iter().map(|&color| self.swatch(local, color));
            children.push(Wrap::new(swatches).spacing(10.0).run_spacing(10.0).into());
        }
        SizedBox::new()
            .width(WIDTH)
            .child(
                Column::new(children)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            )
            .into()
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let color = self.color.get();
        let picker = self.clone();
        let sample = Container::new().width(16.0).height(16.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border(Border::new(1.0, theme.input))
                .border_radius(BorderRadius::circular(4.0)),
        );
        FieldPopover::new(self.label.clone(), Some(write_hex(color)), move |_, _| {
            let (start, picker) = (picker.color.clone(), picker.clone());
            Widget::with_mounted_value_and_deactivate(
                move || {
                    let color = start.get_untracked();
                    let hsv = Hsv::from_color(color);
                    let square = FocusNode::new();
                    square.request_focus();
                    Local {
                        hsv: Signal::new(hsv),
                        hue: Signal::new(f64::from(hsv.hue)),
                        hex: TextEditingController::with_text(write_hex(color)),
                        square,
                    }
                },
                move |local, _| picker.panel(local),
                |_| {},
            )
        })
        .leading(sample)
        .scrolled(WIDTH)
        .enabled(self.enabled)
        .into()
    }
}

/// Fills the square from `from` at its corner to `until` at `to`.
fn gradient(to: Offset, from: Color, until: Color) -> Widget {
    let stops = GradientStops::new(vec![
        GradientStop {
            offset: 0.0,
            color: from,
        },
        GradientStop {
            offset: 1.0,
            color: until,
        },
    ]);
    let fill = LinearGradient::new(Offset::new(0.0, 0.0), to, stops);
    Container::new()
        .width(WIDTH)
        .height(HEIGHT)
        .decoration(BoxDecoration::new().gradient(fill))
        .into()
}

/// The colour at `position` in the square, with the hue it has now.
fn at(local: &Local, position: Offset) -> Hsv {
    let part = |x: f32, length: f32| ((x - THUMB / 2.0) / (length - THUMB)).clamp(0.0, 1.0);
    Hsv {
        hue: local.hsv.get_untracked().hue,
        saturation: part(position.x, WIDTH),
        value: 1.0 - part(position.y, HEIGHT),
    }
}

impl From<ColorPicker> for Widget {
    fn from(value: ColorPicker) -> Self {
        Builder::new(move |context| value.build(context)).into()
    }
}
```
