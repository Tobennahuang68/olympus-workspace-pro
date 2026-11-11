//! Windows registry read helpers for Olympus Workspace Pro.

pub const APP_KEY: &str = "Software\\Olympus\\Olympus Workspace Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Olympus Workspace Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Olympus Workspace Pro") },
        RegValue { name: "Version",     value: String::from("v4.0.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Olympus Workspace Pro") },
        RegValue { name: "Publisher",       value: String::from("Olympus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Olympus Workspace Pro\\uninstall.exe\"") },
    ]
}
