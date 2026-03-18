use std::sync::Arc;

use log::{debug, error, info, warn};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Mutex};

use crate::zwift::{InGameAction, WhooshAction};

const PORT: u16 = 21587;

pub async fn run_server(mut action_rx: mpsc::Receiver<WhooshAction>) {
    let listener = match TcpListener::bind(format!("0.0.0.0:{PORT}")).await {
        Ok(l) => l,
        Err(e) => {
            error!("Failed to bind TCP on port {PORT}: {e}");
            return;
        }
    };
    info!("MyWhoosh Link server listening on port {PORT}");
    info!("Open MyWhoosh HD — it will auto-connect here");

    let client: Arc<Mutex<Option<TcpStream>>> = Arc::new(Mutex::new(None));
    let client_for_accept = client.clone();

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, addr)) => {
                    info!("MyWhoosh connected from {addr}");
                    *client_for_accept.lock().await = Some(stream);
                }
                Err(e) => error!("TCP accept error: {e}"),
            }
        }
    });

    while let Some(action) = action_rx.recv().await {
        let json_str = match action_to_json(&action) {
            Some(s) => s,
            None => continue,
        };

        let mut guard = client.lock().await;
        if let Some(stream) = guard.as_mut() {
            let line = format!("{json_str}\n");
            if let Err(e) = stream.write_all(line.as_bytes()).await {
                warn!("Send to MyWhoosh failed: {e}");
                *guard = None;
                info!("MyWhoosh disconnected");
            }
        }
    }
}

fn action_to_json(action: &WhooshAction) -> Option<String> {
    let obj = match action {
        WhooshAction::ButtonPress(InGameAction::ShiftUp) => {
            json!({"MessageType":"Controls","InGameControls":{"GearShifting":"1"}})
        }
        WhooshAction::ButtonPress(InGameAction::ShiftDown) => {
            json!({"MessageType":"Controls","InGameControls":{"GearShifting":"-1"}})
        }
        WhooshAction::ButtonPress(InGameAction::SteerLeft) => {
            json!({"MessageType":"Controls","InGameControls":{"Steering":"-1"}})
        }
        WhooshAction::ButtonPress(InGameAction::SteerRight) => {
            json!({"MessageType":"Controls","InGameControls":{"Steering":"1"}})
        }
        WhooshAction::ButtonRelease(InGameAction::SteerLeft | InGameAction::SteerRight) => {
            json!({"MessageType":"Controls","InGameControls":{"Steering":"0"}})
        }
        WhooshAction::ButtonPress(InGameAction::UTurn) => {
            json!({"MessageType":"Controls","InGameControls":{"UTurn":"true"}})
        }
        WhooshAction::ButtonPress(InGameAction::Tuck) => {
            json!({"MessageType":"Controls","InGameControls":{"Tuck":"true"}})
        }
        WhooshAction::ButtonRelease(_) => return None,
        WhooshAction::ButtonPress(a) => {
            debug!("{a:?} not mapped for MyWhoosh Link");
            return None;
        }
    };
    Some(obj.to_string())
}
