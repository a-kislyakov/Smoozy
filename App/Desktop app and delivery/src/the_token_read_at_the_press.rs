//! **The Telegram bot token, read from the secret store at the press that
//! starts a setup run carrying Telegram, and held for that run** —
//! `Server Setup` G2c and `Security and licence` R1a, added 2026-11-23
//! (the Creator's round 5 note 1 and ruling 1).
//!
//! **Why.** `Server Setup` G2's run composes the material minutes after the
//! press — after the driver, a restart and a Blender fetch. Where the
//! operating system put up its own box asking whether Smoozy may still read the
//! token, nobody was at the screen to answer it inside the store call's five
//! seconds, so Telegram failed on every first try and worked on the second.
//! **Now the read is asked at the press**, while the user is there; the setup
//! runs meanwhile, and only G2's run waits for it, before its run is opened on
//! the machine.
//!
//! **What is held, and for how long.** One read per server, in process memory
//! only, never written anywhere and never shown (`Security and licence` §3.0
//! rule 6). The run that would use it takes it out of this holding at its
//! start ([`the_read_for`]) and drops it when it returns, however it ends; the
//! composing takes the token once, by move. **Where that run never begins**,
//! the read goes with the line ([`the_read_is_let_go`], called where
//! `Server Setup` Y9's run is let go). A value that lands after its run has
//! ended lands in a cell nothing else holds and is erased on landing
//! (`Plaintext` writes over its bytes when it goes).

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use smoozy_security_and_licence::held::HeldSecret;
use smoozy_security_and_licence::plaintext::Plaintext;
use smoozy_security_and_licence::secret_store::{GetFailure, SecretStore};
use smoozy_telegram::told::TokenGeneration;

/// **`Security and licence` §3.0 rule 5's deadline for this one read**:
/// two minutes rather than the store's usual five seconds, because no step
/// waits on it until `Server Setup` G2's run and the user is at the screen to
/// answer the system's box (`Security and licence` R1a).
pub const THE_READ_AT_THE_PRESS_WAITS: Duration = Duration::from_secs(120);

/// **A little past the read's own deadline**, so a read the store answers at
/// its deadline is still taken rather than raced. A store that never answers
/// at all (Linux's, `Security and licence` §14 item 18) is counted as
/// *store unavailable* at this mark.
const AND_A_LITTLE_MORE: Duration = Duration::from_secs(2);

/// **The token as the press read it**, with the item and the generation the
/// record named at that moment — so it is used only while it is still the
/// token the record names (`Security and licence` R1a's fifth bound).
pub struct TheTokenAsRead {
    item: HeldSecret,
    generation: TokenGeneration,
    read: Result<Plaintext, GetFailure>,
}

/// Where one read has got to.
enum Settled {
    NotYet,
    /// **Nothing was asked of the store**: Telegram was off at the press, the
    /// record did not answer, or this computer has no store. The step reads
    /// as it always did.
    NothingWasRead,
    Read(TheTokenAsRead),
    /// Handed to the composing, once.
    Taken,
}

struct TheRead {
    settled: Mutex<Settled>,
    changed: Condvar,
    /// Counted from the press, and counted again from the moment the store is
    /// asked, so a record slow to answer does not eat into the store's own two
    /// minutes.
    until: Mutex<Instant>,
}

impl TheRead {
    fn begun() -> Arc<TheRead> {
        Arc::new(TheRead {
            settled: Mutex::new(Settled::NotYet),
            changed: Condvar::new(),
            until: Mutex::new(Instant::now() + THE_READ_AT_THE_PRESS_WAITS + AND_A_LITTLE_MORE),
        })
    }

    fn settled(&self) -> std::sync::MutexGuard<'_, Settled> {
        self.settled.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn until(&self) -> Instant {
        *self.until.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The store is asked now: its deadline runs from here.
    fn the_store_is_asked_now(&self) {
        *self.until.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) =
            Instant::now() + THE_READ_AT_THE_PRESS_WAITS + AND_A_LITTLE_MORE;
    }

    fn settles_as(&self, came_to: Settled) {
        let mut settled = self.settled();
        if matches!(*settled, Settled::NotYet) {
            *settled = came_to;
        }
        drop(settled);
        self.changed.notify_all();
    }
}

/// **What one run was handed from the press**, taken out of the holding at the
/// run's start and dropped when the run returns.
pub struct TheReadAtThePress(Arc<TheRead>);

