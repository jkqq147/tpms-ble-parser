use assert_cmd::Command;
use predicates::str::contains;

const TPMS2_MANUFACTURER_DATA: &str = "000181EACA225C0A865F0900230C00006400";

#[test]
fn cli_prints_json_for_manufacturer_data_argument() {
    let mut command = Command::cargo_bin("tpms-ble-parser").unwrap();

    command
        .arg(TPMS2_MANUFACTURER_DATA)
        .assert()
        .success()
        .stdout(contains("\"sensor_key\": \"129234202349210\""))
        .stdout(contains("\"sensor_id_hex\": \"81EACA225C0A\""))
        .stdout(contains("\"pressure_bar\": 6.14278"))
        .stdout(contains("\"temperature_c\": 31.07"))
        .stdout(contains("\"battery_percent\": 100"))
        .stdout(contains("\"alarm\": 0"));
}

#[test]
fn cli_reads_manufacturer_data_from_stdin() {
    let mut command = Command::cargo_bin("tpms-ble-parser").unwrap();

    command
        .write_stdin(TPMS2_MANUFACTURER_DATA)
        .assert()
        .success()
        .stdout(contains("\"manufacturer_id\": 256"))
        .stdout(contains("\"battery_percent\": 100"));
}
