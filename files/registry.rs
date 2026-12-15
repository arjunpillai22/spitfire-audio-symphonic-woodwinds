//! Windows registry read helpers for Spitfire Audio Symphonic Woodwinds.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Audio Symphonic Woodwinds";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Audio Symphonic Woodwinds";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Audio Symphonic Woodwinds") },
        RegValue { name: "Version",     value: String::from("v1.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Audio Symphonic Woodwinds") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Audio Symphonic Woodwinds\\uninstall.exe\"") },
    ]
}
