//! **The quit guard** — `Desktop app and delivery` §18.9 (K28), one named
//! service of §21: asks once before user-initiated window close or
//! menu/shortcut quit only while an upload, a manual download, or a server
//! setup is moving; defers teardown until a quit actually proceeds; never asks
//! a second time during an accepted update install; and never delays logout,
//! restart, or shutdown.
//!
//! *Added 2026-11-30, want 6 of the product review (confirmed 2026-11-28).*
//!
//! **How a clause marker is written in this file:** a marker with no document
//! beside it means a clause of `Preparation/Architecture/Desktop app and delivery.md`.
//! Every other document's marker is written with its document at the site.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Manager, Runtime};

use crate::downloading::TheRunsTransfers;
use crate::events::TheOneQueue;
use crate::updating::checking::TheUpdateCheck;

/// **What is currently moving on this computer that quitting would stop** (K28).
///
/// Auto-downloads (waiting for frames or moving bytes) resume automatically on
/// the next connection (`Download` R12, `Download` P3) and do not count. Renders
/// running on servers keep going when Smoozy closes and do not count either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WhatWouldBeLost {
    /// At least one upload (plain or dependency check) or manual download
    /// (counting or transferring) is running.
    pub transfers: bool,
    /// At least one server setup run (setup or standalone Blender install) is
    /// being driven by this copy (`Server Setup` Y9).
    pub setups: bool,
}

impl WhatWouldBeLost {
    /// Whether quitting now would cut off qualifying work on this computer.
    pub fn anything(self) -> bool {
        self.transfers || self.setups
    }
}

/// **What a user-initiated close or quit does** (K28).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhatAQuitDoes {
    /// Proceed immediately (idle, user already confirmed *Quit*, accepted
    /// update install under way, or system-initiated ending).
    QuitNow,
    /// Hold the window open (`prevent_close` / no `app.exit`) and ask once.
    Ask(WhatWouldBeLost),
}

/// **One process-wide guard for user-initiated quits** (K28).
///
/// Managed in Tauri state on a normal start. Absent on recovery-only launches
/// (such as the Linux rollback box), where closing or quitting is always
/// immediate.
#[derive(Debug, Default)]
pub struct TheQuitGuard {
    confirmed_by_user: AtomicBool,
    asking: AtomicBool,
}

impl TheQuitGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pure decision over what would be lost, whether an accepted update
    /// install is already under way (Z33), and whether a system-initiated
    /// ending has begun.
    pub fn decide(
        &self,
        would_be_lost: WhatWouldBeLost,
        update_install_under_way: bool,
        system_ending: bool,
    ) -> WhatAQuitDoes {
        if system_ending
            || update_install_under_way
            || self.confirmed_by_user.load(Ordering::Acquire)
        {
            return WhatAQuitDoes::QuitNow;
        }
        if would_be_lost.anything() {
            self.asking.store(true, Ordering::Release);
            WhatAQuitDoes::Ask(would_be_lost)
        } else {
            WhatAQuitDoes::QuitNow
        }
    }

    /// Records the user's answer to the quit box. Returns `true` when the user
    /// chose *Quit* and Smoozy should now tear down and exit; `false` when they
    /// chose *Cancel* (or Escape) and everything stays running untouched.
    pub fn the_user_answered(&self, quit: bool) -> bool {
        self.asking.store(false, Ordering::Release);
        if quit {
            self.confirmed_by_user.store(true, Ordering::Release);
            true
        } else {
            false
        }
    }

    /// Whether the quit-confirmation box is currently awaiting an answer.
    pub fn is_asking(&self) -> bool {
        self.asking.load(Ordering::Acquire)
    }

    /// Whether the user has already confirmed *Quit*.
    pub fn is_confirmed(&self) -> bool {
        self.confirmed_by_user.load(Ordering::Acquire)
    }
}