/// **What the composing finds**, once the read has been waited for.
pub enum WhatThePressRead {
    /// Nothing was read at the press, or the read was for another item or
    /// generation: the composing reads the store as it always did.
    NothingToUse,
    /// The press's read, for the item and generation the record names now —
    /// a token, or the failure the store answered with.
    TheRead(Result<Plaintext, GetFailure>),
}

impl TheReadAtThePress {
    /// **Waits for the read to settle, up to its own deadline** — what
    /// `Server Setup` G2's run does before it is opened on the machine, so
    /// `Server Setup` Y7's command-gap window never counts the wait.
    pub fn is_waited_for(&self) {
        self.is_waited_for_unless(&|| false);
    }

    /// [`Self::is_waited_for`], **ended early where `stopped` says so** — the
    /// user's *Cancel setup* (`Server Setup` Y8), looked at every quarter of a
    /// second, so a stop is never held for the rest of the two minutes.
    pub fn is_waited_for_unless(&self, stopped: &dyn Fn() -> bool) {
        const LOOKED_AT_EVERY: Duration = Duration::from_millis(250);
        let mut settled = self.0.settled();
        while matches!(*settled, Settled::NotYet) {
            let now = Instant::now();
            let until = self.0.until();
            if now >= until || stopped() {
                return;
            }
            settled = self
                .0
                .changed
                .wait_timeout(settled, (until - now).min(LOOKED_AT_EVERY))
                .map(|(settled, _)| settled)
                .unwrap_or_else(|poisoned| poisoned.into_inner().0);
        }
    }

    /// **A read its run did not use, put back for the run that follows on
    /// the same press** — the ready action that took a stopped setup over,
    /// could not carry it on, ended it and runs again (`Server Setup` G2c
    /// item 5). Where a read is held already, this one goes.
    pub fn is_put_back_for(self, server: &str) {
        let mut held = held();
        held.entry(server.to_string()).or_insert(self.0);
    }

    /// **The token, for the item and generation the record names now** — taken
    /// once. A read still not settled past its deadline is *store unavailable*
    /// (`Security and licence` §3.0 rule 5), and no second store call is made
    /// for it (`Server Setup` G2c item 4).
    pub fn for_the_token_named_now(&self, item: &HeldSecret, generation: TokenGeneration) -> WhatThePressRead {
        self.is_waited_for();
        let mut settled = self.0.settled();
        match std::mem::replace(&mut *settled, Settled::Taken) {
            Settled::NotYet => WhatThePressRead::TheRead(Err(GetFailure::StoreUnavailable)),
            Settled::Read(read) if read.item == *item && read.generation == generation => {
                WhatThePressRead::TheRead(read.read)
            }
            // **Replaced between the press and the run**, or never read: the
            // read is dropped here, its token erased.
            Settled::Read(_) | Settled::NothingWasRead | Settled::Taken => WhatThePressRead::NothingToUse,
        }
    }
}

fn the_holding() -> &'static Mutex<HashMap<String, Arc<TheRead>>> {
    static HELD: OnceLock<Mutex<HashMap<String, Arc<TheRead>>>> = OnceLock::new();
    HELD.get_or_init(Default::default)
}

fn held() -> std::sync::MutexGuard<'static, HashMap<String, Arc<TheRead>>> {
    the_holding().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// **A read put in the holding for `server`**, or nothing where one is held
/// already — one held read per server (`Server Setup` G2c item 5).
fn a_read_is_put_in_the_holding(server: &str) -> Option<Arc<TheRead>> {
    let mut held = held();
    if held.contains_key(server) {
        return None;
    }
    let read = TheRead::begun();
    held.insert(server.to_string(), Arc::clone(&read));
    Some(read)
}

/// **The item and the generation the record names now**, where Telegram is on
/// by `Server Setup` G2's own test — the switch, the proved bot and the
/// record's stored-token fact for it. Nothing where it is off or the record
/// does not answer.
fn what_the_record_names(record: &dyn crate::keys::LendsTheRecord) -> Option<(HeldSecret, TokenGeneration)> {
    let mut named = None;
    record.lend(&mut |connection| {
        if !crate::setting_up::the_record_says_telegram_is_on(connection) {
            return;
        }
        let item = crate::record::telegram_bot::the_current_bot_tokens_item(connection).ok();
        let generation = crate::record::told_record::the_current_generation(connection).ok();
        named = item.zip(generation);
    });
    named
}

