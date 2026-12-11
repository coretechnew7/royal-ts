//! Windows registry read helpers for Royal Ts.

pub const APP_KEY: &str = "Software\\Royal\\Royal Ts";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Royal Ts";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Royal Ts") },
        RegValue { name: "Version",     value: String::from("v3.6.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Royal Ts") },
        RegValue { name: "Publisher",       value: String::from("Royal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Royal Ts\\uninstall.exe\"") },
    ]
}
