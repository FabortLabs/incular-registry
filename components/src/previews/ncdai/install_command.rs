use crate::ui::ncdai::install_command::InstallCommand;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("pnpm".to_owned()),
        |chosen, _| InstallCommand::npm(chosen.clone(), "npx shadcn add button").into(),
    )
}

/// Your own commands
pub fn own() -> Widget {
    Widget::with_mounted_value(
        || Signal::new("cargo".to_owned()),
        |chosen, _| {
            let commands = [
                ("cargo", "cargo install incular-ui"),
                ("binstall", "cargo binstall incular-ui"),
            ];
            InstallCommand::new(chosen.clone(), commands).into()
        },
    )
}