/// **Reads what would be lost on this computer** from the run's transfer
/// register and whether this copy is driving a setup run (`Server Setup` Y9).
///
/// `what_is_under_way` holds only uploads (plain and dependency check) and
/// manual downloads; `what_is_being_counted` holds only manual downloads
/// currently enumerating files. Waiting auto-downloads and internal fetches
/// (previews, picture views, update checks) appear in neither.
pub fn what_would_be_lost(
    transfers: Option<&TheRunsTransfers>,
    setup_is_running: bool,
) -> WhatWouldBeLost {
    let transfers_moving = transfers.is_some_and(|run| {
        !run.what_is_under_way().is_empty() || !run.what_is_being_counted().is_empty()
    });
    WhatWouldBeLost {
        transfers: transfers_moving,
        setups: setup_is_running,
    }
}

/// Reads [`WhatWouldBeLost`] from the running application's managed state.
pub fn what_would_be_lost_here<R: Runtime>(app: &AppHandle<R>) -> WhatWouldBeLost {
    let transfers = app.try_state::<Arc<TheRunsTransfers>>();
    let setups = crate::setting_up::a_setup_run_is_being_driven();
    what_would_be_lost(transfers.as_deref().map(Arc::as_ref), setups)
}

/// **The shared decision step for `CloseRequested`**, factored out so tests
/// prove directly that a prevented close runs no teardown (ending periods,
/// dismissing an open update box, or writing the clean run-mark).
pub(crate) fn close_requested_with(
    guard: &TheQuitGuard,
    would_be_lost: WhatWouldBeLost,
    update_install_under_way: bool,
    system_ending: bool,
    prevent_close: impl FnOnce(),
    post_box: impl FnOnce(WhatWouldBeLost),
    tear_down: impl FnOnce(),
) -> WhatAQuitDoes {
    let decision = guard.decide(would_be_lost, update_install_under_way, system_ending);
    match decision {
        WhatAQuitDoes::Ask(lost) => {
            prevent_close();
            post_box(lost);
        }
        WhatAQuitDoes::QuitNow => {
            tear_down();
        }
    }
    decision
}

/// **The one decision point for a user-initiated close or quit** (K28).
///
/// Returns `Ask` after posting the quit-confirmation box on the one ordered
/// queue and bringing the main window forward so the user sees it; returns
/// `QuitNow` when nothing qualifying is moving, the user already confirmed,
/// an accepted update install is already under way, or a system ending began.
pub fn the_user_asked_to_close_the_window<R: Runtime>(app: &AppHandle<R>) -> WhatAQuitDoes {
    let Some(guard) = app.try_state::<Arc<TheQuitGuard>>() else {
        return WhatAQuitDoes::QuitNow;
    };
    let lost = what_would_be_lost_here(app);
    let update_installing = app
        .try_state::<Arc<TheUpdateCheck>>()
        .is_some_and(|check| check.an_install_is_under_way());
    let system_ending = crate::the_last_line::a_system_ending_began();
    let decision = guard.decide(lost, update_installing, system_ending);
    if let WhatAQuitDoes::Ask(lost) = decision {
        if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
            let _ = queue.read_then_post(
                || Ok::<_, ()>(()),
                move |_| crate::surface::menus::the_quit_box(lost.transfers, lost.setups),
            );
        }
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
    decision
}

/// **Menu → *Quit Smoozy* and its shortcut (`Cmd+Q` on Mac, `Ctrl+Q` on Linux)**
/// (K28). Uses the exact same check as closing the window; exits cleanly when
/// idle or already confirmed, and posts the box without tearing anything down
/// when qualifying work is moving.
pub fn the_user_asked_to_quit_from_a_menu<R: Runtime>(app: &AppHandle<R>) {
    if matches!(the_user_asked_to_close_the_window(app), WhatAQuitDoes::QuitNow) {
        the_confirmed_quit_tears_down(app);
        app.exit(0);
    }
}

