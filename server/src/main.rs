//! `incular-registry`: checks, builds and serves the component registry.

use clap::{Parser, Subcommand};
use incular_registry::{Catalog, CatalogError, Icons, IconsError, Site, SiteError, http, icons};
use std::{error::Error, io, net::SocketAddr, path::PathBuf, process::ExitCode};
use thiserror::Error;
use tokio::{net::TcpListener, runtime::Runtime, signal};
use tracing_subscriber::filter::LevelFilter;

/// Publishes components that `cargo incular add` copies into apps.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// The package with the components.
    #[arg(
        long,
        global = true,
        env = "INCULAR_REGISTRY_COMPONENTS",
        default_value = "components"
    )]
    components: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that every component can be published.
    Check,
    /// Write the registry as static files, for any web host. Icons that
    /// `import-icons` wrote to the same place get their pages.
    Build {
        #[arg(long, default_value = "dist")]
        out: PathBuf,
    },
    /// Serve the registry over HTTP.
    Serve {
        #[arg(
            long,
            env = "INCULAR_REGISTRY_LISTEN",
            default_value = "127.0.0.1:8080"
        )]
        listen: SocketAddr,
        /// The directory `import-icons` wrote to, to serve its icons too.
        #[arg(long, env = "INCULAR_REGISTRY_ICONS")]
        icons: Option<PathBuf>,
    },
}

#[derive(Debug, Error)]
enum AppError {
    #[error("the components cannot be published")]
    Catalog(#[from] CatalogError),
    #[error("the icons cannot be published")]
    Icons(#[from] IconsError),
    #[error("the registry cannot be built")]
    Site(#[from] SiteError),
    #[error("cannot start the server")]
    Start(#[source] io::Error),
    #[error("cannot listen on {address}")]
    Listen {
        address: SocketAddr,
        source: io::Error,
    },
    #[error("the server stopped")]
    Serve(#[source] io::Error),
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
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

fn run(cli: Cli) -> Result<(), AppError> {
    let catalog = Catalog::load(&cli.components)?;
    match cli.command {
        Command::Check => {
            Site::render(&catalog, None)?;
            println!("{} components are ready to publish", catalog.entries.len());
        }
        Command::Build { out } => {
            let icons = out
                .join(icons::DIRECTORY)
                .is_dir()
                .then(|| Icons::load(&out))
                .transpose()?;
            let site = Site::render(&catalog, icons.as_ref())?;
            site.write(&out)?;
            println!("Wrote {} files to {}", site.paths().count(), out.display());
        }
        Command::Serve { listen, icons } => {
            let icons = icons.as_deref().map(Icons::load).transpose()?;
            let site = Site::render(&catalog, icons.as_ref())?;
            tracing_subscriber::fmt()
                .with_max_level(LevelFilter::INFO)
                .init();
            Runtime::new()
                .map_err(AppError::Start)?
                .block_on(serve(site, listen))?;
        }
    }
    Ok(())
}

async fn serve(site: Site, address: SocketAddr) -> Result<(), AppError> {
    let listener = TcpListener::bind(address)
        .await
        .map_err(|source| AppError::Listen { address, source })?;
    let address = listener.local_addr().map_err(AppError::Start)?;
    println!("Serving the registry on http://{address}");
    axum::serve(listener, http::router(site))
        .with_graceful_shutdown(shutdown())
        .await
        .map_err(AppError::Serve)
}

/// Waits for Ctrl+C, or for the SIGTERM a container host sends.
async fn shutdown() {
    let interrupted = async {
        // Without a handler Ctrl+C still ends the process, less gracefully.
        if signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    {
        use signal::unix::{SignalKind, signal};
        let Ok(mut terminated) = signal(SignalKind::terminate()) else {
            return interrupted.await;
        };
        tokio::select! {
            () = interrupted => {}
            _ = terminated.recv() => {}
        }
    }
    #[cfg(not(unix))]
    interrupted.await;
}
