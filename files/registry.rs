//! Windows registry read helpers for Minitool Shadowmaker Pro 5.

pub const APP_KEY: &str = "Software\\Minitool\\Minitool Shadowmaker Pro 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Minitool Shadowmaker Pro 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Minitool Shadowmaker Pro 5") },
        RegValue { name: "Version",     value: String::from("v3.8.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Minitool Shadowmaker Pro 5") },
        RegValue { name: "Publisher",       value: String::from("Minitool") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Minitool Shadowmaker Pro 5\\uninstall.exe\"") },
    ]
}
