mod cli;
mod hub;
mod protocol;
mod server;
mod source;
mod update;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::IsTerminal;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tracing::{info, warn};

use crate::cli::Cli;
use crate::hub::Hub;
use crate::protocol::ServerMessage;
use crate::source::PumpOptions;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    if !cli.no_update_check {
        tokio::spawn(update::check_for_updates());
    }

    let addr = format!("{}:{}", cli.host, cli.port);
    let listener = TcpListener::bind(&addr).await.with_context(|| {
        format!("Could not listen on {addr} (is another bridge running? try --port)")
    })?;

    let hub = Hub::new(cli.max_history);
    let exec = !cli.command.is_empty();
    hub.set_meta(ServerMessage::Meta {
        version: env!("CARGO_PKG_VERSION").to_string(),
        command: exec.then(|| cli.command.join(" ")),
        exec,
    });

    info!(
        "Codexion Live Bridge v{} started.",
        env!("CARGO_PKG_VERSION")
    );
    info!("WebSocket server listening on ws://{addr}");

    let opts = PumpOptions {
        auto_reset: cli.auto_reset,
        echo: !cli.quiet,
    };

    let rerun_tx = if exec {
        let (tx, rx) = mpsc::channel::<()>(1);
        if std::io::stdin().is_terminal() {
            source::spawn_terminal_rerun(tx.clone());
        }
        tokio::spawn(source::run_exec(hub.clone(), cli.command.clone(), opts, rx));
        Some(tx)
    } else {
        if std::io::stdin().is_terminal() {
            warn!("codexion_live is designed to be used with a pipe or a command (codexion_live -- ./codexion ...). It is waiting for manual input.");
        }
        tokio::spawn(source::run_stdin(hub.clone(), opts));
        None
    };

    tokio::select! {
        _ = server::serve(listener, hub.clone(), rerun_tx) => {}
        _ = tokio::signal::ctrl_c() => {
            info!("Received SIGINT, shutting down...");
        }
    }

    Ok(())
}
