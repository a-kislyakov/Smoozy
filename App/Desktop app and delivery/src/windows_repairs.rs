//! `Desktop app and delivery` H13, K26, P12 and Z15a, Windows ruling
//! of 2026-11-16. Helpers and rollback never follow a newer shortcut.
use std::path::{Path, PathBuf};

pub const NEEDS_RUNTIME: &str = "Smoozy needs Microsoft Edge WebView2 Runtime. Install it now?";
pub const DECLINED: &str = "WebView2 Runtime was not installed. Smoozy will close.";
pub const INSTALL_FAILED: &str = "WebView2 Runtime installation failed. Smoozy will close.";
pub const START_FAILED: &str =
    "Could not start the installed version. Open Smoozy from the Start menu.";
pub const WINDOW_FAILED: &str = "Could not set up the window. Smoozy will close.";

/// H13: re-read after the install, so an installer exit code cannot by itself
/// claim the runtime is usable. The tests substitute all three outside acts.
pub fn ensure_runtime(
    mut present: impl FnMut() -> bool,
    mut asks: impl FnMut(&str) -> bool,
    mut installs: impl FnMut() -> bool,
) -> Result<(), &'static str> {
    if present() {
        return Ok(());
    }
    if !asks(NEEDS_RUNTIME) {
        return Err(DECLINED);
    }
    if !installs() || !present() {
        return Err(INSTALL_FAILED);
    }
    Ok(())
}

/// Z15a: only the shortcut's existing, newer, direct child in our builds
/// area can be followed. No folder scan, no downgrade, no arbitrary target.
pub fn newer_installed(
    builds: &Path,
    running: &Path,
    version: &str,
    candidate: &Path,
) -> Option<PathBuf> {
    fn parts(version: &str) -> Option<Vec<u64>> {
        let mut pieces: Vec<u64> = version
            .split('.')
            .map(|one| {
                (!one.is_empty() && one.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| one.parse().ok())
                    .flatten()
            })
            .collect::<Option<_>>()?;
        while pieces.last() == Some(&0) {
            pieces.pop();
        }
        Some(pieces)
    }
    let folder = candidate.parent()?;
    if folder.parent()? != builds
        || !candidate.is_file()
        || !candidate.extension()?.eq_ignore_ascii_case("exe")
    {
        return None;
    }
    let proposed = folder.file_name()?.to_str()?;
    let mut other = parts(proposed)?;
    let mut ours = parts(version)?;
    let len = other.len().max(ours.len());
    other.resize(len, 0);
    ours.resize(len, 0);
    if other <= ours {
        return None;
    }
    let canonical = std::fs::canonicalize(candidate).ok()?;
    let root = std::fs::canonicalize(builds).ok()?;
    if canonical.parent()? != root.join(proposed)
        || std::fs::canonicalize(running).ok().as_ref() == Some(&canonical)
    {
        return None;
    }
    Some(canonical)
}

#[cfg(windows)]
pub fn message(text: &str, question: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, IDYES, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_YESNO,
    };
    let text: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "Smoozy".encode_utf16().chain(Some(0)).collect();
    // Both strings and their terminators live across the synchronous call.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            if question {
                MB_YESNO | MB_ICONQUESTION
            } else {
                MB_OK | MB_ICONERROR
            },
        ) == IDYES
    }
}

#[cfg(windows)]
fn install_runtime() -> bool {
    use crate::platform::{
        files,
        locations::{self, Location},
    };
    // This path is Smoozy's private per-user temporary area, never shared /tmp.
    let Ok(temporary) = locations::resolve(Location::TemporaryArea) else {
        return false;
    };
    let folder = temporary.join(format!("webview-install-{}", std::process::id()));
    if files::ensure_directory(&folder).is_err() {
        return false;
    }
    let program = folder.join("MicrosoftEdgeWebview2Setup.exe");
    let bytes = include_bytes!("../runtime/MicrosoftEdgeWebview2Setup.exe");
    let written = files::write_whole_file(&program, bytes, files::Durability::ToTheDevice);
    let installed = written.first_error.is_none()
        && matches!(written.recheck, files::Recheck::Present { .. })
        && crate::starting_a_program::without_a_window(&program)
            .args(["/silent", "/install"])
            .status()
            .is_ok_and(|exit| exit.success());
    let _ = files::a_folder_is_removed_whole(&folder);
    installed
}

