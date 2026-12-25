# Signup form

Asks for what a new account needs: a name, an address and a password written twice.

```sh
cargo incular add blocks/signup_form
```

- Works with incular 0.1.6
- Also adds: blocks/account_page, blocks/login_form, button, field, theme

## Usage

```rust
use crate::ui::{
    blocks::{account_page::AccountPage, signup_form::SignupForm},
    icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

/// The name of the app, with a mark.
fn brand() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let mark = Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(vector(
                lucide::GALLERY_VERTICAL_END,
                14.0,
                theme.primary_foreground,
            ));
        let name = Text::new("Harbour").style(Theme::label(theme.foreground));
        Row::new([Widget::from(mark), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let form = SignupForm::new("Create an account")
        .description("It takes a minute.")
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).brand(brand()).into()
}
```

Its icons: `cargo incular add icons/lucide/gallery-vertical-end`

## Examples

### Beside a cover

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel},
        signup_form::SignupForm,
    },
    icons::lucide, theme::{Theme, hex},
    vector::vector,
};
use incular::prelude::*;

/// The name of the app, with a mark.
fn brand() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let mark = Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(vector(
                lucide::GALLERY_VERTICAL_END,
                14.0,
                theme.primary_foreground,
            ));
        let name = Text::new("Harbour").style(Theme::label(theme.foreground));
        Row::new([Widget::from(mark), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}

/// Your picture goes here.
fn cover() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(300.0, 700.0),
        GradientStops::even(&[hex(0x1e_3a_8a), hex(0x7c_3a_ed), hex(0xfb_92_3c)]),
    );
    Container::new().background(sky).into()
}

pub fn cover_beside() -> Widget {
    let form = SignupForm::new("Create an account")
        .panel(AccountPanel::Plain)
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).brand(brand()).cover(cover()).into()
}
```

Its icons: `cargo incular add icons/lucide/gallery-vertical-end`

### On a muted page

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, Provider},
        signup_form::SignupForm,
    },
    icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

/// The name of the app, with a mark.
fn brand() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let mark = Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(vector(
                lucide::GALLERY_VERTICAL_END,
                14.0,
                theme.primary_foreground,
            ));
        let name = Text::new("Harbour").style(Theme::label(theme.foreground));
        Row::new([Widget::from(mark), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}

fn passkey() -> Provider {
    Provider::new(
        "Continue with a passkey",
        |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
        || {},
    )
}

pub fn muted() -> Widget {
    let form = SignupForm::new("Create an account")
        .provider(passkey())
        .on_submit(|_| {})
        .on_log_in(|| {})
        .legal("By going on you agree to the terms of service.");
    AccountPage::new(form).brand(brand()).muted().into()
}
```

Its icons: `cargo incular add icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

### Picture in the card

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, Provider},
        signup_form::SignupForm,
    },
    icons::lucide, theme::{Theme, hex},
    vector::vector,
};
use incular::prelude::*;

/// The name of the app, with a mark.
fn brand() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let mark = Container::new()
            .width(24.0)
            .height(24.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(vector(
                lucide::GALLERY_VERTICAL_END,
                14.0,
                theme.primary_foreground,
            ));
        let name = Text::new("Harbour").style(Theme::label(theme.foreground));
        Row::new([Widget::from(mark), name.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0)
            .into()
    })
    .into()
}

/// Your picture goes here.
fn cover() -> Widget {
    let sky = LinearGradient::new(
        Offset::ZERO,
        Offset::new(300.0, 700.0),
        GradientStops::even(&[hex(0x1e_3a_8a), hex(0x7c_3a_ed), hex(0xfb_92_3c)]),
    );
    Container::new().background(sky).into()
}

fn passkey() -> Provider {
    Provider::new(
        "Continue with a passkey",
        |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
        || {},
    )
}

/// On a muted page
pub fn muted() -> Widget {
    let form = SignupForm::new("Create an account")
        .provider(passkey())
        .on_submit(|_| {})
        .on_log_in(|| {})
        .legal("By going on you agree to the terms of service.");
    AccountPage::new(form).brand(brand()).muted().into()
}

pub fn picture() -> Widget {
    let form = SignupForm::new("Create an account")
        .panel(AccountPanel::Picture(cover()))
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).muted().into()
}
```

Its icons: `cargo incular add icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

## ui/blocks/signup_form.rs

```rust
//! Asks for what a new account needs: a name, an address and a password
//! written twice.

use super::{
    super::{button::Button, field::Field, theme::Theme},
    account_page::{
        AccountPanel, AccountStatus, Provider, ask, failure, form, or, providers, title,
    },
    login_form::is_address,
};
use incular::prelude::*;
use std::rc::Rc;

/// What someone wrote.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Signup {
    pub name: String,
    pub email: String,
    pub password: String,
}

/// The fields, from the top.
const FIELDS: usize = 4;
const NAME: usize = 0;
const EMAIL: usize = 1;
const PASSWORD: usize = 2;
const AGAIN: usize = 3;

type Problems = [Option<String>; FIELDS];

type Submit = Rc<dyn Fn(&Signup)>;

