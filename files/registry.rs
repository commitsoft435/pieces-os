//! Windows registry read helpers for Pieces Os.

pub const APP_KEY: &str = "Software\\Pieces\\Pieces Os";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pieces Os";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pieces Os") },
        RegValue { name: "Version",     value: String::from("v1.9.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pieces Os") },
        RegValue { name: "Publisher",       value: String::from("Pieces") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pieces Os\\uninstall.exe\"") },
    ]
}
