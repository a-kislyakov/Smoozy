//! Copy and Remove from Smoozy — `Keys` §9.5 and §9.7.

use std::time::Duration;

use smoozy_security_and_licence::erasure::{self, EraseMarks, Erasure};
use smoozy_security_and_licence::secret_store::SecretStore;

use crate::fingerprint::Fingerprint;
use crate::rows::KeyRow;

/// **W7: copy reads `path.pub` and only that.**
///
/// **Present:** its contents go to the clipboard. **Absent:** the control is
/// unavailable — Smoozy does not go looking for a public half that isn't
/// there, and **does not reconstruct one from the private file**: under the
/// construction every local read runs with, `ssh-keygen -y` against an
/// encrypted key fails with an exit status rather than asking, and **the
/// control failing soft is the spec's own shape**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Copy {
    /// The contents of the `.pub`, on their way to the clipboard, **with W7a's
    /// comparison run and agreeing**.
    ToTheClipboard(String),
    /// **W7a: copy stays available and says what it could not check.**
    ///
    /// The private half's own fingerprint would not read, so the `.pub` beside
    /// it was **not** compared against it and this copy is unchecked. **The
    /// type had two endings and no third, so a caller could not tell a checked
    /// copy from an unchecked one** — and under U7b that is not an edge case:
    /// the private read is refused for **every** protected key, so the guard is
    /// off for exactly the keys a user is most likely to have.
    ///
    /// The contents go to the clipboard either way, which is the honest ending
    /// §13 item 6 already takes. What the row says beside it is Design's under
    /// Rule 10.
    ///
    /// **The words, ruled 2026-09-13 at step 10a piece 4** under the Creator's
    /// standing delegation of 2026-08-31, the Design stage being closed. They
    /// are composed at `src/surface/keys.rs` in the desktop crate, where every
    /// word this screen shows is composed, and the reasoning is in that piece's
    /// account and in both decisions records.
    ToTheClipboardWithoutTheComparison(String),
    /// **In the same shape as an absent `.pub`**: the control is unavailable
    /// with the reason said. Nothing is deleted, nothing is rewritten, and no
    /// `.pub` is reconstructed — the file is the user's and stays exactly as it
    /// is.
    Unavailable(WhyNot),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyNot {
    /// No public half sits beside the private one.
    ThereIsNoPublicHalf,
    /// **W7a: the `.pub` beside it is a different key's.** What is not past the
    /// line is Smoozy showing one fingerprint on the row and copying a
    /// different key's public half without noticing — the app being wrong on
    /// screen about its own state, which costs the user a rented machine they
    /// can never connect to.
    ItIsADifferentKeysPublicHalf,
}

/// **W7a: where the private file's own fingerprint is readable, the `.pub`
/// beside it is fingerprinted and the two are compared before the contents
/// reach the clipboard.**
///
/// **Nothing new is read for it**: for any key whose private half yields a
/// fingerprint, U4 clause 4a reads exactly that value at the same moment, and
/// the public half's own fingerprint is U7's existing reading.
///
/// **Where the private read is refused, the comparison cannot run and the
/// limit is stated rather than a verdict invented** — that is **every
/// protected key**, whose row takes its fingerprint from the `.pub` in the
/// first place, and where comparing the file against itself would answer
/// nothing. **Copy stays available there and says what it could not check**,
/// which is its own third ending rather than a silent pass.
pub fn copy(
    contents_of_the_public_half: Option<String>,
    the_private_files_own_fingerprint: Option<&Fingerprint>,
    the_public_halfs_fingerprint: Option<&Fingerprint>,
) -> Copy {
    let Some(contents) = contents_of_the_public_half else {
        return Copy::Unavailable(WhyNot::ThereIsNoPublicHalf);
    };
    match (the_private_files_own_fingerprint, the_public_halfs_fingerprint) {
        (Some(private), Some(public)) if private != public => {
            Copy::Unavailable(WhyNot::ItIsADifferentKeysPublicHalf)
        }
        (Some(_), Some(_)) => Copy::ToTheClipboard(contents),
        // **One of the two values is missing, so the comparison did not run.**
        // The contents still go to the clipboard, and the copy says so rather
        // than presenting itself as checked.
        _ => Copy::ToTheClipboardWithoutTheComparison(contents),
    }
}

