use crate::ui::{
    button::{Button, ButtonVariant},
    ncdai::consent_banner::{ConsentBanner, Purpose},
    theme::Theme,
};
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(None::<BTreeSet<String>>),
        |allowed, context| {
            let banner = ConsentBanner::new(
                "Your privacy",
                "We would like to count visits and remember your settings. You choose what \
                 we may keep.",
                [
                    Purpose::new("Necessary", "Keeps you signed in.").needed(),
                    Purpose::new("Measurement", "Counts which pages are read."),
                    Purpose::new("Marketing", "Shows offers that fit you elsewhere."),
                ],
                allowed.clone(),
            );
            let mut parts = vec![Widget::from(banner)];
            if let Some(allowed_now) = allowed.get() {
                let names: Vec<_> = allowed_now.into_iter().collect();
                let said = format!("Allowed: {}", names.join(", "));
                let theme = Theme::of(context);
                parts.push(Text::new(said).style(Theme::text(theme.foreground)).into());
                let again = allowed.clone();
                let again = Button::new("Ask again")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        again.set(None);
                    });
                parts.push(again.into());
            }
            let all = Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0);
            SizedBox::new().width(400.0).child(all).into()
        },
    )
}
