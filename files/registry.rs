//! Windows registry read helpers for Deepspeed.

pub const APP_KEY: &str = "Software\\Deepspeed\\Deepspeed";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Deepspeed";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Deepspeed") },
        RegValue { name: "Version",     value: String::from("v1.1.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Deepspeed") },
        RegValue { name: "Publisher",       value: String::from("Deepspeed") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Deepspeed\\uninstall.exe\"") },
    ]
}
