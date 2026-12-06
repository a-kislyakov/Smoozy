//! `Desktop app and delivery` H13, K26, P12, Z15a, F16 and P11.
//! The native-only calls must stay on the ordinary startup route, before
//! the shell or record can hide a failure. Behaviour is tested beside them.
const MAIN: &str = include_str!("../src/main.rs");

#[test]
fn windows_repairs_check_the_runtime_before_building_the_shell() {
    assert!(MAIN.contains("windows_repairs::prepare_this_start(mode)"));
    assert!(
        MAIN.find("windows_repairs::prepare_this_start(mode)")
            .unwrap()
            < MAIN.find("the_one_instance::").unwrap()
    );
}
#[test]
fn windows_repairs_disable_the_browser_before_showing_the_window() {
    assert!(MAIN.contains("windows_repairs::set_the_webview"));
    assert!(MAIN.contains(".visible(false)"));
}
#[test]
fn windows_repairs_fit_the_usable_area_before_building() {
    assert!(MAIN.contains("window_fit::in_work_area"));
    assert!(!MAIN.contains(".inner_size(1180.0, 760.0)"));
}
#[test]
fn windows_repairs_retry_publication_and_name_a_file_in_use() {
    let source = include_str!("../src/platform/files.rs");
    assert!(source.contains("rename_with_retries"));
    let line = include_str!("../src/surface/transfers.rs");
    assert!(line.contains("TheDestinationTrouble::AFileIsOpen"));
    assert!(source.contains("File open in another program. Close it and retry."));
}
#[test]
fn windows_repairs_name_the_windows_optional_feature() {
    let source = include_str!("../src/surface/keys.rs");
    assert!(source.contains("Add OpenSSH Client in Windows Settings → Optional features."));
}

#[test]
fn windows_repairs_carry_the_official_bootstrapper_bytes() {
    // H13: the release must not quietly become installer-only again.
    let bytes = include_bytes!("../runtime/MicrosoftEdgeWebview2Setup.exe");
    assert_eq!(&bytes[..2], b"MZ");
    let mut digest = smoozy_server_protocol::transfers::integrity::Running::new();
    digest.take(bytes);
    assert_eq!(
        digest.so_far().as_text(),
        "cf2f2445fef0c5c14e372045f84998771eeb8bb01d59be4afd00692fa160082e"
    );
}
