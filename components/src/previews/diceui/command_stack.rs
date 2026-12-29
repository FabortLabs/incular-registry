use crate::ui::{
    diceui::command_stack::{CommandPage, CommandStack},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("Nothing yet".to_owned()),
        |done, context| {
            let theme = Theme::of(context);
            let say = |text: &str| {
                let (done, text) = (done.clone(), text.to_owned());
                move || {
                    done.set(text.clone());
                }
            };
            let home = CommandPage::new("Home", "What do you need?")
                .group("Projects")
                .open("Search projects…", "Projects")
                .command("Create new project…", say("Create a project"))
                .hint("Ctrl N")
                .group("Teams")
                .open("Search teams…", "Teams")
                .command("Invite teammates…", say("Invite teammates"));
            let projects = [
                "Marketing website",
                "Mobile app",
                "Design system",
                "Billing",
            ]
            .into_iter()
            .fold(
                CommandPage::new("Projects", "Search projects"),
                |page, name| page.command(name, say(name)),
            );
            let teams = ["Design", "Engineering", "Product"]
                .into_iter()
                .fold(CommandPage::new("Teams", "Search teams"), |page, name| {
                    page.command(name, say(name))
                });
            let stack = CommandStack::new([home, projects, teams]);
            let stack = SizedBox::new().width(400.0).child(stack);
            let done = Text::new(done.get()).style(Theme::small(theme.muted_foreground));
            let all = Column::new([Widget::from(stack), done.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0);
            SizedBox::new()
                .height(330.0)
                .child(Align::new(Alignment::TOP_CENTER, all))
                .into()
        },
    )
}
