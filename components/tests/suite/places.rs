//! Chanhdai's cards, lists and sections of a page.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    ncdai::{
        card_gallery::{CardGallery, GalleryCard},
        consent_banner::{ConsentBanner, Purpose},
        foldable::Foldable,
        install_command::{InstallCommand, from_npm},
        metrics::{Metric, Metrics},
        pill_accordion::{Pill, PillAccordion},
        star_count::{StarCount, shortened},
        work_experience::{Employer, Position, WorkExperience, YearMonth, months},
    },
    theme::Theme,
};
use std::{collections::BTreeSet, time::Duration};

fn show(child: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), child)
}

fn blank() -> Container {
    Container::new().color(Color::BLACK)
}

#[test]
fn consent_is_only_what_was_chosen() {
    let allowed = Signal::new(None::<BTreeSet<String>>);
    let purposes = || {
        [
            Purpose::new("Necessary", "Works.").needed(),
            Purpose::new("Measurement", "Counts."),
            Purpose::new("Marketing", "Offers."),
        ]
    };
    let names = |allowed: &Signal<Option<BTreeSet<String>>>| {
        let names = allowed.get_untracked().unwrap_or_default();
        names.into_iter().collect::<Vec<_>>().join(" ")
    };
    let banner = ConsentBanner::new("Privacy", "Choose.", purposes(), allowed.clone());
    let mut harness = show(banner);
    harness.click(Role::Button, "Reject all");
    assert_eq!(names(&allowed), "Necessary");
    harness.settle();
    assert!(!harness.dump().contains("Reject all"), "it has an answer");

    allowed.set(None);
    harness.settle();
    harness.click(Role::Button, "Accept all");
    assert_eq!(names(&allowed), "Marketing Measurement Necessary");

    allowed.set(None);
    harness.settle();
    harness.click(Role::Button, "Customize");
    harness.settle();
    harness.click(Role::Switch, "Measurement");
    harness.click(Role::Button, "Save my choice");
    harness.settle();
    assert_eq!(names(&allowed), "Measurement Necessary");
    assert!(!harness.dump().contains("Save my choice"));
}

#[test]
fn an_npm_command_is_translated_for_the_others() {
    let all = |command| from_npm(command).map(|(_, run)| run).join(" | ");
    assert_eq!(
        all("npm install zod"),
        "pnpm add zod | yarn add zod | npm install zod | bun add zod"
    );
    assert_eq!(
        all("npx create-next-app"),
        "pnpm create next-app | yarn create next-app | npx create-next-app | \
         bunx --bun create-next-app"
    );
    assert_eq!(
        all("npx shadcn add"),
        "pnpm dlx shadcn add | yarn dlx shadcn add | npx shadcn add | bunx --bun shadcn add"
    );
    assert_eq!(
        all("npm run dev"),
        "pnpm dev | yarn dev | npm run dev | bun dev"
    );
    assert_eq!(all("make"), "make | make | make | make");
}

#[test]
fn commands_of_one_app_change_together() {
    let chosen = Signal::new("npm".to_owned());
    let one = InstallCommand::npm(chosen.clone(), "npm install zod");
    let two = InstallCommand::npm(chosen.clone(), "npm run dev");
    let mut harness = show(Column::new([one, two]));
    assert!(harness.dump().contains("npm run dev"));
    chosen.set("bun".to_owned());
    harness.settle();
    let shown = harness.dump();
    assert!(shown.contains("bun add zod") && shown.contains("bun dev"));
}

#[test]
fn time_at_work_counts_both_ends() {
    let at = YearMonth::new;
    assert_eq!(months(at(2024, 1), at(2024, 1)), "1m");
    assert_eq!(months(at(2023, 1), at(2023, 12)), "1y");
    assert_eq!(months(at(2022, 10), at(2024, 12)), "2y 3m");
    assert_eq!(months(at(2024, 2), at(2024, 1)), "");
    assert_eq!(months(at(2024, 5), at(2024, 1)), "");
}

#[test]
fn a_position_opens_and_closes() {
    let positions = [
        Position::new("Engineer", YearMonth::new(2024, 1)).about("Built the bridge."),
        Position::new("Intern", YearMonth::new(2023, 1)).to(YearMonth::new(2023, 6)),
    ];
    let work = WorkExperience::new(
        [Employer::new("Harbor", positions)],
        YearMonth::new(2024, 3),
    );
    let mut harness = show(work);
    assert!(!harness.dump().contains("Built the bridge."));
    harness.click(Role::Button, "Engineer");
    harness.settle();
    assert!(harness.dump().contains("Built the bridge."));
    harness.click(Role::Button, "Engineer");
    harness.settle();
    assert!(!harness.dump().contains("Built the bridge."));
}

