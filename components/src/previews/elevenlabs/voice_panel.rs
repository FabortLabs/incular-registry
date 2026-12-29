use crate::ui::{
    elevenlabs::{
        voice_button::{VoiceButton, VoiceState},
        voice_panel::VoicePanel,
    },
    input::Input,
    theme::Theme,
    timer::every,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// A button that listens for a while, and calls `done` with what it heard.
fn listening(
    state: &Signal<VoiceState>,
    done: impl Fn() + 'static,
    build: impl FnOnce(VoiceButton) -> VoicePanel,
) -> Widget {
    let now = state.get();
    let next = state.clone();
    let button = VoiceButton::new(
        if now == VoiceState::Idle {
            "Speak"
        } else {
            "Stop"
        },
        now,
    )
    .levels([0.3, 0.7, 0.5, 0.9, 0.4, 0.6, 0.8, 0.3, 0.5])
    .on_press(move || {
        next.set(match now {
            VoiceState::Recording => VoiceState::Processing,
            _ => VoiceState::Recording,
        });
    });
    let own = state.clone();
    let running = Signal::new(matches!(
        now,
        VoiceState::Recording | VoiceState::Processing
    ));
    let step = move || match own.get_untracked() {
        VoiceState::Recording => {
            own.set(VoiceState::Processing);
        }
        VoiceState::Processing => {
            done();
            own.set(VoiceState::Success);
        }
        _ => {}
    };
    let panel = every(Duration::from_millis(1400), running, step, build(button));
    SizedBox::new().width(460.0).child(panel).into()
}

/// Fills in a form.
pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let fields = [(); 2].map(|()| TextEditingController::new());
            (Signal::new(VoiceState::Idle), Rc::new(fields))
        },
        |(state, fields), _| {
            let filled = fields.clone();
            let done = move || {
                filled[0].set_text("Maya");
                filled[1].set_text("Lindqvist");
            };
            let form = ["First name", "Last name"].into_iter().zip(fields.iter());
            let form = form.map(|(name, words)| {
                Expanded::new(Input::new(name, words.clone()).placeholder(name))
            });
            let form = Row::new(form).spacing(12.0);
            listening(state, done, |button| {
                VoicePanel::new(
                    "Your name",
                    "Say it, and check what was heard",
                    button,
                    form,
                )
            })
        },
    )
}

/// Goes to a page.
pub fn navigation() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(VoiceState::Idle), Signal::new(0_usize)),
        |(state, page), context| {
            let theme = Theme::of(context);
            let pages = [
                ("Home", "The newest things from everyone you follow."),
                (
                    "Settings",
                    "Your account, how it looks, and what it tells you.",
                ),
                ("Orders", "Three orders are on their way to you."),
            ];
            let (name, about) = pages[page.get() % pages.len()];
            let own = page.clone();
            let done = move || own.update(|page| *page += 1);
            let words = Column::new([
                Text::new(name).style(Theme::title(theme.foreground)),
                Text::new(about).style(Theme::text(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
            let content = Container::new()
                .height(130.0)
                .padding(EdgeInsets::all(20.0))
                .alignment(Alignment::TOP_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(words);
            listening(state, done, |button| {
                let about = "For example, “Take me to the settings”";
                VoicePanel::new("Go somewhere", about, button, content)
            })
        },
    )
}
