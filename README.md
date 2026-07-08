# tpms-ble-parser

Cross-platform Rust parser and CLI for BLE TPMS advertisement payloads.

This project intentionally focuses on the portable parsing layer:

- parse raw BLE manufacturer data;
- monitor BLE advertisements and parse supported TPMS packets;
- expose a small Rust library for reuse by other applications;
- provide a CLI that prints plain JSON for debugging;
- keep Victron/Venus OS D-Bus and UI integration out of the parser.

## Supported Packet

The current implementation is based on a captured TPMS BLE advertisement:

```text
name: TPMS2_225C0A
manufacturer_data: 000181EACA225C0A865F0900230C00006400
service_uuid: FBB0
```

Manufacturer data layout:

| Offset | Size | Field |
| --- | ---: | --- |
| 0 | 2 | BLE manufacturer id, little-endian, currently `0x0100` |
| 2 | 6 | Sensor identifier bytes |
| 8 | 4 | Pressure raw value, little-endian, multiplied by `0.00001` bar |
| 12 | 2 | Temperature raw value, little-endian, divided by `100` C |
| 14 | 2 | Reserved/unknown |
| 16 | 1 | Battery percentage |
| 17 | 1 | Alarm/status byte |

Wheel position is not encoded in the payload. Applications should map
`sensor_key` values to vehicle wheel positions in their own configuration.

## Usage

Monitor nearby BLE TPMS advertisements:

```sh
cargo run -- monitor
```

The monitor prints one compact JSON object per discovered or changed TPMS
reading:

```json
{"observed_at_unix_ms":1783500000000,"peripheral_address":"AA:BB:CC:DD:EE:FF","local_name":"TPMS2_225C0A","rssi":-64,"reading":{"manufacturer_id":256,"sensor_key":"129234202349210","sensor_id_hex":"81EACA225C0A","pressure_bar":6.14278,"temperature_c":31.07,"battery_percent":100,"alarm":0}}
```

Parse one captured manufacturer data payload:

```sh
cargo run -- "000181EACA225C0A865F0900230C00006400"
```

or:

```sh
printf "000181EACA225C0A865F0900230C00006400" | cargo run
```

Example output:

```json
{
  "manufacturer_id": 256,
  "sensor_key": "129234202349210",
  "sensor_id_hex": "81EACA225C0A",
  "pressure_bar": 6.14278,
  "temperature_c": 31.07,
  "battery_percent": 100,
  "alarm": 0
}
```

`monitor` uses the system Bluetooth adapter. On macOS, allow Bluetooth access
when prompted.

## Build Profiles

Default build includes the headless BLE monitor:

```sh
cargo build
```

Parser-only build excludes Bluetooth monitor dependencies:

```sh
cargo build --no-default-features
```

## Development

```sh
cargo fmt
cargo test
```

## Scope

This repository is not a Victron CCGX/Venus OS integration. A future daemon can
depend on this crate and handle platform-specific BLE scanning, D-Bus publishing,
and display integration separately.
