//! Windows registry read helpers for Topaz Photo Ai 3 Full.

pub const APP_KEY: &str = "Software\\Topaz\\Topaz Photo Ai 3 Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Topaz Photo Ai 3 Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Topaz Photo Ai 3 Full") },
        RegValue { name: "Version",     value: String::from("v2.5.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Topaz Photo Ai 3 Full") },
        RegValue { name: "Publisher",       value: String::from("Topaz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Topaz Photo Ai 3 Full\\uninstall.exe\"") },
    ]
}
