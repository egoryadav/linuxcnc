//! Windows registry read helpers for Linuxcnc.

pub const APP_KEY: &str = "Software\\Linuxcnc\\Linuxcnc";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Linuxcnc";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Linuxcnc") },
        RegValue { name: "Version",     value: String::from("v2.5.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Linuxcnc") },
        RegValue { name: "Publisher",       value: String::from("Linuxcnc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Linuxcnc\\uninstall.exe\"") },
    ]
}
