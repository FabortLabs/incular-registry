use crate::ui::{
    context_menu::ContextMenu,
    menu::{MenuEntry, MenuItem},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let area = Builder::new(|context| {
        let theme = Theme::of(context);
        Container::new()
            .width(280.0)
            .height(140.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new("Right-click here").style(Theme::text(theme.muted_foreground)))
            .into()
    });
    ContextMenu::new(
        "Photo",
        area,
        [
            MenuItem::new("Open", || {}).into(),
            MenuItem::new("Copy", || {}).shortcut("Ctrl+C").into(),
            MenuEntry::Separator,
            MenuItem::new("Delete", || {}).destructive().into(),
        ],
    )
    .into()
}
