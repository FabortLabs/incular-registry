use crate::ui::wigggle::facts::Facts;
use incular::prelude::*;

pub fn preview() -> Widget {
    Facts::new("harbour_db", 0.64)
        .fact("Database", "Postgres")
        .fact("Size", "128 MB")
        .fact("Tables", "42")
        .fact("Up for", "3 d 4 h")
        .fact("Queries", "57 a second")
        .fact("Backup", "02:13")
        .into()
}
