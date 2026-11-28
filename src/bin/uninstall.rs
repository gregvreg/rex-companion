#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::Command;

fn main() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    let unins = dir.join("unins000.exe");
    if unins.is_file() {
        let _ = Command::new(unins).spawn();
    }
}
