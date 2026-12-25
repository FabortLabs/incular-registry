use crate::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, Provider},
        signup_form::SignupForm,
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

fn passkey() -> Provider {
    Provider::new(
        "Continue with a passkey",
        |color| vector(lucide::FINGERPRINT_PATTERN, 16.0, color),
        || {},
    )
}

pub fn preview() -> Widget {
    let form = SignupForm::new("Create an account")
        .description("It takes a minute.")
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).brand(brand()).into()
}

/// Beside a cover
pub fn cover_beside() -> Widget {
    let form = SignupForm::new("Create an account")
        .panel(AccountPanel::Plain)
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).brand(brand()).cover(cover()).into()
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

/// Picture in the card
pub fn picture() -> Widget {
    let form = SignupForm::new("Create an account")
        .panel(AccountPanel::Picture(cover()))
        .on_submit(|_| {})
        .on_log_in(|| {});
    AccountPage::new(form).muted().into()
}
