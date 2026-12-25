# Login form

Asks for an email address and a password, or leads to another way in.

```sh
cargo incular add blocks/login_form
```

- Works with incular 0.1.6
- Also adds: blocks/account_page, button, field, theme

## Usage

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, Provider},
        login_form::LoginForm,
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

pub fn preview() -> Widget {
    let form = LoginForm::new("Log in")
        .description("With the email address of your account")
        .provider(Provider::new(
            "Continue with a passkey",
            |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
            || {},
        ))
        .on_submit(|_| {})
        .on_forgot(|| {})
        .on_sign_up(|| {});
    AccountPage::new(form).brand(brand()).into()
}
```

Its icons: `cargo incular add icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

## Examples

### Beside a cover

The cover goes away in a narrow window.

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, Provider},
        login_form::LoginForm,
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
    let form = LoginForm::new("Log in")
        .description("With the email address of your account")
        .panel(AccountPanel::Plain)
        .provider(Provider::new(
            "Continue with GitHub",
            |color| vector(lucide::CODE, 16.0, color),
            || {},
        ))
        .on_submit(|_| {})
        .on_forgot(|| {})
        .on_sign_up(|| {});
    AccountPage::new(form).brand(brand()).cover(cover()).into()
}
```

Its icons: `cargo incular add icons/lucide/code icons/lucide/gallery-vertical-end`

### On a muted page

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, Provider},
        login_form::LoginForm,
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

pub fn muted() -> Widget {
    let form = LoginForm::new("Welcome back")
        .provider(Provider::new(
            "Continue with a passkey",
            |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
            || {},
        ))
        .provider(Provider::new(
            "Continue with your company",
            |color| vector(lucide::BUILDING, 16.0, color),
            || {},
        ))
        .on_submit(|_| {})
        .legal("By going on you agree to the terms of service.");
    AccountPage::new(form).brand(brand()).muted().into()
}
```

Its icons: `cargo incular add icons/lucide/building icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

### Picture in the card

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, Provider},
        login_form::LoginForm,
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

/// On a muted page
pub fn muted() -> Widget {
    let form = LoginForm::new("Welcome back")
        .provider(Provider::new(
            "Continue with a passkey",
            |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
            || {},
        ))
        .provider(Provider::new(
            "Continue with your company",
            |color| vector(lucide::BUILDING, 16.0, color),
            || {},
        ))
        .on_submit(|_| {})
        .legal("By going on you agree to the terms of service.");
    AccountPage::new(form).brand(brand()).muted().into()
}

pub fn picture() -> Widget {
    let provider =
        |label: &str, icon| Provider::new(label, move |color| vector(icon, 16.0, color), || {});
    let form = LoginForm::new("Welcome back")
        .description("Log in to your Harbour account")
        .panel(AccountPanel::Picture(cover()))
        .provider(provider(
            "Continue with a passkey",
            lucide::FINGERPRINT_PATTERN,
        ))
        .provider(provider("Continue with GitHub", lucide::CODE))
        .provider(provider("Continue with your company", lucide::BUILDING))
        .on_submit(|_| {})
        .on_sign_up(|| {});
    AccountPage::new(form).muted().into()
}
```

Its icons: `cargo incular add icons/lucide/building icons/lucide/code icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

### Email only

For an app that sends a link or a code.

```rust
use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, Provider},
        login_form::LoginForm,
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

pub fn email_only() -> Widget {
    let form = LoginForm::new("Welcome to Harbour")
        .description("We will send you a link to log in.")
        .panel(AccountPanel::Plain)
        .email_only()
        .provider(Provider::new(
            "Continue with a passkey",
            |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
            || {},
        ))
        .on_submit(|_| {});
    AccountPage::new(form).brand(brand()).into()
}
```

Its icons: `cargo incular add icons/lucide/fingerprint-pattern icons/lucide/gallery-vertical-end`

### What went wrong

The app sets the status after it asked its server.

```rust
use crate::ui::blocks::{
    account_page::{AccountPage, AccountStatus},
    login_form::LoginForm,
};
use incular::prelude::*;

pub fn status() -> Widget {
    let status = Signal::new(AccountStatus::Failed(
        "There is no account with this address and password.".into(),
    ));
    let set = status.clone();
    let form = LoginForm::new("Log in").status(status).on_submit(move |_| {
        set.set(AccountStatus::Busy);
    });
    AccountPage::new(form).into()
}
```

## ui/blocks/login_form.rs

```rust
//! Asks for an email address and a password, or leads to another way in.

use super::{
    super::{button::Button, field::Field, theme::Theme},
    account_page::{
        AccountPanel, AccountStatus, Provider, ask, failure, form, link, or, providers, title,
    },
};
use incular::prelude::*;
use std::rc::Rc;

/// What someone wrote.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Login {
    pub email: String,
    /// Empty in a form that asks for the address only.
    pub password: String,
}

/// What is missing, for each field.
#[derive(Clone, Default, PartialEq)]
struct Problems {
    email: Option<String>,
    password: Option<String>,
}

type Action = Rc<dyn Fn()>;

type Submit = Rc<dyn Fn(&Login)>;

