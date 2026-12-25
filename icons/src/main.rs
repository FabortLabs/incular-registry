//! `import-icons`: makes the registry's icon files from a package of SVG
//! libraries.

use clap::Parser;
use incular_registry_icons::{
    publish::{self, PublishError},
    source::{self, SourceError, Sources},
};
use std::{collections::BTreeMap, error::Error, fs, io, path::PathBuf, process::ExitCode};
use thiserror::Error;

/// Turns SVG icon libraries into drawings for the component registry.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The package with the libraries, as downloaded from the address in
    /// sets.toml.
    package: PathBuf,
    /// Which libraries to import.
    #[arg(long, default_value = "icons/sets.toml")]
    sets: PathBuf,
    /// The licences' texts, one file for each library that must keep its own.
    #[arg(long, default_value = "icons/licences")]
    licences: PathBuf,
    /// Where to write `v1/icons`.
    #[arg(long, default_value = "dist")]
    out: PathBuf,
    /// Only these libraries.
    #[arg(long, value_name = "NAME")]
    only: Vec<String>,
}

#[derive(Debug, Error)]
enum AppError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error("the icons cannot be published")]
    Publish(#[from] PublishError),
    #[error("cannot read {}", path.display())]
    Licence { path: PathBuf, source: io::Error },
    #[error("{0:?} is not a library in the list")]
    Unknown(String),
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            let mut cause = error.source();
            while let Some(error) = cause {
                eprintln!("  caused by: {error}");
                cause = error.source();
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> Result<(), AppError> {
    let mut sources = Sources::load(&cli.sets)?;
    if let Some(name) = cli
        .only
        .iter()
        .find(|name| sources.sets.iter().all(|set| set.name != **name))
    {
        return Err(AppError::Unknown(name.clone()));
    }
    if !cli.only.is_empty() {
        sources.sets.retain(|set| cli.only.contains(&set.name));
    }
    let names: Vec<&str> = sources.sets.iter().map(|set| set.name.as_str()).collect();
    let libraries = source::libraries(&cli.package, &sources.package, &names)?;

    let mut sets = Vec::new();
    let mut samples = BTreeMap::new();
    for (name, reason) in &sources.left_out {
        println!("Left out {name}: {reason}");
    }
    for chosen in &sources.sets {
        let Some(library) = libraries.get(&chosen.name) else {
            continue;
        };
        let path = cli.licences.join(format!("{}.txt", chosen.name));
        let notice = match fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(source) => return Err(AppError::Licence { path, source }),
        };
        let published = publish::publish(chosen, library, &sources.left_out, notice)?;
        for name in &published.blank {
            println!("Left out {}/{name}: nothing is on it.", chosen.name);
        }
        publish::write(&published, &cli.out)?;
        samples.insert(chosen.name.clone(), published.samples());
        sets.push(published.set);
    }
    let count: usize = sets.iter().map(|set| set.icons.len()).sum();
    println!(
        "Wrote {count} icons of {} libraries to {}",
        sets.len(),
        cli.out.display()
    );
    publish::write_index(sets, samples, &cli.out)?;
    Ok(())
}
