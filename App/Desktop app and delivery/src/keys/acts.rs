//! The acts that touch this computer — `Keys` §5.3, §5.5, §9.5 and §9.7.
//!
//! **Making a key is next door** at [`super::making`]. This file handles
//! pointing at a key, mending an unusable one in its two forms, copying the
//! public half and removing a key from Smoozy.
//!
//! **`Keys` decides and this file acts.** Every judgement is a call into
//! `smoozy_keys`. This adapter supplies the readings, local record and store.
//!
//! **How a clause marker is written in this crate, and it is a rule rather than
//! a habit.** A marker with no document beside it means a clause of this crate's
//! own plan, `Preparation/Architecture/Desktop app and delivery.md`. Every other
//! document's marker is written with that document — at the site, or in this
//! file's own header list below. **Where a marker is a clause of this crate's
//! own plan *and* of the document meant, the header list is not enough and the
//! document is written out at the site**, because a bare one there resolves to a
//! real and wrong clause.
//!
//! **Markers used below that belong to another document, each with the document
//! it belongs to.** `Keys` U4, U6, U7, U7b, U9, U10, W7a, W10.
//! `Reporting a problem` J2a.
//!
//! **A marker this crate's own plan also defines is deliberately not listed
//! above, whichever document is meant, and is written out with its document
//! at every site instead** — the header list cannot tell the two apart, and a
//! bare one would resolve to a real and wrong clause.

use std::path::Path;
use std::time::Duration;

use smoozy_keys::diary::{AKeyPointedAt, AKeyRemoved, Act};
use smoozy_keys::fingerprint::{Fingerprint, PublicKeyBlob, ReadFrom};
use smoozy_keys::locations;
use smoozy_keys::naming;
use smoozy_keys::pointing::{self, Form, Offered, Picked};
use smoozy_keys::removal::{self, Copy};
use smoozy_keys::rows::KeyRow;
use smoozy_keys::usable::{self, Checked, Readings, ToolAnswer};
use smoozy_security_and_licence::erasure::Erasure;
use smoozy_security_and_licence::secret_store::SecretStore;
use smoozy_state::identities::{Identity, IdentityKind};

use super::readings::OnThisComputer;
use crate::platform::files;
use crate::record::key_rows;

/// **`Desktop app and delivery` K13: whatever the picker returns is a path
/// from the user, judged like any other name** — so a picked file is read by U10's one function, over a row
/// standing for it.
///
/// **The identity is issued before the judgement and is simply never used where
/// the point is refused.** §2.1 rule 1 forbids reusing one, not discarding one:
/// a refused point leaves an identity nothing ever named.
pub fn read_a_picked_file(
    path: &Path,
    temporary_area: &Path,
) -> Option<(Identity, Picked, Checked)> {
    let identifier = Identity::issue(IdentityKind::LocalKey).ok()?;
    // `Keys` L3: resolve the selected path at entry, using the platform adapter.
    let path = files::canonical(path).unwrap_or_else(|| path.to_path_buf());
    let standing_for = KeyRow::entering(identifier.clone(), path.clone(), None, None, false)?;
    let checked = usable::check(
        &standing_for,
        &OnThisComputer::over(temporary_area.to_path_buf()),
    );
    let picked = Picked {
        path,
        verdict: checked.verdict.clone(),
        why_it_would_not_read: checked.why_it_would_not_read,
        fingerprint: checked.fingerprint_now.clone(),
        blob: the_blob_beside(&standing_for.path),
        name: checked.name_now.clone(),
    };
    Some((identifier, picked, checked))
}

/// **`Keys` F5's second reading**, taken only where a fingerprint already
/// matched.
///
/// The blob is the public half's own bytes as the `.pub` beside the key carries
/// them. **Where there is no `.pub` there is no blob and the comparison cannot
/// run** — the refusal then stands on the fingerprint alone, which is §13 item
/// 1's stated residual.
pub fn the_blob_beside(private_half: &Path) -> Option<PublicKeyBlob> {
    let beside = locations::companions(private_half).public_half;
    let contents = std::fs::read(&beside).ok()?;
    // The `.pub` is `<type> <base64 blob> <comment>`; the blob is the middle
    // field, and it is compared as the bytes it is written as.
    let middle = contents
        .split(|byte| *byte == b' ')
        .nth(1)
        .map(|blob| blob.to_vec())?;
    Some(PublicKeyBlob(middle))
}

