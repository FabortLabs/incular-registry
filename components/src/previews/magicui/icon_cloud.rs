use crate::ui::{icons::lucide, magicui::icon_cloud::IconCloud, theme::Theme, vector::vector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let color = Theme::of(context).foreground;
        let icons = [
            lucide::ARCHIVE,
            lucide::BOOK_OPEN,
            lucide::BOT,
            lucide::CALENDAR,
            lucide::CHART_LINE,
            lucide::CHART_PIE,
            lucide::CLOCK,
            lucide::CODE,
            lucide::EYE,
            lucide::FILE,
            lucide::FOLDER,
            lucide::LOCK,
            lucide::MAP,
            lucide::PALETTE,
            lucide::ROCKET,
            lucide::SEND,
            lucide::SETTINGS,
            lucide::SHOPPING_CART,
            lucide::TRASH,
            lucide::USERS,
            lucide::WRENCH,
        ];
        IconCloud::new(icons.map(|icon| vector(icon, 32.0, color))).into()
    })
    .into()
}
