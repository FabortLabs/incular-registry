use crate::ui::assistantui::quoted_pages::QuotedPages;
use incular::prelude::*;

pub fn preview() -> Widget {
    let quotes = [
        (4, "Boats longer than twelve metres call before they enter."),
        (11, "The lock opens on the hour."),
        (23, "Guests may stay for three nights."),
    ];
    let chosen = Signal::new(Some(0));
    QuotedPages::new("Harbour rules", 48, quotes, chosen, |_| {}).into()
}
