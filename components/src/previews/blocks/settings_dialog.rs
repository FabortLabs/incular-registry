use crate::ui::{
    blocks::settings_dialog::{SettingsDialog, SettingsPage},
    button::{Button, ButtonVariant},
    icons::lucide,
    radio_group::{Radio, RadioGroup},
    switch::Switch,
    theme::Theme,
    vector::{Vector, vector},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

fn page(title: &str, icon: Vector, content: impl Fn() -> Widget + 'static) -> SettingsPage {
    SettingsPage::new(title, move |color| vector(icon, 16.0, color), content)
}

fn switches(switches: &[(&'static str, Signal<bool>)]) -> Widget {
    let rows = switches.iter().map(|(label, on)| {
        let (label, on) = (*label, on.clone());
        Builder::new(move |context| {
            let style = Theme::text(Theme::of(context).foreground);
            // The switch says it to assistive technology.
            let text = ExcludeSemantics::new(Text::new(label).style(style));
            let switch = Switch::new(label, on.clone());
            Row::new([Expanded::new(text).into(), Widget::from(switch)]).into()
        })
    });
    Column::new(rows)
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let show = open.clone();
    let [mail, push, sound, motion, contrast, visible] =
        [true, true, false, false, false, true].map(Signal::new);
    let look = Signal::new(Some("system"));
    let pages = [
        page("Notifications", lucide::BELL, move || {
            switches(&[
                ("Send me emails", mail.clone()),
                ("Show notifications", push.clone()),
                ("Play a sound", sound.clone()),
            ])
        }),
        page("Appearance", lucide::PALETTE, move || {
            let looks = [
                ("system", "As the system"),
                ("light", "Light"),
                ("dark", "Dark"),
            ];
            let looks = looks.map(|(value, label)| Radio::new(value, label));
            RadioGroup::new("Theme", look.clone(), looks).into()
        }),
        page("Accessibility", lucide::EYE, move || {
            switches(&[
                ("Less motion", motion.clone()),
                ("More contrast", contrast.clone()),
            ])
        }),
        page("Privacy", lucide::LOCK, move || {
            switches(&[("Others can see when I am here", visible.clone())])
        }),
    ];
    let button = Button::new("Settings")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.set(true);
        });
    let dialog = SettingsDialog::new(open, pages);
    Column::new([Widget::from(button), dialog.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
