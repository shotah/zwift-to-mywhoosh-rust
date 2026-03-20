use enigo::{Direction, Enigo, Keyboard, Settings};
use log::{debug, error, info, warn};
use tokio::sync::mpsc;

use crate::config::{key_from_string, KeyBindings};
use crate::zwift::WhooshAction;

/// Maps Zwift controller actions to MyWhoosh keyboard shortcuts and sends them.
pub async fn run_handler(mut action_rx: mpsc::Receiver<WhooshAction>, cfg: KeyBindings) {
    let mut enigo = match Enigo::new(&Settings::default()) {
        Ok(e) => e,
        Err(e) => {
            error!("Failed to initialize keyboard: {e}");
            return;
        }
    };

    info!("Keyboard handler ready — MyWhoosh must be in focus for shortcuts to work");

    while let Some(action) = action_rx.recv().await {
        if let Err(e) = send_key_for_action(&mut enigo, &action, &cfg) {
            warn!("Keyboard send failed: {e}");
        }
    }
}

fn send_key_for_action(
    enigo: &mut Enigo,
    action: &WhooshAction,
    cfg: &KeyBindings,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        WhooshAction::ButtonPress(a) => {
            let s = cfg.binding_for(*a);
            if s.is_empty() {
                debug!("{a:?} unmapped (empty string in {})", crate::config::CONFIG_FILENAME);
                return Ok(());
            }
            let key = match key_from_string(s) {
                Ok(k) => k,
                Err(e) => {
                    warn!("Invalid key {:?} for {a:?}: {e}", s);
                    return Ok(());
                }
            };
            enigo.key(key, Direction::Click)?;
            debug!("Sent key for {a:?} ← {s}");
        }
        WhooshAction::ButtonRelease(_) => {
            // MyWhoosh shortcuts are momentary (press-only), no release needed
        }
    }
    Ok(())
}
