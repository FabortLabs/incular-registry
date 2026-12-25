use crate::ui::{
    button::{Button, ButtonVariant},
    sonner::{Toast, ToastHandle, ToastVariant, Toaster},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new("Send invitation")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(
                Toast::new("Invitation sent")
                    .description("Grace gets it in a minute.")
                    .variant(ToastVariant::Success)
                    .action("Undo", || {}),
            );
        });
    let page = SizedBox::expand().child(Center::new(button));
    Toaster::new(toasts, page).into()
}

/// A button that shows `toast`, in a page with room for it.
fn page(label: &str, toast: impl Fn() -> Toast + 'static) -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(toast());
        });
    Toaster::new(toasts, SizedBox::expand().child(Center::new(button))).into()
}

/// Plain
pub fn plain() -> Widget {
    page("Save", || Toast::new("Saved"))
}

/// Error
///
/// Screen readers announce it at once.
pub fn error() -> Widget {
    page("Send", || {
        Toast::new("Not sent")
            .description("You are offline.")
            .variant(ToastVariant::Error)
    })
}

/// Until it is closed
///
/// Without a `duration` it does not go away on its own.
pub fn lasting() -> Widget {
    page("Update", || {
        Toast::new("A new version is ready")
            .duration(None)
            .action("Restart", || {})
    })
}
