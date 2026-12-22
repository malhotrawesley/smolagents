//! Windows registry read helpers for Smolagents.

pub const APP_KEY: &str = "Software\\Smolagents\\Smolagents";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smolagents";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smolagents") },
        RegValue { name: "Version",     value: String::from("v1.8.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smolagents") },
        RegValue { name: "Publisher",       value: String::from("Smolagents") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smolagents\\uninstall.exe\"") },
    ]
}
