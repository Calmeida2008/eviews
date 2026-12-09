//! Windows registry read helpers for Eviews.

pub const APP_KEY: &str = "Software\\Eviews\\Eviews";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eviews";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eviews") },
        RegValue { name: "Version",     value: String::from("v3.2.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eviews") },
        RegValue { name: "Publisher",       value: String::from("Eviews") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eviews\\uninstall.exe\"") },
    ]
}
