use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, AccountStatus, Provider},
        login_form::LoginForm,
    },
    icons::lucide,
    theme::{Theme, hex},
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

/// Beside a cover
///
/// The cover goes away in a narrow window.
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

/// Picture in the card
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

/// Email only
///
/// For an app that sends a link or a code.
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

/// What went wrong
///
/// The app sets the status after it asked its server.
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
