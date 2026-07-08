use tpms_ble_parser::tpms::{
    parse_hex_manufacturer_data, parse_hex_manufacturer_data_with_map, parse_manufacturer_data,
    SensorMapping, TpmsParseError, WheelPosition, SUPPORTED_MANUFACTURER_ID,
};

const TPMS2_MANUFACTURER_DATA: &str = "000181EACA225C0A865F0900230C00006400";

#[test]
fn parses_real_tpms2_manufacturer_data() {
    let reading = parse_hex_manufacturer_data(TPMS2_MANUFACTURER_DATA).unwrap();

    assert_eq!(reading.manufacturer_id, SUPPORTED_MANUFACTURER_ID);
    assert_eq!(reading.sensor_key, "129234202349210");
    assert_eq!(reading.sensor_id_hex, "81EACA225C0A");
    assert_eq!(reading.wheel, None);
    assert!((reading.pressure_bar - 6.14278).abs() < f32::EPSILON);
    assert_eq!(reading.temperature_c, 31.07);
    assert_eq!(reading.battery_percent, 100);
    assert_eq!(reading.alarm, 0);
}

#[test]
fn can_apply_external_wheel_mapping() {
    let mappings = [SensorMapping {
        sensor_key: "129234202349210",
        wheel: WheelPosition::FrontRight,
    }];

    let reading = parse_hex_manufacturer_data_with_map(TPMS2_MANUFACTURER_DATA, &mappings).unwrap();

    assert_eq!(reading.wheel, Some(WheelPosition::FrontRight));
}

#[test]
fn accepts_spaced_colon_or_dash_separated_hex() {
    let reading =
        parse_hex_manufacturer_data("00:01 81-EA-CA-22-5C-0A 86 5F 09 00 23 0C 00 00 64 00")
            .unwrap();

    assert_eq!(reading.sensor_key, "129234202349210");
    assert_eq!(reading.battery_percent, 100);
}

#[test]
fn rejects_wrong_length() {
    let error = parse_manufacturer_data(&[0x00, 0x01, 0x81]).unwrap_err();

    assert_eq!(
        error,
        TpmsParseError::InvalidLength {
            expected: 18,
            actual: 3
        }
    );
}

#[test]
fn rejects_unknown_manufacturer_id() {
    let mut bytes = hex::decode(TPMS2_MANUFACTURER_DATA);
    bytes[0] = 0xff;
    bytes[1] = 0xff;

    let error = parse_manufacturer_data(&bytes).unwrap_err();

    assert_eq!(
        error,
        TpmsParseError::UnsupportedManufacturerId {
            expected: 0x0100,
            actual: 0xffff
        }
    );
}

#[test]
fn rejects_invalid_hex() {
    let error = parse_hex_manufacturer_data("00 01 ZZ").unwrap_err();

    assert_eq!(error, TpmsParseError::InvalidHex);
}

mod hex {
    pub fn decode(input: &str) -> Vec<u8> {
        input
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| {
                let high = nibble(pair[0]);
                let low = nibble(pair[1]);
                (high << 4) | low
            })
            .collect()
    }

    fn nibble(byte: u8) -> u8 {
        match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => panic!("invalid test hex"),
        }
    }
}