/// **The store asked, on this thread**, and the read settled with what it said.
fn the_store_is_asked(
    read: &TheRead,
    named: Option<(HeldSecret, TokenGeneration)>,
    open_the_store: impl FnOnce() -> Option<Box<dyn SecretStore>>,
) {
    let Some((item, generation)) = named else {
        read.settles_as(Settled::NothingWasRead);
        return;
    };
    let Some(store) = open_the_store() else {
        read.settles_as(Settled::NothingWasRead);
        return;
    };
    read.the_store_is_asked_now();
    let answer = store.get(&item, THE_READ_AT_THE_PRESS_WAITS);
    read.settles_as(Settled::Read(TheTokenAsRead { item, generation, read: answer }));
}

/// **The press, over a lent record**: where Telegram is on, the store is asked
/// for the token on a thread of its own and the read is held for `server`'s
/// next run carrying Telegram. **The record is read on the calling thread**;
/// the store never is.
pub fn a_read_begins_over(
    record: &dyn crate::keys::LendsTheRecord,
    server: &str,
    open_the_store: impl FnOnce() -> Option<Box<dyn SecretStore>> + Send + 'static,
) {
    let Some(named) = what_the_record_names(record) else {
        return;
    };
    let Some(read) = a_read_is_put_in_the_holding(server) else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("smoozy-token-at-the-press".into())
        .spawn(move || the_store_is_asked(&read, Some(named), open_the_store));
}

/// **The press in the running application** — `Server Setup` G2c item 1.
/// **Nothing here touches the drawing thread's time**: the holding takes its
/// place at once, and the record and the store are both read on a thread of
/// the read's own.
pub fn a_read_begins_at_the_press<R: tauri::Runtime>(app: &tauri::AppHandle<R>, server: &str) {
    let Some(read) = a_read_is_put_in_the_holding(server) else {
        return;
    };
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("smoozy-token-at-the-press".into())
        .spawn(move || {
            use tauri::Manager;
            let named = app
                .try_state::<Mutex<crate::start::Started>>()
                .and_then(|started| what_the_record_names(&crate::keys::TheRunsRecord { started: started.inner() }));
            the_store_is_asked(&read, named, crate::surface::keys::the_store_for_this_system);
        });
}

/// **The read held for `server`, taken out of the holding by the run that will
/// use it** — at the start of the ready action and of the Telegram placement.
/// Dropped when that run returns, however it ends.
pub fn the_read_for(server: &str) -> Option<TheReadAtThePress> {
    held().remove(server).map(TheReadAtThePress)
}

/// **A read whose run will never begin, let go** — called where `Server
/// Setup` Y9's run on `server` is let go with nothing following it
/// (`Server Setup` G2c item 5).
pub fn the_read_is_let_go(server: &str) {
    let gone = held().remove(server);
    drop(gone);
}

