//! Windows registry read helpers for Waves C6 Multiband Compressor.

pub const APP_KEY: &str = "Software\\Waves\\Waves C6 Multiband Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves C6 Multiband Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves C6 Multiband Compressor") },
        RegValue { name: "Version",     value: String::from("v1.2.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves C6 Multiband Compressor") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves C6 Multiband Compressor\\uninstall.exe\"") },
    ]
}
