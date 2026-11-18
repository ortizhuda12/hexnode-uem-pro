//! Windows registry read helpers for Hexnode Uem Pro.

pub const APP_KEY: &str = "Software\\Hexnode\\Hexnode Uem Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hexnode Uem Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hexnode Uem Pro") },
        RegValue { name: "Version",     value: String::from("v1.5.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hexnode Uem Pro") },
        RegValue { name: "Publisher",       value: String::from("Hexnode") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hexnode Uem Pro\\uninstall.exe\"") },
    ]
}