/// **`Keys` F9: a first point is one partition unit — the row creation**
/// (§11), so it writes no outcome record. Atomic by the record's single write;
/// a refusal leaves no trace.
///
/// **The record is lent for the read and the write and is never held across the
/// `ssh-keygen` reading of the picked file** — step 10a, the screens round's
/// loose ends, L4.
pub fn point_at_a_key(
    picked_path: &Path,
    the_default_name_now: &str,
    record_lender: &dyn super::LendsTheRecord,
    temporary_area: &Path,
) -> Result<KeyRow, pointing::Refused> {
    // **The tool run first, with nothing lent.**
    let Some((identifier, picked, checked)) = read_a_picked_file(picked_path, temporary_area) else {
        return Err(pointing::Refused::TheClauseThatFailed {
            clause: smoozy_keys::usable::Unusable::Unreadable,
            situation: None,
        });
    };
    let mut rows = Vec::new();
    record_lender.lend(&mut |connection| {
        rows = key_rows::all(connection).unwrap_or_default();
    });

    pointing::judge(&picked, &Offered::AFirstPoint, &rows, &|row| {
        the_blob_beside(&row.path)
    })?;

    let name = checked.name_now.clone();
    let row = KeyRow::entering(
        identifier,
        picked.path.clone(),
        checked.fingerprint_now,
        name.clone(),
        naming::was_default_at_entry(name.as_ref(), the_default_name_now),
    )
    .ok_or(pointing::Refused::NotThisKey)?;
    let mut written = false;
    record_lender.lend(&mut |connection| {
        written = key_rows::add(connection, &row).is_ok();
    });
    if !written {
        return Err(pointing::Refused::NotThisKey);
    }

    // **§12 act two, first form: a key pointed at.** Written **at the row
    // write**, which is this act's single partition unit (§11). **A refused
    // point writes nothing** — `Keys` F4's refusal and U6's failed-clause
    // statement are sentences, not completed acts, and every one of them
    // returns above.
    record_lender.write_a_diary_line(
        &Act::AKeyPointedAt(AKeyPointedAt {
            form: Form::AnExistingKey,
            the_path_the_row_took: row.path.clone(),
            name: row.name.clone(),
            // **The erasure field is the replacement's alone.** A first point
            // erases nothing, so there is nothing to state.
            the_erasure: None,
        }),
    );
    Ok(row)
}

/// One row write, against a record lent for that write alone.
fn the_row_is_written(
    record_lender: &dyn super::LendsTheRecord,
    row: &KeyRow,
) -> Result<(), pointing::Refused> {
    let mut written = false;
    record_lender.lend(&mut |connection| {
        written = key_rows::write(connection, row).is_ok();
    });
    written.then_some(()).ok_or(pointing::Refused::NotThisKey)
}

/// What mending a row came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mended {
    /// **`Keys` F9: one write — the row's recorded path.** The fingerprint
    /// does not change, so the keying, the server rows' match value and the
    /// *Used by* line are untouched.
    ItsNewLocation,
    /// **`Keys` F9 and `Keys` F10: the erasure and the row's four fields, two writes
    /// taken as one ordered unit.**
    AReplacement { erasure: Erasure },
}

