use crate::ui::{
    cult::{
        onboarding::{Onboarding, OnboardingPage, choices, tips},
        section_band::{BandShape, SectionBand},
    },
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let picture = || -> Widget {
        let hills = SectionBand::new(BandShape::Waves(3))
            .height(70.0)
            .color(hex(0x3f_7d_58));
        Container::new()
            .height(150.0)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0xbf_e3_f2))
                    .border_radius(BorderRadius::circular(10.0)),
            )
            .child(ClipRRect::new(
                10.0,
                Align::new(Alignment::BOTTOM_CENTER, hills),
            ))
            .into()
    };
    let chosen = Signal::new(vec![0]);
    let pages = [
        OnboardingPage::new(
            "Welcome to Trail",
            "Plan your walks and find them again.",
            picture,
        ),
        OnboardingPage::new(
            "What do you like?",
            "We show you such walks first.",
            move || choices("Interests", ["Forests", "Mountains", "Coasts"], &chosen),
        ),
        OnboardingPage::new("Before you go", "Three things that help.", || {
            Builder::new(|context| {
                let advice = [
                    "Save the map for when you have no signal.",
                    "Tell a friend when you will be back.",
                    "Press the flag to mark a place.",
                ];
                tips(&Theme::of(context), advice)
            })
            .into()
        }),
    ];
    let at = Signal::new(0);
    let again = at.clone();
    Onboarding::new(at, pages)
        .on_done(move || {
            again.set(0);
        })
        .into()
}

/// Choices
pub fn questions() -> Widget {
    choices(
        "Interests",
        ["Forests", "Mountains", "Coasts"],
        &Signal::new(vec![1]),
    )
}

/// Tips
pub fn advice() -> Widget {
    Builder::new(|context| {
        let advice = [
            "Save the map for when you have no signal.",
            "Tell a friend when you will be back.",
        ];
        tips(&Theme::of(context), advice)
    })
    .into()
}