#[derive(Clone)]
pub struct LoginForm {
    title: String,
    description: Option<String>,
    panel: AccountPanel,
    providers: Vec<Provider>,
    email_only: bool,
    status: Option<Signal<AccountStatus>>,
    on_submit: Option<Submit>,
    on_forgot: Option<Action>,
    on_sign_up: Option<Action>,
    legal: Option<String>,
}

impl LoginForm {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            panel: AccountPanel::default(),
            providers: Vec::new(),
            email_only: false,
            status: None,
            on_submit: None,
            on_forgot: None,
            on_sign_up: None,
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

    /// Another way in, under the form.
    #[must_use]
    pub fn provider(mut self, provider: Provider) -> Self {
        self.providers.push(provider);
        self
    }

    /// Asks for no password, for an app that sends a link or a code.
    #[must_use]
    pub fn email_only(mut self) -> Self {
        self.email_only = true;
        self
    }

    /// Lets the app say that it is busy, or what went wrong.
    #[must_use]
    pub fn status(mut self, status: Signal<AccountStatus>) -> Self {
        self.status = Some(status);
        self
    }

    /// Called with what looks like an address and, unless the form asks for
    /// none, a password.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(&Login) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    /// Adds a link for people who forgot their password.
    #[must_use]
    pub fn on_forgot(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_forgot = Some(Rc::new(callback));
        self
    }

    /// Adds a link for people without an account.
    #[must_use]
    pub fn on_sign_up(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_sign_up = Some(Rc::new(callback));
        self
    }

    /// Small text under the form, such as what someone agrees to.
    #[must_use]
    pub fn legal(mut self, text: impl Into<String>) -> Self {
        self.legal = Some(text.into());
        self
    }

    /// What is wrong with `login`, if anything is.
    fn problems(&self, login: &Login) -> Problems {
        let password = !self.email_only && login.password.is_empty();
        Problems {
            email: (!is_address(&login.email))
                .then(|| "Enter your email address, like name@example.com.".to_owned()),
            password: password.then(|| "Enter your password.".to_owned()),
        }
    }

    /// Sends what is written, or says what is missing.
    fn submit(&self, local: &Local) -> impl Fn() + Clone + 'static {
        let (value, local) = (self.clone(), local.clone());
        move || {
            let login = Login {
                email: local.email.text().trim().to_owned(),
                password: local.password.text(),
            };
            let problems = value.problems(&login);
            if problems != Problems::default() {
                let first = if problems.email.is_some() {
                    &local.focus[0]
                } else {
                    &local.focus[1]
                };
                first.request_focus();
                local.problems.set(problems);
                return;
            }
            local.problems.set(problems);
            if let Some(on_submit) = &value.on_submit {
                on_submit(&login);
            }
        }
    }

    fn build(&self, theme: Theme, local: &Local) -> Widget {
        let status = self.status.as_ref().map_or_default(Signal::get);
        let ready = status != AccountStatus::Busy;
        let problems = local.problems.get();
        let submit = self.submit(local);
        let mut parts = vec![title(&theme, &self.title, self.description.as_deref())];
        parts.extend(failure(&status));
        let field = |label: &str, at: usize, text: &TextEditingController, submit| {
            let (text, submit): (_, Rc<dyn Fn()>) = (text.clone(), submit);
            Field::new(label, move |state| {
                let submit = submit.clone();
                state
                    .input(text.clone())
                    .obscured(at == 1)
                    .placeholder(if at == 0 { "name@example.com" } else { "" })
                    .enabled(ready)
                    .on_submit(move |_| submit())
                    .into()
            })
            .focus_node(local.focus[at].clone())
        };
        parts.push(
            field("Email", 0, &local.email, Rc::new(submit.clone()))
                .error(problems.email)
                .into(),
        );
        if !self.email_only {
            let mut password = field("Password", 1, &local.password, Rc::new(submit.clone()))
                .error(problems.password);
            if let Some(on_forgot) = &self.on_forgot {
                password = password.action(link("Forgot your password?", on_forgot.clone()));
            }
            parts.push(password.into());
        }
        let label = match (ready, self.email_only) {
            (false, _) => "Logging in\u{2026}",
            (true, true) => "Continue",
            (true, false) => "Log in",
        };
        parts.push(Button::new(label).enabled(ready).on_press(submit).into());
        if !self.providers.is_empty() {
            parts.push(or(&theme, "or"));
            parts.push(providers(&self.providers, ready));
        }
        parts.extend(
            self.on_sign_up
                .clone()
                .map(|go| ask(&theme, "New here?", "Create an account", go)),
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

/// Whether `text` could be an email address. Only a message to it can tell
/// whether it is one.
#[must_use]
pub fn is_address(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty() && host.len() > 2 && !host.contains('@') && !text.contains(' ')
    })
}

#[derive(Clone)]
struct Local {
    email: TextEditingController,
    password: TextEditingController,
    focus: [FocusNode; 2],
    problems: Signal<Problems>,
}

impl From<LoginForm> for Widget {
    fn from(value: LoginForm) -> Self {
        Self::with_mounted_value(
            || Local {
                email: TextEditingController::new(),
                password: TextEditingController::new(),
                focus: [FocusNode::new(), FocusNode::new()],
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
