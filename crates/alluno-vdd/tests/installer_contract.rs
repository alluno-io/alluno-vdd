//! The display driver installer's contract with the input drivers, read from `src/Installer.cs`:
//! both packages ship the same certificate, so uninstalling the display driver keeps it while the
//! input drivers are installed.

#![cfg(target_os = "windows")]

const INSTALLER: &str = include_str!("../../../src/Installer.cs");

fn declared(signature: &str) -> &'static str {
    let start = INSTALLER
        .find(signature)
        .unwrap_or_else(|| panic!("Installer.cs declares {signature}"));
    let rest = &INSTALLER[start..];
    let end = rest[1..]
        .find("\n        static ")
        .map_or(rest.len(), |at| at + 1);
    &rest[..end]
}

/// Uninstalling the display driver removed every Alluno certificate, the one the input drivers'
/// bus is signed with included, while the input drivers stayed installed.
#[test]
fn regression_uninstalling_the_display_driver_keeps_the_certificate_the_input_drivers_use() {
    let uninstall = declared("static void Uninstall()");
    let check = uninstall
        .find("if (InputDriversInstalled())")
        .expect("Uninstall asks whether the input drivers are installed");
    let keep = uninstall
        .find("Keeping the certificate")
        .expect("Uninstall keeps the certificate for them");
    let remove = uninstall
        .find("-delstore Root")
        .expect("Uninstall still removes the certificate otherwise");
    assert!(check < keep && keep < remove);

    let installed = declared("static bool InputDriversInstalled()");
    for service in ["AllunoVHID", "KeyboardAllunoInput", "MouseAllunoInput"] {
        assert!(installed.contains(&format!("\"{service}\"")), "{service}");
    }
    assert!(installed.contains("CurrentControlSet"));
}
