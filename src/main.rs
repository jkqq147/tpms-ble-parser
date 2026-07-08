use std::env;
use std::io::{self, Read};

#[cfg(feature = "scanner")]
use tpms_ble_parser::ble_scanner::{run_tpms_scanner, ScannerResult};
use tpms_ble_parser::tpms::parse_hex_manufacturer_data;

#[cfg(feature = "scanner")]
#[tokio::main]
async fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("monitor") => {
            if let Err(error) = run_monitor().await {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        Some(input) => parse_and_print(input),
        None => parse_stdin(),
    }
}

#[cfg(not(feature = "scanner"))]
fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("monitor") => {
            eprintln!("BLE scanner support is disabled; rebuild with --features scanner");
            std::process::exit(2);
        }
        Some(input) => parse_and_print(input),
        None => parse_stdin(),
    }
}

fn parse_stdin() {
    let mut buffer = String::new();
    if let Err(error) = io::stdin().read_to_string(&mut buffer) {
        eprintln!("failed to read stdin: {error}");
        std::process::exit(2);
    }

    parse_and_print(&buffer);
}

fn parse_and_print(input: &str) {
    match parse_hex_manufacturer_data(input) {
        Ok(reading) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&reading).expect("TPMS reading must serialize")
            );
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(feature = "scanner")]
async fn run_monitor() -> ScannerResult<()> {
    eprintln!("scanning BLE advertisements for TPMS manufacturer data; press Ctrl-C to stop");
    run_tpms_scanner(|observation| {
        println!(
            "{}",
            serde_json::to_string(&observation).expect("TPMS observation must serialize")
        );
    })
    .await
}
