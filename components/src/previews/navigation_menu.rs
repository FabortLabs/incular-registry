use crate::ui::navigation_menu::{NavigationItem, NavigationLink, NavigationMenu};
use incular::prelude::*;

pub fn preview() -> Widget {
    NavigationMenu::new(
        "Main",
        [
            NavigationItem::link("Home", || {}),
            NavigationItem::panel(
                "Products",
                [
                    NavigationLink::new("Editor", "Write and review together.", || {}),
                    NavigationLink::new("Boards", "Plan work and follow it.", || {}),
                    NavigationLink::new("Forms", "Ask people and collect answers.", || {}),
                ],
            ),
            NavigationItem::link("Pricing", || {}),
        ],
    )
    .into()
}
