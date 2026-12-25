use crate::ui::{
    icons::lucide,
    kokonutui::marking_menu::{MarkingItem, MarkingMenu},
    theme::Theme,
    vector::vector,
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("Press here, and move to a side"),
        |said, context: &BuildContext<'_>| {
            let theme = Theme::of(context);
            let area = Container::new()
                .width(400.0)
                .height(260.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(said.get()).style(Theme::text(theme.muted_foreground)));
            let items = [
                ("Home", "Going home", lucide::HOUSE),
                ("Send", "Sent", lucide::SEND),
                ("Archive", "Archived", lucide::ARCHIVE),
                ("Delete", "Deleted", lucide::TRASH),
                ("Settings", "Here are the settings", lucide::SETTINGS),
            ];
            let items = items.map(|(name, done, icon)| {
                let said = said.clone();
                MarkingItem::new(
                    name,
                    move |color| vector(icon, 18.0, color),
                    move || {
                        said.set(done);
                    },
                )
            });
            MarkingMenu::new("Letter", area, items).into()
        },
    )
}
