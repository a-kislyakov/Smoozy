//! The marker guard: a clause marker written here resolves to the clause it
//! means, and never to a different document's clause of the same name.
//!
//! **A marker with no document beside it means a clause of this crate's own
//! plan**, `Preparation/Architecture/Queue & History.md`. **Every other
//! document's marker is written with that document**, at the site, or in that
//! file's own header list of the markers in it that belong elsewhere. The same
//! short marker is defined by many plans at once, so a bare one does not fail
//! to resolve: **it resolves to a real and wrong clause, which nobody reading
//! it can tell from a right one.**
//!
//! **Where a marker is a clause of this crate's own plan *and* of the document
//! meant, the header list is not enough and the document is written out at the
//! site**, because a bare use could then mean either.
//!
//! This is the shape settled on 2026-09-04 in `App/Server Setup/` and carried
//! into `App/Keys/` and `App/Render Settings/`, taken here unchanged but for
//! the plan's name, the file count and the clause count.
//!
//! **This crate and `App/Queue & History — machine/` are one module in two
//! folders and are held to one plan**, so each carries this guard over its own
//! files. Fourteen files and half of a fifteenth moved there on 2026-09-19;
//! the guard there holds them.

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// This crate's own plan.
    const THIS_PLANS_NAME: &str = "Queue & History";

    /// **Every file of this crate, counted exactly.** See
    /// [`every_file_of_this_crate`] for why the number is here rather than a
    /// floor.
    const THE_FILE_COUNT: usize = 20;

    /// Whether a word has a clause marker's shape.
    ///
    /// **One or two letters, one or two digits, and at most two trailing
    /// lower-case letters.**
    ///
    /// **It is deliberately tighter than a capital followed by a digit**, which
    /// matches a version number inside a derived path — `Blender5` is the
    /// standing instance — and would put the attribution leg on prose rather
    /// than on a marker.
    fn looks_like_a_marker(word: &str) -> bool {
        let bytes = word.as_bytes();
        if bytes.is_empty() || !bytes[0].is_ascii_uppercase() {
            return false;
        }
        let mut at = 1;
        if at < bytes.len() && bytes[at].is_ascii_alphabetic() {
            at += 1;
        }
        let digits_from = at;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
        }
        if !(1..=2).contains(&(at - digits_from)) {
            return false;
        }
        let mut tail = 0;
        while at < bytes.len() && bytes[at].is_ascii_lowercase() && tail < 2 {
            at += 1;
            tail += 1;
        }
        at == bytes.len()
    }

    /// Every clause a plan defines, in the plan's own order.
    ///
    /// **The same reading is applied to this plan and to every other**, so a
    /// marker's document is decided one way rather than two.
    ///
    /// **It admits three shapes that a stricter reading misses, and each was
    /// found by a correct citation being called a wrong one.**
    ///
    /// - **A clause is not required to be followed by a full stop.** One plan
    ///   opens a clause with the marker, a space and a dash, and a reading that
    ///   demanded the full stop could not see it at all.
    /// - **A clause may be a row of a table.** `Servers` states its two
    ///   period-opening acts and its three connection acts that way, and a
    ///   reading that only took bold runs at the start of a line called this
    ///   crate's neighbours' correct bare citations of them faults.
    /// - **A clause may sit under a heading that carries no number.**
    ///   `State, identity and recovery` states the four rules that bind it
    ///   before anything is decided under such a heading.
    ///
    /// **A clause a checker cannot see is a clause nothing guards**, and it is
    /// worse than that: the same blindness turns a correct citation of it into
    /// a reported wrong attribution.
    fn the_clauses_defined_by(plan: &str) -> Vec<String> {
        let mut under_a_heading = false;
        let mut out = Vec::new();
        for line in plan.lines() {
            if line.starts_with("## ") || line.starts_with("### ") {
                under_a_heading = true;
            }
            if !under_a_heading {
                continue;
            }
            let mut body = line.trim();
            for opener in ["- ", "* ", "| "] {
                if let Some(rest) = body.strip_prefix(opener) {
                    body = rest;
                    break;
                }
            }
            let Some(rest) = body.strip_prefix("**") else {
                continue;
            };
            let marker: String = rest
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            // The marker is followed by its own punctuation, a space, or the
            // rest of the bold run; a bolded sentence opening with an ordinary
            // word is not one.
            let after = rest[marker.len()..].chars().next().unwrap_or(' ');
            if looks_like_a_marker(&marker) && matches!(after, '.' | ' ' | ',' | ':' | '*' | '—')
            {
                out.push(marker);
            }
        }
        out
    }

    fn the_architecture_folder() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Preparation/Architecture")
    }

    /// Every plan, by name, with the clauses it defines. **Read from the folder
    /// rather than kept here**, so a plan added later is read without anybody
    /// remembering.
    fn the_marker_dictionary() -> Vec<(String, HashSet<String>)> {
        let mut out = Vec::new();
        for entry in fs::read_dir(the_architecture_folder()).expect("the folder is readable") {
            let path = entry.expect("the entry is readable").path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("the plan has a name")
                .to_string();
            let text = fs::read_to_string(&path).expect("the plan is readable");
            out.push((name, the_clauses_defined_by(&text).into_iter().collect()));
        }
        assert!(
            out.len() > 40,
            "the Architecture documents were not found, so the dictionary would be empty"
        );
        assert!(
            out.iter().any(|(name, _)| name == THIS_PLANS_NAME),
            "this crate's own plan was not found in the dictionary"
        );
        out
    }

    /// Every `.rs` file under a folder, **however deep**, as (path, text).
    ///
    /// A directory named `target` is not walked: it holds no source of this
    /// crate's, only what a build put there.
    pub(crate) fn every_rust_file_under(folder: &Path) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(folder) else {
            return out;
        };
        for entry in entries {
            let path = entry.expect("the entry is readable").path();
            if path.is_dir() {
                if path.file_name().and_then(|s| s.to_str()) == Some("target") {
                    continue;
                }
                out.extend(every_rust_file_under(&path));
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push((
                    path.display().to_string(),
                    fs::read_to_string(&path).expect("the file is readable"),
                ));
            }
        }
        out
    }

    /// **Every `.rs` file of this module, in both its folders, as (path,
    /// text)** — the walk the source-reading guards elsewhere in this crate
    /// share, so a folder added under `src/` is read by all of them rather than
    /// silently skipped by a one-level `read_dir`. **Added 2026-09-04 with the
    /// acting half's own folder, which is exactly the case a one-level walk
    /// misses.**
    ///
    /// **Both folders since 2026-09-19**, when this module was split in two.
    /// The guards that share this walk hold a rule over the whole module — no
    /// device field composed from the ask, for one — and a walk of one folder
    /// would have gone quiet over the other. [`every_file_of_this_crate`] is
    /// this crate's own files alone, because each folder carries its own
    /// marker guard with its own exact count.
    pub(crate) fn every_source_of_this_crate() -> Vec<(String, String)> {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut out = every_rust_file_under(&here.join("src"));
        out.extend(every_rust_file_under(&here.join("../Queue & History — machine/src")));
        out
    }

    /// Every file of this crate, as (name, body, header list).
    ///
    /// **Nothing is left out** — the front matter and any integration test are
    /// read the same as the working files, because a marker written bare in
    /// any of them resolves to the wrong clause just as readily.
    ///
    /// **The walk recurses and the count is asserted exactly, and both halves
    /// of that are the point.** `Rented-server runtime` grew two sub-folders
    /// during the very step that settled this test. Under a walk that read one
    /// level with a floor rather than an exact count, every file in a new
    /// folder would have escaped the check in silence with the floor still
    /// passing. **A floor cannot fail on a file that was never read, and cannot
    /// notice one that has gone.**
    fn every_file_of_this_crate() -> Vec<(String, String, String)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = every_rust_file_under(root);
        assert_eq!(
            read.len(),
            THE_FILE_COUNT,
            "this crate's files were not all found, or one was added or removed \
             without this count moving with it"
        );
        let mut out = Vec::new();
        for (path, text) in read {
            let name = Path::new(&path)
                .file_name()
                .and_then(|s| s.to_str())
                .expect("the file has a name")
                .to_string();
            let (body, header) = split_off_the_header_list(&text);
            out.push((name, body, header));
        }
        out
    }

    /// The file's text as one run with the comment markers taken off, split
    /// into the body and **the header list of markers that belong to another
    /// document** — that list names other documents' clauses and never keeps
    /// one.
    ///
    /// **The list ends at the first empty comment line**, so a file may follow
    /// it with a note saying which markers it deliberately does not list and
    /// why. A note inside the list would put those markers straight back into
    /// it.
    ///
    /// **Every line of both halves is trimmed before it is joined, and joined
    /// with exactly one space.** A document's name broken across two comment
    /// lines otherwise reads with a double space in it, matches no plan, and
    /// turns a correct citation into an unattributed one.
    fn split_off_the_header_list(text: &str) -> (String, String) {
        let mut body = String::new();
        let mut header = String::new();
        let mut in_the_header_list = false;
        for line in text.lines() {
            let line = line.trim();
            if line.contains("Markers used") {
                in_the_header_list = true;
            }
            if in_the_header_list {
                match line
                    .strip_prefix("//!")
                    .or_else(|| line.strip_prefix("///"))
                {
                    Some(rest) if !rest.trim().is_empty() => {
                        header.push_str(rest.trim());
                        header.push(' ');
                        continue;
                    }
                    _ => in_the_header_list = false,
                }
            }
            let line = line
                .strip_prefix("///")
                .or_else(|| line.strip_prefix("//!"))
                .or_else(|| line.strip_prefix("//"))
                .unwrap_or(line);
            body.push_str(line.trim());
            body.push(' ');
        }
        (body, header)
    }

    /// The header list read **as segments rather than as one flat list**: each
    /// entry is a marker with the document whose name last opened a segment.
    ///
    /// **A header list is written as a plan's name in backticks followed by
    /// that plan's markers, then the next plan's name and its markers**, so a
    /// backticked plan name opens a segment and every marker after it belongs
    /// to that plan until the next name. **Reading the list flat is what let a
    /// wrongly attributed marker through**: the flat list forgave any bare
    /// marker in the body that appeared anywhere in it, whatever document it
    /// was filed under, and nothing ever asked whether that document defines
    /// it.
    ///
    /// A marker standing before any plan name carries `None` and is a fault of
    /// its own — the list's own heading says each marker is named with the
    /// document it belongs to.
    fn the_header_list_by_document(
        header: &str,
        plan_names: &[String],
    ) -> Vec<(Option<String>, String)> {
        let mut out = Vec::new();
        let mut current: Option<String> = None;
        let bytes = header.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] == b'`' {
                let Some(closes) = header[at + 1..].find('`').map(|found| at + 1 + found) else {
                    break;
                };
                let named = &header[at + 1..closes];
                if let Some(plan) = plan_names.iter().find(|plan| plan.as_str() == named) {
                    current = Some(plan.clone());
                }
                at = closes + 1;
                continue;
            }
            if bytes[at].is_ascii_alphanumeric() {
                let mut end = at;
                while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
                    end += 1;
                }
                let word = &header[at..end];
                if looks_like_a_marker(word) {
                    out.push((current.clone(), word.to_string()));
                }
                at = end;
                continue;
            }
            at += 1;
        }
        out
    }

    /// The document written immediately before the marker at `at`, in
    /// backticks, where that is one of the plans.
    ///
    /// **By the rule this file states, a marker with nothing backticked before
    /// it means a clause of this crate's own plan.**
    fn the_document_standing_beside(
        text: &str,
        at: usize,
        plan_names: &[String],
    ) -> Option<String> {
        let before = text[..at]
            .trim_end()
            .trim_end_matches(|c: char| "*([{\"'".contains(c))
            .trim_end();
        let inner = before.strip_suffix('`')?;
        let opens = inner.rfind('`')?;
        let named = &inner[opens + 1..];
        plan_names
            .iter()
            .find(|plan| plan.as_str() == named)
            .cloned()
    }

    /// Every marker-shaped word in `text`, with the document written beside it
    /// where one is, as (marker, that document).
    fn the_markers_in(text: &str, plan_names: &[String]) -> Vec<(String, Option<String>)> {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let starts_a_word = bytes[at].is_ascii_uppercase()
                && (at == 0 || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_'));
            if !starts_a_word {
                at += 1;
                continue;
            }
            let mut end = at;
            while end < bytes.len() && bytes[end].is_ascii_alphanumeric() {
                end += 1;
            }
            let word = &text[at..end];
            let followed_by_underscore = end < bytes.len() && bytes[end] == b'_';
            if looks_like_a_marker(word) && !followed_by_underscore {
                out.push((
                    word.to_string(),
                    the_document_standing_beside(text, at, plan_names),
                ));
            }
            at = end.max(at + 1);
        }
        out
    }

    /// **The marker rule, held rather than remembered.**
    ///
    /// About a hundred and fifty bare markers were swept out of nine crates on
    /// 2026-09-03 having survived five gate runs, and fifteen more were found
    /// on the day the first two of these tests were written. **Every earlier
    /// fix was a habit somebody had to remember at the moment the comment was
    /// typed. This is the first one that does not depend on anybody
    /// remembering.**
    ///
    /// Five things fail here, over every file of this crate.
    ///
    /// - **A bare marker belonging to another document.** A bare one is allowed
    ///   only where this plan defines it, or where the file's own header list
    ///   names it.
    /// - **A marker written with a document that does not define it.** That is
    ///   the wrongly-attributed case, and it reads exactly like a right one.
    /// - **A header list naming a marker this plan also defines.** The header
    ///   list is not enough for such a marker, because a bare use could then
    ///   mean either document and nothing could tell; the document is written
    ///   out at the site instead.
    /// - **A header list naming a marker the document it is filed under does
    ///   not define.** Without this the list is an unchecked whitelist: every
    ///   marker in it flattened into one set, and any bare marker in the body
    ///   that appeared there forgiven, whatever document it was filed under.
    /// - **A header entry filed under no document at all**, which the list's
    ///   own heading forbids.
    ///
    /// **What it cannot see, said rather than glossed, because a test that
    /// claims more than it does is worse than a narrow one.**
    ///
    /// - **The scan is line-based and compiles nothing.** A marker inside a
    ///   name with an underscore in it is skipped, and so is one reached
    ///   through a link rather than written out.
    /// - **A capital followed by a digit is not taken as a marker's shape**,
    ///   because that matches a version number inside a derived path and puts
    ///   the attribution leg on prose. [`looks_like_a_marker`] is tighter.
    /// - **A plan's name broken across two comment lines reads with a double
    ///   space** unless every line is trimmed before it is joined — and a name
    ///   with a double space in it matches no plan, so a correct citation is
    ///   called unattributed. [`split_off_the_header_list`] trims both halves.
    /// - **A bare marker-shaped word that no plan defines anywhere is not a
    ///   fault**, because it is not a marker: `MD5` has that shape and is the
    ///   name of a digest. **This leg fires on the case the class is about** —
    ///   a bare marker that resolves to a real clause of the wrong document —
    ///   and not on a stale or invented marker that resolves to nothing.
    /// - **It cannot tell a bare marker that means this plan's clause from one
    ///   that means a colliding clause of a document named earlier in the same
    ///   sentence**, which is why the third leg above forbids the header list
    ///   from standing in for writing the document out.
    /// - **It decides what a document defines by one reading applied
    ///   everywhere**, so a clause stated in a shape [`the_clauses_defined_by`]
    ///   does not catch is invisible to it in both directions.
    #[test]
    fn no_marker_stands_bare_that_is_not_this_plans_and_none_is_wrongly_attributed() {
        let dictionary = the_marker_dictionary();
        let plan_names: Vec<String> = dictionary.iter().map(|(name, _)| name.clone()).collect();
        let ours: &HashSet<String> = &dictionary
            .iter()
            .find(|(name, _)| name == THIS_PLANS_NAME)
            .expect("this crate's plan is in the dictionary")
            .1;
        let anybody_elses: HashSet<&String> = dictionary
            .iter()
            .filter(|(name, _)| name != THIS_PLANS_NAME)
            .flat_map(|(_, markers)| markers.iter())
            .collect();

        let mut faults = Vec::new();
        for (name, body, header) in every_file_of_this_crate() {
            let filed = the_header_list_by_document(&header, &plan_names);
            let in_the_header: HashSet<String> =
                filed.iter().map(|(_, marker)| marker.clone()).collect();
            for (document, marker) in &filed {
                match document {
                    None => faults.push(format!(
                        "{name}: the header list names {marker} under no document — the list \
                         names each marker with the document it belongs to"
                    )),
                    Some(document) => {
                        let defines = dictionary
                            .iter()
                            .find(|(plan, _)| plan == document)
                            .map(|(_, markers)| markers.contains(marker))
                            .unwrap_or(false);
                        if !defines {
                            faults.push(format!(
                                "{name}: the header list files {marker} under `{document}`, \
                                 which does not define it"
                            ));
                        }
                    }
                }
            }
            for ambiguous in in_the_header.intersection(ours) {
                faults.push(format!(
                    "{name}: the header list names {ambiguous}, which this plan also defines \
                     — write the document out at the site instead"
                ));
            }
            for (marker, beside) in the_markers_in(&body, &plan_names) {
                match beside {
                    Some(document) => {
                        let defines = dictionary
                            .iter()
                            .find(|(plan, _)| *plan == document)
                            .map(|(_, markers)| markers.contains(&marker))
                            .unwrap_or(false);
                        if !defines {
                            faults.push(format!(
                                "{name}: {marker} is written with `{document}`, which does \
                                 not define it"
                            ));
                        }
                    }
                    None => {
                        if !ours.contains(&marker)
                            && !in_the_header.contains(&marker)
                            && anybody_elses.contains(&marker)
                        {
                            faults.push(format!(
                                "{name}: {marker} stands bare and belongs to another document \
                                 — it resolves to a real and wrong clause"
                            ));
                        }
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }

    /// **A document's name governs the marker immediately after it and no
    /// further**, so every later marker in the same run is read as that
    /// document's and resolves to the wrong clause.
    ///
    /// Returns each run of markers that follows a backticked plan name, as
    /// (file, plan, markers in the run after the first).
    ///
    /// **A run is markers joined by nothing but separators** — a space, a
    /// comma, `and`, `or`, a dash, `to`. Anything else ends it, so a marker
    /// in the next sentence is not swept up and a bolded run that closes
    /// after the first marker is not read past.
    fn the_runs_after_a_document_name(
        text: &str,
        plan_names: &[String],
    ) -> Vec<(String, Vec<String>)> {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] != b'`' {
                at += 1;
                continue;
            }
            let Some(closes) = text[at + 1..].find('`').map(|found| at + 1 + found) else {
                break;
            };
            let named = text[at + 1..closes].to_string();
            at = closes + 1;
            if !plan_names.contains(&named) {
                continue;
            }
            // The run: marker, separator, marker, separator, … Anything that is
            // neither ends it.
            let mut run: Vec<String> = Vec::new();
            let mut rest = &text[at..];
            loop {
                let rest_trimmed = rest.trim_start_matches(' ');
                let word: String = rest_trimmed
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .collect();
                if word.is_empty() || !looks_like_a_marker(&word) {
                    break;
                }
                let mut after = &rest_trimmed[word.len()..];
                // A marker inside a name with an underscore in it is not a
                // citation, and the outer guard already skips one.
                if after.starts_with('_') {
                    break;
                }
                run.push(word);
                // A marker's own possessive is part of the citation.
                after = after.strip_prefix("'s").unwrap_or(after);
                // Exactly the separators a list of citations is written with.
                // Anything else — a full stop, a bold run closing, a word —
                // ends the run.
                let stepped = after
                    .strip_prefix(',')
                    .unwrap_or(after)
                    .trim_start_matches(' ');
                let stepped = ["and ", "or ", "to ", "– ", "- "]
                    .iter()
                    .find_map(|joiner| stepped.strip_prefix(joiner))
                    .unwrap_or(stepped);
                let separated = stepped.len() < after.len();
                if !separated {
                    break;
                }
                rest = stepped;
            }
            if run.len() > 1 {
                out.push((named, run[1..].to_vec()));
            }
        }
        out
    }

    /// **The neighbour rule, held rather than remembered: a document's name
    /// governs the marker immediately after it and lends itself to no
    /// other.**
    ///
    /// This is the class the guard above cannot see, named in its own list of
    /// limits: *"it cannot tell a bare marker that means this plan's clause
    /// from one that means a colliding clause of a document named earlier in
    /// the same sentence"*. On 2026-09-04 two citations in one crate each
    /// paired a plan's name with two markers, and in both pairs the second
    /// was one that plan does not define. The guard above forgave both: it
    /// read each second marker as bare, and a bare marker this plan defines
    /// is what it allows. The eye, meanwhile, takes the name as governing
    /// both. **No example is written out here on purpose** — a real plan's
    /// name beside a marker it does not define is the very fault this leg
    /// reports, and every leg reads this file too.
    ///
    /// **A marker in such a run that the named document does not define is a
    /// fault whatever it means**, and the fix is always the same: write the
    /// document out at the site, this plan's own name included.
    ///
    /// **What it cannot see.** A run that the named document *does* define
    /// every marker of is passed, which is right; and a marker separated from
    /// the run by anything but a plain separator is not in the run at all, so
    /// a citation spread across a clause is not reached.
    #[test]
    fn a_document_name_governs_only_the_run_it_opens_and_lends_itself_to_none() {
        let dictionary = the_marker_dictionary();
        let plan_names: Vec<String> = dictionary.iter().map(|(name, _)| name.clone()).collect();

        let mut faults = Vec::new();
        for (name, body, header) in every_file_of_this_crate() {
            for text in [&body, &header] {
                for (document, run) in the_runs_after_a_document_name(text, &plan_names) {
                    let defines = dictionary
                        .iter()
                        .find(|(plan, _)| *plan == document)
                        .map(|(_, markers)| markers.clone())
                        .unwrap_or_default();
                    for marker in run {
                        if !defines.contains(&marker) {
                            faults.push(format!(
                                "{name}: {marker} stands in a run opened by `{document}`, \
                                 which does not define it — the name governs only the marker \
                                 after it, so write this one's document out"
                            ));
                        }
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{faults:#?}");
    }

    /// **The count of clauses this plan defines, derived rather than trusted.**
    ///
    /// The scout who proposed this crate's split counted 190 distinct markers,
    /// and the builder derived 190 again before writing a line — 193
    /// clause-opening lines, because three bullets open with a bolded marker
    /// of a clause defined once: B3a's *B5 and B6 are untouched*, C2a's *C2
    /// does not move*, and N16's *D5 permits it in its own words*. This
    /// derives the number by the same reading the guard above applies to
    /// every plan, and it fails where the two disagree — so a clause added to
    /// the plan moves this number rather than a note somewhere going stale.
    ///
    /// **190 until 2026-09-05, when the code's Round 1 carried three clauses
    /// up into the plan**: L23, the clear's own machine-side act record; L24,
    /// the same record for a reorder and a block move; and D14, reconciliation
    /// finishing an outstanding one before the admission point may start
    /// anything.
    ///
    /// **195 from 2026-10-11**, when the plan pass on the Creator's ruling that
    /// a job needing the newer driver is held back gained **H12** — what such a
    /// job's entry says and does — and **N23** — the mark it carries where its
    /// swap missed the bar. The figure moved for held-job piece A on
    /// 2026-10-12, which built N23's field (`record`'s
    /// `TheDriverWasBelowTheBar`, record version 42 on the desk) and H12's
    /// line, release and live-set halves (in `Server Setup` R1c's desk code).
    /// **Nothing of either is owed since held-job piece B, 2026-10-12**: H12's
    /// entry is drawn by the desk's queue surface, and N23's mark is
    /// `record`'s `AMark::TheDriverWasBelowTheBar`, which the history entry
    /// draws.
    ///
    /// **196 from 2026-10-23**, when the seventeenth notes' design pass gave
    /// the plan **P5a** — a first-frame job keeps its purpose and its pair in
    /// the job records. **Built** by piece 2 again: record version 47 keeps
    /// purpose, exact frame and pair/range metadata on the desktop job records.
    ///
    /// **198 from 2026-10-24**, when the eighteenth notes' design pass gave
    /// the plan **P5b** — the frame text the user typed kept in the local job
    /// record and drawn as stored (ruling 6, note 8) — and **X6b** — clearing
    /// the history of removed servers, reaching no machine (ruling 10, note
    /// 13). **Both are built since that work's piece 7, 2026-10-25**: P5b's
    /// text is written at submission under the desk's record version 51
    /// (`typed_frames`) and drawn on Queue's and History's entries and the
    /// waiting first-frame question, and *Submit again* hands it to the page;
    /// X6b is `deletion`'s `ClearingScope::TheServersNoLongerInSmoozy` and
    /// `the_removed_servers_boxs_groups`, which the desk's History draws under
    /// its *Removed servers* group and box.
    ///
    /// **199 from 2026-10-27**, when the nineteenth notes' design pass gave
    /// the plan **X1a** — a first-frame pair drawn as one History entry is
    /// deleted as one, X1 over each of its two records, and a check a live job
    /// depends on is not deleted alone (note 7). **Built** by note 7's build
    /// the same day: the desk's History deletes a pair's two records together
    /// and reaches a check whose full range is still live by no delete and no
    /// clearing.
    /// **200 from 2026-11-04**: R6a carries simulation progress before rendering.
    /// **201 from 2026-11-09**: **L19a** — stopping a first-frame check stops
    /// its pair, L13's machinery scoped to the pair (the Creator's
    /// twenty-eighth notes, note 16). **Built** by that note's piece 8: the
    /// machine answers the pair's two requests, and the desk and the phone
    /// send them. The test's name keeps its old number.
    /// **202 from 2026-11-10**: **D14a** — three acts written in more than one
    /// step are finished from the records they left, and a cancel reads the
    /// operation records first (the Fable review's first sitting). **Built**
    /// by that sitting, in the program a rented machine runs.
    /// **203 from 2026-11-14**: **C10a** — a job the server never took, its
    /// provisional record removed at a connection, is drawn as C10's
    /// not-submitted row, *Smoozy closed while sending it.* (the Rough what-if
    /// answers, share 1, question 42; commit `978bf36bc`). **Built** by that
    /// share on the desk: `submitting`'s `a_submission_was_found_never_taken`,
    /// called from `servers::the_machines_work`. That share did not run this
    /// crate, so the count was moved by the leftovers sitting.
    /// **204 from 2026-11-14, the same sitting**: **H7a** — a *yes* to a
    /// first-frame check held because it writes nothing releases the range
    /// behind it (the Rough what-if answers' leftovers, 459). **Built** there,
    /// in the program a rented machine runs (`the_range_goes_with_its_check`).
    /// **205 from 2026-11-29**: **C11a** — History's filter narrows which
    /// entries the list draws, at the draw, and the count and the clearings
    /// keep the whole list (want 10 of the product review). **Built** in the
    /// desktop application (`surface::the_history`); nothing in this crate
    /// moved.
    /// **207 from 2026-11-30**: **L25** and **L26** — a server's queue paused
    /// by one machine-level state that stops the admission point's take from
    /// the line, and the two commands that pause and resume it (want 9 of the
    /// product review). **Built** in the program a rented machine runs, the
    /// desktop's Queue and `idle`'s W1 here.
    #[test]
    fn the_plan_defines_two_hundred_distinct_clauses() {
        let plan =
            fs::read_to_string(the_architecture_folder().join(format!("{THIS_PLANS_NAME}.md")))
                .expect("the plan is readable");
        let defined: HashSet<String> = the_clauses_defined_by(&plan).into_iter().collect();
        assert_eq!(defined.len(), 207, "{:?}", {
            let mut sorted: Vec<&String> = defined.iter().collect();
            sorted.sort();
            sorted
        });
    }
}