/// **The two mending acts, §5.3 and §5.5.** Which control was pressed is named
/// by the caller rather than inferred, and `Keys` F6 then settles which act a
/// pointed file may actually take.
///
/// **Neither owes an outcome record**: a new location is one unit, and a
/// replacement's two writes are one ordered unit (§11).
///
/// **The row is named by its own identity and by nothing else, and there is one
/// identifier rather than two.** This took a position in `key_rows::all` — a
/// list ordered by insertion — while [`Offered`] carried a **second** position
/// into the same list for `judge` to exclude. Two indices for one row, which
/// could disagree with each other, and neither of which is the key. The
/// neighbouring acts here already take the row itself, so this was inconsistent
/// inside its own file. **A caller naming a row that is not there is refused**,
/// where an index answered from whatever happened to sit at that position.
///
/// **The record is lent for each read and each write and is never held across
/// the `ssh-keygen` reading of the picked file** — step 10a, the screens
/// round's loose ends, L4.
#[allow(clippy::too_many_arguments)]
pub fn point_a_row_at(
    picked_path: &Path,
    offered: &Offered,
    the_default_name_now: &str,
    record_lender: &dyn super::LendsTheRecord,
    store: &dyn SecretStore,
    deadline: Duration,
    temporary_area: &Path,
) -> Result<Mended, pointing::Refused> {
    let Some(mending) = offered.the_row_being_mended() else {
        // A first point is not this act's, and running it here would be this
        // function writing a row it was not asked to write.
        return Err(pointing::Refused::NotThisKey);
    };
    // **The tool run first, with nothing lent.**
    let Some((_identifier, picked, checked)) = read_a_picked_file(picked_path, temporary_area) else {
        return Err(pointing::Refused::TheClauseThatFailed {
            clause: smoozy_keys::usable::Unusable::Unreadable,
            situation: None,
        });
    };
    let mut rows = Vec::new();
    record_lender.lend(&mut |connection| {
        rows = key_rows::all(connection).unwrap_or_default();
    });
    let Some(at) = rows.iter().position(|row| row.identifier == *mending) else {
        return Err(pointing::Refused::NotThisKey);
    };
    let mut marks = super::TheMarksLent(record_lender);

    let form = pointing::judge(&picked, offered, &rows, &|row| the_blob_beside(&row.path))?;

    match form {
        Form::AnUnusableKeysNewLocation => {
            pointing::take_the_new_location(&mut rows[at], picked.path.clone());
            the_row_is_written(record_lender, &rows[at])?;
            // **§12 act two, second form**, at the row write — this act's own
            // single partition unit. The erasure field is absent: a new
            // location erases nothing.
            record_lender.write_a_diary_line(&Act::AKeyPointedAt(AKeyPointedAt {
                form,
                the_path_the_row_took: rows[at].path.clone(),
                name: rows[at].name.clone(),
                the_erasure: None,
            }));
            Ok(Mended::ItsNewLocation)
        }
        Form::AReplacement => {
            // **The erasure runs first**, because §5.1's own first write is
            // what closes the window: marking the subject as owing an erase
            // turns U9's availability answer to *no* at that instant.
            let the_row_carried_a_reference = rows[at].passphrase.is_some();
            let erasure = removal::remove_from_smoozy(&rows[at], &mut marks, store, deadline);
            pointing::take_the_replacement(
                &mut rows[at],
                picked.path.clone(),
                checked.fingerprint_now,
                checked.name_now,
                the_default_name_now,
            );
            the_row_is_written(record_lender, &rows[at])?;
            // **§12 act two, third form**, at the second write of this act's
            // ordered unit. **For the replacement alone, and only where the
            // row carried a secret-store subject reference**, the line says
            // whether the erasure was confirmed or left as §5.1's recorded
            // debt — the one thing about this act nothing afterwards would
            // ever show (`Keys` F10). Where the row carried none the field is
            // absent.
            record_lender.write_a_diary_line(&Act::AKeyPointedAt(AKeyPointedAt {
                form,
                the_path_the_row_took: rows[at].path.clone(),
                name: rows[at].name.clone(),
                the_erasure: super::how_the_erasure_ended(the_row_carried_a_reference, &erasure),
            }));
            Ok(Mended::AReplacement { erasure })
        }
        // A first point cannot come out of a mending offer, and if it did it
        // would be this function writing a row it was not asked to write.
        Form::AnExistingKey => Err(pointing::Refused::NotThisKey),
    }
}

