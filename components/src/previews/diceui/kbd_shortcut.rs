use crate::ui::{diceui::kbd_shortcut::KbdShortcut, theme::Theme};
use incular::prelude::*;

fn list(mac: bool) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let rows = [
            ("Redo", KbdShortcut::new("mod+shift+z mod+y")),
            ("Move the line up", KbdShortcut::new("alt+up")),
            ("Send", KbdShortcut::new("mod+enter")),
            ("Pick several", KbdShortcut::new("shift").then("click")),
        ];
        let rows = rows.map(|(name, keys)| {
            let name = Text::new(name).style(Theme::text(theme.foreground));
            Row::new([Widget::from(Expanded::new(name)), keys.mac(mac).into()])
        });
        let rows = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        SizedBox::new().width(360.0).child(rows).into()
    })
    .into()
}

pub fn preview() -> Widget {
    list(false)
}

/// On a Mac
pub fn mac() -> Widget {
    list(true)
}
