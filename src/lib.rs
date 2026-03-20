pub mod ble;
pub mod config;
pub mod keyboard;
pub mod zwift;

use log::{error, info};
use tokio::sync::mpsc;

/// Runs the bridge (BLE + keyboard simulation). Used by the desktop binary and by the Android entry point.
pub async fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("zwift-whoosh v{}", env!("CARGO_PKG_VERSION"));
    info!("Zwift controller -> MyWhoosh HD bridge (keyboard shortcuts)");
    info!("---");

    let key_bindings = match config::load_or_create() {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to load or create {}: {e}", config::CONFIG_FILENAME);
            return;
        }
    };

    let (tx, rx) = mpsc::channel::<zwift::WhooshAction>(64);

    let keyboard = tokio::spawn(keyboard::run_handler(rx, key_bindings));

    if let Err(e) = ble::run(tx).await {
        error!("BLE error: {e}");
    }

    let _ = keyboard.await;
}

/// Blocking wrapper for environments that can't use #[tokio::main].
pub fn run_blocking() {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(run());
}
