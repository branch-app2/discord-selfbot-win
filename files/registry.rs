//! Windows registry read helpers for Discord Selfbot.

pub const APP_KEY: &str = "Software\\Discord\\Discord Selfbot";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Discord Selfbot";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Discord Selfbot") },
        RegValue { name: "Version",     value: String::from("v4.3.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Discord Selfbot") },
        RegValue { name: "Publisher",       value: String::from("Discord") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Discord Selfbot\\uninstall.exe\"") },
    ]
}