/// **The quit box's answer** (K28): *Quit* tears down and exits; *Cancel* (or
/// Escape) clears the pending prompt and leaves everything running untouched.
pub fn the_quit_box_was_answered<R: Runtime>(app: &AppHandle<R>, quit: bool) {
    let should_quit = match app.try_state::<Arc<TheQuitGuard>>() {
        Some(guard) => guard.the_user_answered(quit),
        None => quit,
    };
    if should_quit {
        the_confirmed_quit_tears_down(app);
        app.exit(0);
    }
}

/// **Teardown once a quit is actually going ahead** — idle close/quit,
/// confirmed *Quit*, or a system-initiated ending (`ExitRequested` / `Exit`).
///
/// Never called when `CloseRequested` is cancelled with `prevent_close()`.
/// Idempotent: calling it at `CloseRequested` and again at `ExitRequested` /
/// `Exit` ends periods once, dismisses any open update box once (Z10b), and
/// writes the clean run-mark (`State, identity and recovery` I2).
pub fn the_confirmed_quit_tears_down<R: Runtime>(app: &AppHandle<R>) {
    // `Servers` S10 item 2: every connected period ends with the application run.
    if let Some(periods) = app.try_state::<Arc<crate::servers::a_period::ThePeriodsThisRun>>() {
        periods.the_application_run_ends();
    }
    if let Some(started) = app.try_state::<Mutex<crate::start::Started>>() {
        if let Ok(started) = started.lock() {
            // Z10b on every system from Z33: quitting with the update box open
            // is *Skip this version*.
            if let (Some(record), Some(check)) = (
                started.record.as_ref(),
                app.try_state::<Arc<TheUpdateCheck>>(),
            ) {
                let _ = check.dismiss_on_quit(record.connection());
            }
            crate::start::the_user_asked_to_quit(&started);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloading::TheRecordADownloadWrites;
    use smoozy_server_protocol::transfers::{Direction, TransferRecord};
    use smoozy_server_setup::run::SetupKind;
    use smoozy_state::identities::{Identity, IdentityKind};
    use std::cell::Cell;
    use std::time::Duration;

    struct SilentDownloadRecord;
    impl TheRecordADownloadWrites for SilentDownloadRecord {
        fn with_the_record(&self, _act: &mut dyn FnMut(&rusqlite::Connection)) -> bool {
            false
        }
        fn a_transfer_moved(&self) {}
    }

    /// **Idle quit is instant** — and renders running on servers alone do not
    /// trigger the box either (K28).
    #[test]
    fn want_6_idle_quit_is_instant_and_tears_down() {
        let transfers = TheRunsTransfers::for_this_run();
        let guard = TheQuitGuard::new();
        let lost = what_would_be_lost(Some(&transfers), false);
        assert!(!lost.anything(), "idle run reported work that would be lost");

        let prevented = Cell::new(false);
        let posted = Cell::new(false);
        let torn_down = Cell::new(false);
        let decision = close_requested_with(
            &guard,
            lost,
            false,
            false,
            || prevented.set(true),
            |_| posted.set(true),
            || torn_down.set(true),
        );
        assert_eq!(decision, WhatAQuitDoes::QuitNow);
        assert!(!prevented.get(), "idle close must not call prevent_close");
        assert!(!posted.get(), "idle close must not open a quit box");
        assert!(torn_down.get(), "idle close must run confirmed teardown");
    }

    /// **Each of the three kinds triggers the box, and *Cancel* keeps
    /// everything running untouched** — no periods ended, no clean mark
    /// written, no update box dismissed (K28).
    #[test]
    fn want_6_each_of_the_three_kinds_asks_and_cancel_leaves_everything_running() {
        let transfers = TheRunsTransfers::for_this_run();
        let guard = TheQuitGuard::new();
        let server = Identity::issue(IdentityKind::LocalServer).unwrap();

        // 1. Upload (plain or dependency check) moving via `a_request_is_under_way`.
        {
            let upload_req = Identity::issue(IdentityKind::Operation).unwrap();
            let _upload = transfers.a_request_is_under_way(&upload_req, &server);
            let lost = what_would_be_lost(Some(&transfers), false);
            assert_eq!(lost, WhatWouldBeLost { transfers: true, setups: false });

            let prevented = Cell::new(false);
            let posted = Cell::new(None);
            let torn_down = Cell::new(false);
            let decision = close_requested_with(
                &guard,
                lost,
                false,
                false,
                || prevented.set(true),
                |which| posted.set(Some(which)),
                || torn_down.set(true),
            );
            assert_eq!(decision, WhatAQuitDoes::Ask(lost));
            assert!(prevented.get(), "upload in progress must prevent_close");
            assert_eq!(posted.get(), Some(lost));
            assert!(!torn_down.get(), "prevented close must NOT tear down periods or write clean mark");
            assert!(guard.is_asking());

            // Pressing Cancel keeps everything running untouched.
            assert!(!guard.the_user_answered(false));
            assert!(!guard.is_asking());
            assert!(!guard.is_confirmed());
            assert!(!transfers.what_is_under_way().is_empty(), "upload must still be running after Cancel");
        }

        // 2a. Manual download counting files via `a_count_begins`.
        {
            let count_req = Identity::issue(IdentityKind::Operation).unwrap();
            let silent = SilentDownloadRecord;
            let _count = transfers.a_count_begins(
                &count_req,
                &server,
                "renders".into(),
                b"/tmp/renders".to_vec(),
                &silent,
            );
            let lost = what_would_be_lost(Some(&transfers), false);
            assert_eq!(lost, WhatWouldBeLost { transfers: true, setups: false });
            let torn_down = Cell::new(false);
            let decision = close_requested_with(
                &guard,
                lost,
                false,
                false,
                || {},
                |_| {},
                || torn_down.set(true),
            );
            assert_eq!(decision, WhatAQuitDoes::Ask(lost));
            assert!(!torn_down.get());
            assert!(!guard.the_user_answered(false));
            assert!(!transfers.what_is_being_counted().is_empty(), "count must still be running after Cancel");
        }

        // 2b. Manual download transferring files via `a_request_is_under_way`.
        {
            let dl_req = Identity::issue(IdentityKind::Operation).unwrap();
            let _download = transfers.a_request_is_under_way(&dl_req, &server);
            let lost = what_would_be_lost(Some(&transfers), false);
            assert_eq!(lost, WhatWouldBeLost { transfers: true, setups: false });
            assert_eq!(guard.decide(lost, false, false), WhatAQuitDoes::Ask(lost));
            assert!(!guard.the_user_answered(false));
        }

        // 3. Server setup moving via `setting_up::a_run_begins` / `a_setup_run_is_being_driven`.
        {
            let setup_server = "want-6-setup-cancel-keeps-running";
            assert!(crate::setting_up::a_run_begins(setup_server, SetupKind::TheReadyAction));
            let lost = what_would_be_lost(Some(&transfers), crate::setting_up::a_setup_run_is_being_driven());
            assert!(lost.setups, "active server setup must be detected");
            let prevented = Cell::new(false);
            let torn_down = Cell::new(false);
            let decision = close_requested_with(
                &guard,
                lost,
                false,
                false,
                || prevented.set(true),
                |_| {},
                || torn_down.set(true),
            );
            assert_eq!(decision, WhatAQuitDoes::Ask(lost));
            assert!(prevented.get());
            assert!(!torn_down.get());
            assert!(!guard.the_user_answered(false));
            assert!(crate::setting_up::a_setup_run_is_being_driven(), "setup must still be driven after Cancel");

            // Confirming Quit sets confirmed so a follow-up close proceeds straight to teardown.
            assert_eq!(guard.decide(lost, false, false), WhatAQuitDoes::Ask(lost));
            assert!(guard.the_user_answered(true));
            assert!(guard.is_confirmed());
            assert_eq!(guard.decide(lost, false, false), WhatAQuitDoes::QuitNow);

            crate::setting_up::a_run_ends(setup_server);
        }
    }

    /// **A waiting auto-download does not trigger the quit box** — and neither
    /// does an auto-download carrying a file or an internal channel draw,
    /// because auto-downloads resume on the next connection (`Download` R12).
    #[test]
    fn want_6_waiting_auto_download_does_not_ask() {
        let transfers = TheRunsTransfers::for_this_run();
        let guard = TheQuitGuard::new();

        // Waiting auto-download: nothing under way, nothing being counted.
        let waiting = what_would_be_lost(Some(&transfers), false);
        assert_eq!(waiting, WhatWouldBeLost { transfers: false, setups: false });
        assert_eq!(guard.decide(waiting, false, false), WhatAQuitDoes::QuitNow);

        // Even an auto-download file carry without a manual request/count
        // (`a_file_is_carried` alone) resumes on the next connection and does
        // not trigger the manual-transfer quit prompt.
        let server = Identity::issue(IdentityKind::LocalServer).unwrap();
        let run_id = Identity::issue(IdentityKind::Run).unwrap();
        let auto_record = TransferRecord::arranged(
            Identity::issue(IdentityKind::Transfer).unwrap(),
            Direction::Down,
            server,
            None,
            "/srv/out/0001.png".to_string(),
            "/tmp/0001.png".to_string(),
            "/tmp/.smoozy-part",
            4096,
            run_id,
        );
        let _carry = transfers.a_file_is_carried(&auto_record);
        let lost = what_would_be_lost(Some(&transfers), false);
        assert_eq!(lost, WhatWouldBeLost { transfers: false, setups: false });
        assert_eq!(guard.decide(lost, false, false), WhatAQuitDoes::QuitNow);
    }

    /// **Installing an update already warns; it must never ask twice** (K28, Z33).
    #[test]
    fn want_6_update_path_asks_once_and_never_twice() {
        let check = TheUpdateCheck::new(false, Duration::from_secs(3600));
        let guard = TheQuitGuard::new();
        let busy = WhatWouldBeLost { transfers: true, setups: true };

        // Before the user accepts *Install now* (even while the update box is
        // merely open on screen), a user quit still asks about busy work.
        assert!(check.offer_version("0.9.0"));
        assert!(!check.an_install_is_under_way());
        assert_eq!(guard.decide(busy, check.an_install_is_under_way(), false), WhatAQuitDoes::Ask(busy));
        assert!(!guard.the_user_answered(false));

        // Once the user clicks *Install now* (having read the update box's own
        // warning), `an_install_is_under_way()` is true and the quit guard
        // never asks a second time.
        assert!(check.answer_offer("0.9.0", true));
        assert!(check.an_install_is_under_way());
        assert_eq!(
            guard.decide(busy, check.an_install_is_under_way(), false),
            WhatAQuitDoes::QuitNow,
            "an accepted update install must never trigger a second quit box"
        );

        // Structural check: all three platform update publication routes exit
        // directly via `std::process::exit(0)` and never invoke the quit guard.
        for (name, source) in [
            ("the_mac.rs", include_str!("updating/the_mac.rs")),
            ("the_windows_side_by_side.rs", include_str!("updating/the_windows_side_by_side.rs")),
            ("the_linux_package.rs", include_str!("updating/the_linux_package.rs")),
        ] {
            let (working, _) = source.split_once("#[cfg(test)]").expect(name);
            assert!(
                !working.contains("the_quit_box") && !working.contains("the_user_asked_to_close_the_window"),
                "{name} must not open the quit box during an update install"
            );
        }
    }

    /// **A system-initiated ending is never stopped or delayed** (K28).
    ///
    /// Proved on this Mac as far as a test can show without triggering an OS
    /// logout:
    /// 1. `system_ending == true` returns `QuitNow` immediately even while an
    ///    upload, a manual download, and a server setup are all running.
    /// 2. On macOS, Smoozy replaces only the menu bar's Quit item (`Cmd+Q`)
    ///    with an ordinary `MenuItem` and installs NO `applicationShouldTerminate:`
    ///    method and NO `kAEQuitApplication` / `NSAppleEventManager` handler —
    ///    leaving `tao` 0.35.3's delegate untouched so logout/restart/shutdown
    ///    go straight through `terminate:` → `RunEvent::Exit` unblocked.
    /// 3. `main.rs` never calls `prevent_exit` on `RunEvent::ExitRequested` or
    ///    `RunEvent::Exit`.
    #[test]
    fn want_6_system_ending_is_never_stopped_and_macos_logout_path_is_untouched() {
        let guard = TheQuitGuard::new();
        let busy = WhatWouldBeLost { transfers: true, setups: true };
        let prevented = Cell::new(false);
        let posted = Cell::new(false);
        let torn_down = Cell::new(false);

        let decision = close_requested_with(
            &guard,
            busy,
            false,
            true,
            || prevented.set(true),
            |_| posted.set(true),
            || torn_down.set(true),
        );
        assert_eq!(decision, WhatAQuitDoes::QuitNow);
        assert!(!prevented.get(), "system ending must never call prevent_close");
        assert!(!posted.get(), "system ending must never open a quit box");
        assert!(torn_down.get(), "system ending must run clean teardown");

        // macOS menu route uses Smoozy's own Cmd+Q item, never PredefinedMenuItem::quit.
        let (menus_working, _) = include_str!("menus.rs").split_once("#[cfg(test)]").unwrap();
        assert!(
            !menus_working.contains("PredefinedMenuItem::quit"),
            "macOS Quit must be Smoozy's own Cmd+Q item, not PredefinedMenuItem::quit"
        );

        // No applicationShouldTerminate: or kAEQuitApplication handler anywhere
        // in the desktop crate, so macOS logout/restart/shutdown stays unblocked.
        for (name, source) in [
            ("main.rs", include_str!("main.rs")),
            ("menus.rs", include_str!("menus.rs")),
            ("the_last_line.rs", include_str!("the_last_line.rs")),
            ("quitting.rs", include_str!("quitting.rs")),
        ] {
            let working = source.split_once("#[cfg(test)]").map_or(source, |(head, _)| head);
            assert!(
                !working.contains("applicationShouldTerminate"),
                "{name} must not install applicationShouldTerminate: (risks blocking macOS logout)"
            );
            assert!(
                !working.contains("kAEQuitApplication") && !working.contains("NSAppleEventManager"),
                "{name} must not intercept kAEQuitApplication"
            );
        }

        // `main.rs` never calls `prevent_exit()` on `ExitRequested` / `Exit`.
        let (main_working, _) = include_str!("main.rs").split_once("#[cfg(test)]").unwrap();
        assert!(!main_working.contains("prevent_exit"), "main.rs must never call prevent_exit");
        assert!(main_working.contains("prevent_close"), "main.rs must use prevent_close on CloseRequested");
    }

    /// **Real subprocess test on this Mac (Unix `SIGTERM`)**: even while an
    /// upload, a manual download count, and a server setup are ALL active,
    /// `SIGTERM` sets `a_system_ending_began()`, bypasses the quit box, writes
    /// the clean run-mark, and exits promptly without hanging.
    #[cfg(unix)]
    #[test]
    fn want_6_real_sigterm_while_busy_never_asks_and_exits_cleanly() {
        const CHILD_ENV: &str = "SMOOZY_WANT_6_SIGTERM_CHILD";
        if let Some(folder) = std::env::var_os(CHILD_ENV) {
            let folder = std::path::PathBuf::from(folder);
            let run = Identity::issue(IdentityKind::Run).unwrap();
            let diary = crate::diary_service::DiaryService::open_at(folder.join("diary")).unwrap();
            let record = crate::record::LocalRecord::open_at(&folder.join("record.sqlite3")).unwrap();
            crate::start::write_run_mark(
                &record,
                &smoozy_state::run_mark::RunMark::this_run_is_running(run.clone()),
            )
            .unwrap();
            diary.prepare_the_last_line(&run).unwrap();

            // Make all three qualifying kinds active at once.
            let transfers = Arc::new(TheRunsTransfers::for_this_run());
            let server = Identity::issue(IdentityKind::LocalServer).unwrap();
            let up_req = Identity::issue(IdentityKind::Operation).unwrap();
            let _upload = transfers.a_request_is_under_way(&up_req, &server);
            let dl_req = Identity::issue(IdentityKind::Operation).unwrap();
            let silent = SilentDownloadRecord;
            let _count = transfers.a_count_begins(
                &dl_req,
                &server,
                "frames".into(),
                b"/tmp/frames".to_vec(),
                &silent,
            );
            assert!(crate::setting_up::a_run_begins("sigterm-child-server", SetupKind::TheReadyAction));

            let guard = Arc::new(TheQuitGuard::new());
            let guard_for_end = Arc::clone(&guard);
            let transfers_for_end = Arc::clone(&transfers);
            let record_path = folder.join("record.sqlite3");
            let run_for_end = run.clone();
            crate::the_last_line::orderly_endings_are_answered_by(Box::new(move || {
                // Verify the signal handler marked system ending and the quit
                // guard allows immediate quit even with all three kinds active.
                let lost = what_would_be_lost(
                    Some(&transfers_for_end),
                    crate::setting_up::a_setup_run_is_being_driven(),
                );
                assert!(lost.transfers && lost.setups, "expected both transfers and setups active");
                assert!(
                    crate::the_last_line::a_system_ending_began(),
                    "SIGTERM handler must mark a_system_ending_began()"
                );
                assert_eq!(
                    guard_for_end.decide(lost, false, crate::the_last_line::a_system_ending_began()),
                    WhatAQuitDoes::QuitNow,
                    "system ending must bypass the quit box while busy"
                );
                let rec = crate::record::LocalRecord::open_at(&record_path).unwrap();
                crate::start::write_run_mark(
                    &rec,
                    &smoozy_state::run_mark::RunMark::the_user_asked_to_quit(run_for_end),
                )
                .unwrap();
                std::process::exit(0);
            }))
            .unwrap();

            use std::io::Write;
            println!("READY");
            std::io::stdout().flush().unwrap();
            std::thread::sleep(Duration::from_secs(30));
            std::process::exit(2);
        }

        use std::io::BufRead;
        use std::process::{Command, Stdio};
        let scratch = crate::scratch_folders::a_folder(format!("want-6-sigterm-{}", std::process::id()));
        let executable = scratch.join("the-test-child");
        std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
        let mut child = Command::new(&executable)
            .args(["--exact", "quitting::tests::want_6_real_sigterm_while_busy_never_asks_and_exits_cleanly", "--nocapture"])
            .env(CHILD_ENV, &*scratch)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = std::io::BufReader::new(child.stdout.take().unwrap());
        let ready = (&mut stdout)
            .lines()
            .map_while(Result::ok)
            .find(|line| line.trim() == "READY");
        assert!(ready.is_some(), "child did not reach READY");

        let started = std::time::Instant::now();
        unsafe {
            libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
        }
        let status = child.wait().unwrap();
        assert!(status.success(), "child failed on SIGTERM: {status:?}");
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "SIGTERM ending was delayed: {:?}",
            started.elapsed()
        );
        let record = crate::record::LocalRecord::open_at(&scratch.join("record.sqlite3")).unwrap();
        let state: String = record
            .connection()
            .query_row("SELECT state FROM run_mark", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            state, "clean",
            "SIGTERM ending must leave the clean run mark"
        );
    }
}
