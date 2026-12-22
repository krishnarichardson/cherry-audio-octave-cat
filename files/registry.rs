//! Windows registry read helpers for Cherry Audio Octave Cat.

pub const APP_KEY: &str = "Software\\Cherry\\Cherry Audio Octave Cat";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cherry Audio Octave Cat";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cherry Audio Octave Cat") },
        RegValue { name: "Version",     value: String::from("v3.5.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cherry Audio Octave Cat") },
        RegValue { name: "Publisher",       value: String::from("Cherry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cherry Audio Octave Cat\\uninstall.exe\"") },
    ]
}
