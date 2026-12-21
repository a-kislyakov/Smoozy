//! The saved key list and its per-row checks — `Keys` §4 and U10a.

use crate::ownership::UsedBy;
use crate::rows::KeyRow;
use crate::usable::Verdict;

/// One row as a list draws it — `Keys` U10a.
///
/// **A list draws first and each key's verdict fills in behind it; no draw
/// waits on a reading.** The answer is forced rather than chosen: every clause
/// of U4 is a filesystem call or a tool invocation, and `Desktop app and
/// delivery` P4 and `Desktop app and delivery` P5 put every one of them off
/// the thread that draws.
///
/// **What a row carries before its verdict arrives is everything the
/// record holds** — the name as last read, the fingerprint, the recorded path
/// and the *Used by* line — all of them R1's and none of them needing the
/// file. **What is absent is the usable-or-unusable verdict and U6's reason,
/// and nothing else.** How the row draws that absence is Design's; **the bound
/// is that no verdict may be drawn that has not been read**, which is why the
/// verdict is an absence here rather than a value with a third meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtDraw {
    pub row: KeyRow,
    /// W11a's line, taken once for the whole list at this draw.
    pub used_by: UsedBy,
    /// `None` until this key's own reading answers. **A row is never shown as
    /// usable while it is still being asked, and never as unusable either.**
    pub verdict: Option<Verdict>,
}

impl AtDraw {
    /// A row at the instant the list is drawn: everything the record
    /// holds, and no verdict.
    pub fn from_the_record(row: KeyRow, used_by: UsedBy) -> AtDraw {
        AtDraw {
            row,
            used_by,
            verdict: None,
        }
    }

    /// **Nothing is cached and U10 is unchanged**: leaving the screen and
    /// coming back is a new ask, and the verdict is never durable (R1's
    /// *derived, never stored*), so carrying it here is not state under
    /// `Desktop app and delivery` P7.
    pub fn the_reading_answered(&mut self, verdict: Verdict) {
        self.verdict = Some(verdict);
    }
}

/// U1: only saved rows appear, including keys whose files are now unusable.
pub fn from_the_record(rows: &[KeyRow]) -> &[KeyRow] {
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::{Fingerprint, ReadFrom, Reading};
    use smoozy_state::identities::{Identity, IdentityKind};
    use std::path::PathBuf;

    fn sha(body: &str) -> Fingerprint {
        Fingerprint::from_the_printed_form(&format!("SHA256:{body}")).expect("a form")
    }

    fn private(body: &str) -> Reading {
        Reading {
            value: sha(body),
            read_from: ReadFrom::PrivateFile,
        }
    }

    fn a_row(path: &str, fingerprint: Option<&str>) -> KeyRow {
        KeyRow::entering(
            Identity::issue(IdentityKind::LocalKey).expect("randomness"),
            PathBuf::from(path),
            fingerprint.map(private),
            None,
            false,
        )
        .expect("a row")
    }

    #[test]
    fn a_row_draws_from_the_record_with_no_verdict_and_takes_one_when_it_arrives() {
        let mut drawn = AtDraw::from_the_record(a_row("/k/id_rsa", Some("one")), UsedBy::NoSavedServer);
        assert_eq!(drawn.verdict, None);
        drawn.the_reading_answered(Verdict::Usable);
        assert_eq!(drawn.verdict, Some(Verdict::Usable));
    }

    #[test]
    fn every_key_row_is_in_the_list_whatever_its_file_is_doing() {
        let rows = vec![a_row("/k/id_rsa", Some("one")), a_row("/elsewhere/legacy", None)];
        assert_eq!(from_the_record(&rows).len(), 2);
    }
}