#[test]
fn stars_are_shortened_without_a_thousand_thousands() {
    let pairs = [
        (0, "0"),
        (999, "999"),
        (1_000, "1k"),
        (1_234, "1.2k"),
        (12_480, "12k"),
        (999_499, "999k"),
        (999_500, "1m"),
        (2_340_000, "2.3m"),
        (4_000_000_000, "4b"),
    ];
    for (number, short) in pairs {
        assert_eq!(shortened(number), short);
    }
    let harness = show(StarCount::new("a/b", 12_480, || {}));
    let button = harness.node(Role::Link, "12k");
    assert_eq!(button.description.as_deref(), Some("a/b, 12,480 stars"));
}

#[test]
fn a_change_is_said_with_its_direction() {
    let metrics = Metrics::new([
        Metric::new("Visitors", "10").change(12.44),
        Metric::new("Views", "20").change(-3.2),
        Metric::new("Errors", "30").change(-0.01),
        Metric::new("New", "40"),
    ]);
    let shown = show(metrics).dump();
    assert!(shown.contains("Up by 12.4% compared"));
    assert!(shown.contains("Down by 3.2% compared"));
    assert!(shown.contains("0% compared") && !shown.contains("-0%"));
}

#[test]
fn pills_open_one_at_a_time_and_escape_closes() {
    let open = Signal::new(None);
    let pills = [
        Pill::new("Colors", "Four finishes."),
        Pill::new("Frame", "One sheet."),
        Pill::new("Lights", "They see."),
    ];
    let mut harness = show(PillAccordion::new("Bicycle", open.clone(), blank(), pills));
    harness.click(Role::Button, "Colors");
    harness.settle();
    assert_eq!(open.get_untracked(), Some(0));
    let said = |harness: &Harness| harness.node(Role::Button, "Colors").description.clone();
    assert_eq!(said(&harness).as_deref(), Some("Four finishes."));
    harness.click(Role::Button, "Next");
    harness.settle();
    assert_eq!(open.get_untracked(), Some(1));
    assert_eq!(said(&harness), None);
    harness.click(Role::Button, "Close");
    harness.settle();
    assert_eq!(open.get_untracked(), None);
    harness.click(Role::Button, "Lights");
    harness.settle();
    harness.key(Code::Escape);
    assert_eq!(open.get_untracked(), None);
}

#[test]
fn a_folded_card_opens_by_a_press_or_a_long_drag() {
    let open = Signal::new(false);
    let card = Foldable::new("Invitation", open.clone(), blank(), blank(), blank());
    let mut harness = show(card);
    harness.click(Role::Button, "Invitation");
    harness.settle();
    assert!(open.get_untracked());
    harness.click(Role::Button, "Invitation");
    harness.settle();
    assert!(!open.get_untracked());
    let middle = center(harness.node(Role::Button, "Invitation").bounds);
    let left = |far: f32| Offset::new(middle.x - far, middle.y);
    harness.drag(middle, left(60.0));
    harness.settle();
    assert!(!open.get_untracked(), "that was not far enough");
    harness.drag(middle, left(190.0));
    harness.settle();
    assert!(open.get_untracked());
}

#[test]
fn a_gallery_plays_pauses_and_can_be_dragged() {
    let current = Signal::new(0);
    let cards = ["One", "Two", "Three"].map(|name| GalleryCard::new(name, blank()));
    let gallery = CardGallery::new("News", current.clone(), cards);
    let mut harness = show(gallery.each(Duration::from_secs(1)));
    let wait = |harness: &mut Harness| {
        for _ in 0..13 {
            harness.advance(Duration::from_millis(100));
        }
    };
    wait(&mut harness);
    assert_eq!(current.get_untracked(), 1);
    harness.click(Role::Button, "Pause");
    wait(&mut harness);
    assert_eq!(current.get_untracked(), 1);
    harness.click(Role::Button, "Three");
    assert_eq!(current.get_untracked(), 2);
    harness.settle();
    let middle = Offset::new(300.0, 100.0);
    harness.drag(middle, Offset::new(560.0, 100.0));
    assert_eq!(current.get_untracked(), 1);
}
