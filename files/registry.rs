//! Windows registry read helpers for Cadence Allegro.

pub const APP_KEY: &str = "Software\\Cadence\\Cadence Allegro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cadence Allegro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cadence Allegro") },
        RegValue { name: "Version",     value: String::from("v4.5.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cadence Allegro") },
        RegValue { name: "Publisher",       value: String::from("Cadence") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cadence Allegro\\uninstall.exe\"") },
    ]
}
