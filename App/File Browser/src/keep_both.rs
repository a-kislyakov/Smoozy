//! Keep both — `File Browser` §4.3, X9, Rows 192 and 186.
//!
//! **Markers used below that belong to another document, each with the document
//! it belongs to.** `Server protocol and transfers` §12 item 12.

use std::collections::{HashMap, HashSet};

use crate::already_exists::{components, names_are_equal, AComparison, Arriving};
use crate::listing::{CompleteListing, EntryName};

/// **N4's bound, in bytes, per component.** 255 passes, 256 fails.
///
/// **These are the observed *accepted* lengths and the observed refusals are the
/// next byte up** — `One box with Blender on it` §7: *"Longest single name: 255
/// characters. 256 was refused at open"* (that tester posed the length in ASCII
/// and reported characters; Fact 29 records the unit as **bytes**), and the
/// three-seller batch's *"255 accepted, 256 refused"*, with
/// `statvfs@openssh.com` reporting `f_namemax` **255** on all three.
///
/// **§13 item 3 rides with them and is permanently unresolved**: the numbers are
/// right **for Linux**, from the kernel's own header, and they are not
/// universal — POSIX.1-2024's `<limits.h>` says *"The values in the following
/// list may be constants within an implementation or may vary from one pathname
/// to another."* **What breaks:** a rental with tighter limits refuses names
/// the pre-flight passed; the transfer then fails at open with the true
/// wording, never the machine's string. **What holds:** N4's per-file
/// containment of the failure.
pub const THE_LONGEST_ACCEPTED_COMPONENT: usize = 255;

/// **N4's bound, in bytes, over the whole path.** 4095 passes, 4096 fails.
pub const THE_LONGEST_ACCEPTED_PATH: usize = 4095;

/// Whether a landing path is inside N4's two bounds. **Both inclusive.**
pub fn is_inside_the_length_bounds(landing_path: &[u8]) -> bool {
    if landing_path.len() > THE_LONGEST_ACCEPTED_PATH {
        return false;
    }
    crate::already_exists::components(landing_path)
        .iter()
        .all(|component| component.len() <= THE_LONGEST_ACCEPTED_COMPONENT)
}

/// A name split into the part a counted suffix is appended to and the part that
/// follows it.
///
/// **X9 names *the stem* as the thing that is trimmed, and that is what settles
/// where the suffix goes**: a stem is only distinct from the rest of a name if
/// the rest is kept, so `scene.blend` becomes `scene (2).blend` rather than
/// `scene.blend (2)`. **It is a decision and it has a consequence worth
/// stating:** a `.blend` renamed the other way would stop being a `.blend` to
/// L7's version reading and to N7a's toolbar rule, which is a cost no clause
/// grants.
///
/// **The split is by bytes and by one rule**: the last `.` in a **file's** name,
/// where it is not the first byte. A folder takes the suffix at the end of its
/// whole name — a folder has no extension to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    pub stem: Vec<u8>,
    /// The dot and everything after it, or empty.
    pub rest: Vec<u8>,
}

pub fn split(name: &EntryName, is_a_folder: bool) -> Split {
    let bytes = name.as_bytes();
    if is_a_folder {
        return Split {
            stem: bytes.to_vec(),
            rest: Vec::new(),
        };
    }
    match bytes.iter().rposition(|byte| *byte == b'.') {
        Some(0) | None => Split {
            stem: bytes.to_vec(),
            rest: Vec::new(),
        },
        Some(at) => Split {
            stem: bytes[..at].to_vec(),
            rest: bytes[at..].to_vec(),
        },
    }
}

