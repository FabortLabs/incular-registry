# Code form

Asks for the code that the app sent someone, and sends another after a while.

```sh
cargo incular add blocks/code_form
```

- Works with incular 0.1.6
- Also adds: blocks/account_page, button, input_otp, theme, timer

## Usage

```rust
use crate::ui::blocks::{account_page::AccountPage, code_form::CodeForm};
use incular::prelude::*;

pub fn preview() -> Widget {
    let form = CodeForm::new("Check your messages")
        .description("We sent a code with six digits to ada@example.com.")
        .on_submit(|_| {})
        .on_resend(30, || {});
    AccountPage::new(form).into()
}
```

## Examples

### Wrong code

The app checks the code and says how it went. Here only 123456 is right.

```rust
use crate::ui::blocks::{
    account_page::{AccountPage, AccountStatus},
    code_form::CodeForm,
};
use incular::prelude::*;

pub fn wrong() -> Widget {
    let status = Signal::new(AccountStatus::Failed("This is not the code.".into()));
    let set = status.clone();
    let form = CodeForm::new("Check your messages")
        .status(status)
        .on_submit(move |code| {
            set.set(if code == "123456" {
                AccountStatus::Ready
            } else {
                AccountStatus::Failed("This is not the code.".into())
            });
        });
    AccountPage::new(form).muted().into()
}
```

## ui/blocks/code_form.rs

```rust
//! Asks for the code that the app sent someone, and sends another after a
//! while.

use super::{
    super::{button::Button, input_otp::InputOtp, theme::Theme, timer::every},
    account_page::{AccountPanel, AccountStatus, failure, form, link, title},
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

type Submit = Rc<dyn Fn(&str)>;

#[derive(Clone)]
pub struct CodeForm {
    title: String,
    description: Option<String>,
    panel: AccountPanel,
    length: usize,
    wait: u32,
    status: Option<Signal<AccountStatus>>,
    on_submit: Option<Submit>,
    on_resend: Option<Rc<dyn Fn()>>,
}

impl CodeForm {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            panel: AccountPanel::default(),
            length: 6,
            wait: 30,
            status: None,
            on_submit: None,
            on_resend: None,
        }
    }

    /// Where the code went.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn panel(mut self, panel: AccountPanel) -> Self {
        self.panel = panel;
        self
    }

    /// How many digits the code has. Defaults to 6.
    #[must_use]
    pub fn length(mut self, digits: usize) -> Self {
        self.length = digits;
        self
    }

    /// Lets the app say that it is busy, or that the code was wrong.
    #[must_use]
    pub fn status(mut self, status: Signal<AccountStatus>) -> Self {
        self.status = Some(status);
        self
    }

    /// Called with the code, also as soon as its last digit is there.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(&str) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    /// Lets people ask for another code, once `wait` seconds are over.
    #[must_use]
    pub fn on_resend(mut self, wait: u32, callback: impl Fn() + 'static) -> Self {
        self.wait = wait;
        self.on_resend = Some(Rc::new(callback));
        self
    }

    fn resend(&self, theme: &Theme, local: &Local, on_resend: Rc<dyn Fn()>) -> Widget {
        let left = local.left.get();
        let (signal, running, wait) = (local.left.clone(), local.running.clone(), self.wait);
        let shown: Widget = if left == 0 {
            let send = link(
                "Send another code",
                Rc::new(move || {
                    signal.set(wait);
                    running.set(wait > 0);
                    on_resend();
                }),
            );
            Center::new(send).height_factor(1.0).into()
        } else {
            let text = format!("You can ask for another in {left} s.");
            let text = Text::new(text)
                .style(Theme::text(theme.muted_foreground))
                .align(TextAlign::Center);
            // As high as the link.
            Padding::new(EdgeInsets::symmetric(0.0, 2.0), text).into()
        };
        let (signal, running) = (local.left.clone(), local.running.clone());
        let tick = move || {
            signal.update(|left| *left = left.saturating_sub(1));
            running.set(signal.get_untracked() > 0);
        };
        every(Duration::from_secs(1), local.running.clone(), tick, shown)
    }

    fn build(&self, theme: Theme, local: &Local) -> Widget {
        let status = self.status.as_ref().map_or_default(Signal::get);
        let ready = status != AccountStatus::Busy;
        let submit = {
            let (code, length) = (local.code.clone(), self.length);
            let (incomplete, on_submit) = (local.incomplete.clone(), self.on_submit.clone());
            move || {
                let code = code.text();
                let complete = code.chars().count() == length;
                incomplete.set(!complete);
                if let Some(on_submit) = on_submit.as_ref().filter(|_| complete) {
                    on_submit(&code);
                }
            }
        };
        let incomplete = local.incomplete.get();
        let complete = submit.clone();
        let field = InputOtp::new("Code", local.code.clone(), self.length)
            .enabled(ready)
            .invalid(incomplete || matches!(status, AccountStatus::Failed(_)))
            .on_complete(move |_| complete());
        let mut parts = vec![title(&theme, &self.title, self.description.as_deref())];
        parts.extend(failure(&status));
        parts.push(Center::new(field).height_factor(1.0).into());
        if incomplete {
            let text = format!("The code has {} digits.", self.length);
            let text = Text::new(text)
                .style(Theme::small(theme.destructive_text()))
                .align(TextAlign::Center);
            parts.push(Semantics::new(text).live_region(true).into());
        }
        let label = if ready { "Go on" } else { "Checking\u{2026}" };
        parts.push(Button::new(label).enabled(ready).on_press(submit).into());
        parts.extend(
            self.on_resend
                .clone()
                .map(|on_resend| self.resend(&theme, local, on_resend)),
        );
        form(theme, &self.title, &self.panel, parts, None)
    }
}

#[derive(Clone)]
struct Local {
    code: TextEditingController,
    incomplete: Signal<bool>,
    /// How many seconds there are to wait.
    left: Signal<u32>,
    running: Signal<bool>,
}

impl From<CodeForm> for Widget {
    fn from(value: CodeForm) -> Self {
        let wait = value.wait;
        Self::with_mounted_value(
            move || Local {
                code: TextEditingController::new(),
                incomplete: Signal::new(false),
                left: Signal::new(wait),
                running: Signal::new(wait > 0),
            },
            move |local, context| value.build(Theme::of(context), local),
        )
    }
}

// Adapted from shadcn/ui, <https://github.com/shadcn-ui/ui>, under the MIT License:
//
// Copyright (c) 2023 shadcn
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
