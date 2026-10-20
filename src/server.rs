use crate::hub::Hub;
use crate::protocol::{ClientMessage, ServerMessage};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast::error::RecvError, mpsc};
use tokio_tungstenite::tungstenite::Message;
use tracing::{error, info, warn};

const PING_INTERVAL: Duration = Duration::from_secs(30);

pub async fn serve(listener: TcpListener, hub: Arc<Hub>, rerun: Option<mpsc::Sender<()>>) {
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                info!("New connection from {addr}.");
                tokio::spawn(handle_connection(stream, hub.clone(), rerun.clone()));
            }
            Err(e) => error!("Error accepting connection: {e}"),
        }
    }
}

pub async fn handle_connection(stream: TcpStream, hub: Arc<Hub>, rerun: Option<mpsc::Sender<()>>) {
    let ws_stream = match tokio_tungstenite::accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            error!("WebSocket handshake failed: {e}");
            return;
        }
    };

    let (mut sink, mut incoming) = ws_stream.split();
    let (snapshot, mut rx) = hub.subscribe();
    for frame in snapshot {
        if sink.send(Message::Text(frame.to_string())).await.is_err() {
            return;
        }
    }

    let mut ping = tokio::time::interval(PING_INTERVAL);
    ping.tick().await;

    loop {
        tokio::select! {
            msg = rx.recv() => match msg {
                Ok(frame) => {
                    if sink.send(Message::Text(frame.to_string())).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    warn!("Client too slow, {skipped} message(s) skipped: resynchronizing.");
                    let (snapshot, new_rx) = hub.subscribe();
                    rx = new_rx;
                    let mut frames = vec![ServerMessage::Reset.to_json()];
                    frames.extend(snapshot.iter().map(|f| f.to_string()));
                    let mut failed = false;
                    for frame in frames {
                        if sink.send(Message::Text(frame)).await.is_err() {
                            failed = true;
                            break;
                        }
                    }
                    if failed {
                        break;
                    }
                }
                Err(RecvError::Closed) => break,
            },
            message = incoming.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    if let Some(ClientMessage::Rerun) = ClientMessage::parse(&text) {
                        match &rerun {
                            Some(tx) => {
                                info!("Rerun requested by the visualizer.");
                                let _ = tx.try_send(());
                            }
                            None => warn!("Rerun requested, but the bridge is reading stdin (use: codexion_live -- ./codexion ...)."),
                        }
                    }
                }
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
            _ = ping.tick() => {
                if sink.send(Message::Ping(Vec::new())).await.is_err() {
                    break;
                }
            }
        }
    }
    info!("WebSocket connection closed.");
}
