//! Windows registry read helpers for High Logic Font Creator.

pub const APP_KEY: &str = "Software\\High\\High Logic Font Creator";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\High Logic Font Creator";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\High Logic Font Creator") },
        RegValue { name: "Version",     value: String::from("v4.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("High Logic Font Creator") },
        RegValue { name: "Publisher",       value: String::from("High") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\High Logic Font Creator\\uninstall.exe\"") },
    ]
}