/// **X9: Keep both renames the whole arriving top-level thing, and the
/// generated name is checked like any other and backstopped like any other.**
///
/// The name is the original with a counted suffix — **the first of `name (2)`,
/// `name (3)`, … that collides with nothing in the destination listing and
/// nothing else arriving.** The check is X5's byte comparison; the length bound
/// is applied **in bytes, per component and over the whole landing path**,
/// **trimming the stem at a byte boundary** where the suffix would push a name
/// over; and **the publication is create-intended, so a generated name that
/// still lands on something — a folding filesystem, a race — is refused by X7
/// rather than written over anything.** Nothing inside a renamed folder is
/// merged, per the spec.
///
/// **The trim is in bytes because the name is bytes, and N2 is why.** N2 reads
/// source names as stored on disk and *"nothing rewrites, normalises or
/// re-encodes a name in flight"*, so a stem need not be valid in any encoding —
/// `Server protocol and transfers` §12 item 12 records *"one tool aborted an
/// entire transfer on a non-UTF-8 name"*, so such names are real here. **A
/// *character* boundary is a statement about an encoding**, and running the stem
/// through a decoder to find one either raises on the undecodable case, a
/// per-file failure this document does not owe, or substitutes replacement
/// characters, which is the re-encoding N2 forbids. **So the trim is at a byte
/// boundary in every case.** Where the stem's bytes do decode as UTF-8, the
/// boundary chosen is one that does not split a multi-byte sequence — **a
/// courtesy that costs nothing**.
///
/// `None` where no name inside the bounds can be composed at all — which is the
/// per-file failure N4 already describes, worded as the truth and never sent.
pub fn compose(
    original: &EntryName,
    is_a_folder: bool,
    destination: &[u8],
    destination_listing: &CompleteListing,
    also_arriving: &[EntryName],
) -> Option<EntryName> {
    let Split { stem, rest } = split(original, is_a_folder);

    for counter in 2..=u32::MAX {
        let suffix = format!(" ({counter})").into_bytes();
        let room = room_for_the_stem(destination, &suffix, &rest)?;
        let trimmed = trim_at_a_byte_boundary(&stem, room);

        let mut composed = trimmed;
        composed.extend_from_slice(&suffix);
        composed.extend_from_slice(&rest);
        let candidate = EntryName::from_the_machine(composed);

        // X5's byte comparison, against the destination listing and against
        // everything else arriving.
        let taken = destination_listing.holds(&candidate).is_some()
            || also_arriving
                .iter()
                .any(|other| names_are_equal(other, &candidate));
        if !taken {
            return Some(candidate);
        }
    }
    None
}

/// **Whether a name is one *Keep both* gives this thing**: the front of its own
/// name, a counted suffix, and what a copy keeps after it. **For *Resume***,
/// which reads what was picked back from the two names (X9): a request that is
/// itself a resumed one carries the new name and no word that it was renamed.
pub fn is_a_name_it_gives(original: &[u8], name: &[u8]) -> bool {
    let Some(at) = name.windows(2).rposition(|two| two == b" (") else {
        return false;
    };
    let counted = &name[at + 2..];
    let digits = counted.iter().take_while(|byte| byte.is_ascii_digit()).count();
    digits > 0
        && counted.get(digits) == Some(&b')')
        && original.starts_with(&name[..at])
        && original[at..].ends_with(&counted[digits + 1..])
}

/// **X9 over a whole request: the new name of each top-level thing that
/// collides**, chosen once, and where that puts everything beneath it. Added
/// 2026-12-22: each colliding file had been renamed by itself, and a folder
/// was merged into the one already there.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TheNewNames {
    destination: Vec<u8>,
    /// By the top-level name as it arrives. Nothing where no name inside the
    /// length bounds could be made.
    names: HashMap<Vec<u8>, Option<EntryName>>,
}

/// Where a path of the request lands once *Keep both* is applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhereItLands {
    /// Its top-level thing holds no collision, so it lands where it was going.
    WhereItWas,
    /// Under its top-level thing's new name.
    Under(Vec<u8>),
    /// No name could be made for its top-level thing.
    NoNameFits,
}

impl TheNewNames {
    /// These names, chosen already.
    pub fn of(
        destination: &[u8],
        names: impl IntoIterator<Item = (EntryName, Option<EntryName>)>,
    ) -> TheNewNames {
        TheNewNames {
            destination: destination.to_vec(),
            names: names
                .into_iter()
                .map(|(from, to)| (from.as_bytes().to_vec(), to))
                .collect(),
        }
    }

    /// **The names, chosen** against the destination folder's own listing —
    /// nothing where it could not be read, and then no name fits.
    ///
    /// `handed` is the landing paths of the units another module sends (U12):
    /// one of them colliding renames nothing.
    pub fn chosen(
        destination: &[u8],
        arriving: &[Arriving],
        comparisons: &[AComparison],
        handed: &HashSet<Vec<u8>>,
        destination_listing: Option<&CompleteListing>,
    ) -> TheNewNames {
        let mut colliding: HashSet<&[u8]> = HashSet::new();
        for one in comparisons {
            if one.what.is_a_collision() && !handed.contains(&one.landing_path) {
                colliding.extend(the_top_of(&one.landing_path, destination));
            }
        }
        // Each top-level thing once, in the order it arrives. It is a folder
        // where it arrives as one.
        let mut tops: Vec<(&EntryName, bool)> = Vec::new();
        let mut seen: HashSet<&EntryName> = HashSet::new();
        for thing in arriving {
            if let Some(top) = thing.relative.first() {
                if seen.insert(top) {
                    tops.push((top, thing.is_a_folder || thing.relative.len() > 1));
                }
            }
        }
        let mut also: Vec<EntryName> = tops.iter().map(|(top, _)| (*top).clone()).collect();
        let mut names = Vec::new();
        for (top, is_a_folder) in tops {
            if !colliding.contains(top.as_bytes()) {
                continue;
            }
            let fresh = destination_listing
                .and_then(|listing| compose(top, is_a_folder, destination, listing, &also));
            also.extend(fresh.clone());
            names.push((top.clone(), fresh));
        }
        TheNewNames::of(destination, names)
    }

