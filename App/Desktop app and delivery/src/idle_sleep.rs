//! **The idle-sleep hold** — `Desktop app and delivery` §18.8 (`K27`), one
//! named service of §21 (`A1` admits no other route to the system's sleep
//! assertions).
//!
//! **Holds off idle sleep alone while the *Keep computer awake* setting is on
//! and at least one transfer or server setup is running.** Never holds off lid
//! close, an explicit user Sleep, low-battery sleep, or (on macOS and Windows)
//! display sleep.
//!
//! - **Off by default**: no assertion is taken until the user switches it on.
//! - **On with nothing running**: no assertion is taken.
//! - **Concurrent work**: any number of running transfers and setups share one
//!   platform assertion; it is released only when all of them have ended (or
//!   the setting is switched off).
//! - **Crash or kill**: every platform mechanism below is process-owned by the
//!   operating system kernel or bus daemon and drops automatically when the
//!   process ends.
//! - **Linux without an inhibit service**: the switch does nothing silently —
//!   no failure record, no words on screen, and no polling or retry loop (P9,
//!   P10).
//!
//! # How a clause marker is written in this file
//!
//! A marker with no document beside it means a clause of this crate's own plan,
//! `Preparation/Architecture/Desktop app and delivery.md`. Every marker of
//! another document is written with that document at the site.

use std::sync::{Arc, Mutex};

/// **The plain-English reason handed to the operating system's assertion** —
/// visible in `pmset -g assertions` (macOS), `powercfg /requests` (Windows),
/// and the desktop inhibit service (Linux).
pub const THE_HOLD_REASON: &str = "Smoozy is running transfers or setups.";

/// **One live platform assertion**, held until dropped.
pub trait HeldAssertion: Send {}

/// **Platform backend for K27's idle-sleep assertion.**
///
/// Returning `None` means the platform declined or has no inhibit service
/// available; K27 treats that silently without raising a failure record.
pub trait TheIdleSleepBackend: Send + Sync {
    fn acquire(&self, reason: &str) -> Option<Box<dyn HeldAssertion>>;
}

struct State {
    enabled: bool,
    transfer_claims: usize,
    setup_claims: usize,
    held: Option<Box<dyn HeldAssertion>>,
    /// Prevents hammering an unavailable backend on every new claim within the
    /// same active span; cleared as soon as the wanted state returns to false.
    attempted_while_wanted: bool,
}

/// **The application run's one idle-sleep hold** (`K27`, §21).
///
/// Managed once at application start in `main.rs` and shared with
/// [`crate::downloading::TheRunsTransfers`], [`crate::setting_up`], and
/// [`crate::surface::settings`].
pub struct TheIdleSleepHold {
    backend: Box<dyn TheIdleSleepBackend>,
    state: Mutex<State>,
}

impl std::fmt::Debug for TheIdleSleepHold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        f.debug_struct("TheIdleSleepHold")
            .field("enabled", &state.enabled)
            .field("transfer_claims", &state.transfer_claims)
            .field("setup_claims", &state.setup_claims)
            .field("holding", &state.held.is_some())
            .finish()
    }
}

/// **One RAII claim for a running transfer** (an upload, a manual download, a
/// manual download's folder count, or a live file carry including an
/// auto-download moving bytes). Dropping it releases the claim and drops the
/// platform assertion if nothing else is running.
pub struct AnIdleSleepClaim {
    hold: Arc<TheIdleSleepHold>,
}

impl Drop for AnIdleSleepClaim {
    fn drop(&mut self) {
        self.hold.a_transfer_claim_ended();
    }
}

impl TheIdleSleepHold {
    /// The hold backed by the real operating system on macOS, Windows, or Linux.
    pub fn for_this_system() -> Self {
        Self::with_backend(the_systems_backend())
    }

    /// A hold backed by a test or custom backend.
    pub fn with_backend(backend: Box<dyn TheIdleSleepBackend>) -> Self {
        Self {
            backend,
            state: Mutex::new(State {
                enabled: false,
                transfer_claims: 0,
                setup_claims: 0,
                held: None,
                attempted_while_wanted: false,
            }),
        }
    }

    /// **Updates the durable setting value** (read at start or after Settings
    /// saves). Turning it off releases any held assertion immediately; turning
    /// it on acquires immediately if a transfer or setup is already running.
    pub fn the_setting_is(&self, enabled: bool) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.enabled = enabled;
        self.reconcile(&mut state);
    }

    /// Whether the setting is currently on.
    pub fn is_enabled(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .enabled
    }

    /// Whether a platform assertion is currently held.
    pub fn is_holding(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .held
            .is_some()
    }

    /// Total number of active transfer and setup claims right now.
    pub fn active_claims(&self) -> usize {
        let state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.transfer_claims + state.setup_claims
    }

    /// **Takes one RAII claim for a running transfer.**
    pub fn claim_for_transfer(self: &Arc<Self>) -> AnIdleSleepClaim {
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            state.transfer_claims += 1;
            self.reconcile(&mut state);
        }
        AnIdleSleepClaim {
            hold: Arc::clone(self),
        }
    }

    fn a_transfer_claim_ended(&self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.transfer_claims = state.transfer_claims.saturating_sub(1);
        self.reconcile(&mut state);
    }

    /// **A server setup run began driving a server** (`Server Setup` Y9).
    pub fn a_setup_began(&self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.setup_claims += 1;
        self.reconcile(&mut state);
    }

    /// **A server setup run finished, stopped, or failed.**
    pub fn a_setup_ended(&self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.setup_claims = state.setup_claims.saturating_sub(1);
        self.reconcile(&mut state);
    }

    fn reconcile(&self, state: &mut State) {
        let want = state.enabled && (state.transfer_claims + state.setup_claims) > 0;
        if want {
            if state.held.is_none() && !state.attempted_while_wanted {
                state.attempted_while_wanted = true;
                state.held = self.backend.acquire(THE_HOLD_REASON);
            }
        } else {
            state.held = None;
            state.attempted_while_wanted = false;
        }
    }
}

fn the_systems_backend() -> Box<dyn TheIdleSleepBackend> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacOsBackend)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows_backend::WindowsBackend)
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux_backend::LinuxBackend)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        Box::new(NoOpBackend)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
struct NoOpBackend;

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
impl TheIdleSleepBackend for NoOpBackend {
    fn acquire(&self, _reason: &str) -> Option<Box<dyn HeldAssertion>> {
        None
    }
}

// ════════════════════════════════════════════════════════════════════════════
// macOS — NSProcessInfo beginActivityWithOptions:reason: (K27)
// ════════════════════════════════════════════════════════════════════════════

