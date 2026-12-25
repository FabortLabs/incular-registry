//! What a call with an agent needs: its sound, mute, a place to type, and the
//! button that starts and ends it.

use super::{
    super::{
        button::{Button, ButtonVariant},
        icon::{Glyph, icon},
        marks::{Mark, mark},
        separator::Separator,
        textarea::Textarea,
        theme::Theme,
    },
    microphone::microphone,
    waveform::Waveform,
};
use incular::{prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// How far a call is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Call {
    #[default]
    Ended,
    Connecting,
    Connected,
}

/// What people do with the bar.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BarAction {
    Start,
    End,
    Send(String),
}

/// The call and whether it is muted are signals you own. It is as wide as its
/// parent.
#[derive(Clone)]
pub struct ConversationBar {
    name: String,
    call: Signal<Call>,
    muted: Signal<bool>,
    levels: Signal<Vec<f32>>,
    on_action: Rc<dyn Fn(BarAction)>,
}

impl ConversationBar {
    /// `name` is who is called, and `levels` are the latest loudnesses, from 0
    /// to 1.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        call: Signal<Call>,
        muted: Signal<bool>,
        levels: Signal<Vec<f32>>,
        on_action: impl Fn(BarAction) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            call,
            muted,
            levels,
            on_action: Rc::new(on_action),
        }
    }

    fn sound(&self, theme: &Theme) -> Widget {
        let inside: Widget = match self.call.get() {
            Call::Ended => Text::new(self.name.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
                .into(),
            Call::Connecting => Text::new("Connecting")
                .style(Theme::small(theme.muted_foreground))
                .into(),
            Call::Connected => {
                let levels = if self.muted.get() {
                    Vec::new()
                } else {
                    self.levels.get()
                };
                SizedBox::new()
                    .height(22.0)
                    .child(Waveform::new(self.name.clone(), levels).fade_edges(true))
                    .into()
            }
        };
        Container::new()
            .height(36.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(inside)
            .into()
    }

    fn typing(&self, words: &TextEditingController) -> Widget {
        let (tell, own) = (self.on_action.clone(), words.clone());
        let ready = !words.text().trim().is_empty();
        let send = Button::icon("Send", |color| mark(Mark::ArrowUp, 16.0, color))
            .enabled(ready)
            .on_press(move || {
                let text = own.text().trim().to_string();
                own.clear();
                tell(BarAction::Send(text));
            });
        let field = Textarea::new("Message", words.clone())
            .lines(2, 5)
            .input(|input| input.placeholder("Type a message"));
        let row = Row::new([Widget::from(Expanded::new(field)), send.into()])
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(8.0);
        Padding::new(EdgeInsets::only(8.0, 8.0, 8.0, 0.0), row).into()
    }

    fn build(&self, words: &TextEditingController, typing: &Signal<bool>, theme: &Theme) -> Widget {
        let call = self.call.get();
        let on = call == Call::Connected;
        let muted = self.muted.get();
        let signal = self.muted.clone();
        let mute = Button::icon(if muted { "Unmute" } else { "Mute" }, move |color| {
            microphone(18.0, color, muted)
        })
        .variant(ButtonVariant::Ghost)
        .enabled(on)
        .on_press(move || {
            signal.set(!muted);
        });
        let open = typing.get() && on;
        let signal = typing.clone();
        let label = if open { "Stop typing" } else { "Type" };
        let keys = Button::icon(label, move |color| {
            if open {
                icon(Glyph::ChevronDown, 16.0, color)
            } else {
                mark(Mark::Pencil, 16.0, color)
            }
        })
        .variant(ButtonVariant::Ghost)
        .enabled(on)
        .on_press(move || {
            signal.set(!open);
        });
        let tell = self.on_action.clone();
        let end = if call == Call::Ended {
            Button::new("Call").on_press(move || tell(BarAction::Start))
        } else {
            Button::new("End")
                .variant(ButtonVariant::Destructive)
                .on_press(move || tell(BarAction::End))
        };
        let line = SizedBox::new().height(20.0).child(Separator::vertical());
        let low = Row::new([
            Widget::from(Expanded::new(self.sound(theme))),
            mute.into(),
            keys.into(),
            line.into(),
            end.into(),
        ])
        .spacing(6.0);
        let field = if open {
            self.typing(words)
        } else {
            SizedBox::new().width(f32::INFINITY).into()
        };
        let parts = Column::new([
            Widget::from(AnimatedSize::new(Duration::from_millis(250), field)),
            Padding::new(EdgeInsets::all(8.0), low).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5))
                    .box_shadow(Theme::elevation()),
            )
            .child(parts)
            .into()
    }
}

impl From<ConversationBar> for Widget {
    fn from(value: ConversationBar) -> Self {
        Self::with_mounted_value(
            || (TextEditingController::new(), Signal::new(false)),
            move |(words, typing), context| value.build(words, typing, &Theme::of(context)),
        )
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
