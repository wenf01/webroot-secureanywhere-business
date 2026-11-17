//! Windows registry read helpers for Webroot Secureanywhere Business.

pub const APP_KEY: &str = "Software\\Webroot\\Webroot Secureanywhere Business";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Webroot Secureanywhere Business";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Webroot Secureanywhere Business") },
        RegValue { name: "Version",     value: String::from("v4.5.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Webroot Secureanywhere Business") },
        RegValue { name: "Publisher",       value: String::from("Webroot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Webroot Secureanywhere Business\\uninstall.exe\"") },
    ]
}
