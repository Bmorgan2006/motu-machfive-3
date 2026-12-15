//! Windows registry read helpers for Motu Machfive 3.

pub const APP_KEY: &str = "Software\\Motu\\Motu Machfive 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Motu Machfive 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Motu Machfive 3") },
        RegValue { name: "Version",     value: String::from("v2.1.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Motu Machfive 3") },
        RegValue { name: "Publisher",       value: String::from("Motu") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Motu Machfive 3\\uninstall.exe\"") },
    ]
}
