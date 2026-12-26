//! Windows registry read helpers for Total Commander 10 Legacy.

pub const APP_KEY: &str = "Software\\Total\\Total Commander 10 Legacy";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Total Commander 10 Legacy";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Total Commander 10 Legacy") },
        RegValue { name: "Version",     value: String::from("v4.5.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Total Commander 10 Legacy") },
        RegValue { name: "Publisher",       value: String::from("Total") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Total Commander 10 Legacy\\uninstall.exe\"") },
    ]
}
