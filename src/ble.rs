use std::collections::HashSet;

use btleplug::api::{Central, CentralEvent, Manager as _, Peripheral as _, ScanFilter, WriteType};
use btleplug::platform::{Manager, Peripheral};
use futures::StreamExt;
use log::{debug, error, info, trace, warn};
use tokio::sync::mpsc;

use crate::zwift::{self, DeviceType, InGameAction, WhooshAction};

pub async fn run(action_tx: mpsc::Sender<WhooshAction>) -> Result<(), Box<dyn std::error::Error>> {
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters
        .into_iter()
        .next()
        .ok_or("No Bluetooth adapter found")?;

    info!("BLE adapter: {}", adapter.adapter_info().await?);

    info!("Starting broad BLE scan...");
    adapter.start_scan(ScanFilter::default()).await?;
    info!("Scanning for Zwift devices...");

    let mut events = adapter.events().await?;
    let mut seen: HashSet<String> = HashSet::new();

    while let Some(event) = events.next().await {
        let id = match &event {
            CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) => id.clone(),
            _ => continue,
        };

        let peripheral = match adapter.peripheral(&id).await {
            Ok(p) => p,
            Err(_) => continue,
        };

        let props = match peripheral.properties().await {
            Ok(Some(p)) => p,
            _ => continue,
        };

        let name = props.local_name.clone().unwrap_or_else(|| "Unknown".into());
        let services = props
            .services
            .iter()
            .map(|uuid| uuid.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mfg_ids = props
            .manufacturer_data
            .keys()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        let device_type = props
            .manufacturer_data
            .get(&zwift::ZWIFT_MANUFACTURER_ID)
            .and_then(|d| d.first().copied())
            .and_then(DeviceType::from_manufacturer_byte);

        let device_type = match device_type {
            Some(dt) => dt,
            None => {
                trace!(
                    "Ignoring device without Zwift manufacturer match: id={id:?} name={name}"
                );
                continue;
            }
        };

        debug!(
            "Matched Zwift device: id={id:?} name={name} rssi={:?} services=[{}] manufacturer_ids=[{}]",
            props.rssi,
            services,
            mfg_ids
        );

        let device_id = id.to_string();
        if !seen.insert(device_id.clone()) {
            debug!("Already handled {device_type}: id={id:?} name={name}");
            continue;
        }

        info!("Found {device_type}: {name} (id={device_id})");

        let tx = action_tx.clone();
        tokio::spawn(async move {
            info!("Attempting to connect to {device_type}...");
            if let Err(e) = handle_device(peripheral, device_type, tx).await {
                error!("{device_type} connection/operation error: {e}");
            }
        });
    }

    Ok(())
}

async fn handle_device(
    peripheral: Peripheral,
    device_type: DeviceType,
    action_tx: mpsc::Sender<WhooshAction>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("Connecting to {device_type}...");
    
    // Check if already connected
    if peripheral.is_connected().await? {
        info!("{device_type} already connected, skipping connection attempt");
    } else {
        // Add a timeout to the connection attempt (10 seconds)
        match tokio::time::timeout(
            std::time::Duration::from_secs(10),
            peripheral.connect()
        ).await {
            Ok(Ok(_)) => info!("{device_type} connected successfully"),
            Ok(Err(e)) => return Err(format!("Connection failed: {e}").into()),
            Err(_) => return Err("Connection timeout after 10 seconds".into()),
        }
    }

    peripheral.discover_services().await?;
    let chars = peripheral.characteristics();

    let async_char = chars
        .iter()
        .find(|c| c.uuid == zwift::ZWIFT_ASYNC_CHAR)
        .cloned()
        .ok_or("Async characteristic not found")?;

    let sync_rx = chars
        .iter()
        .find(|c| c.uuid == zwift::ZWIFT_SYNC_RX_CHAR)
        .cloned();

    let sync_tx = chars
        .iter()
        .find(|c| c.uuid == zwift::ZWIFT_SYNC_TX_CHAR)
        .cloned();

    peripheral.subscribe(&async_char).await?;
    debug!("{device_type}: subscribed to async notifications");

    if let Some(ref stx) = sync_tx {
        let _ = peripheral.subscribe(stx).await;
    }

    if let Some(ref srx) = sync_rx {
        peripheral
            .write(srx, zwift::RIDE_ON, WriteType::WithoutResponse)
            .await?;
        info!("{device_type}: handshake sent");
    }

    let mut stream = peripheral.notifications().await?;
    let mut last_actions: Vec<InGameAction> = vec![];

    while let Some(notif) = stream.next().await {
        if notif.uuid != zwift::ZWIFT_ASYNC_CHAR {
            continue;
        }

        let actions = match zwift::parse_notification(device_type, &notif.value) {
            Some(a) => a,
            None => continue,
        };

        if actions == last_actions {
            continue;
        }

        let pressed: Vec<_> = actions
            .iter()
            .filter(|a| !last_actions.contains(a))
            .copied()
            .collect();
        let released: Vec<_> = last_actions
            .iter()
            .filter(|a| !actions.contains(a))
            .copied()
            .collect();

        for action in &pressed {
            info!("{device_type}: {action:?} pressed");
            let _ = action_tx.send(WhooshAction::ButtonPress(*action)).await;
        }
        for action in &released {
            debug!("{device_type}: {action:?} released");
            let _ = action_tx.send(WhooshAction::ButtonRelease(*action)).await;
        }

        last_actions = actions;
    }

    warn!("{device_type} disconnected");
    Ok(())
}
