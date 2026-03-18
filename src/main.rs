mod ble;
mod whoosh;
mod zwift;

use log::{error, info};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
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