#[derive(Clone)]
pub struct SignupForm {
    title: String,
    description: Option<String>,
    panel: AccountPanel,
    providers: Vec<Provider>,
    shortest: usize,
    status: Option<Signal<AccountStatus>>,
    on_submit: Option<Submit>,
    on_log_in: Option<Rc<dyn Fn()>>,
    legal: Option<String>,
}

impl SignupForm {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            panel: AccountPanel::default(),
            providers: Vec::new(),
            shortest: 8,
            status: None,
            on_submit: None,
            on_log_in: None,
            legal: None,
        }
    }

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

    /// Another way to sign up, under the form.
    #[must_use]
    pub fn provider(mut self, provider: Provider) -> Self {
        self.providers.push(provider);
        self
    }

    /// How many characters a password needs. Defaults to 8.
    #[must_use]
    pub fn shortest_password(mut self, characters: usize) -> Self {
        self.shortest = characters;
        self
    }

    /// Lets the app say that it is busy, or what went wrong.
    #[must_use]
    pub fn status(mut self, status: Signal<AccountStatus>) -> Self {
        self.status = Some(status);
        self
    }

    /// Called once everything is filled in and both passwords are the same.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(&Signup) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    /// Adds a link for people who have an account.
    #[must_use]
    pub fn on_log_in(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_log_in = Some(Rc::new(callback));
        self
    }

    /// Small text under the form, such as what someone agrees to.
    #[must_use]
    pub fn legal(mut self, text: impl Into<String>) -> Self {
        self.legal = Some(text.into());
        self
    }

    /// What is wrong, for each field.
    fn problems(&self, signup: &Signup, again: &str) -> Problems {
        let when = |wrong: bool, problem: &str| wrong.then(|| problem.to_owned());
        let short = signup.password.chars().count() < self.shortest;
        [
            when(signup.name.is_empty(), "Enter your name."),
            when(
                !is_address(&signup.email),
                "Enter your email address, like name@example.com.",
            ),
            when(short, &self.rule()),
            when(
                !short && signup.password != again,
                "This is not the same password.",
            ),
        ]
    }

    fn rule(&self) -> String {
        format!("Use {} characters or more.", self.shortest)
    }

    /// Sends what is written, or says what is missing.
    fn submit(&self, local: &Local) -> impl Fn() + Clone + 'static {
        let (value, local) = (self.clone(), local.clone());
        move || {
            let text = |at: usize| local.texts[at].text();
            let signup = Signup {
                name: text(NAME).trim().to_owned(),
                email: text(EMAIL).trim().to_owned(),
                password: text(PASSWORD),
            };
            let problems = value.problems(&signup, &text(AGAIN));
            let first = problems.iter().position(Option::is_some);
            local.problems.set(problems);
            if let Some(first) = first {
                local.focus[first].request_focus();
            } else if let Some(on_submit) = &value.on_submit {
                on_submit(&signup);
            }
        }
    }

    fn build(&self, theme: Theme, local: &Local) -> Widget {
        let status = self.status.as_ref().map_or_default(Signal::get);
        let ready = status != AccountStatus::Busy;
        let problems = local.problems.get();
        let submit = self.submit(local);
        let field = |label: &str, at: usize| {
            let (text, submit) = (local.texts[at].clone(), submit.clone());
            let placeholder = if at == EMAIL { "name@example.com" } else { "" };
            Field::new(label, move |state| {
                let submit = submit.clone();
                state
                    .input(text.clone())
                    .obscured(at >= PASSWORD)
                    .placeholder(placeholder)
                    .enabled(ready)
                    .on_submit(move |_| submit())
                    .into()
            })
            .focus_node(local.focus[at].clone())
            .error(problems[at].clone())
        };
        let mut parts = vec![title(&theme, &self.title, self.description.as_deref())];
        parts.extend(failure(&status));
        parts.push(field("Full name", NAME).into());
        parts.push(field("Email", EMAIL).into());
        parts.push(field("Password", PASSWORD).description(self.rule()).into());
        parts.push(field("The password again", AGAIN).into());
        let label = if ready {
            "Create account"
        } else {
            "Creating it\u{2026}"
        };
        parts.push(Button::new(label).enabled(ready).on_press(submit).into());
        if !self.providers.is_empty() {
            parts.push(or(&theme, "or"));
            parts.push(providers(&self.providers, ready));
        }
        parts.extend(
            self.on_log_in
                .clone()
                .map(|go| ask(&theme, "Have an account?", "Log in", go)),
        );
        form(
            theme,
            &self.title,
            &self.panel,
            parts,
            self.legal.as_deref(),
        )
    }
}

#[derive(Clone)]
struct Local {
    texts: [TextEditingController; FIELDS],
    focus: [FocusNode; FIELDS],
    problems: Signal<Problems>,
}

impl From<SignupForm> for Widget {
    fn from(value: SignupForm) -> Self {
        Self::with_mounted_value(
            || Local {
                texts: std::array::from_fn(|_| TextEditingController::new()),
                focus: std::array::from_fn(|_| FocusNode::new()),
                problems: Signal::new(Problems::default()),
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
