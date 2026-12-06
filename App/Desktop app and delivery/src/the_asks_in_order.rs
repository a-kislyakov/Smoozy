//! **`Desktop app and delivery` P5a: the screens' asks that answer as events,
//! composed off the drawing thread and in the order the page made them.**
//!
//! A plain command runs on the drawing thread — Tauri's *Calling Rust from the
//! Frontend*, read 2026-11-21: *"Commands without the async keyword are
//! executed on the main thread unless defined with #[tauri::command(async)]"*
//! — and an `async` command's task is spawned with no promised order. Queue
//! and History answer as events, and their *shown* and *put away* must land in
//! the page's order, so their commands set only their run-held marks where
//! they stand and hand the rest here: **one worker thread, taking each ask in
//! turn.** The Creator's note 1 on the 0.4.0 test copy, round 3: the window was
//! slow to answer clicks and scrolling while a large upload ran.
//!
//! **An ask that panics ends alone**, and the worker takes the next. **Where no
//! worker can be started the ask is composed where it was made**, which is how
//! every ask was composed before.

use std::sync::{mpsc, Mutex, OnceLock};

type AnAsk = Box<dyn FnOnce() + Send + 'static>;

fn the_worker() -> &'static Mutex<Option<mpsc::Sender<AnAsk>>> {
    static HELD: OnceLock<Mutex<Option<mpsc::Sender<AnAsk>>>> = OnceLock::new();
    HELD.get_or_init(|| Mutex::new(None))
}

/// **Compose `ask` on the one worker, after every ask handed in before it.**
pub fn in_order(ask: impl FnOnce() + Send + 'static) {
    let mut ask: Option<AnAsk> = Some(Box::new(ask));
    if let Ok(mut held) = the_worker().lock() {
        // A second try where the worker had gone, with a fresh one.
        for _ in 0..2 {
            if held.is_none() {
                *held = a_worker_is_started();
            }
            let Some(sender) = held.as_ref() else {
                break;
            };
            match sender.send(ask.take().expect("the ask is still here")) {
                Ok(()) => return,
                Err(mpsc::SendError(back)) => {
                    ask = Some(back);
                    *held = None;
                }
            }
        }
    }
    if let Some(ask) = ask {
        ask();
    }
}

fn a_worker_is_started() -> Option<mpsc::Sender<AnAsk>> {
    let (sender, asks) = mpsc::channel::<AnAsk>();
    std::thread::Builder::new()
        .name("smoozy-screen-asks".to_string())
        .spawn(move || {
            for ask in asks {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask));
            }
        })
        .ok()?;
    Some(sender)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    /// **Every ask runs off the thread that made it, in the order made, and
    /// one that panics does not stop the next.**
    #[test]
    fn asks_run_off_the_calling_thread_in_the_order_made() {
        let here = std::thread::current().id();
        let seen = Arc::new(Mutex::new(Vec::new()));
        for at in 0..50 {
            let seen = Arc::clone(&seen);
            in_order(move || seen.lock().unwrap().push((at, std::thread::current().id())));
            if at == 25 {
                in_order(|| panic!("an ask that fails"));
            }
        }
        let (done, finished) = mpsc::channel();
        in_order(move || done.send(()).unwrap());
        finished.recv_timeout(Duration::from_secs(20)).expect("the worker took every ask");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.iter().map(|(at, _)| *at).collect::<Vec<_>>(), (0..50).collect::<Vec<_>>());
        assert!(seen.iter().all(|(_, thread)| *thread != here), "an ask ran on the thread that made it");
    }

    /// **`Desktop app and delivery` P5a, kept: the page commands that read the
    /// record or compose a screen do not do it on the drawing thread.** Queue
    /// and History set their marks and hand the rest to [`in_order`] before
    /// anything reads the record; the others are `async` and work on a
    /// blocking worker. **Before round 3** all five were plain commands.
    #[test]
    fn the_heavy_page_commands_leave_the_drawing_thread() {
        let body = |source: &'static str, opening: &str| -> &'static str {
            let rest = &source[source.find(opening).unwrap_or_else(|| panic!("{opening}")) + opening.len()..];
            &rest[..rest.find("\n}\n").expect("its end")]
        };
        for (source, opening) in [
            (include_str!("surface/the_queue.rs"), "pub fn the_queue<"),
            (include_str!("surface/the_history.rs"), "pub fn the_history<"),
            // **A press on Queue or History**, `Stop` and `Cancel` among them —
            // added later on 2026-11-21 (the transfer session opened beside,
            // ruling 3), when it still read the record on the drawing thread.
            (include_str!("surface/the_queue.rs"), "pub fn an_act_on_a_job<"),
            // **Settings' screen and its list acts** read the record and, for
            // the search folders' marks, the dependency check's own lock — the
            // Creator's note 5 on the 0.4.0 test copy, round 5. **Settings'
            // restore-warnings asks** read and write the record beside it — the
            // Creator's note 1 on 0.4.1.
            (include_str!("surface/settings.rs"), "pub fn the_settings_screen<"),
            (include_str!("surface/settings.rs"), "fn the_list_act_in_order<"),
            (include_str!("surface/said_once.rs"), "pub fn the_warnings_switched_off<"),
            (include_str!("surface/said_once.rs"), "pub fn every_switched_off_warning_is_restored<"),
        ] {
            let body = body(source, opening);
            let (before, _) = body.split_once("crate::the_asks_in_order::in_order(").expect("handed to the worker");
            assert!(!before.contains("started") && !before.contains("record"), "{opening} reads the record on the drawing thread");
        }
        for (source, opening) in [
            (include_str!("surface/the_dependency_check.rs"), "pub async fn the_dependency_check_panel<"),
            (include_str!("surface/the_dependency_check.rs"), "pub async fn the_dependency_check_progress<"),
            (include_str!("surface/set_up.rs"), "pub async fn the_setup_under_way<"),
            (include_str!("surface/set_up.rs"), "pub async fn the_servers_output<"),
            // **Round 5, note 5: nothing on the drawing thread takes the
            // dependency check's own lock.** Render Settings asked its panel on
            // every act of the check, and the panel, *Render* and *Check
            // dependencies…* each waited on that lock there.
            (include_str!("surface/render_settings.rs"), "pub async fn the_render_settings_panel<"),
            (include_str!("surface/render_settings.rs"), "pub async fn a_job_is_submitted<"),
            (include_str!("surface/the_dependency_check.rs"), "pub async fn the_check_is_started<"),
        ] {
            assert!(body(source, opening).contains("spawn_blocking("), "{opening} works on the async task itself");
        }
        // **And no plain command reaches the check's lock by name.**
        for (name, source) in [
            ("render_settings.rs", include_str!("surface/render_settings.rs")),
            ("settings.rs", include_str!("surface/settings.rs")),
            ("the_dependency_check.rs", include_str!("surface/the_dependency_check.rs")),
            ("files.rs", include_str!("surface/files.rs")),
            ("transfers.rs", include_str!("surface/transfers.rs")),
        ] {
            let working = source.split("#[cfg(test)]").next().expect("the working half");
            for command in working.split("#[tauri::command]\npub fn ").skip(1) {
                let command = &command[..command.find("\n}\n").unwrap_or(command.len())];
                for the_lock in ["the_dependency_check::the_run_holds()", "what_holds_render(", "the_folders_a_search_could_not_read()", "a_check_is_pressed("] {
                    assert!(
                        !command.contains(the_lock) || command.contains("in_order("),
                        "{name}: a plain command reaches the check's lock on the drawing thread: {}",
                        &command[..command.find('(').unwrap_or(0)]
                    );
                }
            }
        }
    }
}
