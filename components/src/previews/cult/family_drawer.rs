use crate::ui::{
    button::{Button, ButtonVariant},
    cult::family_drawer::FamilyDrawer,
    theme::Theme,
};
use incular::prelude::*;

fn text(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Text::new(text).style(style).into()
    })
    .into()
}

fn stacked(parts: impl IntoIterator<Item = Widget>) -> Widget {
    Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(8.0)
        .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let press = open.clone();
    let button = Button::new("Wallet").on_press(move || {
        press.set(true);
    });
    let drawer = FamilyDrawer::new("Wallet", open)
        .view(|views| {
            let (key, remove) = (views.clone(), views.clone());
            stacked([
                Button::new("Show the private key")
                    .variant(ButtonVariant::Outline)
                    .on_press(move || key.show(1))
                    .into(),
                Button::new("Remove the wallet")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || remove.show(2))
                    .into(),
            ])
        })
        .view(|_| {
            text("Whoever has the key has the wallet. Nobody who helps you will ever ask for it.")
        })
        .view(|views| {
            let views = views.clone();
            stacked([
                text("You can add it again with its key."),
                Button::new("Remove")
                    .variant(ButtonVariant::Destructive)
                    .on_press(move || views.close())
                    .into(),
            ])
        });
    Stack::new([Widget::from(button), drawer.into()]).into()
}
