pub mod ble;
pub mod whoosh;
pub mod zwift;

use log::{error, info};
use tokio::sync::mpsc;

/// Runs the bridge (BLE + Link server). Used by the desktop binary and by the Android entry point.
pub async fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("zwift-whoosh v{}", env!("CARGO_PKG_VERSION"));
    info!("Zwift controller -> MyWhoosh HD bridge");
    info!("---");

    let (tx, rx) = mpsc::channel::<zwift::WhooshAction>(64);

    let server = tokio::spawn(whoosh::run_server(rx));

    if let Err(e) = ble::run(tx).await {
        error!("BLE error: {e}");
    }

    let _ = server.await;
}

/// Blocking wrapper for environments that can't use #[tokio::main].
pub fn run_blocking() {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    rt.block_on(run());
}
