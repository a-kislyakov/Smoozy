//! **Every copy in the application, written to the system clipboard by the
//! application** — `Desktop app and delivery` K26.
//!
//! *Added 2026-11-16, the Creator's first test of 0.4.0 on Windows: "Creating
//! an SSH key does not copy it to the clipboard."* The page had written the
//! clipboard itself, and Windows' web view refused a page's write that did not
//! come straight after a click — a new key's public half is copied after the
//! key is made. **So the page hands the text to [`the_text_is_copied`] and is
//! answered whether it landed**, on all three systems, and draws *copied* only
//! on that answer.
//!
//! **It runs on the interface thread**, which is where the shell runs a
//! command that is not asynchronous (`src/picker.rs` cites the page) and where
//! GTK's clipboard has to be used. That is K26's narrowing of P5. The write is
//! a handful of calls; the most it holds the thread is Windows' retries.
//!
//! The per-system writes, each with what its own documentation says (the
//! citations are in the plan's sources file, *P12 and K26*):
//!
//! - **macOS**: the general pasteboard is cleared, then given the text.
//!   `setString(_:forType:)` answers whether it was written.
//! - **Windows**: the clipboard is opened for the main window — opened for no
//!   window, the write would fail — emptied, and handed the text as UTF-16
//!   ending in a zero, in movable memory. An open another program holds is
//!   tried again, up to five times, 10 ms apart. A write that failed frees the
//!   memory; one that succeeded leaves it to the system.
//! - **Linux**: GTK's clipboard is given the text. GTK's call answers nothing,
//!   so a write that was made is answered as copied.

use tauri::{Runtime, WebviewWindow};

/// **The one route a copy takes.** The page hands the text and is answered
/// `true` only where the system took it.
#[tauri::command]
pub fn the_text_is_copied<R: Runtime>(window: WebviewWindow<R>, text: String) -> bool {
    text_is_written(&window, &text)
}

/// Also used on the main thread for a secret kept inside the desktop process.
pub(crate) fn text_is_written<R: Runtime>(window: &WebviewWindow<R>, text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    written(window, text)
}

#[cfg(target_os = "macos")]
fn written<R: Runtime>(_window: &WebviewWindow<R>, text: &str) -> bool {
    written_to(&objc2_app_kit::NSPasteboard::generalPasteboard(), text)
}

/// **The macOS write, onto a pasteboard the caller names** — the general one
/// in the application, a private one in the test.
#[cfg(target_os = "macos")]
fn written_to(pasteboard: &objc2_app_kit::NSPasteboard, text: &str) -> bool {
    use objc2_foundation::NSString;
    pasteboard.clearContents();
    // SAFETY: a constant string Apple's framework defines for the life of the
    // process.
    let as_a_string = unsafe { objc2_app_kit::NSPasteboardTypeString };
    pasteboard.setString_forType(&NSString::from_str(text), as_a_string)
}

#[cfg(windows)]
fn written<R: Runtime>(window: &WebviewWindow<R>, text: &str) -> bool {
    let Ok(handle) = window.hwnd() else {
        return false;
    };
    windows_write(handle.0 as windows_sys::Win32::Foundation::HWND, text)
}

#[cfg(windows)]
fn windows_write(owner: windows_sys::Win32::Foundation::HWND, text: &str) -> bool {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut opened = false;
    for attempt in 0..5 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // SAFETY: the main window's own handle, live while its command runs.
        if unsafe { OpenClipboard(owner) } != 0 {
            opened = true;
            break;
        }
    }
    if !opened {
        return false;
    }
    // SAFETY: the clipboard is open on this thread; the memory is allocated
    // movable, written within its length, and unlocked before it is handed
    // over; it is freed only where the hand-over failed.
    let written = unsafe {
        if EmptyClipboard() == 0 {
            false
        } else {
            let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * std::mem::size_of::<u16>());
            if memory.is_null() {
                false
            } else {
                let at = GlobalLock(memory) as *mut u16;
                if at.is_null() {
                    GlobalFree(memory);
                    false
                } else {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), at, wide.len());
                    GlobalUnlock(memory);
                    if SetClipboardData(u32::from(CF_UNICODETEXT), memory).is_null() {
                        GlobalFree(memory);
                        false
                    } else {
                        true
                    }
                }
            }
        }
    };
    // SAFETY: closes the open made above.
    unsafe { CloseClipboard() };
    written
}

#[cfg(target_os = "linux")]
fn written<R: Runtime>(_window: &WebviewWindow<R>, text: &str) -> bool {
    if !gtk::is_initialized_main_thread() {
        return false;
    }
    gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD).set_text(text);
    true
}

#[cfg(test)]
mod tests {
    /// **The macOS write lands, read back off a pasteboard of its own** — so
    /// no test touches the user's own clipboard. Observed on this Mac.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_text_is_on_the_pasteboard_after_the_write() {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        let board = NSPasteboard::pasteboardWithUniqueName();
        let text = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI copied — é 鍵";
        assert!(super::written_to(&board, text), "the write did not report success");
        // SAFETY: a constant string Apple's framework defines.
        let read = board
            .stringForType(unsafe { NSPasteboardTypeString })
            .expect("text on the pasteboard");
        assert_eq!(read.to_string(), text);
        // SAFETY: a message every pasteboard takes; it gives the private
        // pasteboard back to the system.
        let _: () = unsafe { objc2::msg_send![&*board, releaseGlobally] };
    }

    /// **The page reaches the clipboard through this command and no other
    /// way** — no page module writes it itself any more, and every module
    /// that copies asks the application.
    #[test]
    fn every_copy_on_the_page_goes_through_the_application() {
        let web = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        let mut asking = Vec::new();
        for entry in std::fs::read_dir(&web).expect("the page folder") {
            let path = entry.expect("an entry").path();
            if path.extension().and_then(|one| one.to_str()) != Some("js") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a page module");
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            for never in ["navigator.clipboard", "execCommand(\"copy\")", "ClipboardItem"] {
                assert!(
                    !text.contains(never),
                    "{name} writes the clipboard itself ({never}); K26 sends every copy to the application"
                );
            }
            if text.contains("\"the_text_is_copied\"") {
                asking.push(name);
            }
        }
        asking.sort();
        assert_eq!(
            asking,
            ["keys.js", "reporting.js", "servers.js", "telegram.js", "the-machines-own-words.js"],
            "the modules that copy"
        );
    }
}
