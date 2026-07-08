use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, SystemTimeError, UNIX_EPOCH};

use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use thiserror::Error;
use tokio::time::sleep;

use crate::tpms::{parse_manufacturer_data, TpmsReading};

pub const SCANNER_REPEAT_INTERVAL: Duration = Duration::from_secs(30);
pub const SCANNER_POLL_INTERVAL: Duration = Duration::from_secs(1);

pub type ScannerResult<T> = Result<T, ScannerError>;

#[derive(Debug, Error)]
pub enum ScannerError {
    #[error("bluetooth error: {0}")]
    Bluetooth(#[from] btleplug::Error),
    #[error("no Bluetooth adapter found")]
    NoBluetoothAdapter,
    #[error("system time is before Unix epoch: {0}")]
    SystemTime(#[from] SystemTimeError),
}

#[derive(Debug, Clone)]
struct CachedReading {
    reading: TpmsReading,
    last_emitted: Instant,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TpmsObservation {
    pub observed_at_unix_ms: u128,
    pub peripheral_address: String,
    pub local_name: Option<String>,
    pub rssi: Option<i16>,
    pub manufacturer_data_hex: String,
    pub reading: TpmsReading,
}

pub async fn run_tpms_scanner<F>(mut on_observation: F) -> ScannerResult<()>
where
    F: FnMut(TpmsObservation),
{
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let central = adapters
        .into_iter()
        .next()
        .ok_or(ScannerError::NoBluetoothAdapter)?;

    central.start_scan(ScanFilter::default()).await?;

    let mut readings = HashMap::<String, CachedReading>::new();
    loop {
        for peripheral in central.peripherals().await? {
            let Some(properties) = peripheral.properties().await? else {
                continue;
            };

            for (manufacturer_id, payload) in &properties.manufacturer_data {
                let mut manufacturer_data = Vec::with_capacity(2 + payload.len());
                manufacturer_data.extend_from_slice(&manufacturer_id.to_le_bytes());
                manufacturer_data.extend_from_slice(payload);

                let Ok(reading) = parse_manufacturer_data(&manufacturer_data) else {
                    continue;
                };

                let now = Instant::now();
                let should_emit = readings
                    .get(&reading.sensor_id_hex)
                    .map(|cached| {
                        cached.reading != reading
                            || now.duration_since(cached.last_emitted) >= SCANNER_REPEAT_INTERVAL
                    })
                    .unwrap_or(true);

                if !should_emit {
                    continue;
                }

                on_observation(TpmsObservation {
                    observed_at_unix_ms: SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
                    peripheral_address: properties.address.to_string(),
                    local_name: properties.local_name.clone(),
                    rssi: properties.rssi,
                    manufacturer_data_hex: hex_upper(&manufacturer_data),
                    reading: reading.clone(),
                });

                readings.insert(
                    reading.sensor_id_hex.clone(),
                    CachedReading {
                        reading,
                        last_emitted: now,
                    },
                );
            }
        }

        sleep(SCANNER_POLL_INTERVAL).await;
    }
}

fn hex_upper(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join("")
}
