use std::collections::HashMap;
use std::error::Error;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use btleplug::api::{Central, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::Manager;
use serde::Serialize;
use tokio::time::sleep;

use crate::tpms::{parse_manufacturer_data, TpmsReading};

pub const MONITOR_REPEAT_INTERVAL: Duration = Duration::from_secs(30);
pub const SCAN_POLL_INTERVAL: Duration = Duration::from_secs(1);

pub type MonitorResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Debug, Clone)]
struct CachedReading {
    reading: TpmsReading,
    last_printed: Instant,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonitorEvent {
    pub observed_at_unix_ms: u128,
    pub peripheral_address: String,
    pub local_name: Option<String>,
    pub rssi: Option<i16>,
    pub reading: TpmsReading,
}

pub async fn run_tpms_monitor<F>(mut on_event: F) -> MonitorResult<()>
where
    F: FnMut(MonitorEvent),
{
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let central = adapters
        .into_iter()
        .next()
        .ok_or("no Bluetooth adapter found")?;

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
                    .get(&reading.sensor_key)
                    .map(|cached| {
                        cached.reading != reading
                            || now.duration_since(cached.last_printed) >= MONITOR_REPEAT_INTERVAL
                    })
                    .unwrap_or(true);

                if !should_emit {
                    continue;
                }

                on_event(MonitorEvent {
                    observed_at_unix_ms: SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
                    peripheral_address: properties.address.to_string(),
                    local_name: properties.local_name.clone(),
                    rssi: properties.rssi,
                    reading: reading.clone(),
                });

                readings.insert(
                    reading.sensor_key.clone(),
                    CachedReading {
                        reading,
                        last_printed: now,
                    },
                );
            }
        }

        sleep(SCAN_POLL_INTERVAL).await;
    }
}