/// W10: forget the saved passphrase. The desktop removes the row only
/// after this succeeds or leaves a durable erase mark for the sweep.
/// The key files stay where they are.
pub fn remove_from_smoozy(
    row: &KeyRow,
    marks: &mut dyn EraseMarks,
    store: &dyn SecretStore,
    deadline: Duration,
) -> Erasure {
    the_erasure_unit(row, marks, store, deadline)
}

/// S3: clear the remembered passphrase but keep the key listed.
pub fn clear_a_remembered_passphrase(
    row: &KeyRow,
    marks: &mut dyn EraseMarks,
    store: &dyn SecretStore,
    deadline: Duration,
) -> Erasure {
    the_erasure_unit(row, marks, store, deadline)
}

/// The erasure unit — **one ordered unit whose internal order is §5.1's own**.
///
/// A row carrying no store item has nothing to erase and the unit is done:
/// F12's *"Where none is carried there is nothing to lose"* seen from the act's
/// end.
fn the_erasure_unit(
    row: &KeyRow,
    marks: &mut dyn EraseMarks,
    store: &dyn SecretStore,
    deadline: Duration,
) -> Erasure {
    match row.store_item() {
        Some(item) => erasure::erase(marks, store, &item, deadline),
        None => Erasure::Done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::{ReadFrom, Reading};
    use crate::rows::PassphraseReference;
    use smoozy_security_and_licence::held::{HeldSecret, Subject};
    use smoozy_security_and_licence::plaintext::Plaintext;
    use smoozy_security_and_licence::secret_store::{
        GetFailure, ProbeOutcome, StoreFailure,
    };
    use smoozy_state::identities::{Identity, IdentityKind};
    use std::path::PathBuf;

    fn sha(body: &str) -> Fingerprint {
        Fingerprint::from_the_printed_form(&format!("SHA256:{body}")).expect("a form")
    }

    fn a_row(holding: bool) -> KeyRow {
        let mut row = KeyRow::entering(
            Identity::issue(IdentityKind::LocalKey).expect("randomness"),
            PathBuf::from("/k/.ssh/smoozy_ed25519"),
            Some(Reading {
                value: sha("one"),
                read_from: ReadFrom::PrivateFile,
            }),
            None,
            false,
        )
        .expect("a row");
        if holding {
            row.passphrase = Some(PassphraseReference {
                subject: Subject::issued_by_the_local_record("s-1"),
                owing_an_erase: false,
            });
        }
        row
    }

    #[derive(Default)]
    struct Marks {
        marked: Vec<HeldSecret>,
        cleared: Vec<HeldSecret>,
    }

    impl EraseMarks for Marks {
        fn mark_owing_an_erase(
            &mut self,
            item: &HeldSecret,
        ) -> Result<(), smoozy_security_and_licence::erasure::RecordFailure> {
            self.marked.push(item.clone());
            Ok(())
        }
        fn remove_reference(
            &mut self,
            _item: &HeldSecret,
        ) -> Result<(), smoozy_security_and_licence::erasure::RecordFailure> {
            Ok(())
        }
        fn clear_reference_and_mark(
            &mut self,
            item: &HeldSecret,
        ) -> Result<(), smoozy_security_and_licence::erasure::RecordFailure> {
            self.cleared.push(item.clone());
            Ok(())
        }
        fn marks(
            &self,
        ) -> Result<Vec<HeldSecret>, smoozy_security_and_licence::erasure::RecordFailure> {
            Ok(self.marked.clone())
        }
    }

    struct Store {
        erases: bool,
    }

    impl SecretStore for Store {
        fn put(
            &self,
            _item: &HeldSecret,
            _value: Plaintext,
            _deadline: Duration,
        ) -> Result<(), StoreFailure> {
            Ok(())
        }
        fn get(&self, _item: &HeldSecret, _deadline: Duration) -> Result<Plaintext, GetFailure> {
            Err(GetFailure::NotThere)
        }
        fn erase(&self, _item: &HeldSecret, _deadline: Duration) -> Result<(), StoreFailure> {
            if self.erases {
                Ok(())
            } else {
                Err(StoreFailure::StoreUnavailable)
            }
        }
        fn probe(&self, _deadline: Duration) -> ProbeOutcome {
            ProbeOutcome::RoundTripWorked
        }
        fn enumerate(&self, _deadline: Duration) -> Result<Vec<HeldSecret>, StoreFailure> {
            Ok(Vec::new())
        }
    }

    fn a_moment() -> Duration {
        Duration::from_secs(2)
    }

    #[test]
    fn a_store_failure_leaves_the_passphrase_owed_to_the_sweep() {
        let row = a_row(true);
        let mut marks = Marks::default();
        let erasure = remove_from_smoozy(&row, &mut marks, &Store { erases: false }, a_moment());
        assert_eq!(
            erasure,
            Erasure::ReferenceGoneAndOwedToTheSweep(StoreFailure::StoreUnavailable)
        );
        assert_eq!(marks.marked, vec![row.store_item().unwrap()]);
        assert!(marks.cleared.is_empty());
    }

    #[test]
    fn removal_forgets_the_saved_passphrase() {
        let row = a_row(true);
        let mut marks = Marks::default();
        let erasure = remove_from_smoozy(&row, &mut marks, &Store { erases: true }, a_moment());
        assert_eq!(erasure, Erasure::Done);
        assert_eq!(marks.marked, vec![row.store_item().unwrap()]);
        assert_eq!(marks.cleared, marks.marked);
    }

    #[test]
    fn clearing_a_remembered_passphrase_runs_the_same_erasure() {
        let mut marks = Marks::default();
        let row = a_row(true);
        let erasure =
            clear_a_remembered_passphrase(&row, &mut marks, &Store { erases: true }, a_moment());
        assert_eq!(erasure, Erasure::Done);
        // §5.1's three writes ran, and no file was touched.
        assert_eq!(marks.marked.len(), 1);
        assert_eq!(marks.cleared.len(), 1);
    }

    /// **And a row carrying no reference has nothing to clear**, which is F12's
    /// *"Where none is carried there is nothing to lose"* seen from this act.
    #[test]
    fn clearing_a_passphrase_a_row_never_held_erases_nothing() {
        let mut marks = Marks::default();
        assert_eq!(
            clear_a_remembered_passphrase(
                &a_row(false),
                &mut marks,
                &Store { erases: false },
                a_moment()
            ),
            Erasure::Done
        );
        assert!(marks.marked.is_empty());
    }

    #[test]
    fn a_row_carrying_no_reference_has_nothing_to_lose() {
        let mut marks = Marks::default();
        assert_eq!(
            remove_from_smoozy(&a_row(false), &mut marks, &Store { erases: false }, a_moment()),
            Erasure::Done
        );
        assert!(marks.marked.is_empty());
    }

    #[test]
    fn copy_is_unavailable_where_there_is_no_public_half_and_reconstructs_none() {
        assert_eq!(
            copy(None, Some(&sha("one")), None),
            Copy::Unavailable(WhyNot::ThereIsNoPublicHalf)
        );
    }

    #[test]
    fn a_stale_public_half_is_never_copied_under_the_rows_own_fingerprint() {
        assert_eq!(
            copy(
                Some("ssh-ed25519 AAAA other\n".into()),
                Some(&sha("one")),
                Some(&sha("two"))
            ),
            Copy::Unavailable(WhyNot::ItIsADifferentKeysPublicHalf)
        );
    }

    /// **W7a: where the private read is refused, copy stays available and says
    /// what it could not check.** It had two endings and no third, so a caller
    /// could not tell a checked copy from an unchecked one — and under U7b the
    /// private read is refused for **every** protected key, so the guard is off
    /// for exactly the keys a user is most likely to have.
    #[test]
    fn where_the_private_read_is_refused_copy_says_what_it_could_not_check() {
        assert_eq!(
            copy(Some("ssh-rsa AAAA legacy\n".into()), None, Some(&sha("two"))),
            Copy::ToTheClipboardWithoutTheComparison("ssh-rsa AAAA legacy\n".into())
        );
        // And the other way the comparison can fail to run: the `.pub` is
        // there and its own fingerprint would not read.
        assert_eq!(
            copy(Some("ssh-rsa AAAA legacy\n".into()), Some(&sha("one")), None),
            Copy::ToTheClipboardWithoutTheComparison("ssh-rsa AAAA legacy\n".into())
        );
    }

    #[test]
    fn a_matching_public_half_reaches_the_clipboard() {
        assert_eq!(
            copy(
                Some("ssh-ed25519 AAAA someone\n".into()),
                Some(&sha("one")),
                Some(&sha("one"))
            ),
            Copy::ToTheClipboard("ssh-ed25519 AAAA someone\n".into())
        );
    }
}
