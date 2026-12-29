//! A command for the terminal, for each of the package managers that people
//! may use.

use super::super::{
    code_block::{code_style, frame},
    elevenlabs::copy_text::copy_text,
    tabs::{Tab, Tabs},
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// Which one is shown is a signal you own. Give the same signal to every
/// command of the app and they change together.
#[derive(Clone)]
pub struct InstallCommand {
    commands: Rc<[(String, String)]>,
    chosen: Signal<String>,
}

impl InstallCommand {
    /// `commands` are the name of each manager and what to run. `chosen` is
    /// the name of the one that shows.
    #[must_use]
    pub fn new(
        chosen: Signal<String>,
        commands: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        let commands = commands.into_iter();
        Self {
            commands: commands
                .map(|(name, run)| (name.into(), run.into()))
                .collect(),
            chosen,
        }
    }

    /// The same as `command` of npm for pnpm, yarn, npm and bun. One that is
    /// not known stays as it is.
    #[must_use]
    pub fn npm(chosen: Signal<String>, command: &str) -> Self {
        Self::new(chosen, from_npm(command))
    }

    fn build(&self, theme: &Theme) -> Widget {
        let tabs = self.commands.iter().map(|(name, run)| {
            let (style, run) = (code_style(theme.foreground), run.clone());
            let quiet = code_style(theme.muted_foreground);
            Tab::new(name.clone(), name.clone(), move || {
                let sign = Text::new("$").style(quiet.clone());
                let sign = ExcludeSemantics::new(sign);
                let line = Text::new(run.clone()).style(style.clone());
                let line = Row::new([Widget::from(sign), Expanded::new(line).into()])
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(10.0);
                Padding::new(EdgeInsets::symmetric(0.0, 6.0), line).into()
            })
        });
        let tabs: Widget = Tabs::new("Package manager", self.chosen.clone(), tabs).into();
        let chosen = self.chosen.get();
        let run = self.commands.iter().find(|(name, _)| *name == chosen);
        let mut layers = vec![tabs];
        layers.extend(run.map(|(name, run)| {
            // Another command is not copied yet.
            let copy = KeyedSubtree::new(ValueKey::new(name.clone()), copy_text(run));
            Positioned::new(copy).top(2.0).right(0.0).into()
        }));
        frame(theme, None, Stack::new(layers))
    }
}

/// `command` for each package manager.
#[must_use]
pub fn from_npm(command: &str) -> [(&'static str, String); 4] {
    /// The start of a command for npm, pnpm, yarn and bun. The first that
    /// fits is taken.
    const STARTS: [[&str; 4]; 5] = [
        ["npm install", "pnpm add", "yarn add", "bun add"],
        [
            "npx create-",
            "pnpm create ",
            "yarn create ",
            "bunx --bun create-",
        ],
        ["npm create", "pnpm create", "yarn create", "bun create"],
        ["npx", "pnpm dlx", "yarn dlx", "bunx --bun"],
        ["npm run", "pnpm", "yarn", "bun"],
    ];
    let fitting = STARTS
        .iter()
        .find_map(|starts| Some((starts, command.strip_prefix(starts[0])?)));
    let all = |which: usize| {
        fitting.map_or_else(
            || command.to_owned(),
            |(starts, rest)| format!("{}{rest}", starts[which]),
        )
    };
    [
        ("pnpm", all(1)),
        ("yarn", all(2)),
        ("npm", all(0)),
        ("bun", all(3)),
    ]
}

impl From<InstallCommand> for Widget {
    fn from(value: InstallCommand) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
