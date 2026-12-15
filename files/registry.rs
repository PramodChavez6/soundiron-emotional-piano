//! Windows registry read helpers for Soundiron Emotional Piano.

pub const APP_KEY: &str = "Software\\Soundiron\\Soundiron Emotional Piano";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundiron Emotional Piano";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundiron Emotional Piano") },
        RegValue { name: "Version",     value: String::from("v4.1.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundiron Emotional Piano") },
        RegValue { name: "Publisher",       value: String::from("Soundiron") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundiron Emotional Piano\\uninstall.exe\"") },
    ]
}
