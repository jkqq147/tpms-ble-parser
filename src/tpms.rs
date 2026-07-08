use serde::Serialize;
use thiserror::Error;

pub const SUPPORTED_MANUFACTURER_ID: u16 = 0x0100;
pub const MANUFACTURER_DATA_LEN: usize = 18;
pub const PAYLOAD_LEN: usize = 16;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WheelPosition {
    FrontLeft,
    FrontRight,
    RearLeft,
    RearRight,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SensorMapping {
    pub sensor_key: &'static str,
    pub wheel: WheelPosition,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TpmsReading {
    pub manufacturer_id: u16,
    pub sensor_key: String,
    pub sensor_id_hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wheel: Option<WheelPosition>,
    pub pressure_bar: f32,
    pub temperature_c: f32,
    pub battery_percent: u8,
    pub alarm: u8,
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum TpmsParseError {
    #[error("manufacturer data must be {expected} bytes, got {actual}")]
    InvalidLength { expected: usize, actual: usize },
    #[error("unsupported manufacturer id: expected 0x{expected:04x}, got 0x{actual:04x}")]
    UnsupportedManufacturerId { expected: u16, actual: u16 },
    #[error("hex input contains an invalid character or odd number of digits")]
    InvalidHex,
}

pub fn parse_hex_manufacturer_data(input: &str) -> Result<TpmsReading, TpmsParseError> {
    let bytes = decode_hex(input)?;
    parse_manufacturer_data(&bytes)
}

pub fn parse_hex_manufacturer_data_with_map(
    input: &str,
    mappings: &[SensorMapping],
) -> Result<TpmsReading, TpmsParseError> {
    let mut reading = parse_hex_manufacturer_data(input)?;
    reading.wheel = lookup_wheel(&reading.sensor_key, mappings);
    Ok(reading)
}

pub fn parse_manufacturer_data(bytes: &[u8]) -> Result<TpmsReading, TpmsParseError> {
    if bytes.len() != MANUFACTURER_DATA_LEN {
        return Err(TpmsParseError::InvalidLength {
            expected: MANUFACTURER_DATA_LEN,
            actual: bytes.len(),
        });
    }

    let manufacturer_id = u16::from_le_bytes([bytes[0], bytes[1]]);
    if manufacturer_id != SUPPORTED_MANUFACTURER_ID {
        return Err(TpmsParseError::UnsupportedManufacturerId {
            expected: SUPPORTED_MANUFACTURER_ID,
            actual: manufacturer_id,
        });
    }

    parse_payload(manufacturer_id, &bytes[2..])
}

pub fn parse_payload(manufacturer_id: u16, payload: &[u8]) -> Result<TpmsReading, TpmsParseError> {
    if payload.len() != PAYLOAD_LEN {
        return Err(TpmsParseError::InvalidLength {
            expected: PAYLOAD_LEN,
            actual: payload.len(),
        });
    }

    let pressure_raw = u32::from_le_bytes([payload[6], payload[7], payload[8], payload[9]]);
    let temperature_raw = u16::from_le_bytes([payload[10], payload[11]]);

    Ok(TpmsReading {
        manufacturer_id,
        sensor_key: sensor_key(&payload[0..6]),
        sensor_id_hex: hex_upper(&payload[0..6]),
        wheel: None,
        pressure_bar: pressure_raw as f32 * 0.00001,
        temperature_c: temperature_raw as f32 / 100.0,
        battery_percent: payload[14],
        alarm: payload[15],
    })
}

pub fn lookup_wheel(sensor_key: &str, mappings: &[SensorMapping]) -> Option<WheelPosition> {
    mappings
        .iter()
        .find(|mapping| mapping.sensor_key == sensor_key)
        .map(|mapping| mapping.wheel)
}

fn sensor_key(bytes: &[u8]) -> String {
    bytes.iter().map(u8::to_string).collect()
}

fn hex_upper(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join("")
}

fn decode_hex(input: &str) -> Result<Vec<u8>, TpmsParseError> {
    let normalized: String = input
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace() && *ch != ':' && *ch != '-')
        .collect();

    if normalized.len() % 2 != 0 {
        return Err(TpmsParseError::InvalidHex);
    }

    normalized
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_nibble(pair[0])?;
            let low = hex_nibble(pair[1])?;
            Ok((high << 4) | low)
        })
        .collect()
}

fn hex_nibble(byte: u8) -> Result<u8, TpmsParseError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(TpmsParseError::InvalidHex),
    }
}