#[cfg(target_os = "macos")]
mod macos {
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, NSString};

    use super::{HeldAssertion, TheIdleSleepBackend};

    /// **Idle system sleep alone**: NEVER `NSActivityUserInitiated` (which
    /// sets `NSActivitySuddenTerminationDisabled` and can block logout or
    /// shutdown) and NEVER `NSActivityIdleDisplaySleepDisabled` (the screen
    /// still dims and locks as the user set).
    pub(super) const MACOS_ACTIVITY_OPTIONS: NSActivityOptions =
        NSActivityOptions::IdleSystemSleepDisabled;

    struct MacOsActivity(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    // SAFETY: Apple's `NSProcessInfo` documentation guarantees that
    // `beginActivityWithOptions:reason:` and `endActivity:` are thread-safe
    // process-wide operations; ending an activity token from any thread is
    // supported.
    unsafe impl Send for MacOsActivity {}

    impl HeldAssertion for MacOsActivity {}

    impl Drop for MacOsActivity {
        fn drop(&mut self) {
            let info = NSProcessInfo::processInfo();
            // SAFETY: `self.0` is the exact token returned by
            // `beginActivityWithOptions_reason` on `NSProcessInfo::processInfo()`,
            // ended once here in `Drop`.
            unsafe {
                info.endActivity(&self.0);
            }
        }
    }

    pub(super) struct MacOsBackend;

    impl TheIdleSleepBackend for MacOsBackend {
        fn acquire(&self, reason: &str) -> Option<Box<dyn HeldAssertion>> {
            let info = NSProcessInfo::processInfo();
            let reason = NSString::from_str(reason);
            let token = info.beginActivityWithOptions_reason(MACOS_ACTIVITY_OPTIONS, &reason);
            Some(Box::new(MacOsActivity(token)))
        }
    }
}

// ════════════════════════════════════════════════════════════════════════════
// Windows — PowerCreateRequest / PowerSetRequest(PowerRequestSystemRequired)
// ════════════════════════════════════════════════════════════════════════════
//
// The lifecycle logic (`windows_power_flow`) is compiled on every system so
// unit tests can exercise UTF-16 encoding, context flags, invalid-handle
// checks, `PowerSetRequest` failure cleanup, and `Drop` release at the Mac
// desk. The Win32 FFI shim below binds directly to `windows-sys 0.61.2`.

pub(crate) mod windows_power_flow {
    /// Matches `windows_sys::Win32::System::SystemServices::POWER_REQUEST_CONTEXT_VERSION`.
    pub const CONTEXT_VERSION: u32 = 0;
    /// Matches `windows_sys::Win32::System::Threading::POWER_REQUEST_CONTEXT_SIMPLE_STRING`.
    pub const CONTEXT_SIMPLE_STRING: u32 = 1;
    /// Matches `windows_sys::Win32::System::Power::PowerRequestSystemRequired`
    /// (never `PowerRequestDisplayRequired = 0`).
    pub const REQUEST_SYSTEM_REQUIRED: i32 = 1;
    /// Matches `windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE` (`-1isize`).
    pub const INVALID_HANDLE: isize = -1;

    /// Encodes a reason string as a NUL-terminated UTF-16 buffer for
    /// `REASON_CONTEXT.Reason.SimpleReasonString`.
    pub fn encode_wide_nul(reason: &str) -> Vec<u16> {
        reason.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Rejects both NULL (`0`) and `INVALID_HANDLE_VALUE` (`-1`).
    pub fn handle_is_valid(raw: isize) -> bool {
        raw != 0 && raw != INVALID_HANDLE
    }

    pub trait WindowsPowerOps: Send + Sync {
        fn create_request(&self, version: u32, flags: u32, reason_utf16: &[u16]) -> isize;
        fn set_request(&self, handle: isize, kind: i32) -> bool;
        fn clear_request(&self, handle: isize, kind: i32);
        fn close_handle(&self, handle: isize);
    }

    pub struct WindowsHeldPowerRequest<O: WindowsPowerOps + 'static> {
        ops: std::sync::Arc<O>,
        handle: isize,
    }

    impl<O: WindowsPowerOps + 'static> super::HeldAssertion for WindowsHeldPowerRequest<O> {}

    impl<O: WindowsPowerOps + 'static> Drop for WindowsHeldPowerRequest<O> {
        fn drop(&mut self) {
            self.ops.clear_request(self.handle, REQUEST_SYSTEM_REQUIRED);
            self.ops.close_handle(self.handle);
        }
    }

    pub fn acquire_via<O: WindowsPowerOps + 'static>(
        ops: &std::sync::Arc<O>,
        reason: &str,
    ) -> Option<Box<dyn super::HeldAssertion>> {
        let wide = encode_wide_nul(reason);
        let handle = ops.create_request(CONTEXT_VERSION, CONTEXT_SIMPLE_STRING, &wide);
        if !handle_is_valid(handle) {
            return None;
        }
        if !ops.set_request(handle, REQUEST_SYSTEM_REQUIRED) {
            ops.close_handle(handle);
            return None;
        }
        Some(Box::new(WindowsHeldPowerRequest {
            ops: std::sync::Arc::clone(ops),
            handle,
        }))
    }
}

#[cfg(target_os = "windows")]
mod windows_backend {
    use std::sync::Arc;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Power::{
        PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
    };
    use windows_sys::Win32::System::SystemServices::POWER_REQUEST_CONTEXT_VERSION;
    use windows_sys::Win32::System::Threading::{
        POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
    };

    use super::windows_power_flow::{self, WindowsPowerOps};
    use super::{HeldAssertion, TheIdleSleepBackend};

    // Compile-time check that our cross-platform constants match `windows-sys`.
    const _: () = {
        assert!(windows_power_flow::CONTEXT_VERSION == POWER_REQUEST_CONTEXT_VERSION);
        assert!(windows_power_flow::CONTEXT_SIMPLE_STRING == POWER_REQUEST_CONTEXT_SIMPLE_STRING);
        assert!(windows_power_flow::REQUEST_SYSTEM_REQUIRED == PowerRequestSystemRequired);
    };

    struct Win32PowerOps;

    impl WindowsPowerOps for Win32PowerOps {
        fn create_request(&self, version: u32, flags: u32, reason_utf16: &[u16]) -> isize {
            let mut wide = reason_utf16.to_vec();
            let context = REASON_CONTEXT {
                Version: version,
                Flags: flags,
                Reason: REASON_CONTEXT_0 {
                    SimpleReasonString: wide.as_mut_ptr(),
                },
            };
            // SAFETY: `context` and `wide` live for the duration of
            // `PowerCreateRequest`, which copies the reason string into kernel
            // memory before returning.
            let handle: HANDLE = unsafe { PowerCreateRequest(&context) };
            if handle == INVALID_HANDLE_VALUE {
                windows_power_flow::INVALID_HANDLE
            } else {
                handle as isize
            }
        }

