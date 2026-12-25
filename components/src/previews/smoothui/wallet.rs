use crate::ui::smoothui::wallet::{Wallet, WalletCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Some(1)),
        |chosen, _| {
            Wallet::new(
                [
                    WalletCard::new(
                        "Savings",
                        "0917",
                        "€ 12,480.00",
                        Color::rgba(15, 118, 110, 255),
                    ),
                    WalletCard::new(
                        "Everyday",
                        "4402",
                        "€ 1,264.35",
                        Color::rgba(79, 70, 229, 255),
                    ),
                    WalletCard::new("Travel", "7781", "$ 310.20", Color::rgba(251, 146, 60, 255)),
                ],
                chosen.clone(),
            )
            .into()
        },
    )
}