    /// Whether nothing is renamed.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Where a path of the request lands now.
    pub fn where_it_lands(&self, path: &[u8]) -> WhereItLands {
        let Some(new) = the_top_of(path, &self.destination).and_then(|top| self.names.get(top)) else {
            return WhereItLands::WhereItWas;
        };
        let Some(new) = new else {
            return WhereItLands::NoNameFits;
        };
        let above = components(&self.destination).len();
        let mut landing = Vec::with_capacity(path.len() + 5);
        for (at, component) in components(path).into_iter().enumerate() {
            landing.push(b'/');
            landing.extend_from_slice(if at == above { new.as_bytes() } else { component });
        }
        WhereItLands::Under(landing)
    }
}

/// The one name a path puts directly under the destination.
fn the_top_of<'a>(path: &'a [u8], destination: &[u8]) -> Option<&'a [u8]> {
    let above = components(destination);
    let path = components(path);
    (path.len() > above.len() && path[..above.len()] == above[..]).then(|| path[above.len()])
}

/// How many bytes of stem fit, given the suffix, what follows it, and both of
/// N4's bounds. `None` where the suffix alone will not fit.
fn room_for_the_stem(destination: &[u8], suffix: &[u8], rest: &[u8]) -> Option<usize> {
    // The whole landing path is the destination, a separator, and the name.
    let before_the_name = crate::already_exists::components(destination)
        .iter()
        .map(|component| component.len() + 1)
        .sum::<usize>()
        + 1;
    let fixed = suffix.len() + rest.len();
    let by_component = THE_LONGEST_ACCEPTED_COMPONENT.checked_sub(fixed)?;
    let by_path = THE_LONGEST_ACCEPTED_PATH
        .checked_sub(before_the_name)?
        .checked_sub(fixed)?;
    Some(by_component.min(by_path))
}

