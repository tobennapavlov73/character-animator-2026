//! Windows registry read helpers for Character Animator 2026.

pub const APP_KEY: &str = "Software\\Character\\Character Animator 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Character Animator 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Character Animator 2026") },
        RegValue { name: "Version",     value: String::from("v2.4.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Character Animator 2026") },
        RegValue { name: "Publisher",       value: String::from("Character") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Character Animator 2026\\uninstall.exe\"") },
    ]
}