        fn set_request(&self, handle: isize, kind: i32) -> bool {
            // SAFETY: `handle` is a valid power request handle from `PowerCreateRequest`.
            unsafe { PowerSetRequest(handle as HANDLE, kind) != 0 }
        }

        fn clear_request(&self, handle: isize, kind: i32) {
            // SAFETY: `handle` is a valid power request handle whose request was set.
            unsafe {
                let _ = PowerClearRequest(handle as HANDLE, kind);
            }
        }

        fn close_handle(&self, handle: isize) {
            // SAFETY: `handle` is owned exclusively by this guard and closed once.
            unsafe {
                let _ = CloseHandle(handle as HANDLE);
            }
        }
    }

    pub(super) struct WindowsBackend;

    impl TheIdleSleepBackend for WindowsBackend {
        fn acquire(&self, reason: &str) -> Option<Box<dyn HeldAssertion>> {
            let ops = Arc::new(Win32PowerOps);
            windows_power_flow::acquire_via(&ops, reason)
        }
    }
}

// ════════════════════════════════════════════════════════════════════════════
// Linux — XDG Portal Inhibit (Idle) → ScreenSaver → systemd-logind (K27)
// ════════════════════════════════════════════════════════════════════════════
//
// The 3-step fallback chain (`linux_inhibit_flow`) is compiled on every system
// so unit tests can exercise every route and the silent-absence path on macOS.
//
// On Linux, calls run over `zbus` on a dedicated lazily-created worker thread
// with its own `current_thread` Tokio runtime rather than through `ashpd`,
// because `ashpd 0.11.1` caches its session `zbus::Connection` in a process-
// global `OnceLock` (`ashpd::proxy::SESSION`) that `src/reveal.rs` drives on a
// short-lived runtime which is dropped after each reveal. Running our own
// standing worker also avoids ever calling `Runtime::block_on` from inside
// another Tokio runtime (for instance when `downloading` claims a file carry
// from an async transfer task).

pub(crate) mod linux_inhibit_flow {
    /// `org.freedesktop.portal.Inhibit` flag bit for Idle (8).
    ///
    /// We pass `Idle` alone — never `Suspend` — because
    /// `xdg-desktop-portal-gtk`'s ScreenSaver fallback rejects any flag other
    /// than `Idle`.
    pub const PORTAL_FLAG_IDLE: u32 = 8;
    pub const APP_NAME: &str = "Smoozy";
    pub const LOGIND_WHAT_IDLE: &str = "idle";
    pub const LOGIND_MODE_BLOCK: &str = "block";

    /// Transport abstraction for the 3-step Linux inhibit chain.
    pub trait LinuxInhibitTransport: Send + Sync {
        /// `org.freedesktop.portal.Inhibit.Inhibit("", 8, {"reason": reason})`
        /// returning the `Request` object path.
        fn portal_inhibit(&self, flags: u32, reason: &str) -> Option<String>;
        fn portal_close(&self, request_path: &str);

        /// `org.freedesktop.ScreenSaver.Inhibit("Smoozy", reason)` returning a cookie.
        fn screensaver_inhibit(&self, app_name: &str, reason: &str) -> Option<u32>;
        fn screensaver_uninhibit(&self, cookie: u32);

        /// `org.freedesktop.login1.Manager.Inhibit("idle", "Smoozy", reason, "block")`
        /// returning a token whose drop closes the inhibit file descriptor.
        fn logind_inhibit(
            &self,
            what: &str,
            who: &str,
            why: &str,
            mode: &str,
        ) -> Option<Box<dyn super::HeldAssertion>>;
    }

    enum HeldRoute {
        Portal(String),
        ScreenSaver(u32),
        Logind(Box<dyn super::HeldAssertion>),
    }

    pub struct LinuxHeldInhibit<T: LinuxInhibitTransport + 'static> {
        transport: std::sync::Arc<T>,
        route: Option<HeldRoute>,
    }

    impl<T: LinuxInhibitTransport + 'static> super::HeldAssertion for LinuxHeldInhibit<T> {}

    impl<T: LinuxInhibitTransport + 'static> Drop for LinuxHeldInhibit<T> {
        fn drop(&mut self) {
            match self.route.take() {
                Some(HeldRoute::Portal(path)) => self.transport.portal_close(&path),
                Some(HeldRoute::ScreenSaver(cookie)) => self.transport.screensaver_uninhibit(cookie),
                Some(HeldRoute::Logind(fd_guard)) => drop(fd_guard),
                None => {}
            }
        }
    }

    /// Tries Portal (`Idle`), then `org.freedesktop.ScreenSaver`, then
    /// `org.freedesktop.login1` (`idle`, `block`). Returns `None` silently if
    /// none of the three is available.
    pub fn acquire_via<T: LinuxInhibitTransport + 'static>(
        transport: &std::sync::Arc<T>,
        reason: &str,
    ) -> Option<Box<dyn super::HeldAssertion>> {
        if let Some(request_path) = transport.portal_inhibit(PORTAL_FLAG_IDLE, reason) {
            return Some(Box::new(LinuxHeldInhibit {
                transport: std::sync::Arc::clone(transport),
                route: Some(HeldRoute::Portal(request_path)),
            }));
        }
        if let Some(cookie) = transport.screensaver_inhibit(APP_NAME, reason) {
            return Some(Box::new(LinuxHeldInhibit {
                transport: std::sync::Arc::clone(transport),
                route: Some(HeldRoute::ScreenSaver(cookie)),
            }));
        }
        if let Some(fd_guard) =
            transport.logind_inhibit(LOGIND_WHAT_IDLE, APP_NAME, reason, LOGIND_MODE_BLOCK)
        {
            return Some(Box::new(LinuxHeldInhibit {
                transport: std::sync::Arc::clone(transport),
                route: Some(HeldRoute::Logind(fd_guard)),
            }));
        }
        None
    }
}

#[cfg(target_os = "linux")]
mod linux_backend {
    use std::collections::HashMap;
    use std::sync::{mpsc, Arc, OnceLock};
    use std::time::Duration;

    use tokio::sync::mpsc as tokio_mpsc;
    use zbus::zvariant::{OwnedFd, OwnedObjectPath, Value};
    use zbus::Connection;

