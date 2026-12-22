//! Windows registry read helpers for U He Uhbik A.

pub const APP_KEY: &str = "Software\\U\\U He Uhbik A";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\U He Uhbik A";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\U He Uhbik A") },
        RegValue { name: "Version",     value: String::from("v4.0.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("U He Uhbik A") },
        RegValue { name: "Publisher",       value: String::from("U") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\U He Uhbik A\\uninstall.exe\"") },
    ]
}