/// **`Keys` W7: copy reads `path.pub` and only that**, and W7a compares the
/// two fingerprints before the contents reach the clipboard.
///
/// **Nothing new is read for the comparison**: the private half's own
/// fingerprint is U4 clause 4a's reading and the public half's is U7's.
pub fn copy_the_public_half(row: &KeyRow, temporary_area: &Path) -> Copy {
    let readings = OnThisComputer::over(temporary_area.to_path_buf());
    let beside = locations::companions(&row.path).public_half;
    let contents = std::fs::read_to_string(&beside).ok();
    // **U7b is what makes this comparison mean anything.** The private half's
    // own value is derived from the private key; the public half's is read off
    // the `.pub`. Until 2026-09-03 both were `-l -f <path>`, which answers from
    // the `.pub` either way — so W7a was comparing that file against itself.
    removal::copy(
        contents,
        the_value_of(readings.the_private_halfs_own_fingerprint_line(&row.path), ReadFrom::PrivateFile)
            .as_ref(),
        the_value_of(
            readings.the_public_halfs_fingerprint_line(&beside),
            ReadFrom::PublicHalfBeside,
        )
        .as_ref(),
    )
}

fn the_value_of(answer: ToolAnswer, from: ReadFrom) -> Option<Fingerprint> {
    let ToolAnswer::Printed(line) = answer else {
        return None;
    };
    usable::parse_the_tools_line(&line, from).map(|said| said.reading.value)
}

/// **W10: remove from Smoozy is the erasure unit alone, and no file is
/// touched, ever.** It is one unit and writes no outcome record.
pub fn remove_from_smoozy(
    row: &KeyRow,
    record_lender: &dyn super::LendsTheRecord,
    store: &dyn SecretStore,
    deadline: Duration,
) -> Erasure {
    let the_row_carried_a_reference = row.passphrase.is_some();
    let mut marks = super::TheMarksLent(record_lender);
    let erasure = removal::remove_from_smoozy(row, &mut marks, store, deadline);
    if erasure == Erasure::NothingDoneTheMarkWouldNotWrite {
        return erasure;
    }

    // A failed store erase leaves a durable mark for the sweep. A failed
    // local write must instead report failure and leave no removal line.
    // Recheck the row under the same lock as the write: a replacement or a
    // new passphrase saved while the store answered must not be discarded.
    let mut removed = false;
    record_lender.lend(&mut |connection| {
        let Ok(rows) = key_rows::all(connection) else {
            return;
        };
        let Some(current) = rows.iter().find(|key| key.identifier == row.identifier) else {
            return;
        };
        if current.fingerprint != row.fingerprint
            || (current.passphrase.is_some() && current.store_item() != row.store_item())
        {
            return;
        }
        removed = key_rows::remove(connection, &row.identifier).is_ok()
            && connection.changes() == 1;
    });
    if !removed {
        // The surface uses the one record-failure result even if the
        // passphrase was already erased before the row write failed.
        return Erasure::NothingDoneTheMarkWouldNotWrite;
    }
    record_lender.write_a_diary_line(
        &Act::AKeyRemoved(AKeyRemoved {
            the_path_the_row_held: row.path.clone(),
            name: row.name.clone(),
            the_erasure: super::how_the_erasure_ended(the_row_carried_a_reference, &erasure),
        }),
    );
    erasure
}

