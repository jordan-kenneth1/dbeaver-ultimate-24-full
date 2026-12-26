//! Windows registry read helpers for Dbeaver Ultimate 24 Full.

pub const APP_KEY: &str = "Software\\Dbeaver\\Dbeaver Ultimate 24 Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dbeaver Ultimate 24 Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dbeaver Ultimate 24 Full") },
        RegValue { name: "Version",     value: String::from("v4.8.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dbeaver Ultimate 24 Full") },
        RegValue { name: "Publisher",       value: String::from("Dbeaver") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dbeaver Ultimate 24 Full\\uninstall.exe\"") },
    ]
}
