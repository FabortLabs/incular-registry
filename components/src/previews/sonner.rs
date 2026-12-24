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
