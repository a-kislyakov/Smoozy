//! Saved servers using a key — `Keys` §9.8.

use crate::fingerprint::Fingerprint;
use crate::rows::KeyRow;

/// **W11 and W11a: the servers relying on a key, matched on the fingerprint and
/// nothing else** (`Servers` P16; the row holds the fingerprint for exactly
/// this).
///
/// **W12: where the server rows cannot be read at that moment, the warning
/// says so and never reads as good news.** The two states are distinct and
/// never conflated: *no saved server uses this key* is said only on a
/// **successful** read returning no match; a failed read produces *Smoozy could
/// not check its saved servers just now*, named as what could not be done,
/// **with the user still free to proceed**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsedBy {
    /// The read answered and these saved servers hold this key's fingerprint,
    /// **named by their labels, never counted**.
    TheseServers(Vec<String>),
    /// The read answered and no saved server holds it.
    NoSavedServer,
    /// W12's third state. **It arises at an act's own moment and never on the
    /// standing list**, where the key rows and the server rows come out of one
    /// read: a draw that has key rows to show has the server rows in the same
    /// hand.
    CouldNotCheck,
}

/// One saved server as this module reads it — the two fields W11 needs and
/// nothing else. **This document writes nothing into a server row, ever.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedServer {
    /// What the warning names it by. `Servers` D3's display-only label.
    pub label: String,
    /// The fingerprint that row holds beside its key reference.
    pub fingerprint: Fingerprint,
}

/// The match, over one read of the server rows.
///
/// **W11a: one read per draw, not one per row.** The server rows are read from
/// the local record once and matched against every key row in that one pass,
/// and **the match value is the row's recorded fingerprint**, never a
/// fingerprint read from the file at the draw. So an unusable key names its
/// servers exactly as a usable one does — which is the case that matters,
/// since a key whose file is gone is the one most likely to be taken away.
pub fn used_by(row: &KeyRow, servers: Option<&[SavedServer]>) -> UsedBy {
    let Some(servers) = servers else {
        return UsedBy::CouldNotCheck;
    };
    let Some(held) = &row.fingerprint else {
        // A row that has never held a fingerprint matches nothing, and the read
        // answered — so this is the *no saved server* state and not the third
        // one.
        return UsedBy::NoSavedServer;
    };
    let matching: Vec<String> = servers
        .iter()
        .filter(|server| server.fingerprint == held.value)
        .map(|server| server.label.clone())
        .collect();
    if matching.is_empty() {
        UsedBy::NoSavedServer
    } else {
        UsedBy::TheseServers(matching)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::{ReadFrom, Reading};
    use smoozy_state::identities::{Identity, IdentityKind};
    use std::path::PathBuf;

    fn sha(body: &str) -> Fingerprint {
        Fingerprint::from_the_printed_form(&format!("SHA256:{body}")).expect("a form")
    }

    fn a_row(fingerprint: Option<&str>) -> KeyRow {
        KeyRow::entering(
            Identity::issue(IdentityKind::LocalKey).expect("randomness"),
            PathBuf::from("/Users/someone/.ssh/id_ed25519"),
            fingerprint.map(|body| Reading {
                value: sha(body),
                read_from: ReadFrom::PrivateFile,
            }),
            None,
            false,
        )
        .expect("a row")
    }

    #[test]
    fn the_servers_are_matched_on_the_fingerprint_and_named_by_their_labels() {
        let servers = vec![
            SavedServer {
                label: "render one".into(),
                fingerprint: sha("one"),
            },
            SavedServer {
                label: "render two".into(),
                fingerprint: sha("one"),
            },
            SavedServer {
                label: "something else".into(),
                fingerprint: sha("two"),
            },
        ];
        assert_eq!(
            used_by(&a_row(Some("one")), Some(&servers)),
            UsedBy::TheseServers(vec!["render one".into(), "render two".into()])
        );
    }

    #[test]
    fn a_failed_read_never_reads_as_no_saved_server_uses_this_key() {
        assert_eq!(used_by(&a_row(Some("one")), None), UsedBy::CouldNotCheck);
        assert_eq!(
            used_by(&a_row(Some("one")), Some(&[])),
            UsedBy::NoSavedServer
        );
    }

    #[test]
    fn an_unusable_row_names_its_servers_from_the_record_exactly_as_a_usable_one_does() {
        // Nothing here reads a file: the match value is the row's own recorded
        // fingerprint, so a key whose file is gone still names its servers.
        let servers = vec![SavedServer {
            label: "render one".into(),
            fingerprint: sha("one"),
        }];
        assert_eq!(
            used_by(&a_row(Some("one")), Some(&servers)),
            UsedBy::TheseServers(vec!["render one".into()])
        );
    }
}