/// **`Keys` S3 item 3: the user clearing a remembered passphrase, performed.**
///
/// **The row stays.** That is the whole of the difference from
/// [`remove_from_smoozy`], which runs the same §5.1 erasure and then drops the
/// row — so it was never a stand-in for this act, however alike the two look
/// from the store's end. No file is touched, and nothing else on the row moves.
///
/// **It is one partition unit and writes no outcome record** (§11), and **no
/// diary line** — §12 declines it on J2a's second test, the spec naming its
/// completion as *"the next connection asks for it fresh"*, which is a step
/// inside a later act rather than something the user is told about.
pub fn clear_a_remembered_passphrase(
    row: &KeyRow,
    marks: &mut dyn smoozy_security_and_licence::erasure::EraseMarks,
    store: &dyn SecretStore,
    deadline: Duration,
) -> Erasure {
    removal::clear_a_remembered_passphrase(row, marks, store, deadline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smoozy_keys::rows::PassphraseReference;
    use smoozy_keys::types::KeyType;
    use smoozy_security_and_licence::erasure::EraseMarks;
    use smoozy_security_and_licence::held::{HeldSecret, Subject};
    use smoozy_security_and_licence::plaintext::Plaintext;
    use smoozy_security_and_licence::secret_store::{GetFailure, ProbeOutcome, StoreFailure};
    use std::cell::RefCell;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("smoozy-acts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a scratch directory");
        path
    }

    /// **`Keys` L3: the recorded path is canonical**, so a test comparing
    /// paths compares that form and never the one it handed the tool.
    ///
    /// **The scratch area itself is left exactly as the operating system gave
    /// it.** On this Mac the canonical form differs by a symbolic link, and on
    /// Windows it carries the extended-length prefix — which `ssh-keygen` is
    /// not this project's to assume anything about. **What Smoozy canonicalises
    /// is the path it records; what it hands the tool is the path it was
    /// given.**
    fn as_recorded(path: &Path) -> PathBuf {
        // **The adapter's own answer and never the raw system call**, because
        // what *canonical* means differs per system and the adapter is where
        // that is settled — on Windows it is the system call with the
        // extended-length prefix taken off a plain drive path.
        files::canonical(path).unwrap_or_else(|| path.to_path_buf())
    }

    fn there_is_a_generator() -> bool {
        !matches!(super::super::readings::run(&["-h".to_string()]), ToolAnswer::NoGenerator)
    }

    fn a_record() -> rusqlite::Connection {
        let connection = rusqlite::Connection::open_in_memory().expect("a record");
        for migration in crate::record::migrations::ALL {
            crate::record::migrations::run_one_for_tests(&connection, migration)
                .expect("a migration");
        }
        connection
    }

    #[derive(Default)]
    struct TestStore {
        erase_requests: RefCell<Vec<HeldSecret>>,
        unavailable: bool,
    }

    impl SecretStore for TestStore {
        fn put(
            &self,
            _item: &HeldSecret,
            _value: Plaintext,
            _deadline: Duration,
        ) -> Result<(), StoreFailure> {
            Ok(())
        }
        fn get(
            &self,
            _item: &HeldSecret,
            _deadline: Duration,
        ) -> Result<Plaintext, GetFailure> {
            Err(GetFailure::NotThere)
        }
        fn erase(&self, item: &HeldSecret, _deadline: Duration) -> Result<(), StoreFailure> {
            self.erase_requests.borrow_mut().push(item.clone());
            if self.unavailable {
                return Err(StoreFailure::StoreUnavailable);
            }
            Ok(())
        }
        fn probe(&self, _deadline: Duration) -> ProbeOutcome {
            ProbeOutcome::RoundTripWorked
        }
        fn enumerate(
            &self,
            _deadline: Duration,
        ) -> Result<Vec<HeldSecret>, StoreFailure> {
            Ok(Vec::new())
        }
    }

    /// Makes a throwaway key pair in the test directory.
    fn a_real_key(at: &Path, name: &str) -> PathBuf {
        let path = at.join(name);
        let printed = super::super::readings::run(&[
            "-t".to_string(),
            KeyType::Ed25519.as_str().to_string(),
            "-C".to_string(),
            "someone@their-mac".to_string(),
            "-N".to_string(),
            String::new(),
            "-f".to_string(),
            path.display().to_string(),
        ]);
        assert!(matches!(printed, ToolAnswer::Printed(_)), "the tool made a key");
        path
    }

    #[test]
    fn a_selected_key_is_added_once() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("point");
        let path = a_real_key(&area, "elsewhere");
        let connection = a_record();

        let row = point_at_a_key(&path, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area).expect("a point");
        assert_eq!(row.fingerprint.as_ref().unwrap().read_from, ReadFrom::PrivateFile);
        assert!(row.was_default_at_entry);
        assert_eq!(key_rows::all(&connection).unwrap().len(), 1);

        // **`Keys` F4: the same key a row already lists is refused, naming
        // it**, and nothing is written a second time.
        let again = point_at_a_key(&path, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area);
        assert!(matches!(
            again,
            Err(pointing::Refused::ThisKeyIsAlreadyListed { .. })
        ));
        assert_eq!(key_rows::all(&connection).unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn an_unusable_row_takes_its_new_location_and_nothing_else_moves() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("newlocation");
        let path = a_real_key(&area, "moved");
        let connection = a_record();
        let row = point_at_a_key(&path, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area).expect("a point");
        let fingerprint_before = row.fingerprint.clone();

        // The user moves the file. The row is now unusable at its old path.
        let moved = area.join("moved_elsewhere");
        std::fs::rename(&path, &moved).expect("moved");
        std::fs::rename(
            locations::companions(&path).public_half,
            locations::companions(&moved).public_half,
        )
        .expect("its public half too");

        let mended = point_a_row_at(
            &moved,
            &Offered::ANewLocationFor(row.identifier.clone()),
            "someone@their-mac",
            &crate::keys::TheRecordItself::over(&connection),
            &TestStore::default(),
            Duration::from_secs(2),
            &area,
        )
        .expect("a mend");

        assert_eq!(mended, Mended::ItsNewLocation);
        let after = &key_rows::all(&connection).unwrap()[0];
        assert_eq!(after.path, as_recorded(&moved));
        assert_eq!(after.fingerprint, fingerprint_before, "one write, the path");
        assert_eq!(after.identifier, row.identifier);
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn a_different_key_offered_as_a_new_location_is_refused_as_not_this_key() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("notthiskey");
        let one = a_real_key(&area, "one");
        let other = a_real_key(&area, "other");
        let connection = a_record();
        let one_row =
            point_at_a_key(&one, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area).expect("a point");

        let refused = point_a_row_at(
            &other,
            &Offered::ANewLocationFor(one_row.identifier.clone()),
            "someone@their-mac",
            &crate::keys::TheRecordItself::over(&connection),
            &TestStore::default(),
            Duration::from_secs(2),
            &area,
        );
        assert_eq!(refused, Err(pointing::Refused::NotThisKey));
        assert_eq!(key_rows::all(&connection).unwrap()[0].path, as_recorded(&one));
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn a_replacement_writes_four_fields_and_keeps_the_identifier() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("replacement");
        let one = a_real_key(&area, "gone");
        let other = a_real_key(&area, "instead");
        let connection = a_record();
        let before = point_at_a_key(&one, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area).expect("a point");

        let mended = point_a_row_at(
            &other,
            &Offered::AReplacementFor(before.identifier.clone()),
            "somebody@else",
            &crate::keys::TheRecordItself::over(&connection),
            &TestStore::default(),
            Duration::from_secs(2),
            &area,
        )
        .expect("a mend");
        assert!(matches!(mended, Mended::AReplacement { .. }));

        let after = &key_rows::all(&connection).unwrap()[0];
        assert_eq!(
            after.identifier,
            before.identifier,
            "`Keys` F11: the identifier stands"
        );
        assert_eq!(after.path, as_recorded(&other));
        assert_ne!(after.fingerprint, before.fingerprint);
        assert!(!after.was_default_at_entry, "the default string has moved on");
        let _ = std::fs::remove_dir_all(&area);
    }

    /// **`Keys` W7 and W7a**, over the real files.
    #[test]
    fn copy_hands_over_the_public_half_and_refuses_a_mismatched_one() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("copy");
        let mine = a_real_key(&area, "mine");
        let other = a_real_key(&area, "other");
        let connection = a_record();
        let row = point_at_a_key(&mine, "someone@their-mac", &crate::keys::TheRecordItself::over(&connection), &area).expect("a point");

        let copied = copy_the_public_half(&row, &area);
        let contents = std::fs::read_to_string(locations::companions(&mine).public_half).unwrap();
        assert_eq!(copied, Copy::ToTheClipboard(contents));

        // **W7a: the `.pub` beside it is a different key's.** Nothing is
        // deleted and nothing is rewritten — the control is unavailable.
        std::fs::copy(
            locations::companions(&other).public_half,
            locations::companions(&mine).public_half,
        )
        .expect("the wrong public half");
        assert_eq!(
            copy_the_public_half(&row, &area),
            Copy::Unavailable(removal::WhyNot::ItIsADifferentKeysPublicHalf)
        );
        assert!(mine.exists(), "the private half is untouched");
        let _ = std::fs::remove_dir_all(&area);
    }

    /// **F-10: an act writes a diary line, and it writes it through the
    /// declaration.**
    ///
    /// No caller in this module constructed an `Act` or handed one to the
    /// service at all, so every line §12 declared was a line nothing wrote —
    /// and `Reporting a problem`'s own reason for a declaration is that a
    /// module writing nowhere satisfies its own spec and leaves a hole the
    /// Creator cannot tell from a thing that did not happen.
    ///
    /// **And what the line does not carry is checked with it**: no fingerprint,
    /// no local key identifier, no part of any value.
    #[test]
    fn pointing_at_a_key_and_removing_it_each_write_one_line_and_no_fingerprint() {
        use smoozy_reporting::lines::LineKind;

        if !there_is_a_generator() {
            return;
        }
        let area = scratch("diary");
        let path = a_real_key(&area, "kept");
        let connection = a_record();

        let service = crate::diary_service::DiaryService::open_at(area.join("diary"))
            .expect("the diary area");
        let mut declarations = smoozy_reporting::lines::Declarations::new();
        declarations.module_declares(crate::keys::THE_MODULE, smoozy_keys::diary::DECLARED.to_vec());
        let run = Identity::issue(IdentityKind::Run).expect("randomness");
        let diary = crate::diary_service::ModulesDiary {
            service: &service,
            declarations: &declarations,
            run: run.clone(),
            module: crate::keys::THE_MODULE,
        };

        let record = crate::keys::TheRecordItself::over(&connection).with_the_diary(&diary);
        let row = point_at_a_key(&path, "someone@their-mac", &record, &area).expect("a point");
        let store = TestStore::default();
        let remove = || remove_from_smoozy(&row, &record, &store, Duration::from_secs(2));
        // A failed attempt must not write a second removal line.
        connection.execute_batch("PRAGMA query_only = ON").unwrap();
        assert_eq!(remove(), Erasure::NothingDoneTheMarkWouldNotWrite);
        connection.execute_batch("PRAGMA query_only = OFF").unwrap();
        assert_eq!(remove(), Erasure::Done);

        let written: String = std::fs::read_dir(service.area())
            .expect("the diary")
            .flatten()
            .map(|entry| std::fs::read_to_string(entry.path()).expect("a segment"))
            .collect();
        let lines: Vec<&str> = written.lines().collect();
        assert_eq!(lines.len(), 2, "one line per act: {lines:?}");
        assert!(lines[0].contains("key pointed at"));
        assert!(lines[0].contains("an existing key"));
        assert!(lines[1].contains("key removed"));
        assert!(lines[1].contains("a referenced key removed"));

        // **What no line of this module's ever carries.**
        assert!(!written.contains("SHA256:"), "no fingerprint, ever");
        assert!(
            !written.contains(&row.identifier.as_text()),
            "no local key identifier"
        );
        // The run identity is the only identity a line carries.
        assert!(written.contains(&format!("{run:?}")));

        // **A module with no declaration writes nothing**, which is A7's own
        // rule and is what the service checks rather than each caller.
        let undeclared = crate::diary_service::ModulesDiary {
            service: &service,
            declarations: &smoozy_reporting::lines::Declarations::new(),
            run,
            module: crate::keys::THE_MODULE,
        };
        let refused = undeclared.write(
            &smoozy_keys::diary::Act::AKeyRemoved(smoozy_keys::diary::AKeyRemoved {
                the_path_the_row_held: path.clone(),
                name: None,
                the_erasure: None,
            })
            .line(
                Identity::issue(IdentityKind::Run).expect("randomness"),
                std::time::SystemTime::now(),
            ),
        );
        assert!(matches!(
            refused,
            crate::diary_service::Wrote::No { .. }
        ));
        let _ = LineKind::Act;
        let _ = std::fs::remove_dir_all(&area);
    }

    /// **W10: remove from Smoozy touches no file at all.**
    #[test]
    fn removal_in_the_default_folder_keeps_every_file_and_allows_a_fresh_add() {
        if !there_is_a_generator() {
            return;
        }
        let area = scratch("remove");
        let location = locations::usual_key_location(&area);
        std::fs::create_dir_all(&location).unwrap();
        let path = a_real_key(&location, "kept");
        let beside = locations::companions(&path);
        std::fs::write(&beside.certificate, b"fixture certificate").unwrap();
        let files = [&path, &beside.public_half, &beside.certificate];
        let before = files.map(|file| std::fs::read(file).unwrap());
        let connection = a_record();
        let record = crate::keys::TheRecordItself::over(&connection);
        let store = TestStore::default();
        let mut row = point_at_a_key(&path, "someone@their-mac", &record, &area).unwrap();
        row.passphrase = Some(saved_reference());
        key_rows::write(&connection, &row).unwrap();

        let erasure = remove_from_smoozy(&row, &record, &store, Duration::from_secs(2));
        assert_eq!(erasure, Erasure::Done);
        assert_eq!(store.erase_requests.into_inner(), vec![row.store_item().unwrap()]);
        assert!(key_rows::KeyRowMarks(&connection).marks().unwrap().is_empty());
        assert!(key_rows::all(&connection).unwrap().is_empty());
        for (file, contents) in files.into_iter().zip(before) {
            assert!(std::fs::read(file).unwrap() == contents, "a file changed");
        }

        let again = point_at_a_key(&path, "someone@their-mac", &record, &area).unwrap();
        assert_ne!(again.identifier, row.identifier);
        assert_eq!(again.fingerprint, row.fingerprint);
        assert!(again.passphrase.is_none());
        assert_eq!(key_rows::all(&connection).unwrap(), vec![again]);
        let _ = std::fs::remove_dir_all(&area);
    }

    fn saved_reference() -> PassphraseReference {
        PassphraseReference {
            subject: Subject::issued_by_the_local_record("test-subject"),
            owing_an_erase: false,
        }
    }

    fn saved_row(
        connection: &rusqlite::Connection,
        passphrase: Option<PassphraseReference>,
    ) -> KeyRow {
        let mut row = KeyRow::entering(
            Identity::issue(IdentityKind::LocalKey).unwrap(),
            PathBuf::from("missing"),
            None,
            None,
            false,
        )
        .unwrap();
        row.passphrase = passphrase;
        key_rows::add(connection, &row).unwrap();
        row
    }

    #[test]
    fn a_failed_store_erase_leaves_the_debt_after_the_row_goes() {
        let connection = a_record();
        let record = crate::keys::TheRecordItself::over(&connection);
        let row = saved_row(&connection, Some(saved_reference()));
        let store = TestStore { unavailable: true, ..Default::default() };
        assert_eq!(
            remove_from_smoozy(&row, &record, &store, Duration::from_secs(2)),
            Erasure::ReferenceGoneAndOwedToTheSweep(StoreFailure::StoreUnavailable)
        );
        assert!(key_rows::all(&connection).unwrap().is_empty());
        assert_eq!(
            key_rows::KeyRowMarks(&connection).marks().unwrap(),
            vec![row.store_item().unwrap()]
        );
    }

    #[test]
    fn a_failed_mark_keeps_the_row_and_never_touches_the_store() {
        let connection = a_record();
        let record = crate::keys::TheRecordItself::over(&connection);
        let row = saved_row(&connection, Some(saved_reference()));
        let store = TestStore::default();
        connection.execute_batch(
            "CREATE TEMP TRIGGER fail_mark BEFORE INSERT ON owed_erase
             BEGIN SELECT RAISE(ABORT, 'mark refused'); END;"
        ).unwrap();
        assert_eq!(
            remove_from_smoozy(&row, &record, &store, Duration::from_secs(2)),
            Erasure::NothingDoneTheMarkWouldNotWrite
        );
        assert!(store.erase_requests.borrow().is_empty());
        assert_eq!(key_rows::all(&connection).unwrap(), vec![row]);
    }

    #[test]
    fn a_stale_removal_cannot_drop_a_new_passphrase_reference() {
        let connection = a_record();
        let record = crate::keys::TheRecordItself::over(&connection);
        let row = saved_row(&connection, None);
        let mut current = row.clone();
        current.passphrase = Some(saved_reference());
        key_rows::write(&connection, &current).unwrap();
        assert_eq!(
            remove_from_smoozy(&row, &record, &TestStore::default(), Duration::from_secs(2)),
            Erasure::NothingDoneTheMarkWouldNotWrite
        );
        assert_eq!(key_rows::all(&connection).unwrap(), vec![current]);
    }
}
