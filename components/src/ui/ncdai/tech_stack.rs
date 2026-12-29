//! What something is made with, in numbered groups.

use super::super::{pressable::Pressable, theme::Theme};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

type Icon = Rc<dyn Fn(Color) -> Widget>;

/// One tool.
#[derive(Clone)]
pub struct Tool {
    name: String,
    icon: Option<Icon>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl Tool {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            icon: None,
            on_press: None,
        }
    }

    /// Its logo, 16 wide and high.
    #[must_use]
    pub fn icon(mut self, icon: impl Fn(Color) -> Widget + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    /// Makes it a link, which `open` should follow.
    #[must_use]
    pub fn link(mut self, open: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(open));
        self
    }

    fn face(&self, theme: &Theme, hovered: bool) -> Widget {
        let fill = if hovered { theme.accent } else { theme.muted };
        let name = Text::new(self.name.clone()).style(Theme::text(theme.foreground));
        let icon = self.icon.as_ref().map(|icon| icon(theme.foreground));
        let row = Row::new(icon.into_iter().chain([name.into()]))
            .main_axis_size(MainAxisSize::Min)
            .spacing(7.0);
        Container::new()
            .padding(EdgeInsets::symmetric(10.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(9.0)),
            )
            .child(row)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let Some(open) = self.on_press.clone() else {
            return self.face(theme, false);
        };
        let tool = self.clone();
        Pressable::new(self.name.clone(), move |theme, state| {
            tool.face(theme, state.hovered)
        })
        .radius(9.0)
        .semantics(|semantics| semantics.role(SemanticRole::Link))
        .on_press(move || open())
        .into()
    }
}

/// As wide as its parent. In a narrow place the names of the groups are above
/// their tools.
#[derive(Clone)]
pub struct TechStack {
    groups: Rc<[(String, Vec<Tool>)]>,
}

impl TechStack {
    /// The name of each group and what is in it.
    #[must_use]
    pub fn new<Tools: IntoIterator<Item = Tool>>(
        groups: impl IntoIterator<Item = (impl Into<String>, Tools)>,
    ) -> Self {
        let groups = groups.into_iter();
        Self {
            groups: groups
                .map(|(name, tools)| (name.into(), tools.into_iter().collect()))
                .collect(),
        }
    }

    fn build(&self, wide: f32, theme: &Theme) -> Widget {
        const NARROW: f32 = 480.0;
        let groups = self.groups.iter().enumerate();
        let groups = groups.map(|(index, (name, tools))| {
            let number = Text::new(format!("{:02}", index + 1))
                .style(Theme::mono(Theme::small(theme.muted_foreground)));
            let title = Text::new(name.clone()).style(Theme::label(theme.foreground));
            let title = Row::new([
                Widget::from(ExcludeSemantics::new(number)),
                Flexible::new(title).into(),
            ])
            .spacing(12.0);
            let tools = tools.iter().map(|tool| tool.build(theme));
            let tools = Wrap::new(tools).spacing(8.0).run_spacing(8.0);
            let tools = Semantics::new(tools)
                .role(SemanticRole::List)
                .label(name.clone())
                .container(true)
                .explicit_child_nodes(true);
            let row: Widget = if wide < NARROW {
                Column::new([Widget::from(title), tools.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0)
                    .into()
            } else {
                let title = SizedBox::new().width(190.0).child(title);
                Row::new([Widget::from(title), Expanded::new(tools).into()])
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .into()
            };
            let line = if index == 0 {
                Color::TRANSPARENT
            } else {
                theme.border
            };
            let line = Container::new().height(1.0).color(line);
            let row = Padding::new(EdgeInsets::symmetric(0.0, 16.0), row);
            Column::new([Widget::from(line), row.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
        });
        Column::new(groups)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }
}

impl From<TechStack> for Widget {
    fn from(value: TechStack) -> Self {
        Builder::new(move |context| {
            let (theme, value) = (Theme::of(context), value.clone());
            LayoutBuilder::new(move |_, room| value.build(room.max_width(), &theme)).into()
        })
        .into()
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