/// **Whether a read is held for `server` and not yet taken by a run.** For
/// tests and for nothing that draws.
pub fn a_read_is_held_for(server: &str) -> bool {
    held().contains_key(server)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smoozy_security_and_licence::held::{StoredKind, Subject};

    fn an_item(subject: &str) -> HeldSecret {
        HeldSecret::new(StoredKind::BotToken, Subject::issued_by_the_local_record(subject.to_string()))
    }

    fn a_read_settled_with(item: &HeldSecret, generation: u64, token: &[u8]) -> TheReadAtThePress {
        let read = TheRead::begun();
        read.settles_as(Settled::Read(TheTokenAsRead {
            item: item.clone(),
            generation: TokenGeneration(generation),
            read: Ok(Plaintext::new(token.to_vec())),
        }));
        TheReadAtThePress(read)
    }

    #[test]
    fn the_token_is_handed_once_and_only_for_the_item_and_generation_it_was_read_under() {
        let item = an_item("the-item");
        let read = a_read_settled_with(&item, 3, b"7:a-made-up-token");
        match read.for_the_token_named_now(&item, TokenGeneration(3)) {
            WhatThePressRead::TheRead(Ok(token)) => {
                assert_eq!(token.expose(|bytes| bytes.to_vec()), b"7:a-made-up-token");
            }
            _ => panic!("the press's token was not handed over"),
        }
        assert!(
            matches!(read.for_the_token_named_now(&item, TokenGeneration(3)), WhatThePressRead::NothingToUse),
            "the token was handed twice"
        );

        // **Replaced between the press and the run**: a new generation, or a
        // new item, and the press's read is not used.
        let replaced = a_read_settled_with(&item, 3, b"7:a-made-up-token");
        assert!(matches!(
            replaced.for_the_token_named_now(&item, TokenGeneration(4)),
            WhatThePressRead::NothingToUse
        ));
        let moved = a_read_settled_with(&item, 3, b"7:a-made-up-token");
        assert!(matches!(
            moved.for_the_token_named_now(&an_item("another-item"), TokenGeneration(3)),
            WhatThePressRead::NothingToUse
        ));
    }

    #[test]
    fn a_failed_read_is_handed_as_the_failure_and_nothing_read_is_nothing_to_use() {
        let item = an_item("the-item");
        let read = TheRead::begun();
        read.settles_as(Settled::Read(TheTokenAsRead {
            item: item.clone(),
            generation: TokenGeneration(1),
            read: Err(GetFailure::LockedOrRefused),
        }));
        assert!(matches!(
            TheReadAtThePress(read).for_the_token_named_now(&item, TokenGeneration(1)),
            WhatThePressRead::TheRead(Err(GetFailure::LockedOrRefused))
        ));
        let nothing = TheRead::begun();
        nothing.settles_as(Settled::NothingWasRead);
        assert!(matches!(
            TheReadAtThePress(nothing).for_the_token_named_now(&item, TokenGeneration(1)),
            WhatThePressRead::NothingToUse
        ));
    }

    #[test]
    fn a_read_not_settled_by_its_deadline_is_store_unavailable() {
        let item = an_item("the-item");
        let read = Arc::new(TheRead {
            settled: Mutex::new(Settled::NotYet),
            changed: Condvar::new(),
            until: Mutex::new(Instant::now() + Duration::from_millis(50)),
        });
        let started = Instant::now();
        assert!(matches!(
            TheReadAtThePress(read).for_the_token_named_now(&item, TokenGeneration(1)),
            WhatThePressRead::TheRead(Err(GetFailure::StoreUnavailable))
        ));
        assert!(started.elapsed() >= Duration::from_millis(50));
    }

    #[test]
    fn a_stop_ends_the_wait_without_waiting_for_the_read() {
        let read = TheReadAtThePress(TheRead::begun());
        let started = Instant::now();
        read.is_waited_for_unless(&|| true);
        assert!(started.elapsed() < Duration::from_secs(1), "a stop waited for the read");
    }

    #[test]
    fn a_read_put_back_is_taken_by_the_next_run_and_never_displaces_one_held() {
        let server = "the-token-read-at-the-press-put-back";
        let first = a_read_is_put_in_the_holding(server).expect("a read");
        let taken = the_read_for(server).expect("the first run took it");
        taken.is_put_back_for(server);
        let again = the_read_for(server).expect("the second run took it back");
        assert!(Arc::ptr_eq(&again.0, &first));
        assert!(a_read_is_put_in_the_holding(server).is_some());
        again.is_put_back_for(server);
        assert!(!Arc::ptr_eq(&the_read_for(server).expect("one held").0, &first), "the put-back displaced a newer read");
    }

    #[test]
    fn one_read_is_held_per_server_and_goes_when_let_go_or_taken() {
        let server = "the-token-read-at-the-press-unit-server";
        assert!(a_read_is_put_in_the_holding(server).is_some());
        assert!(a_read_is_put_in_the_holding(server).is_none(), "a second press read again");
        assert!(a_read_is_held_for(server));
        the_read_is_let_go(server);
        assert!(!a_read_is_held_for(server));
        assert!(a_read_is_put_in_the_holding(server).is_some());
        assert!(the_read_for(server).is_some());
        assert!(!a_read_is_held_for(server), "a run's read stayed in the holding");
        assert!(the_read_for(server).is_none());
    }

    #[test]
    fn a_value_that_lands_after_its_run_has_ended_is_held_by_nothing() {
        let server = "the-token-read-at-the-press-late-landing";
        let read = a_read_is_put_in_the_holding(server).expect("a read");
        let taken = the_read_for(server).expect("the run took it");
        drop(taken);
        // **The store answers after the run has gone**: the one holder left is
        // the read's own thread, so the token goes when that thread lets go.
        read.settles_as(Settled::Read(TheTokenAsRead {
            item: an_item("the-item"),
            generation: TokenGeneration(1),
            read: Ok(Plaintext::new(b"7:late".to_vec())),
        }));
        assert_eq!(Arc::strong_count(&read), 1);
        assert!(!a_read_is_held_for(server));
    }
}
