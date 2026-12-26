//! Windows registry read helpers for Easeus Todo Pctrans Pro.

pub const APP_KEY: &str = "Software\\Easeus\\Easeus Todo Pctrans Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Easeus Todo Pctrans Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Easeus Todo Pctrans Pro") },
        RegValue { name: "Version",     value: String::from("v4.1.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Easeus Todo Pctrans Pro") },
        RegValue { name: "Publisher",       value: String::from("Easeus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Easeus Todo Pctrans Pro\\uninstall.exe\"") },
    ]
}
