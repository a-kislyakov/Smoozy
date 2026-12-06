//! `Desktop app and delivery` *Linux repairs, ruled 2026-11-16*. The Linux
//! calls stay on the start route and on the window's first moment, where only
//! a Linux run proves their effect; what decides them is tested beside them.
const MAIN: &str = include_str!("../src/main.rs");

#[test]
fn linux_repairs_choose_the_drawing_route_before_anything_else_starts() {
    let at = MAIN
        .find("linux_repairs::the_drawing_route_is_chosen()")
        .expect("main chooses the drawing route on Linux");
    assert!(at < MAIN.find("keys::askpass::this_launch_is_the_helper").unwrap());
    assert!(at < MAIN.find("tauri::Builder::default()").unwrap());
}

#[test]
fn linux_repairs_answer_the_systems_ending_as_soon_as_the_mark_is_held() {
    // `Reporting a problem` U3 step 2: from the moment the start's record is
    // in the shell's hands, before the window and everything else is built.
    let held = MAIN.find("app.manage(std::sync::Mutex::new(started));").unwrap();
    let answered = MAIN
        .find("the_last_line::the_systems_ending_is_answered(app.handle())")
        .expect("main answers the system's ending on Linux");
    assert!(held < answered);
    assert!(answered < MAIN[held..].find("build_window(app)?;").unwrap() + held);
}

#[test]
fn linux_repairs_switch_the_drawing_route_only_for_nvidias_own_driver() {
    use smoozy_desktop::linux_repairs::{the_drawing_route, NVIDIAS_OWN_DRIVER, THE_DRAWING_SWITCH};
    assert_eq!(THE_DRAWING_SWITCH, "WEBKIT_DISABLE_DMABUF_RENDERER");
    assert_eq!(NVIDIAS_OWN_DRIVER, "/proc/driver/nvidia/version");
    assert_eq!(the_drawing_route(true, false), Some((THE_DRAWING_SWITCH, "1")));
    // The user's own value stands, whichever way they set it.
    assert_eq!(the_drawing_route(true, true), None);
    assert_eq!(the_drawing_route(false, false), None);
    assert_eq!(the_drawing_route(false, true), None);
}

#[test]
fn linux_repairs_the_page_turns_the_web_views_own_menu_off() {
    // On every system, at the window and before any row's own handler, so
    // Smoozy's row menus still open (Design *Linux install, logout and the
    // right-click menu*).
    assert!(include_str!("../web/smoozy.js").contains("import \"./the-right-click.js\";"));
    let page = include_str!("../web/the-right-click.js");
    assert!(page.contains(r#"window.addEventListener("contextmenu", (press) => press.preventDefault(), true);"#));
}

#[test]
fn linux_repairs_the_package_declares_what_smoozy_runs() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let deb = &config["bundle"]["linux"]["deb"];
    let names = |field: &str| -> Vec<String> {
        deb[field]
            .as_array()
            .unwrap_or(&vec![])
            .iter()
            .map(|one| one.as_str().unwrap().to_string())
            .collect()
    };
    let depends = names("depends");
    for required in ["xdg-utils", "openssh-client"] {
        assert!(depends.iter().any(|one| one == required), "{required} is not required");
    }
    assert_eq!(names("recommends"), ["libsecret-1-0"]);
}