/// Called after helpers and argument checks, before the instance hold,
/// local record, shell construction, shortcut rewriting or any window.
#[cfg(windows)]
pub fn prepare_this_start(mode: crate::start::LaunchMode) -> Result<bool, &'static str> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let id: Vec<u16> = crate::notifications::THE_APPLICATION_IDENTIFIER
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe { SetCurrentProcessExplicitAppUserModelID(PCWSTR(id.as_ptr())) }
        .map_err(|_| WINDOW_FAILED)?;
    if mode == crate::start::LaunchMode::Ordinary {
        let places = crate::updating::the_windows_side_by_side::ThePlaces::for_this_copy()
            .map_err(|_| START_FAILED)?;
        if let Some(target) =
            crate::notifications::the_installed_windows_program().and_then(|candidate| {
                newer_installed(
                    &places.builds,
                    &places.running,
                    env!("CARGO_PKG_VERSION"),
                    &candidate,
                )
            })
        {
            crate::starting_a_program::without_a_window(&target)
                .args(std::env::args_os().skip(1))
                .spawn()
                .map_err(|_| START_FAILED)?;
            return Ok(false);
        }
    }
    // An update probe and a rollback do not install software. A missing
    // runtime makes their normal probe fail rather than opening a consent box.
    if mode == crate::start::LaunchMode::Update {
        return tauri::webview_version()
            .map(|_| true)
            .map_err(|_| INSTALL_FAILED);
    }
    ensure_runtime(
        || tauri::webview_version().is_ok(),
        |text| message(text, true),
        install_runtime,
    )?;
    Ok(true)
}

/// K26: configure the native view while hidden; editing shortcuts are the
/// runtime's own and are not intercepted in JavaScript.
#[cfg(windows)]
pub fn set_the_webview(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    let shown = window.clone();
    window.with_webview(move |view| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
        use windows::core::Interface;
        let configured = (|| -> windows::core::Result<()> {
            unsafe {
                let settings = view.controller().CoreWebView2()?.Settings()?;
                settings.SetAreDefaultContextMenusEnabled(false)?;
                settings
                    .cast::<ICoreWebView2Settings3>()?
                    .SetAreBrowserAcceleratorKeysEnabled(false)?;
            }
            Ok(())
        })();
        if configured.is_err() || shown.show().is_err() {
            message(WINDOW_FAILED, false);
            use tauri::Manager;
            shown.app_handle().exit(1);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn windows_repairs_runtime_consent_failure_and_recheck() {
        assert_eq!(
            ensure_runtime(
                || true,
                |_| panic!("must not ask"),
                || panic!("must not install")
            ),
            Ok(())
        );
        assert_eq!(
            ensure_runtime(
                || false,
                |line| {
                    assert_eq!(line, NEEDS_RUNTIME);
                    false
                },
                || panic!("declined")
            ),
            Err(DECLINED)
        );
        assert_eq!(
            ensure_runtime(|| false, |_| true, || false),
            Err(INSTALL_FAILED)
        );
        assert_eq!(
            ensure_runtime(|| false, |_| true, || true),
            Err(INSTALL_FAILED)
        );
        let checks = Cell::new(0);
        assert_eq!(
            ensure_runtime(
                || {
                    checks.set(checks.get() + 1);
                    checks.get() == 2
                },
                |_| true,
                || true
            ),
            Ok(())
        );
        assert_eq!(checks.get(), 2);
    }
    #[test]
    fn windows_repairs_only_follow_an_existing_newer_installed_program() {
        let area = crate::scratch_folders::a_folder(format!(
            "smoozy-windows-start-{}",
            std::process::id()
        ));
        let builds = area.join("builds");
        let new = builds.join("0.10.0/Smoozy.exe");
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::write(&new, b"test bytes, never executed").unwrap();
        let old = area.join("old.exe");
        std::fs::write(&old, b"old").unwrap();
        assert_eq!(
            newer_installed(&builds, &old, "0.9.0", &new),
            std::fs::canonicalize(&new).ok()
        );
        for version in ["0.10.0", "0.10", "0.11.0", "bad", ""] {
            assert!(newer_installed(&builds, &old, version, &new).is_none());
        }
        assert!(newer_installed(&builds, &new, "0.9", &new).is_none());
        assert!(newer_installed(&builds, &old, "0.9", &area.join("99.0/Smoozy.exe")).is_none());
        #[cfg(unix)]
        {
            let outside = area.join("outside.exe");
            std::fs::write(&outside, b"outside").unwrap();
            let link = new.with_file_name("linked.exe");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            assert!(newer_installed(&builds, &old, "0.9", &link).is_none());
        }
        std::fs::remove_file(&new).unwrap();
        assert!(newer_installed(&builds, &old, "0.9", &new).is_none());
        let _ = std::fs::remove_dir_all(area);
    }
}
