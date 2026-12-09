//! Windows registry read helpers for Isee Stella Architect.

pub const APP_KEY: &str = "Software\\Isee\\Isee Stella Architect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Isee Stella Architect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Isee Stella Architect") },
        RegValue { name: "Version",     value: String::from("v4.4.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Isee Stella Architect") },
        RegValue { name: "Publisher",       value: String::from("Isee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Isee Stella Architect\\uninstall.exe\"") },
    ]
}