/// Trim to at most `room` bytes, **at a byte boundary in every case**, and
/// where the bytes decode as UTF-8 at one that does not split a multi-byte
/// sequence.
pub fn trim_at_a_byte_boundary(stem: &[u8], room: usize) -> Vec<u8> {
    if stem.len() <= room {
        return stem.to_vec();
    }
    let mut at = room;
    if std::str::from_utf8(stem).is_ok() {
        // Walk back off a continuation byte. The courtesy, and nothing more:
        // where the stem does not decode this loop is not entered at all.
        while at > 0 && (stem[at] & 0b1100_0000) == 0b1000_0000 {
            at -= 1;
        }
    }
    stem[..at].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listing::{ApparentSize, Kind, ListedEntry};
    use std::time::SystemTime;

    fn name(bytes: &[u8]) -> EntryName {
        EntryName::from_the_machine(bytes.to_vec())
    }

    fn listing(entries: &[&[u8]]) -> CompleteListing {
        CompleteListing::of(
            entries
                .iter()
                .map(|bytes| ListedEntry {
                    name: name(bytes),
                    size: ApparentSize::of(1),
                    last_changed: None,
                    kind: Kind::File,
                })
                .collect(),
            SystemTime::UNIX_EPOCH,
            false,
        )
    }

    #[test]
    fn the_suffix_goes_on_the_stem_and_the_extension_is_kept() {
        let composed = compose(
            &name(b"scene.blend"),
            false,
            b"/dest",
            &listing(&[b"scene.blend"]),
            &[],
        )
        .unwrap();
        assert_eq!(composed.as_bytes(), b"scene (2).blend");
    }

    #[test]
    fn the_counter_walks_past_every_name_already_there_and_every_name_arriving() {
        let composed = compose(
            &name(b"scene.blend"),
            false,
            b"/dest",
            &listing(&[b"scene.blend", b"scene (2).blend"]),
            &[name(b"scene (3).blend")],
        )
        .unwrap();
        assert_eq!(composed.as_bytes(), b"scene (4).blend");
    }

    #[test]
    fn a_folder_takes_the_suffix_at_the_end_of_its_whole_name() {
        let composed = compose(
            &name(b"assets"),
            true,
            b"/dest",
            &listing(&[b"assets"]),
            &[],
        )
        .unwrap();
        assert_eq!(composed.as_bytes(), b"assets (2)");
        // And a folder whose name holds a dot keeps the whole name as the stem.
        let composed = compose(&name(b"my.assets"), true, b"/dest", &listing(&[]), &[]).unwrap();
        assert_eq!(composed.as_bytes(), b"my.assets (2)");
    }

    fn arriving(relative: &[&[u8]], is_a_folder: bool) -> Arriving {
        Arriving { relative: relative.iter().map(|one| name(one)).collect(), is_a_folder }
    }

    /// The comparisons of a walk over `/dest`, colliding where told.
    fn compared(things: &[Arriving], colliding: &[&[u8]]) -> Vec<AComparison> {
        things
            .iter()
            .map(|thing| {
                let landing_path = thing.landing_path(b"/dest");
                let what = if colliding.contains(&landing_path.as_slice()) {
                    crate::already_exists::Comparison::CollidesWithAFile
                } else {
                    crate::already_exists::Comparison::LandsFresh
                };
                AComparison { landing_path, what }
            })
            .collect()
    }

    #[test]
    fn a_folder_with_a_clash_inside_moves_whole_and_one_with_none_stays() {
        let things = vec![
            arriving(&[b"kitchen"], true),
            arriving(&[b"kitchen", b"a.png"], false),
            arriving(&[b"kitchen", b"maps", b"b.png"], false),
            arriving(&[b"props"], true),
            arriving(&[b"props", b"cup.png"], false),
            arriving(&[b"kitchen (2)"], true),
        ];
        let names = TheNewNames::chosen(
            b"/dest",
            &things,
            &compared(&things, &[b"/dest/kitchen/a.png"]),
            &HashSet::new(),
            Some(&listing(&[b"kitchen", b"props"])),
        );
        let lands = |path: &[u8]| names.where_it_lands(path);
        // **`kitchen (2)` is arriving too**, so the count goes past it.
        assert_eq!(lands(b"/dest/kitchen"), WhereItLands::Under(b"/dest/kitchen (3)".to_vec()));
        assert_eq!(lands(b"/dest/kitchen/a.png"), WhereItLands::Under(b"/dest/kitchen (3)/a.png".to_vec()));
        assert_eq!(lands(b"/dest/kitchen/maps/b.png"), WhereItLands::Under(b"/dest/kitchen (3)/maps/b.png".to_vec()));
        assert_eq!(lands(b"/dest/props/cup.png"), WhereItLands::WhereItWas);
        assert_eq!(lands(b"/dest/kitchen (2)"), WhereItLands::WhereItWas);
    }

    #[test]
    fn a_handed_unit_renames_nothing_and_an_unread_destination_gives_no_name() {
        let things = vec![arriving(&[b"kitchen"], true), arriving(&[b"kitchen", b"a.png"], false)];
        let clash = compared(&things, &[b"/dest/kitchen/a.png"]);
        let handed = HashSet::from([b"/dest/kitchen/a.png".to_vec()]);
        assert!(TheNewNames::chosen(b"/dest", &things, &clash, &handed, Some(&listing(&[b"kitchen"]))).is_empty());
        let unread = TheNewNames::chosen(b"/dest", &things, &clash, &HashSet::new(), None);
        assert_eq!(unread.where_it_lands(b"/dest/kitchen/a.png"), WhereItLands::NoNameFits);
        // At the top of the server, a path has nothing above it.
        let at_the_root = TheNewNames::of(b"/", [(name(b"a.png"), Some(name(b"a (2).png")))]);
        assert_eq!(at_the_root.where_it_lands(b"/a.png"), WhereItLands::Under(b"/a (2).png".to_vec()));
    }

    #[test]
    fn a_dotfile_has_no_extension_to_keep() {
        let split = split(&name(b".hidden"), false);
        assert_eq!(split.stem, b".hidden".to_vec());
        assert!(split.rest.is_empty());
        let split = split_of(b"noextension");
        assert_eq!(split.stem, b"noextension".to_vec());
        assert!(split.rest.is_empty());
    }

    fn split_of(bytes: &[u8]) -> Split {
        split(&name(bytes), false)
    }

    #[test]
    fn the_stem_is_trimmed_where_the_suffix_would_push_the_name_over_the_byte_bound() {
        let long = vec![b'a'; 255];
        let mut with_extension = long.clone();
        with_extension.extend_from_slice(b".png");
        // The original is already too long for a component, which is N4's own
        // per-file failure — Keep both still composes a name inside the bound.
        let composed =
            compose(&name(&with_extension), false, b"/dest", &listing(&[]), &[]).unwrap();
        assert!(composed.as_bytes().len() <= THE_LONGEST_ACCEPTED_COMPONENT);
        assert!(composed.as_bytes().ends_with(b" (2).png"));
        assert!(is_inside_the_length_bounds(&{
            let mut path = b"/dest/".to_vec();
            path.extend_from_slice(composed.as_bytes());
            path
        }));
    }

    #[test]
    fn the_trim_never_splits_a_multi_byte_sequence_in_a_name_that_decodes() {
        // Four é, eight bytes. Room for five bytes must not cut the third one
        // in half.
        let stem = "\u{e9}\u{e9}\u{e9}\u{e9}".as_bytes();
        assert_eq!(stem.len(), 8);
        let trimmed = trim_at_a_byte_boundary(stem, 5);
        assert_eq!(trimmed.len(), 4);
        assert!(std::str::from_utf8(&trimmed).is_ok());
    }

    #[test]
    fn a_stem_that_does_not_decode_is_trimmed_at_a_byte_boundary_and_never_re_encoded() {
        let stem = b"bad\xff\xfe\xff\xfename";
        let trimmed = trim_at_a_byte_boundary(stem, 5);
        // Exactly five bytes, and every one of them the original's own.
        assert_eq!(trimmed, b"bad\xff\xfe".to_vec());
        assert!(!trimmed.contains(&0xef)); // no replacement character anywhere
    }

    /// A destination of `components` folders, each 200 bytes — so every
    /// component is inside its own bound and the whole path is what bites.
    fn a_deep_destination(components: usize) -> Vec<u8> {
        let mut path = Vec::new();
        for _ in 0..components {
            path.push(b'/');
            path.extend(std::iter::repeat_n(b'd', 200));
        }
        path
    }

    #[test]
    fn a_long_destination_bites_before_the_component_bound_does() {
        // The whole landing path is bounded too, and it is the tighter of the
        // two here: twenty components of 200 bytes leaves 66 for the stem.
        let deep = a_deep_destination(20);
        let composed = compose(&name(&[b'a'; 200]), false, &deep, &listing(&[]), &[]).unwrap();
        assert!(composed.as_bytes().len() < 200);
        let mut path = deep;
        path.push(b'/');
        path.extend_from_slice(composed.as_bytes());
        assert!(is_inside_the_length_bounds(&path));
    }

    #[test]
    fn where_no_name_fits_at_all_the_answer_is_a_stated_failure_and_not_a_bad_name() {
        // A destination so long that not even the suffix and the extension fit.
        let deep = a_deep_destination(21);
        assert_eq!(
            compose(&name(b"a.png"), false, &deep, &listing(&[]), &[]),
            None
        );
    }

    #[test]
    fn the_bounds_are_inclusive_at_the_accepted_length_and_fail_at_the_next_byte() {
        let mut at_the_bound = b"/".to_vec();
        at_the_bound.extend(std::iter::repeat_n(b'a', 255));
        assert!(is_inside_the_length_bounds(&at_the_bound));

        let mut a_byte_over = b"/".to_vec();
        a_byte_over.extend(std::iter::repeat_n(b'a', 256));
        assert!(!is_inside_the_length_bounds(&a_byte_over));

        // And the whole-path bound, with every component inside its own.
        let mut whole = a_deep_destination(20);
        whole.push(b'/');
        whole.extend(std::iter::repeat_n(b'a', 4095 - whole.len()));
        assert_eq!(whole.len(), 4095);
        assert!(is_inside_the_length_bounds(&whole));
        whole.push(b'a');
        assert_eq!(whole.len(), 4096);
        assert!(!is_inside_the_length_bounds(&whole));
    }

    /// **A name *Keep both* gave is known by its shape**, a trimmed one too,
    /// and no other name is.
    #[test]
    fn a_kept_both_name_is_known_by_its_shape() {
        for (original, name, it_is) in [
            (&b"kitchen"[..], &b"kitchen (2)"[..], true),
            (b"a.blend", b"a (13).blend", true),
            (b"a long name.blend", b"a long (2).blend", true),
            (b"shot (2)", b"shot (2) (2)", true),
            (b"kitchen", b"kitchen", false),
            (b"kitchen", b"kitchen (b)", false),
            (b"kitchen", b"garden (2)", false),
            (b"a.blend", b"a (2).png", false),
            (b"b.png", b"c.png", false),
        ] {
            assert_eq!(is_a_name_it_gives(original, name), it_is, "{original:?} {name:?}");
        }
    }
}
