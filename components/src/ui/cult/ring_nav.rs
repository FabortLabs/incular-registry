//! Large buttons in a tray. A shining ring moves to the chosen one.

use super::super::{
    drawing::{bounds, center, filling},
    motion::{Looping, glide},
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, SweepGradient},
    prelude::*,
};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Builds an icon of a colour and size.
type Icon = Rc<dyn Fn(Color, f32) -> Widget>;

/// One Tab stop; the arrow keys choose.
#[derive(Clone)]
pub struct RingNav {
    label: String,
    chosen: Signal<usize>,
    items: Vec<(String, Icon)>,
    trailing: Option<Widget>,
    size: f32,
}

impl RingNav {
    /// `chosen` counts from 0. `label` is for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, chosen: Signal<usize>) -> Self {
        Self {
            label: label.into(),
            chosen,
            items: Vec::new(),
            trailing: None,
            size: 64.0,
        }
    }

    /// Adds a button. `name` is for assistive technology.
    #[must_use]
    pub fn item(
        mut self,
        name: impl Into<String>,
        icon: impl Fn(Color, f32) -> Widget + 'static,
    ) -> Self {
        self.items.push((name.into(), Rc::new(icon)));
        self
    }

    /// Goes at the end of the tray, such as a button for the theme.
    #[must_use]
    pub fn trailing(mut self, trailing: impl Into<Widget>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// The width and height of a button. Defaults to 64.
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        /// Between two buttons.
        const GAP: f32 = 4.0;
        let (size, chosen) = (self.size, self.chosen.get());
        let choices = self.items.iter().enumerate().map(|(index, (name, icon))| {
            let (name, icon, signal) = (name.clone(), Rc::clone(icon), self.chosen.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |selected| {
                    let icon = Rc::clone(&icon);
                    Pressable::new(name.clone(), move |theme, state| {
                        let color = if selected || state.hovered {
                            theme.foreground
                        } else {
                            theme.muted_foreground
                        };
                        SizedBox::new()
                            .width(size)
                            .height(size)
                            .child(Center::new(icon(color, size * 0.36)))
                            .into()
                    })
                    .radius(size * 0.24)
                    .semantics(move |semantics| {
                        semantics.role(SemanticRole::Radio).checked(selected)
                    })
                }),
                on_select: Rc::new(move || {
                    signal.set(index);
                }),
            }
        });
        let count = self.items.len();
        let group = RovingGroup::new(
            Direction::Horizontal,
            choices,
            Some(chosen).filter(|chosen| *chosen < count),
            |controls| {
                Row::new(controls)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(GAP)
                    .into()
            },
        );
        let group = Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let faces = [theme.muted, theme.card, theme.border];
        let ring = Looping::new(Duration::from_secs(4), move |phase| {
            filling((phase, faces), ring)
        });
        let ring = Widget::from(SizedBox::new().width(size).height(size).child(ring));
        let place = super::super::letters::position(chosen) * (size + GAP);
        let ring = glide(place, place, Duration::from_millis(320), move |left| {
            let ring = Positioned::new(ring.clone()).left(left).top(0.0);
            Stack::new([ring]).into()
        });
        let ring: Option<Widget> =
            (chosen < count).then(|| Positioned::fill(IgnorePointer::new(ring)).into());
        let nav = Stack::new(ring.into_iter().chain([group.into()]));
        let nav = Container::new()
            .padding(EdgeInsets::all(6.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(size.mul_add(0.24, 6.0))),
            )
            .child(nav);
        let trailing = self.trailing.clone();
        let trailing: Option<Widget> = trailing
            .map(|trailing| Padding::new(EdgeInsets::symmetric(12.0, 0.0), trailing).into());
        let tray =
            Row::new(std::iter::once(nav.into()).chain(trailing)).main_axis_size(MainAxisSize::Min);
        Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(size.mul_add(0.24, 10.0))),
            )
            .child(tray)
            .into()
    }
}

/// From the outside: a groove, the colours that turn, another groove, and the
/// face of the button.
fn ring((phase, [groove, face, edge]): &(f32, [Color; 3]), canvas: &mut Canvas, size: Size) {
    const COLORS: [u32; 6] = [
        0x6f_f7_cc, 0x44_eb_cf, 0xad_fa_1f, 0xc8_ff_5a, 0xff_d2_4a, 0x6f_f7_cc,
    ];
    let mut part = |inset: f32, paint: &Paint| {
        let shape = RRect::uniform(bounds(size, inset), size.width.mul_add(0.24, -inset));
        canvas.draw_rrect(shape, paint);
    };
    part(0.0, &Paint::new().color(*groove));
    let mut turning = SweepGradient::new(center(size), 0.0, GradientStops::even(&COLORS.map(hex)));
    turning.rotation = phase * TAU;
    part(3.0, &Paint::new().brush(turning));
    part(5.5, &Paint::new().color(*groove));
    part(8.0, &Paint::new().color(*edge));
    part(9.0, &Paint::new().color(*face));
}

impl From<RingNav> for Widget {
    fn from(value: RingNav) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
