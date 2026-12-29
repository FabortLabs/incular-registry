use crate::ui::{
    button::{Button, ButtonVariant},
    countdown::{countdown, pause},
    kokonutui::check_alert::{Check, CheckAlert, CheckState, Deployment},
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::time::Duration;

fn checks() -> Vec<Check> {
    vec![
        Check::passed("Build"),
        Check::failed("Unit tests", "2 failed in checkout.test"),
        Check::passed("Lint"),
        Check::failed("Type check", "Price is missing in cart.rs"),
    ]
}

#[derive(Clone)]
struct Run {
    checks: Signal<Vec<Check>>,
    deployment: Signal<Deployment>,
    shown: Signal<bool>,
}

impl Run {
    /// Starts the first check that has not passed.
    fn next(&self) {
        self.checks.update(|checks| {
            let mut left = checks.iter_mut();
            if let Some(check) = left.find(|check| check.state != CheckState::Passed) {
                check.state = CheckState::Running;
            }
        });
    }

    /// The work of a real app, as time that goes by.
    fn work(&self) -> Widget {
        let checks = self.checks.get();
        let running = |check: &Check| check.state == CheckState::Running;
        if let Some(index) = checks.iter().position(running) {
            let run = self.clone();
            let check = pause(Duration::from_millis(900), SizedBox::shrink(), move || {
                run.checks
                    .update(|checks| checks[index].state = CheckState::Passed);
                run.next();
            });
            return KeyedSubtree::new(ValueKey::new(index), check).into();
        }
        if matches!(self.deployment.get(), Deployment::Running(_)) {
            let run = self.clone();
            return pause(Duration::from_millis(1800), SizedBox::shrink(), move || {
                run.deployment.set(Deployment::Done);
            });
        }
        SizedBox::shrink().into()
    }

    fn alert(&self) -> Widget {
        let (retry, deploy, dismiss) = (self.clone(), self.clone(), self.shown.clone());
        let deployment = self.deployment.get();
        let alert = CheckAlert::new("main · 4f2a91c", self.checks.get())
            .on_retry(move || retry.next())
            .on_deploy(move || {
                deploy.deployment.set(Deployment::Running(0.0));
            })
            .on_dismiss(move || {
                dismiss.set(false);
            });
        if deployment == Deployment::Running(0.0) {
            return countdown(
                Duration::from_millis(1800),
                || {},
                move |part| alert.clone().deployment(Deployment::Running(part)).into(),
            );
        }
        alert.deployment(deployment).into()
    }
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Run {
            checks: Signal::new(checks()),
            deployment: Signal::new(Deployment::Waiting),
            shown: Signal::new(true),
        },
        |run, _| {
            let alert = if run.shown.get() {
                run.alert()
            } else {
                let run = run.clone();
                Button::new("Bring the alert back")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || {
                        run.checks.set(checks());
                        run.deployment.set(Deployment::Waiting);
                        run.shown.set(true);
                    })
                    .into()
            };
            let work = Positioned::new(run.work()).left(0.0).top(0.0);
            SizedBox::new()
                .width(420.0)
                .child(Stack::new([alert, work.into()]))
                .into()
        },
    )
}
