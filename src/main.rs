// Suppress the console window on Windows; no effect on other platforms.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    solar_system::run();
}
