//! Windows registry read helpers for Quicken Business 2026.

pub const APP_KEY: &str = "Software\\Quicken\\Quicken Business 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quicken Business 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quicken Business 2026") },
        RegValue { name: "Version",     value: String::from("v3.6.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quicken Business 2026") },
        RegValue { name: "Publisher",       value: String::from("Quicken") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quicken Business 2026\\uninstall.exe\"") },
    ]
}