    use super::linux_inhibit_flow::{self, LinuxInhibitTransport};
    use super::{HeldAssertion, TheIdleSleepBackend};

    const CALL_TIMEOUT: Duration = Duration::from_secs(2);

    const PORTAL_BUS: &str = "org.freedesktop.portal.Desktop";
    const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
    const PORTAL_INHIBIT_IFACE: &str = "org.freedesktop.portal.Inhibit";
    const PORTAL_REQUEST_IFACE: &str = "org.freedesktop.portal.Request";

    const SCREENSAVER_BUS: &str = "org.freedesktop.ScreenSaver";
    const SCREENSAVER_PATH: &str = "/org/freedesktop/ScreenSaver";
    const SCREENSAVER_IFACE: &str = "org.freedesktop.ScreenSaver";

    const LOGIND_BUS: &str = "org.freedesktop.login1";
    const LOGIND_PATH: &str = "/org/freedesktop/login1";
    const LOGIND_IFACE: &str = "org.freedesktop.login1.Manager";

    struct LogindFdGuard(OwnedFd);

    impl HeldAssertion for LogindFdGuard {}

    enum BusOp {
        PortalInhibit {
            flags: u32,
            reason: String,
            reply: mpsc::SyncSender<Option<String>>,
        },
        PortalClose {
            path: String,
            reply: mpsc::SyncSender<()>,
        },
        ScreenSaverInhibit {
            app_name: String,
            reason: String,
            reply: mpsc::SyncSender<Option<u32>>,
        },
        ScreenSaverUnInhibit {
            cookie: u32,
            reply: mpsc::SyncSender<()>,
        },
        LogindInhibit {
            what: String,
            who: String,
            why: String,
            mode: String,
            reply: mpsc::SyncSender<Option<OwnedFd>>,
        },
    }

    static WORKER: OnceLock<Option<tokio_mpsc::UnboundedSender<BusOp>>> = OnceLock::new();

