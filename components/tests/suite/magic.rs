//! The behaviour of the Magic UI components.

use crate::{
    rendering::{capture, renderer},
    support::{Harness, center},
};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    magicui::{
        animated_list::AnimatedList, blur_fade::BlurFade, confetti::Confetti,
        hero_video::HeroVideo, hover_button::HoverButton, rainbow_button::RainbowButton,
        ripple_button::RippleButton, scroll_progress::ScrollProgress, shiny_button::ShinyButton,
        tweet_card::TweetCard,
    },
    scroll_area::ScrollArea,
    theme::Theme,
};
use std::time::Duration;

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn labels(app: &Harness) -> Vec<String> {
    app.nodes().filter_map(|node| node.label.clone()).collect()
}

/// Whether anything looks different after `change`.
fn changes(app: &mut Harness, change: impl FnOnce(&mut Harness)) -> bool {
    let before = capture(app, &mut renderer(), 1.0);
    change(app);
    before.pixels() != capture(app, &mut renderer(), 1.0).pixels()
}

#[test]
fn buttons_are_pressed_unless_disabled() {
    let count = Signal::new(0);
    let more = || {
        let count = count.clone();
        move || count.update(|count| *count += 1)
    };
    let buttons: Vec<Widget> = vec![
        RainbowButton::new("Rainbow").on_press(more()).into(),
        ShinyButton::new("Shiny").on_press(more()).into(),
        RippleButton::new("Ripple").on_press(more()).into(),
        HoverButton::new("Hover").on_press(more()).into(),
        RainbowButton::new("No rainbow")
            .enabled(false)
            .on_press(more())
            .into(),
        ShinyButton::new("No shine")
            .enabled(false)
            .on_press(more())
            .into(),
        RippleButton::new("No ripple")
            .enabled(false)
            .on_press(more())
            .into(),
        HoverButton::new("No hover")
            .enabled(false)
            .on_press(more())
            .into(),
    ];
    let mut app = show(Column::new(buttons).main_axis_size(MainAxisSize::Min));
    for label in ["Rainbow", "Shiny", "Ripple", "Hover"] {
        app.click(Role::Button, label);
    }
    assert_eq!(count.get_untracked(), 4);
    for label in ["No rainbow", "No shine", "No ripple", "No hover"] {
        app.click(Role::Button, label);
    }
    assert_eq!(count.get_untracked(), 4);
}

#[test]
fn a_ripple_spreads_and_goes() {
    let mut app = show(RippleButton::new("Ripple").on_press(|| {}));
    let at = center(app.node(Role::Button, "Ripple").bounds);
    app.move_to(at);
    app.settle();
    assert!(changes(&mut app, |app| {
        app.press_at(at);
        app.advance(Duration::from_millis(200));
    }));
    app.release_at(at);
    app.advance(Duration::from_secs(1));
    assert!(!changes(&mut app, |app| app.advance(Duration::from_secs(1))));
}

#[test]
fn confetti_falls_once_for_each_burst() {
    let bursts = Signal::new(0);
    let mut app = show(Confetti::new(bursts.clone(), Text::new("Done")));
    assert!(!changes(&mut app, |app| app.advance(Duration::from_secs(1))));
    for burst in 1..=2 {
        bursts.set(burst);
        app.settle();
        assert!(changes(&mut app, |app| app.advance(Duration::from_millis(500))));
        app.advance(Duration::from_secs(4));
        assert!(!changes(&mut app, |app| app.advance(Duration::from_secs(1))));
    }
}

#[test]
fn less_motion_means_no_confetti() {
    let bursts = Signal::new(0);
    let mut app = show(Confetti::new(bursts.clone(), Text::new("Done")));
    app.reduce_motion();
    assert!(!changes(&mut app, |app| {
        bursts.set(1);
        app.settle();
    }));
}

#[test]
fn a_video_is_opened_from_its_picture() {
    let open = Signal::new(false);
    let poster = SizedBox::new().width(300.0).height(200.0);
    let video = || Text::new("The film runs").into();
    let mut app = show(HeroVideo::new("The film", poster, open.clone(), video));
    assert!(!labels(&app).iter().any(|label| label == "The film runs"));
    app.click(Role::Button, "Play The film");
    assert!(open.get_untracked());
    assert!(labels(&app).iter().any(|label| label == "The film runs"));
    app.key(Code::Escape);
    app.settle();
    assert!(!open.get_untracked());
}

#[test]
fn a_line_follows_the_page() {
    let scroll = ScrollController::new();
    let page = ScrollArea::new(SizedBox::new().width(100.0).height(1000.0));
    let mut app = show(
        Column::new([
            Widget::from(ScrollProgress::new(scroll.clone())),
            SizedBox::new()
                .height(200.0)
                .child(page.controller(scroll))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min),
    );
    let read = |app: &Harness| app.node(Role::ProgressBar, "Read").value.clone();
    assert_eq!(read(&app).as_deref(), Some("0%"));
    let page = Offset::new(320.0, 240.0);
    app.wheel(page, 5000.0);
    app.settle();
    assert_eq!(read(&app).as_deref(), Some("100%"));
}

#[test]
fn a_delayed_child_comes_later() {
    let word = Text::new("Late").style(TextStyle::new().font_size(40.0).color(Color::BLACK));
    let mut app = Harness::sized(
        Theme::light(),
        [200, 100],
        BlurFade::new(word).delay(Duration::from_secs(2)),
    );
    assert!(!changes(&mut app, |app| app.advance(Duration::from_secs(1))));
    assert!(changes(&mut app, |app| app.advance(Duration::from_secs(2))));
}

#[test]
fn a_list_shows_its_items_in_turn() {
    let items = ["One", "Two", "Three"].map(Text::new);
    let list = AnimatedList::new(40.0, items)
        .shown(1)
        .each(Duration::from_secs(1));
    let mut app = show(SizedBox::new().width(200.0).child(list));
    let mut seen = Vec::new();
    for _ in 0..6 {
        app.advance(Duration::from_millis(500));
        seen.extend(labels(&app));
    }
    for label in ["One", "Two", "Three"] {
        assert!(seen.iter().any(|seen| seen == label), "{label}");
    }
}

#[test]
fn a_post_says_who_wrote_what() {
    let post = TweetCard::new("Ada", "ada", "Hello", "Today")
        .verified(true)
        .likes(1200);
    let labels = labels(&show(post)).join(" ");
    for part in ["Ada", "Verified", "@ada", "Hello", "1,200", "Today"] {
        assert!(labels.contains(part), "{part} in {labels}");
    }
}
