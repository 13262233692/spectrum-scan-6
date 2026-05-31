// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    spectrum_scan_lib::init_logger();
    log::info!("Spectrum Scan application starting...");
    spectrum_scan_lib::run();
}
