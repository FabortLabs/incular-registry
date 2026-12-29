use crate::ui::{
    button::{Button, ButtonVariant},
    countdown::pause,
    kokonutui::task_toaster::{TaskToast, TaskToaster, TaskToasts},
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::time::Duration;

const PAGES: u16 = 24;

/// Work that is under way, by the toast that tells about it.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Work {
    Publish(u16),
    Invite { fails: bool },
}

#[derive(Clone)]
struct Tasks {
    toasts: TaskToasts,
    work: Signal<Vec<(u64, Work)>>,
}

fn toast(work: Work) -> TaskToast {
    match work {
        Work::Publish(done) => TaskToast::working("Publishing site")
            .about(format!("Building {done} of {PAGES} pages"))
            .part(f32::from(done) / f32::from(PAGES)),
        Work::Invite { .. } => TaskToast::working("Inviting Maya").about("maya@example.com"),
    }
}

impl Tasks {
    fn start(&self, work: Work) {
        let id = self.toasts.start(toast(work));
        self.work.update(|all| all.push((id, work)));
    }

    /// One step of the work of `id`.
    fn step(&self, id: u64, work: Work) {
        self.work.update(|all| all.retain(|one| one.0 != id));
        match work {
            Work::Publish(done) if done < PAGES => {
                let next = Work::Publish(done + 4);
                self.toasts.update(id, toast(next));
                self.work.update(|all| all.push((id, next)));
            }
            Work::Publish(_) => {
                let site = TaskToast::done("Site published").about("example.com");
                self.toasts.update(id, site.action("Undo", || {}));
            }
            Work::Invite { fails: true } => {
                let tasks = self.clone();
                let failed = TaskToast::failed("Maya was not invited")
                    .about("The mail server did not answer")
                    .action("Retry", move || {
                        let again = Work::Invite { fails: false };
                        tasks.toasts.update(id, toast(again));
                        tasks.work.update(|all| all.push((id, again)));
                    });
                self.toasts.update(id, failed);
            }
            Work::Invite { fails: false } => {
                self.toasts.update(id, TaskToast::done("Maya invited"));
            }
        }
    }

    fn timers(&self) -> Widget {
        let timers = self.work.get().into_iter().map(|(id, work)| {
            let (tasks, time) = (
                self.clone(),
                match work {
                    Work::Publish(_) => 350,
                    Work::Invite { .. } => 1600,
                },
            );
            let done = match work {
                Work::Publish(done) => done,
                Work::Invite { .. } => 0,
            };
            let time = Duration::from_millis(time);
            let timer = pause(time, SizedBox::shrink(), move || tasks.step(id, work));
            KeyedSubtree::new(ValueKey::new((id, done)), timer)
        });
        Stack::new(timers).into()
    }
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Tasks {
            toasts: TaskToasts::new(),
            work: Signal::new(Vec::new()),
        },
        |tasks, _| {
            let button = |label: &str, work| {
                let tasks = tasks.clone();
                Button::new(label)
                    .variant(ButtonVariant::Outline)
                    .on_press(move || tasks.start(work))
            };
            let buttons = Wrap::new([
                button("Publish site", Work::Publish(0)),
                button("Invite Maya", Work::Invite { fails: true }),
            ])
            .spacing(8.0);
            let page = Align::new(Alignment::TOP_CENTER, buttons);
            let own = tasks.clone();
            let timers = Positioned::new(Builder::new(move |_| own.timers()))
                .left(0.0)
                .top(0.0);
            let page = SizedBox::new()
                .height(300.0)
                .child(Stack::new([Positioned::fill(page), timers]));
            TaskToaster::new(tasks.toasts.clone(), page).into()
        },
    )
}