    fn worker() -> Option<&'static tokio_mpsc::UnboundedSender<BusOp>> {
        WORKER
            .get_or_init(|| {
                let (tx, mut rx) = tokio_mpsc::unbounded_channel::<BusOp>();
                let spawned = std::thread::Builder::new()
                    .name("smoozy idle sleep".to_string())
                    .spawn(move || {
                        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                        else {
                            return;
                        };
                        rt.block_on(async move {
                            let mut session: Option<Connection> = None;
                            let mut system: Option<Connection> = None;
                            while let Some(op) = rx.recv().await {
                                match op {
                                    BusOp::PortalInhibit {
                                        flags,
                                        reason,
                                        reply,
                                    } => {
                                        let conn = ensure_session(&mut session).await;
                                        let got = match conn {
                                            Some(c) => portal_inhibit_call(c, flags, &reason).await,
                                            None => None,
                                        };
                                        let _ = reply.send(got);
                                    }
                                    BusOp::PortalClose { path, reply } => {
                                        if let Some(c) = ensure_session(&mut session).await {
                                            portal_close_call(c, &path).await;
                                        }
                                        let _ = reply.send(());
                                    }
                                    BusOp::ScreenSaverInhibit {
                                        app_name,
                                        reason,
                                        reply,
                                    } => {
                                        let conn = ensure_session(&mut session).await;
                                        let got = match conn {
                                            Some(c) => {
                                                screensaver_inhibit_call(c, &app_name, &reason)
                                                    .await
                                            }
                                            None => None,
                                        };
                                        let _ = reply.send(got);
                                    }
                                    BusOp::ScreenSaverUnInhibit { cookie, reply } => {
                                        if let Some(c) = ensure_session(&mut session).await {
                                            screensaver_uninhibit_call(c, cookie).await;
                                        }
                                        let _ = reply.send(());
                                    }
                                    BusOp::LogindInhibit {
                                        what,
                                        who,
                                        why,
                                        mode,
                                        reply,
                                    } => {
                                        let conn = ensure_system(&mut system).await;
                                        let got = match conn {
                                            Some(c) => {
                                                logind_inhibit_call(c, &what, &who, &why, &mode)
                                                    .await
                                            }
                                            None => None,
                                        };
                                        let _ = reply.send(got);
                                    }
                                }
                            }
                        });
                    });
                spawned.ok().map(|_| tx)
            })
            .as_ref()
    }

    async fn ensure_session(slot: &mut Option<Connection>) -> Option<&Connection> {
        if slot.is_none() {
            *slot = tokio::time::timeout(CALL_TIMEOUT, Connection::session())
                .await
                .ok()
                .and_then(Result::ok);
        }
        slot.as_ref()
    }

    async fn ensure_system(slot: &mut Option<Connection>) -> Option<&Connection> {
        if slot.is_none() {
            *slot = tokio::time::timeout(CALL_TIMEOUT, Connection::system())
                .await
                .ok()
                .and_then(Result::ok);
        }
        slot.as_ref()
    }

    async fn portal_inhibit_call(
        connection: &Connection,
        flags: u32,
        reason: &str,
    ) -> Option<String> {
        let mut options: HashMap<&str, Value<'_>> = HashMap::new();
        options.insert("reason", Value::from(reason));
        let reply = tokio::time::timeout(
            CALL_TIMEOUT,
            connection.call_method(
                Some(PORTAL_BUS),
                PORTAL_PATH,
                Some(PORTAL_INHIBIT_IFACE),
                "Inhibit",
                &("", flags, options),
            ),
        )
        .await
        .ok()?
        .ok()?;
        let path: OwnedObjectPath = reply.body().deserialize().ok()?;
        Some(path.as_str().to_string())
    }

    async fn portal_close_call(connection: &Connection, path: &str) {
        let _ = tokio::time::timeout(
            CALL_TIMEOUT,
            connection.call_method(
                Some(PORTAL_BUS),
                path,
                Some(PORTAL_REQUEST_IFACE),
                "Close",
                &(),
            ),
        )
        .await;
    }

    async fn screensaver_inhibit_call(
        connection: &Connection,
        app_name: &str,
        reason: &str,
    ) -> Option<u32> {
        let reply = tokio::time::timeout(
            CALL_TIMEOUT,
            connection.call_method(
                Some(SCREENSAVER_BUS),
                SCREENSAVER_PATH,
                Some(SCREENSAVER_IFACE),
                "Inhibit",
                &(app_name, reason),
            ),
        )
        .await
        .ok()?
        .ok()?;
        reply.body().deserialize::<u32>().ok()
    }

    async fn screensaver_uninhibit_call(connection: &Connection, cookie: u32) {
        let _ = tokio::time::timeout(
            CALL_TIMEOUT,
            connection.call_method(
                Some(SCREENSAVER_BUS),
                SCREENSAVER_PATH,
                Some(SCREENSAVER_IFACE),
                "UnInhibit",
                &(cookie,),
            ),
        )
        .await;
    }

    async fn logind_inhibit_call(
        connection: &Connection,
        what: &str,
        who: &str,
        why: &str,
        mode: &str,
    ) -> Option<OwnedFd> {
        let reply = tokio::time::timeout(
            CALL_TIMEOUT,
            connection.call_method(
                Some(LOGIND_BUS),
                LOGIND_PATH,
                Some(LOGIND_IFACE),
                "Inhibit",
                &(what, who, why, mode),
            ),
        )
        .await
        .ok()?
        .ok()?;
        reply.body().deserialize::<OwnedFd>().ok()
    }

    struct ZbusLinuxTransport;

    impl LinuxInhibitTransport for ZbusLinuxTransport {
        fn portal_inhibit(&self, flags: u32, reason: &str) -> Option<String> {
            let tx = worker()?;
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            tx.send(BusOp::PortalInhibit {
                flags,
                reason: reason.to_string(),
                reply: reply_tx,
            })
            .ok()?;
            reply_rx.recv_timeout(CALL_TIMEOUT).ok().flatten()
        }

        fn portal_close(&self, request_path: &str) {
            let Some(tx) = worker() else { return };
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            if tx
                .send(BusOp::PortalClose {
                    path: request_path.to_string(),
                    reply: reply_tx,
                })
                .is_ok()
            {
                let _ = reply_rx.recv_timeout(CALL_TIMEOUT);
            }
        }

        fn screensaver_inhibit(&self, app_name: &str, reason: &str) -> Option<u32> {
            let tx = worker()?;
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            tx.send(BusOp::ScreenSaverInhibit {
                app_name: app_name.to_string(),
                reason: reason.to_string(),
                reply: reply_tx,
            })
            .ok()?;
            reply_rx.recv_timeout(CALL_TIMEOUT).ok().flatten()
        }

        fn screensaver_uninhibit(&self, cookie: u32) {
            let Some(tx) = worker() else { return };
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            if tx
                .send(BusOp::ScreenSaverUnInhibit {
                    cookie,
                    reply: reply_tx,
                })
                .is_ok()
            {
                let _ = reply_rx.recv_timeout(CALL_TIMEOUT);
            }
        }

        fn logind_inhibit(
            &self,
            what: &str,
            who: &str,
            why: &str,
            mode: &str,
        ) -> Option<Box<dyn HeldAssertion>> {
            let tx = worker()?;
            let (reply_tx, reply_rx) = mpsc::sync_channel(1);
            tx.send(BusOp::LogindInhibit {
                what: what.to_string(),
                who: who.to_string(),
                why: why.to_string(),
                mode: mode.to_string(),
                reply: reply_tx,
            })
            .ok()?;
            let fd = reply_rx.recv_timeout(CALL_TIMEOUT).ok().flatten()?;
            Some(Box::new(LogindFdGuard(fd)))
        }
    }

    pub(super) struct LinuxBackend;

    impl TheIdleSleepBackend for LinuxBackend {
        fn acquire(&self, reason: &str) -> Option<Box<dyn HeldAssertion>> {
            let transport = Arc::new(ZbusLinuxTransport);
            linux_inhibit_flow::acquire_via(&transport, reason)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    struct SpyState {
        acquired: AtomicUsize,
        released: AtomicUsize,
        active: AtomicUsize,
        reasons: Mutex<Vec<String>>,
        fail: AtomicBool,
    }

    impl SpyState {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                acquired: AtomicUsize::new(0),
                released: AtomicUsize::new(0),
                active: AtomicUsize::new(0),
                reasons: Mutex::new(Vec::new()),
                fail: AtomicBool::new(false),
            })
        }
    }

    struct SpyGuard(Arc<SpyState>);

    impl HeldAssertion for SpyGuard {}

    impl Drop for SpyGuard {
        fn drop(&mut self) {
            self.0.released.fetch_add(1, Ordering::SeqCst);
            self.0.active.fetch_sub(1, Ordering::SeqCst);
        }
    }

    struct SpyBackend(Arc<SpyState>);

    impl TheIdleSleepBackend for SpyBackend {
        fn acquire(&self, reason: &str) -> Option<Box<dyn HeldAssertion>> {
            self.0.acquired.fetch_add(1, Ordering::SeqCst);
            self.0.reasons.lock().unwrap().push(reason.to_string());
            if self.0.fail.load(Ordering::SeqCst) {
                return None;
            }
            self.0.active.fetch_add(1, Ordering::SeqCst);
            Some(Box::new(SpyGuard(Arc::clone(&self.0))))
        }
    }

    fn spy_hold() -> (Arc<TheIdleSleepHold>, Arc<SpyState>) {
        let spy = SpyState::new();
        let hold = Arc::new(TheIdleSleepHold::with_backend(Box::new(SpyBackend(
            Arc::clone(&spy),
        ))));
        (hold, spy)
    }

    /// **Off by default**: even while transfers and setups run, nothing is held.
    #[test]
    fn off_by_default_holds_nothing_even_while_work_runs() {
        let (hold, spy) = spy_hold();
        assert!(!hold.is_enabled());
        assert!(!hold.is_holding());

        let _transfer = hold.claim_for_transfer();
        hold.a_setup_began();
        assert_eq!(hold.active_claims(), 2);
        assert!(!hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 0);
        hold.a_setup_ended();
    }

    /// **On with nothing running holds nothing.**
    #[test]
    fn on_with_nothing_running_holds_nothing() {
        let (hold, spy) = spy_hold();
        hold.the_setting_is(true);
        assert!(hold.is_enabled());
        assert!(!hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 0);
    }

    /// **A transfer starting takes the hold and ending releases it.**
    #[test]
    fn a_transfer_starting_takes_the_hold_and_ending_releases_it() {
        let (hold, spy) = spy_hold();
        hold.the_setting_is(true);

        let claim = hold.claim_for_transfer();
        assert!(hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);
        assert_eq!(spy.active.load(Ordering::SeqCst), 1);
        assert_eq!(
            spy.reasons.lock().unwrap().as_slice(),
            &[THE_HOLD_REASON.to_string()]
        );

        drop(claim);
        assert!(!hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 1);
        assert_eq!(spy.active.load(Ordering::SeqCst), 0);
    }

    /// **Two at once hold one assertion and release only when both end.**
    #[test]
    fn two_concurrent_activities_hold_one_assertion_and_release_only_when_both_end() {
        let (hold, spy) = spy_hold();
        hold.the_setting_is(true);

        let first = hold.claim_for_transfer();
        let second = hold.claim_for_transfer();
        hold.a_setup_began();
        assert_eq!(hold.active_claims(), 3);
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);
        assert_eq!(spy.active.load(Ordering::SeqCst), 1);

        drop(first);
        assert!(hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 0);

        drop(second);
        assert!(hold.is_holding(), "setup is still running");
        assert_eq!(spy.released.load(Ordering::SeqCst), 0);

        hold.a_setup_ended();
        assert!(!hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 1);
        assert_eq!(spy.active.load(Ordering::SeqCst), 0);
    }

    /// **Switching on mid-work acquires immediately; switching off mid-work
    /// releases immediately.**
    #[test]
    fn toggling_the_setting_while_work_runs_takes_and_releases_immediately() {
        let (hold, spy) = spy_hold();
        let _claim = hold.claim_for_transfer();
        assert!(!hold.is_holding());

        hold.the_setting_is(true);
        assert!(hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);

        hold.the_setting_is(false);
        assert!(!hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 1);
        assert_eq!(spy.active.load(Ordering::SeqCst), 0);
    }

    /// **A server setup counts on its own, without any transfer.**
    #[test]
    fn a_setup_counts_without_any_transfer() {
        let (hold, spy) = spy_hold();
        hold.the_setting_is(true);

        hold.a_setup_began();
        assert!(hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);

        hold.a_setup_ended();
        assert!(!hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 1);
    }

    /// **Unavailable backend fails silently and does not retry mid-span.**
    #[test]
    fn unavailable_backend_does_nothing_silently_without_retrying_mid_span() {
        let (hold, spy) = spy_hold();
        spy.fail.store(true, Ordering::SeqCst);
        hold.the_setting_is(true);

        let a = hold.claim_for_transfer();
        let b = hold.claim_for_transfer();
        assert!(!hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);

        drop(a);
        drop(b);
        // Next separate span tries once again.
        spy.fail.store(false, Ordering::SeqCst);
        let c = hold.claim_for_transfer();
        assert!(hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 2);
        drop(c);
        assert!(!hold.is_holding());
    }

    /// **Wiring with `TheRunsTransfers`**: uploads / manual downloads /
    /// counts take the hold; a waiting auto-download with no bytes moving does
    /// NOT hold; an auto-download carrying bytes (`a_file_is_carried`) DOES
    /// hold and releases when the carry finishes.
    #[test]
    fn transfers_and_auto_download_carries_hold_only_while_active() {
        use smoozy_server_protocol::transfers::{Direction, TransferRecord};
        use smoozy_state::identities::{Identity, IdentityKind};

        let (hold, spy) = spy_hold();
        hold.the_setting_is(true);
        let queue = Arc::new(crate::events::TheOneQueue::new());
        let transfers = crate::downloading::TheRunsTransfers::for_this_run_with_hold(&queue, &hold);

        // Nothing moving yet (equivalent to an auto-download arrangement
        // waiting for the next finished frame): holds nothing.
        assert!(!hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 0);

        // Plain upload / manual download request under way: holds while live.
        let req_id = Identity::issue(IdentityKind::Operation).unwrap();
        let server_id = Identity::issue(IdentityKind::LocalServer).unwrap();
        let run_id = Identity::issue(IdentityKind::Run).unwrap();
        let under_way = transfers.a_request_is_under_way(&req_id, &server_id);
        assert!(hold.is_holding());
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 1);
        drop(under_way);
        assert!(!hold.is_holding());
        assert_eq!(spy.released.load(Ordering::SeqCst), 1);

        // Auto-download actively moving a file (`a_file_is_carried` without any
        // manual request under way): holds while bytes move, releases when done.
        let auto_record = TransferRecord::arranged(
            Identity::issue(IdentityKind::Transfer).unwrap(),
            Direction::Down,
            server_id,
            None,
            "/srv/out/0001.png".to_string(),
            "/tmp/0001.png".to_string(),
            "/tmp/.smoozy-part",
            4096,
            run_id,
        );
        let carry = transfers.a_file_is_carried(&auto_record);
        assert!(hold.is_holding(), "an auto-download moving bytes must hold");
        assert_eq!(spy.acquired.load(Ordering::SeqCst), 2);
        drop(carry);
        assert!(
            !hold.is_holding(),
            "once the auto-download file finishes and waits again, the hold releases"
        );
        assert_eq!(spy.released.load(Ordering::SeqCst), 2);
    }

    /// **Wiring check**: `main.rs` wires the single `TheIdleSleepHold` into
    /// `TheRunsTransfers::for_this_run_with_hold` and
    /// `setting_up::when_a_setup_run_moves`, and `setting_up.rs` notifies both
    /// begin (`true`) and end (`false`) outside its driving lock.
    #[test]
    fn main_and_setting_up_wire_the_idle_sleep_hold() {
        let main_src = include_str!("main.rs");
        assert!(main_src.contains("TheIdleSleepHold::for_this_system()"));
        assert!(main_src.contains("TheRunsTransfers::for_this_run_with_hold("));
        assert!(main_src.contains("setting_up::when_a_setup_run_moves("));
        assert!(main_src.contains("hold.a_setup_began()"));
        assert!(main_src.contains("hold.a_setup_ended()"));

        let setting_up_src = include_str!("setting_up.rs");
        assert!(setting_up_src.contains("a_setup_run_moved(true)"));
        assert!(setting_up_src.contains("a_setup_run_moved(false)"));
    }

    // ── Windows unit tests (runnable on every platform) ─────────────────────

    #[derive(Default)]
    struct FakeWindowsOps {
        next_handle: Mutex<isize>,
        fail_set: AtomicBool,
        created: Mutex<Vec<(u32, u32, Vec<u16>)>>,
        set_calls: Mutex<Vec<(isize, i32)>>,
        cleared: Mutex<Vec<(isize, i32)>>,
        closed: Mutex<Vec<isize>>,
    }

    impl windows_power_flow::WindowsPowerOps for FakeWindowsOps {
        fn create_request(&self, version: u32, flags: u32, reason_utf16: &[u16]) -> isize {
            self.created
                .lock()
                .unwrap()
                .push((version, flags, reason_utf16.to_vec()));
            *self.next_handle.lock().unwrap()
        }

        fn set_request(&self, handle: isize, kind: i32) -> bool {
            self.set_calls.lock().unwrap().push((handle, kind));
            !self.fail_set.load(Ordering::SeqCst)
        }

        fn clear_request(&self, handle: isize, kind: i32) {
            self.cleared.lock().unwrap().push((handle, kind));
        }

        fn close_handle(&self, handle: isize) {
            self.closed.lock().unwrap().push(handle);
        }
    }

    #[test]
    fn windows_power_request_acquires_system_required_and_releases_cleanly() {
        let ops = Arc::new(FakeWindowsOps::default());
        *ops.next_handle.lock().unwrap() = 0x1234;

        let guard = windows_power_flow::acquire_via(&ops, THE_HOLD_REASON)
            .expect("valid handle acquires");
        {
            let created = ops.created.lock().unwrap();
            assert_eq!(created.len(), 1);
            assert_eq!(created[0].0, windows_power_flow::CONTEXT_VERSION);
            assert_eq!(created[0].1, windows_power_flow::CONTEXT_SIMPLE_STRING);
            assert_eq!(
                created[0].2,
                windows_power_flow::encode_wide_nul(THE_HOLD_REASON)
            );
            assert_eq!(*created[0].2.last().unwrap(), 0u16, "must be NUL-terminated");
        }
        assert_eq!(
            *ops.set_calls.lock().unwrap(),
            vec![(0x1234, windows_power_flow::REQUEST_SYSTEM_REQUIRED)]
        );
        assert!(ops.cleared.lock().unwrap().is_empty());
        assert!(ops.closed.lock().unwrap().is_empty());

        drop(guard);
        assert_eq!(
            *ops.cleared.lock().unwrap(),
            vec![(0x1234, windows_power_flow::REQUEST_SYSTEM_REQUIRED)]
        );
        assert_eq!(*ops.closed.lock().unwrap(), vec![0x1234]);
    }

    #[test]
    fn windows_power_request_rejects_invalid_handles_and_cleans_up_on_set_failure() {
        for bad in [0isize, windows_power_flow::INVALID_HANDLE] {
            let ops = Arc::new(FakeWindowsOps::default());
            *ops.next_handle.lock().unwrap() = bad;
            assert!(windows_power_flow::acquire_via(&ops, THE_HOLD_REASON).is_none());
            assert!(ops.set_calls.lock().unwrap().is_empty());
            assert!(ops.closed.lock().unwrap().is_empty());
        }

        let ops = Arc::new(FakeWindowsOps::default());
        *ops.next_handle.lock().unwrap() = 0x5678;
        ops.fail_set.store(true, Ordering::SeqCst);
        assert!(windows_power_flow::acquire_via(&ops, THE_HOLD_REASON).is_none());
        assert!(ops.cleared.lock().unwrap().is_empty());
        assert_eq!(*ops.closed.lock().unwrap(), vec![0x5678]);
    }

    // ── Linux unit tests (runnable on every platform) ───────────────────────

    struct FakeLogindFd(Arc<AtomicBool>);

    impl HeldAssertion for FakeLogindFd {}

    impl Drop for FakeLogindFd {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    struct FakeLinuxTransport {
        portal_result: Option<String>,
        screensaver_result: Option<u32>,
        logind_succeeds: bool,
        log: Mutex<Vec<String>>,
        logind_fd_dropped: Arc<AtomicBool>,
    }

    impl FakeLinuxTransport {
        fn new(portal: Option<&str>, screensaver: Option<u32>, logind: bool) -> Arc<Self> {
            Arc::new(Self {
                portal_result: portal.map(str::to_string),
                screensaver_result: screensaver,
                logind_succeeds: logind,
                log: Mutex::new(Vec::new()),
                logind_fd_dropped: Arc::new(AtomicBool::new(false)),
            })
        }
    }

    impl linux_inhibit_flow::LinuxInhibitTransport for FakeLinuxTransport {
        fn portal_inhibit(&self, flags: u32, reason: &str) -> Option<String> {
            self.log
                .lock()
                .unwrap()
                .push(format!("portal.Inhibit({flags},{reason})"));
            self.portal_result.clone()
        }

        fn portal_close(&self, request_path: &str) {
            self.log
                .lock()
                .unwrap()
                .push(format!("portal.Close({request_path})"));
        }

        fn screensaver_inhibit(&self, app_name: &str, reason: &str) -> Option<u32> {
            self.log
                .lock()
                .unwrap()
                .push(format!("screensaver.Inhibit({app_name},{reason})"));
            self.screensaver_result
        }

        fn screensaver_uninhibit(&self, cookie: u32) {
            self.log
                .lock()
                .unwrap()
                .push(format!("screensaver.UnInhibit({cookie})"));
        }

        fn logind_inhibit(
            &self,
            what: &str,
            who: &str,
            why: &str,
            mode: &str,
        ) -> Option<Box<dyn HeldAssertion>> {
            self.log
                .lock()
                .unwrap()
                .push(format!("logind.Inhibit({what},{who},{why},{mode})"));
            if self.logind_succeeds {
                Some(Box::new(FakeLogindFd(Arc::clone(&self.logind_fd_dropped))))
            } else {
                None
            }
        }
    }

    #[test]
    fn linux_prefers_portal_idle_and_closes_request_on_release() {
        let transport =
            FakeLinuxTransport::new(Some("/org/freedesktop/portal/desktop/request/1/t"), Some(7), true);
        let guard = linux_inhibit_flow::acquire_via(&transport, THE_HOLD_REASON)
            .expect("portal succeeds");
        assert_eq!(
            *transport.log.lock().unwrap(),
            vec![format!("portal.Inhibit(8,{THE_HOLD_REASON})")]
        );
        drop(guard);
        assert_eq!(
            *transport.log.lock().unwrap(),
            vec![
                format!("portal.Inhibit(8,{THE_HOLD_REASON})"),
                "portal.Close(/org/freedesktop/portal/desktop/request/1/t)".to_string(),
            ]
        );
    }

    #[test]
    fn linux_falls_back_to_screensaver_then_logind_and_is_silent_when_all_absent() {
        // Portal unavailable -> ScreenSaver
        let t_ss = FakeLinuxTransport::new(None, Some(42), true);
        let guard =
            linux_inhibit_flow::acquire_via(&t_ss, THE_HOLD_REASON).expect("screensaver succeeds");
        drop(guard);
        assert_eq!(
            *t_ss.log.lock().unwrap(),
            vec![
                format!("portal.Inhibit(8,{THE_HOLD_REASON})"),
                format!("screensaver.Inhibit(Smoozy,{THE_HOLD_REASON})"),
                "screensaver.UnInhibit(42)".to_string(),
            ]
        );

        // Portal + ScreenSaver unavailable -> logind
        let t_logind = FakeLinuxTransport::new(None, None, true);
        let guard =
            linux_inhibit_flow::acquire_via(&t_logind, THE_HOLD_REASON).expect("logind succeeds");
        assert!(!t_logind.logind_fd_dropped.load(Ordering::SeqCst));
        drop(guard);
        assert!(t_logind.logind_fd_dropped.load(Ordering::SeqCst));
        assert_eq!(
            *t_logind.log.lock().unwrap(),
            vec![
                format!("portal.Inhibit(8,{THE_HOLD_REASON})"),
                format!("screensaver.Inhibit(Smoozy,{THE_HOLD_REASON})"),
                format!("logind.Inhibit(idle,Smoozy,{THE_HOLD_REASON},block)"),
            ]
        );

        // All three unavailable -> None silently
        let t_none = FakeLinuxTransport::new(None, None, false);
        assert!(linux_inhibit_flow::acquire_via(&t_none, THE_HOLD_REASON).is_none());
        assert_eq!(t_none.log.lock().unwrap().len(), 3);
    }

    // ── macOS real system tests (observed via `pmset -g assertions`) ────────

    #[cfg(target_os = "macos")]
    fn pmset_assertions_for_pid(pid: u32) -> Vec<String> {
        let output = std::process::Command::new("/usr/bin/pmset")
            .args(["-g", "assertions"])
            .output()
            .expect("pmset -g assertions runs on macOS");
        assert!(output.status.success(), "pmset failed: {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let needle = format!("pid {pid}(");
        stdout
            .lines()
            .filter(|line| line.contains(&needle))
            .map(str::to_string)
            .collect()
    }

    /// **Real Mac observation**: verifies `NSActivityIdleSystemSleepDisabled`
    /// alone (no sudden-termination-disabled, no display-sleep-disabled), takes
    /// a real hold, sees `PreventUserIdleSystemSleep` with our PID and reason
    /// in `pmset -g assertions`, releases it, and sees it disappear while this
    /// process is still alive.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_real_hold_appears_in_pmset_and_clears_on_release() {
        use objc2_foundation::NSActivityOptions;

        // Bite 3 guard: idle system sleep alone, never UserInitiated or display sleep.
        assert_eq!(
            macos::MACOS_ACTIVITY_OPTIONS,
            NSActivityOptions::IdleSystemSleepDisabled
        );
        assert!(!macos::MACOS_ACTIVITY_OPTIONS.contains(NSActivityOptions::SuddenTerminationDisabled));
        assert!(!macos::MACOS_ACTIVITY_OPTIONS.contains(NSActivityOptions::IdleDisplaySleepDisabled));

        let pid = std::process::id();
        let hold = Arc::new(TheIdleSleepHold::for_this_system());
        hold.the_setting_is(true);

        let claim = hold.claim_for_transfer();
        assert!(hold.is_holding());

        let lines = pmset_assertions_for_pid(pid);
        assert!(
            lines.iter().any(|line| {
                line.contains("PreventUserIdleSystemSleep") && line.contains(THE_HOLD_REASON)
            }),
            "expected PreventUserIdleSystemSleep with our reason for pid {pid}, got:\n{}",
            lines.join("\n")
        );
        assert!(
            !lines
                .iter()
                .any(|line| line.contains("PreventUserIdleDisplaySleep")),
            "must not hold off display sleep:\n{}",
            lines.join("\n")
        );

        drop(claim);
        assert!(!hold.is_holding());

        let after = pmset_assertions_for_pid(pid);
        assert!(
            !after
                .iter()
                .any(|line| line.contains(THE_HOLD_REASON)),
            "assertion should be gone after release while process is alive, got:\n{}",
            after.join("\n")
        );
    }

    #[cfg(target_os = "macos")]
    const CRASH_HELPER_ENV: &str = "SMOOZY_TEST_IDLE_SLEEP_CRASH_CHILD";

    /// Child helper for [`macos_crash_kill_releases_assertion_automatically`].
    /// Marked `#[ignore]` so normal test runs only invoke it when spawned by
    /// the parent crash test.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore]
    fn macos_crash_release_helper() {
        if std::env::var_os(CRASH_HELPER_ENV).is_none() {
            return;
        }
        use std::io::Write;
        let hold = Arc::new(TheIdleSleepHold::for_this_system());
        hold.the_setting_is(true);
        let _claim = hold.claim_for_transfer();
        println!("READY");
        let _ = std::io::stdout().flush();
        // Wait quietly on stdin until the parent sends SIGKILL.
        let mut buf = [0u8; 1];
        let _ = std::io::Read::read(&mut std::io::stdin(), &mut buf);
    }

    /// **Real Mac crash/kill release test**: spawns a child test process that
    /// takes the real `NSProcessInfo` hold, verifies its PID appears in
    /// `pmset -g assertions`, kills it with `SIGKILL` (`kill -9`) so no Rust
    /// destructor can run, reaps it, and verifies macOS immediately cleared its
    /// power assertion.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_crash_kill_releases_assertion_automatically() {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};

        let exe = std::env::current_exe().expect("test binary path");
        let mut child = Command::new(exe)
            .args([
                "--exact",
                "idle_sleep::tests::macos_crash_release_helper",
                "--ignored",
                "--nocapture",
            ])
            .env(CRASH_HELPER_ENV, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn crash helper");

        let child_pid = child.id();
        let stdout = child.stdout.take().expect("child stdout");
        let mut reader = BufReader::new(stdout);
        let mut ready = false;
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            if line.trim() == "READY" {
                ready = true;
                break;
            }
            line.clear();
        }
        assert!(ready, "child helper did not signal READY");

        let while_alive = pmset_assertions_for_pid(child_pid);
        assert!(
            while_alive.iter().any(|l| {
                l.contains("PreventUserIdleSystemSleep") && l.contains(THE_HOLD_REASON)
            }),
            "child pid {child_pid} assertion not observed in pmset while alive:\n{}",
            while_alive.join("\n")
        );

        // Hard crash (SIGKILL): no Drop runs.
        child.kill().expect("SIGKILL child");
        let _ = child.wait().expect("reap child");

        // powerd cleans up Mach-port assertions asynchronously right on process
        // death; check a few times briefly (bounded, not an open wait loop).
        let mut cleared = false;
        for _ in 0..20 {
            if pmset_assertions_for_pid(child_pid).is_empty() {
                cleared = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(
            cleared,
            "macOS did not release child pid {child_pid}'s assertion after SIGKILL:\n{}",
            pmset_assertions_for_pid(child_pid).join("\n")
        );
    }
}
