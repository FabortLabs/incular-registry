//! A small toolbar that makes room for a search field.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    marks::{Mark, mark},
    theme::Theme,
};
use incular::{config::Clip, prelude::*, widgets::AnimatedSize};
use std::{rc::Rc, time::Duration};

/// Escape and the arrow at its left bring the buttons back.
#[derive(Clone)]
pub struct ToolbarDynamic {
    label: String,
    actions: Vec<Widget>,
    on_search: Rc<dyn Fn(String)>,
}

#[derive(Clone)]
struct Local {
    searching: Signal<bool>,
    text: TextEditingController,
    field: FocusNode,
    button: FocusNode,
}

impl Local {
    fn close(&self) {
        self.text.clear();
        self.searching.set(false);
        self.button.request_focus();
    }
}

impl ToolbarDynamic {
    /// `actions` are the other buttons. `on_search` is given what was typed,
    /// at each change.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        actions: impl IntoIterator<Item = impl Into<Widget>>,
        on_search: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            actions: actions.into_iter().map(Into::into).collect(),
            on_search: Rc::new(on_search),
        }
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let parts: Vec<Widget> = if local.searching.get() {
            let (back, escape, search) = (local.clone(), local.clone(), self.on_search.clone());
            let back = Button::icon("Back", |color| icon(Glyph::ChevronLeft, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || back.close());
            let field = Input::new("Search", local.text.clone())
                .placeholder("Search…")
                .focus_node(local.field.clone())
                .on_change(move |text| search(text))
                .on_key(move |event| {
                    let escapes = event.code == Code::Escape;
                    if escapes {
                        escape.close();
                    }
                    escapes
                });
            vec![
                back.into(),
                SizedBox::new().width(220.0).child(field).into(),
            ]
        } else {
            let open = local.clone();
            let search = Button::icon("Search", |color| mark(Mark::Search, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    open.searching.set(true);
                    open.field.request_focus();
                })
                .into_pressable()
                .focus_node(local.button.clone());
            self.actions
                .iter()
                .cloned()
                .chain([search.into()])
                .collect()
        };
        let row = Row::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let sized =
            AnimatedSize::new(Duration::from_millis(200), row).clip_behavior(Clip::HardEdge);
        let bar = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0))
                    .box_shadow(Theme::elevation()),
            )
            .child(sized);
        Semantics::new(bar)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ToolbarDynamic> for Widget {
    fn from(value: ToolbarDynamic) -> Self {
        let local = || Local {
            searching: Signal::new(false),
            text: TextEditingController::new(),
            field: FocusNode::new(),
            button: FocusNode::new(),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
