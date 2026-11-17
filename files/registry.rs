//! Windows registry read helpers for Valorant No Recoil.

pub const APP_KEY: &str = "Software\\Valorant\\Valorant No Recoil";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valorant No Recoil";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valorant No Recoil") },
        RegValue { name: "Version",     value: String::from("v1.7.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valorant No Recoil") },
        RegValue { name: "Publisher",       value: String::from("Valorant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valorant No Recoil\\uninstall.exe\"") },
    ]
}
