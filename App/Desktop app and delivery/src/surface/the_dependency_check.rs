//! **The dependency check — the twin of the render settings panel.**
//!
//! The page half is `web/the-dependency-check.js`, and it draws inside piece
//! 5's panel-over-a-server mechanism: **the contract at the head of
//! `web/a-server.js` is what this piece obeys**, and nothing here builds a panel
//! of its own.
//!
//! **This file is the surface and not the deciding.** What a row's state is and
//! the action that fits it, the qualifiers a located answer carries, the order a
//! group's rows sit in, what a reading that gave nothing is, which endings a
//! sitting can have and what the live-job warning says are all another module's:
//! `App/Dependency Upload & Remap/`, `App/Render Settings/` for the four read
//! endings, and `src/surface/files.rs` for the browser's own live-job warning.
//! **Nothing here re-decides any of them.**
//!
//! ## What this piece draws, cited the way the runner ruled on 2026-09-12
//!
//! **The Design document and the heading**, and **the mockup state names**.
//! `Preparation/Design/Dependency Upload & Remap.md` carries no clause marker, so
//! the headings are the citation:
//!
//! - `Design/Dependency Upload & Remap § Where it sits` — a panel over the
//!   server, collapsing to a strip that shows the summary sentence.
//! - `§ Above the rows` — the summary sentence first under the title, the
//!   search's progress with its Stop, a folder that could not be read named
//!   in Settings' own words, and *Search folders…*.
//! - `§ A row`, `§ The seven states`, `§ How the rows are grouped and sorted`,
//!   `§ When more than one reference points at one thing`, `§ Acting on many
//!   rows`, `§ A guess the user rejected` — the rows, named once, in their
//!   groups, chosen the way a file manager chooses them.
//! - `§ Along the bottom` — the upload control alone.
//!
//! **Rebuilt 2026-10-18 for the dependency check's fresh look** (approved by
//! the Creator that day, both decisions yes; the account is `Audits/Build/
//! Step 10c/The dependency check rebuilt, with W1 — what landed.md`): the
//! row names the file once, with its notes in a fixed order; the seven
//! groups in the new order and names, two folded; no checkbox; the summary
//! sentence on the panel and the strip; a foot of one button; choosing rows
//! by click, Shift-click and Cmd-click.
//! - `§ This panel's own overwrite warning` — replace or stop, and the folder
//!   reading.
//! - `§ When the file could not be read at all` — the four endings, no rows.
//! - `§ When the connection drops mid-check` — the band, and the three acts
//!   that need the server made unavailable.
//! - `§ While it is still reading below a linked file` — the header's own line,
//!   and *Reading the file…* there while the file itself is read, with nothing
//!   under the header (the Creator's note 8 on the test copy).
//! - `§ The search folders on this panel` — the folders line, with the
//!   folders named and *Check again* on it wherever a check ran; where none
//!   of the file is held, no folders line, only *File not checked yet* and one
//!   *Check dependencies* (the Creator's thirteenth notes, note 2); and the
//!   add box,
//!   which *Add* closes before the panel says once what the folder found
//!   (the Creator's note 5 on 0.1.8, the account `Audits/Build/Step 10c/The
//!   Creator's notes on 0.1.8, piece 3 — what landed.md`).
//! - `§ What this document left open, and how it was answered` — the
//!   statements above the rows.
//! - `Design/Whole app § Panels over a server` and `§ The failure shape` —
//!   piece 5's frame and the one shape, obeyed and not re-decided.
//!
//! **The mockup states this piece draws** are [`THE_STATES_THIS_PIECE_DRAWS`],
//! read out of `Preparation/Design/Mockup/Smoozy.html`'s own state list by a
//! test below. The account is `Audits/Build/Step 10a/Piece 9 — what landed.md`.
//!
//! ## What happens, said plainly — from step 10c's dependency wave piece 5
//!
//! - **Opening the check runs one.** [`the_check_is_started`] gathers what a
//!   sitting starts from and hands it to `crate::checking_a_file`, which reads
//!   each `.blend` through the machine's own worker, looks for every reference
//!   on the user's computer, writes each reading's findings through the
//!   record's keeper as it lands, and writes the check standing at the end.
//!   The page is told each time there is something new to draw. **What stops a
//!   check before anything is asked of the machine** — no live connection, no
//!   placement, no Blender to read with — is answered at once, and a root that
//!   gave nothing lands one of the four endings in [`the_check_gave_nothing`],
//!   which hands it to the diary.
//! - **What runs in the run's memory alone**: choosing rows (and the row a
//!   Shift-click runs from), the search's Stop
//!   (which also tells a running sitting to stop), and the cross on a failure.
//!   The selection is run-held by the plan's own footing (`Dependency Upload &
//!   Remap` F22), the search's per-folder outcome is run-held by decision
//!   (`Dependency Upload & Remap` F7), and a cleared failure changes nothing a
//!   record holds.
//! - **Every decision about the user's own computer is saved** — Locate…,
//!   ignore (the spec's *set aside*), restore, accept, use it, undo a guess, choose a folder, undo the
//!   shift, a search folder added — through `crate::checking_a_file`, one save
//!   per row, with the application's lock taken before the run's.
//! - **The acts that send something to the server send it** — *Upload*, a
//!   row's *Try again*, the overwrite box's *Replace* and a row's *Verify* —
//!   through `crate::the_found_files_sent`, off the drawing thread, since step
//!   10c's dependency wave piece 6. **The upload is taken here and then
//!   Transfers is shown**, where its request is. A row reads *already on the
//!   server* where this module's own placement record says so; see that
//!   file's head. **Admin access is offered nowhere** (`File Browser` P6a).
//!
//! ## The way in
//!
//! **A check is of a file, and the way in is `theCheckIsOpenedOn(server,
//! file)`** in `web/the-dependency-check.js`, with the file's exact bytes
//! (`File Browser` L1a). **`theCheckIsShownOn(server, file)` is the second way
//! in**: it opens the panel on the rows already there and starts nothing, which
//! is what the band's *Open the check* is, and Transfers' since the Creator's
//! note 8 on the test copy. `web/render-settings.js`'s band
//! hands it the file those settings are of, and `web/files.js`'s *Check
//! dependencies…* menu item and toolbar control hand it the chosen row's path —
//! closed on 2026-09-13, and a test in each of those two files' halves fails if
//! either goes back to the bare panel. A panel opened with no file still says
//! exactly that rather than guessing which file was meant.
//!
//! ## How a clause marker is written in this file
//!
//! A marker with no document beside it means a clause of this crate's own plan,
//! `Preparation/Architecture/Desktop app and delivery.md`. **Every marker of
//! another document is written with that document at the site.** This module's
//! plan and this crate's collide on many letters, so no header list is used.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock};

use tauri::Manager;

use smoozy_dependencies::bytes::{MachineLocation, RecordedLocation, StoredLocation};
use smoozy_dependencies::landing::TheWayLookedUp;
use smoozy_dependencies::check::{compare_recorded, Attribution, Kind, LinkedItemStatement, Row, WhichColourName};
use smoozy_dependencies::record::{HoldingFile, HowResolved, LocatedAnswer, ResolvedTo, ShiftKey};
use smoozy_dependencies::search::{Outstanding, WantedShape};
use smoozy_dependencies::rows::{the_qualifiers_of, Action, Qualifier, RowState};
use smoozy_dependencies::search::FolderVerdict;
use smoozy_dependencies::standing::{CheckStanding, Completion};
use smoozy_server_protocol::transfers::SourceReading;
use smoozy_file_browser::warnings::AJobNamed;
use smoozy_render_settings::endings::Ending;
use smoozy_render_settings::file_half::{version_text, BlenderIdentity};
use smoozy_state::identities::{Identity, IdentityKind};

use crate::events::{Event, Said, Subject, TheOneQueue};
use crate::surface::files::{the_live_job_warning, TheLiveJobWarning, Words};
use crate::surface::servers::{AControl, Words as AStripsWords};
use crate::typography::{Prose, Verbatim};

// ════════════════════════════════════════════════════════════════════════════
// The names this piece and its page agree on
// ════════════════════════════════════════════════════════════════════════════

/// **The panel key, and it is the drawing's own.** The same string
/// `src/surface/a_server.rs` holds; importing it rather than typing it is what
/// that piece's contract asks for.
pub const THE_DEPENDENCY_CHECK: &str = crate::surface::a_server::THE_DEPENDENCY_CHECK;

/// **The one sentence, the same in the check and in Transfers** —
/// `Design/Dependency Upload & Remap § Above the rows` and `Design/Transfers §
/// The dependency check's own transfers`, 2026-11-09 (the twenty-eighth notes,
/// note 11). Transfers reads it from here, so the two cannot differ.
pub const LINKED_FILES_GO_FIRST: &str = words::LINKED_FILES_GO_FIRST;

/// **The kind, declared beside the service that posts it.**
/// `web/the-dependency-check.js` names the same string.
pub const AN_ACT_ON_THIS_PANEL: &str = "the-dependency-check:an-act";

/// **The eighteen mockup states this piece draws**, exactly as
/// `Preparation/Design/Mockup/Smoozy.html`'s own `<select id="state">` names
/// them — the `chk-` options of its *A server* group. **The runner ruled on
/// 2026-09-12 that the mockup state names are what this half is counted by**,
/// and [`tests::the_eighteen_states_are_the_drawings_own`] reads the drawing.
/// *(Nine until the plan pass for the Creator's notes on 0.1.8 drew `chk-added`
/// and `chk-folders`; eleven until the drawing pass for the Creator's notes on
/// the test copy drew `chk-reading`; twelve until the dependency check's fresh
/// look drew `chk-clean` and `chk-sel`, 2026-10-18; fourteen until the drawing
/// pass for the Creator's thirteenth notes drew `chk-none`, the same day;
/// fifteen until the drawing pass for their fourteenth notes drew
/// `chk-nosearch`, the same day; sixteen until the eighteenth notes' design
/// pass drew `chk-sending`, 2026-10-24 — a row already uploading reads
/// *Uploading* and the foot counts only the rest. **Built 2026-10-25 by that
/// work's piece 3**, which reads this run's sends per file into the rows and
/// the foot, `Dependency Upload & Remap` A9a.)*
///
/// *Twenty-two from 2026-11-09, when the twenty-eighth notes' piece 11 drew
/// `chk-linked`, the check before the press with linked files to upload first,
/// and redrew `chk-sending` as the upload reading them (note 11).*
///
/// *Twenty-five from 2026-11-13, when the test copy's notes, second round,
/// drew `chk-addedrun` (note 14) and `chk-fileup` (note 17).*
///
/// *Twenty-four from 2026-11-17, when the Creator's note 7 on the 0.4.0 test
/// copy dropped `chk-wasdep`, the *Uploaded before as a dependency* line.*
///
/// *Twenty-six from 2026-11-28, when the Creator's note 1 on the Mac test copy
/// drew the tabs: `chk-tabs`, three files, two of the same name, and
/// `chk-tabsmore`, ten, five behind *5 more*.*
///
/// *Twenty-seven from 2026-11-30, when wants 7 and 8 of the product review
/// drew `chk-space`, the pre-flight *may not fit* warning.*
pub const THE_STATES_THIS_PIECE_DRAWS: [&str; 27] = [
    "chk-macos", // Design: the slow local read asks the user to look for the macOS prompt.
    "chk-walk",
    "chk-addedrun",
    "chk-fileup",
    "chk-unchecked",
    "chk-linked",
    "chk-unsetup",
    "chk-clean",
    "chk-sel",
    "chk-cut",
    "chk-unread",
    "chk-unsrv",
    "chk-unpart",
    "chk-unstop",
    "chk-many",
    "chk-over",
    "chk-overset",
    "chk-space",
    "chk-added",
    "chk-folders",
    "chk-reading",
    "chk-none",
    "chk-nosearch",
    "chk-onserver",
    "chk-sending",
    "chk-tabs",
    "chk-tabsmore",
];

// ════════════════════════════════════════════════════════════════════════════
// Every word the user reads
// ════════════════════════════════════════════════════════════════════════════

mod words {
    // The header. `§ Where it sits`, and `§ While it is still reading below a
    // linked file`.
    /// The panel's title as the drawing writes it — *Dependencies —
    /// kitchen_v14.blend* — the words with the dash, then the file's name as a
    /// value. The render settings panel's title is built the same way
    /// (must-do 17).
    pub const DEPENDENCIES: &str = "Dependencies —";
    pub const READ_WITH_BLENDER: &str = "Checked with Blender";
    pub const LINKED_FILES: &str = "linked files";
    pub const LINKED_FILE: &str = "linked file";
    /// **The linked `.blend` being read on the server, named** —
    /// *Reading set.blend on the server*. It read *Reading files linked from
    /// set.blend — progress unknown*, which said the files it links were read
    /// (`§ Round 5 on the 0.4.0 test copy`, the Creator's note 3, round 5).
    pub const STILL_READING_BELOW: &str = "Reading";
    pub const ON_THE_SERVER: &str = "on the server";
    /// **While the file itself is read**, in place of the reading line —
    /// that section's closing paragraph, the Creator's note 8 on the test
    /// copy.
    pub const READING_THE_FILE: &str = "Reading the file…";
    /// **While the walk over a reading's files runs**, in place of either line
    /// above, with *Stop* beside it — that section, 2026-11-04.
    pub const CHECKING_FILES_ON_THE_SERVER: &str = "Checking files on the server:";
    /// **The header's line while a check runs and no other line says what it
    /// is doing** — the remap of the linked files on the server, say. Render
    /// Settings' own words for the same moment. The twenty-eighth notes, piece
    /// 12.
    pub const CHECKING_DEPENDENCIES: &str = "Checking dependencies…";
    /// **From the press of *Stop* until the check has ended** —
    /// `Design/Dependency Upload & Remap § Stop, pressed` (2026-11-16, the
    /// Creator's note 10 on 0.4.0).
    pub const STOPPING: &str = "Stopping…";
    pub const HEADER_CHECKING: &str = "Checking…";
    pub const HEADER_UPLOADING: &str = "Uploading…";
    pub const HEADER_NOT_CHECKED: &str = "Not checked";
    pub const HEADER_COMPLETE: &str = "Check complete";
    pub const HEADER_NEEDS_ATTENTION: &str = "Needs attention";
    pub const HEADER_STOPPED: &str = "Stopped";
    pub const REVEAL_MISSING: &str = "File no longer on the server.";
    pub const REVEAL_UNAVAILABLE: &str = "Could not open this file in Files.";
    pub const A_CHECK_IS_ALREADY_RUNNING: &str = "A dependency check is already running.";
    // **`§ Tabs`, 2026-11-28 (the Creator's note 1 on the Mac test copy):
    // the tab row.** *N more*, the count before it as a value. The × on a
    // tab is the window's own *Close*. *(The way back's words — what another
    // file on this server is doing — went with its line.)*
    pub const MORE_TABS: &str = "more";
    pub const CLOSE: &str = crate::surface::the_machines_own_words::CLOSE;
    pub const MACOS_MAY_BE_ASKING: &str = "macOS may be asking for access to";
    pub const LOOK_FOR_ITS_QUESTION: &str = ". Look for its prompt.";

    // `Dependency Upload & Remap`, *Colour spaces and image sequences*: the
    // files a sequence needs that its folder does not hold. *(The linked-item,
    // bake-folder and colour-name statements became lines of *Notes* on
    // 2026-11-23, round 5 on the 0.4.0 test copy; their words are there.)*
    pub const FILE_MISSING: &str = "file missing:";
    pub const FILES_MISSING: &str = "files missing:";
    pub const MORE_AT_THE_END: &str = "more.";
    // **`§ Round 5 on the 0.4.0 test copy`, the lines above the rows** (the
    // Creator's ruling 6, round 5), and the folded *Notes* group, one line
    // per kind. **The search folders that could not be read are said in red
    // on the folders bar where files are missing** (`§ Tabs`, the second
    // pass, 2026-11-28); *7 missing. Locate them or add a search folder.*
    // went then, since every missing row has *Locate…*.
    pub const SEARCH_FOLDERS_COULD_NOT_BE_READ_HINT: &str = "search folders could not be read; is a drive disconnected?";
    pub const SEARCH_FOLDER_COULD_NOT_BE_READ_HINT: &str = "search folder could not be read; is a drive disconnected?";
    pub const NOTES: &str = "Notes";
    pub const SEARCH_FOLDERS_COULD_NOT_BE_READ: &str = "search folders could not be read.";
    pub const SEARCH_FOLDER_COULD_NOT_BE_READ: &str = "search folder could not be read.";
    pub const BAKE_FOLDERS_NOT_RESOLVED: &str = "bake folders can't be resolved. They may be packed in the .blend.";
    pub const BAKE_FOLDER_NOT_RESOLVED: &str = "bake folder can't be resolved. It may be packed in the .blend.";
    pub const THIS_SERVERS_BLENDER_LACKS: &str = "This server's Blender lacks";
    pub const COLOUR_NAMES_IT_LACKS: &str = "colour names. It will use its defaults.";
    pub const COLOUR_NAME_IT_LACKS: &str = "colour name. It will use its default.";
    pub const COLOUR_SPACE: &str = "Colour space";
    pub const VIEW_TRANSFORM: &str = "View transform";
    pub const DISPLAY: &str = "Display";
    pub const LINKED_FILES_MISS_DATA: &str =
        "linked files are here, but data linked from them is missing. Blender does not say which.";
    pub const LINKED_FILE_MISSES_DATA: &str =
        "linked file is here, but data linked from it is missing. Blender does not say which.";
    pub const IN: &str = "in";
    // **`§ A check that has finished`** (the Creator's ruling 4, round 5): when
    // the check ran, and whether the server changed since — on the header's
    // one *Checked* line since 2026-11-28 (`§ Tabs`, the second pass):
    // *Checked at 14:02 with Blender 5.2.3*.
    pub const CHECKED_AT: &str = "Checked at";
    pub const WITH_BLENDER: &str = "with Blender";
    pub const CHANGED_ON_THE_SERVER_SINCE: &str = "Changed on the server since this check.";
    pub const THE_CONNECTION_DROPPED: &str = "Connection lost.";
    pub const THERE_MAY_BE_MORE: &str = "Check incomplete.";
    // **`§ When the connection drops mid-check`, 2026-11-28: the server's
    // connection, whatever the check's own state** (the Creator's note 10 on
    // the Mac test copy). *Reconnecting…* is the server row's and Transfers'
    // word for the same fact.
    pub const RECONNECTING: &str = crate::surface::transfers::words::RECONNECTING;
    pub const NOT_CONNECTED: &str = "Not connected.";
    pub const HEADER_NOT_CONNECTED: &str = "Not connected";
    pub const UPLOAD_INCOMPLETE: &str = "Upload incomplete.";
    // `§ The search folders on this panel`: the folders line names them, three
    // then how many more, and *Check again* sits on it. The Creator's note 5 on
    // 0.1.8.
    pub const SEARCHED: &str = "Searched";
    pub const AND: &str = "and";
    pub const MORE_FOLDERS: &str = "more.";
    pub const YOUR_SEARCH_FOLDERS_CHANGED: &str = "Search folders changed since this search.";
    // **A searched folder's link, where the computer's file manager would not
    // open it** — worded as a job's downloaded files say it where they cannot
    // be opened (`Download` H8; the Creator's note 5 on the test copy). *Step
    // 13's words sweep took Smoozy's name off this copy and off Transfers'
    // own, a separate literal with the same words.*
    pub const COULD_NOT_OPEN_THE_FOLDER: &str = "Could not open this folder.";
    // What *Add* says once, in front of the statements.
    pub const ADDED: &str = "Added";
    pub const FOUND_AND_MORE: &str = "found,";
    pub const FOUND_AND_NO_MORE: &str = "found.";
    pub const STILL_MISSING: &str = "still missing.";
    pub const NOTHING_MORE_WAS_FOUND: &str = "Nothing more found.";
    pub const FULL_STOP: &str = ".";
    pub const COMMA: &str = ",";

    // `§ The seven states` — several failing for one reason, said once.
    pub const THESE_FILES_COULD_NOT_BE_WRITTEN: &str =
        "Could not upload these files.";
    pub const NO_PERMISSION_THERE: &str = "Permission denied.";
    pub const WHAT_THE_SERVER_SAID: &str = "What the server said";
    pub const FILES: &str = "Files";
    pub const FOLDER: &str = "Folder";

    // `§ Above the rows`. *Could not be read* is `Design/Settings § Search
    // folders`' own word for that state, and this panel names it in those words.
    pub const SEARCHING_YOUR_FOLDERS: &str = "Searching your folders —";
    pub const OF: &str = "of";
    pub const DONE: &str = "done";
    pub const STOP: &str = "Stop";
    pub const SEARCH_FOLDERS: &str = "Search folders…";

    // `§ Acting on many rows` — the bar, once two or more rows are chosen:
    // *20 selected · Accept 3 · Choose a folder… · Ignore · Reject match*.
    // The dependency check's fresh look, decision 2.
    pub const SELECTED: &str = "selected";
    pub const ACCEPT: &str = "Accept";
    pub const CHOOSE_A_FOLDER: &str = "Choose a folder…";
    pub const IGNORE: &str = "Ignore";
    pub const UNDO_SMOOZYS_GUESS: &str = "Reject match";

    // `§ Above the rows` — a shift, stated once at the top, in one sentence
    // counting files: *12 more files under /work were found under /Archive.*,
    // or *No other missing files under /work were found under /Archive.* with
    // no undo. The Creator's twenty-eighth notes, note 15. *(Until then:*
    // Files recorded under … were found under … . N rows resolved.*)*
    pub const MORE_FILES_UNDER: &str = "more files under";
    pub const MORE_FILE_UNDER: &str = "more file under";
    pub const WERE_FOUND_UNDER: &str = "were found under";
    pub const WAS_FOUND_UNDER: &str = "was found under";
    pub const NO_OTHER_MISSING_FILES_UNDER: &str = "No other missing files under";
    pub const UNDO_THIS_CHANGE: &str = "Undo this change";

    // `§ When the file could not be read at all` — the four endings, worded for
    // a check. Only the one that knows what to do next carries a second
    // sentence.
    pub const THIS_BLENDER_COULD_NOT_OPEN: &str = "This Blender could not open this file.";
    pub const PICK_A_DIFFERENT_BLENDER: &str =
        "Pick another Blender in Render settings, or upload the file’s whole folder, then check again.";
    pub const COULD_NOT_REACH_THE_SERVER: &str = "Could not reach the server.";
    pub const THE_READ_DID_NOT_FINISH: &str = "Reading the file did not finish.";
    /// **`§ When the file could not be read at all`, 2026-11-04: the server took
    /// no reading and this server's setup stands stopped.**
    pub const SETUP_STOPPED: &str = "Setup stopped.";
    pub const FINISH_SETUP_THEN_CHECK_AGAIN: &str = "Finish setup, then check again.";
    pub const SET_UP_AGAIN: &str = "Set up again";
    pub const THE_CHECK_WAS_STOPPED: &str = "Check stopped.";
    pub const BLENDER: &str = "Blender";
    pub const SERVER: &str = "Server";
    pub const CHECK_AGAIN: &str = "Check again";
    /// **Where no check of the file has run since Smoozy was opened**, the
    /// one button under *File not checked yet*: the check's own name, with no
    /// ellipsis, since it starts the check where it stands — `§ The search
    /// folders on this panel`, the Creator's thirteenth notes, note 2.
    pub const CHECK_DEPENDENCIES: &str = "Check dependencies";
    pub const BLENDER_OUTPUT: &str = "Blender output";
    pub const NOTHING_WAS_READ: &str =
        "File not checked yet. Dependencies unknown.";

    // `§ A row`, rewritten 2026-10-18 for the dependency check's fresh look
    // (approved by the Creator that day, both decisions yes): the name, then
    // its kind; one location; notes in a fixed order; the size; at most one
    // visible action; ⋯. No column headings and no checkbox.
    pub const MORE: &str = "More";
    /// Between a kind and how many files a set stands for — *Cache · 340
    /// files* — and between the parts of the summary sentence. Punctuation.
    pub const BETWEEN: &str = "·";
    pub const FILES_WORD: &str = "files";
    pub const FILE_WORD: &str = "file";
    // The kinds, in the industry's own words (Rule 9). *Image*, *Linked
    // .blend*, *Font*, *Cache* and *Sequence* are the Design document's own;
    // the rest are this builder's, one per kind the reading names.
    pub const LINKED_BLEND: &str = "Linked .blend";
    pub const IMAGE: &str = "Image";
    pub const SEQUENCE: &str = "Sequence";
    pub const MOVIE_CLIP: &str = "Movie clip";
    pub const SOUND: &str = "Sound";
    pub const FONT: &str = "Font";
    pub const VOLUME: &str = "Volume";
    pub const CACHE: &str = "Cache";
    pub const TEXT: &str = "Text";
    pub const OSL_SCRIPT: &str = "OSL script";
    pub const IES_PROFILE: &str = "IES profile";
    pub const DISPLACEMENT: &str = "Displacement";
    pub const BAKE: &str = "Bake";
    pub const STRIP: &str = "Strip";
    pub const PROXY: &str = "Proxy";
    pub const BRUSH_ICON: &str = "Brush icon";
    pub const IMPORTED_FILE: &str = "Imported file";
    pub const A_FILE: &str = "File";
    /// The one location where nothing was found: *The file says:* and the
    /// folder as the `.blend` writes it.
    pub const THE_FILE_SAYS: &str = "The file says:";

    // `§ A row`'s notes, in their fixed order.
    // 1. A change since the check ran, in the new state's colour.
    pub const FILE_NO_LONGER_FOUND: &str = "File no longer found";
    pub const READY_TO_UPLOAD: &str = "Ready to upload";
    // 2. A failure's own reason, in red.
    pub const UPLOAD_FAILED_NO_PERMISSION: &str = "Upload failed: permission denied";
    // **Scout 3.14, 2026-11-11**: *remap* is Smoozy's own word.
    pub const COULD_NOT_UPDATE_ITS_FILE_PATHS: &str = "Uploaded, but its file paths on the server could not be updated";
    /// **Not a failure, in the waiting colour** — `Dependency Upload & Remap`
    /// M14a of 2026-11-07, the build runner's ruling 2 on the demo's faults 6
    /// and 8.
    pub const THE_REMAP_WAITS_FOR_ITS_LINKED_FILES: &str = "Uploaded; its file paths update once its linked files are uploaded.";
    pub const COULD_NOT_OPEN_IT_TO_REMAP: &str = "Uploaded, but Blender could not open it to update its file paths";
    pub const UPLOAD_FAILED_THE_PATH_IS_TOO_LONG: &str = "Upload failed: path too long for the server";
    pub const UPLOAD_FAILED: &str = "Upload failed";
    /// Transfers' own sentence for the same file, not a second one.
    pub const COULD_NOT_READ_ON_YOUR_COMPUTER: &str =
        crate::surface::transfers::words::COULD_NOT_READ_ON_YOUR_COMPUTER;
    // 3. How it was found, where that is not where the file says.
    pub const FOUND_THROUGH_SEARCH_FOLDER: &str = "Found in search folder";
    pub const MATCHES_IN: &str = "matches in";
    pub const SMOOZY_CHOSE_ONE: &str = "arbitrary pick";
    pub const SEMICOLON: &str = ";";
    pub const FOUND_BY_YOUR_MOVE: &str = "Found by your path change";
    pub const FROM: &str = "from";
    pub const TO: &str = "to";
    pub const YOU_CHOSE_THIS_FILE: &str = "You chose this file";
    pub const ONLY_THE_CAPITALS_DIFFER: &str = "Only the case differs:";
    pub const YOU_REJECTED: &str = "You rejected";
    // 4. What the row stands for.
    pub const THE_FILE_POINTS_TO_THIS: &str = "Referenced";
    pub const TIMES: &str = "times";
    pub const IT_MAY_ADD_MORE_ROWS: &str = "Uploading it may add more rows.";
    /// **`Dependency Upload & Remap` G14f: a linked `.blend` the check did not
    /// read, since it is not on the server** — the Creator's ruling 3, round 5.
    pub const READ_AFTER_UPLOAD: &str = "Will be checked after upload.";
    // 5. The spec's one exception to saying nothing about scenes —
    // `Specs/Dependency Upload & Remap`, *Checking a file*, Creator-stated
    // 2026-10-18.
    pub const NO_SCENE_USES_IT: &str = "Not used by any scene.";
    // **The rows no scene uses, folded and left out of the upload until
    // included** — `§ How the rows are grouped and sorted`, the Creator's
    // twenty-eighth notes, note 14.
    pub const NOT_USED_BY_ANY_SCENE: &str = "Not used by any scene";
    pub const INCLUDE: &str = "Include";
    pub const INCLUDE_ALL: &str = "Include all";
    pub const YOU_INCLUDED_THIS: &str = "You included this.";
    pub const NOT_USED_FIGURE: &str = "not used by any scene, not uploaded.";
    // **The system picker's title for *Locate…***: the word, no ellipsis,
    // then the row's own name as a value (`Desktop app and delivery` X5's
    // sentence of 2026-11-09; the twenty-eighth notes, note 13).
    pub const LOCATE_TITLE: &str = "Locate";

    // `§ The seven states` — the screen's names, the spec keeping its own
    // (Rule 9), and the visible actions.
    pub const FAILED: &str = "Failed";
    pub const MISSING: &str = "Missing";
    pub const UPLOADED_BEFORE_NOT_VERIFIED: &str = "Uploaded before, not verified";
    pub const TO_UPLOAD_HEADING: &str = "To upload";
    pub const ALREADY_ON_THE_SERVER: &str = "Already on the server";
    pub const IGNORED: &str = "Ignored";
    pub const LOCATE: &str = "Locate…";
    pub const VERIFY: &str = "Verify";
    pub const RESTORE: &str = "Restore";
    pub const TRY_AGAIN: &str = "Retry";
    pub const USE_IT: &str = "Use it";

    // `§ Above the rows` — the summary sentence, the answer to the whole
    // check; collapsed, the strip shows it. `§ Where it sits` keeps
    // *Uploading 4 of 12* while the check's uploads run (the Creator's note 6
    // on 0.1.8).
    pub const NOTHING_IS_MISSING: &str = "Nothing is missing.";
    /// **A row to upload is a linked file nobody has read**, so what lies below
    /// it is not known — `§ Above the rows`, 2026-11-04.
    pub const LINKED_FILES_NOT_CHECKED_YET: &str = "Linked files not checked yet.";
    /// **And it counts them** — *50 files to upload, 2.1 GB. 10 linked files
    /// not checked yet.* — `§ Above the rows`, 2026-11-09 (the twenty-eighth
    /// notes, note 11).
    pub const LINKED_FILES_NOT_CHECKED_YET_COUNTED: &str = "linked files not checked yet.";
    pub const LINKED_FILE_NOT_CHECKED_YET_COUNTED: &str = "linked file not checked yet.";
    /// **The same count on the header's line**, a part of it with no full
    /// stop — *Checked at 14:02 with Blender 5.2.3 · 10 linked files not
    /// checked yet* (`§ Tabs`, the second pass, 2026-11-28).
    pub const LINKED_FILES_NOT_CHECKED_YET_ON_THE_LINE: &str = "linked files not checked yet";
    pub const LINKED_FILE_NOT_CHECKED_YET_ON_THE_LINE: &str = "linked file not checked yet";
    /// **While the check's upload runs, the summary's upload figure is the
    /// upload's own** — *Uploading 0 of 50 files, found so far.*, or after
    /// another figure *2 missing · uploading 120 of 280 files* — `§ Above the
    /// rows`, 2026-11-09.
    pub const UPLOADING_AT_THE_START: &str = "Uploading";
    pub const UPLOADING_AFTER_A_FIGURE: &str = "uploading";
    pub const FILES_AFTER_A_COUNT: &str = "files";
    pub const FILE_AFTER_A_COUNT: &str = "file";
    /// **The one sentence, the same in the check and in Transfers** — `§ Above
    /// the rows` and `Design/Transfers § The dependency check's own transfers`,
    /// 2026-11-09.
    pub const LINKED_FILES_GO_FIRST: &str =
        "Linked files upload first, to be read on the server. Their dependencies are added, so the total may grow.";
    /// **The header's line during the check's upload** — `§ While it is still
    /// reading below a linked file`, 2026-11-09: *Reading shelf.blend · 4 of 11
    /// linked files checked*, or *Waiting for linked files to upload · 4 of 11
    /// checked*, the second only where that is the reason.
    pub const READING: &str = "Reading";
    pub const BETWEEN_ON_THE_LINE: &str = "·";
    pub const LINKED_FILES_READ: &str = "linked files checked";
    pub const LINKED_FILE_READ: &str = "linked file checked";
    pub const WAITING_FOR_LINKED_FILES_TO_UPLOAD: &str = "Waiting for linked files to upload";
    pub const READ: &str = "checked";
    /// **`§ A row`'s two notes of 2026-11-09.**
    pub const UPLOADED_COULD_NOT_BE_READ: &str = "Uploaded; could not be read.";
    pub const A_DIFFERENT_FILE_IS_ALREADY_THERE: &str = "A different file is already there.";
    pub const FAILED_FIGURE: &str = "failed";
    pub const MISSING_FIGURE: &str = "missing";
    pub const NOT_VERIFIED_FIGURE: &str = "not verified";
    pub const FILES_TO_UPLOAD: &str = "files to upload";
    pub const FILE_TO_UPLOAD: &str = "file to upload";
    pub const ALREADY_ON_THE_SERVER_FIGURE: &str = "already on the server";
    pub const FOUND_SO_FAR_AT_THE_END: &str = "found so far.";
    pub const UPLOADING: &str = "Uploading";
    /// **After the upload's count while a linked file of it can still add to
    /// it** — *12 of 41 files so far* (`§ Tabs`, the second pass).
    pub const SO_FAR: &str = "so far";
    /// **A finished check that found no rows** — `§ Tabs`, the second pass:
    /// the summary sentence that said *Nothing is missing.* there is gone.
    pub const NO_DEPENDENCIES: &str = "No dependencies.";
    // `§ Along the bottom`: a press that sent nothing says why, once.
    // `§ A row`, `Dependency Upload & Remap` G6f.
    pub const LINKED_BY_FULL_PATH: &str =
        "Linked by full path, so scripts may not find it on the server. Make it relative in Blender and save.";
    pub const NOTHING_TO_UPLOAD: &str = "Nothing to upload.";
    pub const FILE_IS_ALREADY_THERE: &str = "file is already on the server.";
    pub const FILES_ARE_ALREADY_THERE: &str = "files are already on the server.";
    pub const THEY_ARE_ALREADY_UPLOADING: &str = "These files are already uploading.";

    // `§ Along the bottom` — only the button.
    pub const UPLOAD: &str = "Upload";
    pub const OPENS: &str = "(";
    pub const CLOSES: &str = ")";
    pub const UPLOAD_THE: &str = "Upload the";
    pub const FOUND_SO_FAR: &str = "found so far";

    // `§ This panel's own overwrite warning`.
    pub const A_DIFFERENT_FILE_IS_THERE: &str = "A different file is already at that location";
    pub const SMOOZY_READ_THE_FILE_THERE: &str = "Compared by contents.";
    pub const IT_IS_NOT_THE_ONE: &str = "They differ.";
    pub const THIS_ROW_IS_A_FOLDER: &str = "This row is a folder.";
    pub const OF_ITS: &str = "of its";
    pub const FILES_DIFFER_AND_THE_SERVER_HOLDS: &str =
        "files differ, and the folder on the server holds";
    pub const FILES_YOURS_DOES_NOT: &str = "files yours does not.";
    pub const REPLACE: &str = "Replace";
    pub const THIS_UPLOAD_MAY_NOT_FIT_SENTENCE: &str = "This upload may not fit.";

    // `§ The search folders on this panel`.
    pub const ADD_A_SEARCH_FOLDER: &str = "Add a search folder";
    /// `§ The search folders on this panel`, as changed 2026-11-13.
    pub const SEARCHED_IN_THIS_CHECK: &str = "Searched in this check.";
    /// `Design/Whole app § While other work runs`, 2026-11-13.
    pub const A_CHECK_IS_RUNNING: &str = "A check is running.";
    pub const THIS_FILE_IS_UPLOADING: &str = "This file is uploading.";
    /// The box's one sentence, as Design writes it since the Creator's note 5
    /// on 0.1.8 (three sentences before).
    pub const IT_IS_ADDED_AND_SEARCHED: &str =
        "Adds it to your search folders in Settings and searches it for missing files.";
    pub const CANCEL: &str = "Cancel";
    pub const ADD: &str = "Add";
    /// **The box lists Settings' folders first, under this, with *Change
    /// them in Settings* below them** — the Creator's note 7 on the test copy,
    /// as the drawing's `#ckfold` writes it.
    pub const YOUR_SEARCH_FOLDERS: &str = "Your search folders";
    pub const CHANGE_THEM_IN_SETTINGS: &str = "Change them in Settings";

    // What an act answers where it cannot happen. **L8a: the screen says so
    // rather than showing a control that does nothing.** *(The sentence every
    // server's screen answered an act with while nothing instructed the
    // server went from this panel at step 10c's dependency wave piece 6: the
    // last acts that answered it now send.)*
    /// **A decision the record refused** — the Servers screen's own sentence
    /// for a write the record refused, not a fresh one (Rule 9).
    pub const THE_CHANGE_WAS_NOT_SAVED: &str = crate::surface::servers::words::THE_CHANGE_WAS_NOT_SAVED;
    /// **A server with no placement recorded, or none confirmed** — the render
    /// settings panel's own sentence for the same server.
    pub const NOT_SET_UP_ON_THIS_SERVER: &str = crate::surface::render_settings::words::NOT_SET_UP_ON_THIS_SERVER;
    /// **`Dependency Upload & Remap` G2's honest case: no Blender to read
    /// with** — the render settings panel's own sentence for `Render Settings`
    /// B5.
    pub const NO_BLENDER_ON_THIS_SERVER: &str = crate::surface::render_settings::words::NO_BLENDER_ON_THIS_SERVER;
    /// **The render settings panel's own sentence where no build answered and
    /// the server's disk reads full** (`Render Settings` B5 as added
    /// 2026-11-11), in place of the one above.
    pub const THE_SERVERS_DISK_IS_FULL: &str = crate::surface::render_settings::words::THE_SERVERS_DISK_IS_FULL;
    /// **The way to a Blender beside it** — `§ When the file could not be read
    /// at all`, the demo's fault 4 (2026-11-07): the Set up tab's own control
    /// name, which the press opens that tab at.
    pub const INSTALL_BLENDER: &str = crate::surface::set_up::words::INSTALL_BLENDER;
    /// **`Dependency Upload & Remap` G2's other two cases, where the server has
    /// Blenders and none resolves for this file** — the render settings
    /// panel's own sentences for `Render Settings` B5's below-the-floor case
    /// and for a file with no saved-with version to match on (`Render Settings` B2a;
    /// `Render Settings` B5a). Borrowed rather than written again (Rule 9).
    /// Step 10c's twelfth-pass fix piece 6.
    pub const NOTHING_TO_MATCH_ON: &str = crate::surface::render_settings::words::NOTHING_TO_MATCH_ON;
    pub const SMOOZY_DOES_NOT_CHOOSE_BELOW_THE_FLOOR: &str =
        crate::surface::render_settings::words::SMOOZY_DOES_NOT_CHOOSE_BELOW_THE_FLOOR;
    /// **`Dependency Upload & Remap` K5's limit, said at the top once** —
    /// `Design/Dependency Upload & Remap § Above the rows`, E1-3's line as
    /// it stands there. Step 10c's twelfth-pass fix piece 6.
    ///
    /// *Changed 2026-10-01, fix piece 6b.* It read *relative paths are looked
    /// for only on the server*, and the check does not search the server for
    /// one: such a path has no folder on the user's computer to be measured
    /// from (`Dependency Upload & Remap` K5; `Dependency Upload & Remap` F27),
    /// so it is found, where it is, by the search of the user's search folders
    /// (`Dependency Upload & Remap` F3).
    pub const NO_RECORD_OF_WHERE_IT_CAME_FROM: &str =
        "Original folder unknown, so your search folders were searched. Matches apply to this server only.";
    pub const OPENED_WITHOUT_A_FILE: &str = "No file chosen.";
    pub const THE_RECORD_WOULD_NOT_READ: &str = "Could not read Smoozy’s database.";
}

// ════════════════════════════════════════════════════════════════════════════
// What the run holds, and it is process memory for the life of the run
// ════════════════════════════════════════════════════════════════════════════

/// **What this panel is composed from.**
///
/// **A sitting is the readings of a machine and the decisions taken over them**
/// (`Dependency Upload & Remap` G14 and `Dependency Upload & Remap` G16), put
/// here by `crate::checking_a_file` as each reading lands. **The endings are Q9's**
/// (`Render Settings` Q9: a failed read changes nothing), so they are held beside
/// the panel and cleared by the cross. **The selection is run-held on the
/// plan's own footing** (`Dependency Upload & Remap` F22).
///
/// **It is a static rather than a value the shell manages**, because `main.rs` is
/// shared and a piece adds nothing to it — the same answer piece 8 gave.
#[derive(Default)]
pub struct WhatTheRunHolds {
    pub sittings: BTreeMap<String, ASitting>,
    pub endings: BTreeMap<String, AnEnding>,
    pub overwrites: BTreeMap<String, AnOverwrite>,
    pub selections: BTreeMap<String, BTreeSet<usize>>,
    /// **Where the last plain click or Cmd-click landed**, which a Shift-click
    /// chooses the range from — `§ Acting on many rows`, run-held beside the
    /// selection (`Dependency Upload & Remap` F22). An anchor with nothing
    /// chosen, or one past the rows, is not used.
    pub anchors: BTreeMap<String, usize>,
    /// **The groups the user has folded, by file**, as the page last named
    /// them: a range leaves their rows out (`Dependency Upload & Remap` F22,
    /// 2026-12-19).
    pub folded: BTreeMap<String, Vec<String>>,
    /// **The sittings running now**, and whether the user asked each to stop
    /// — `Dependency Upload & Remap` G15: stopping is the desktop ceasing to
    /// issue readings, and `Dependency Upload & Remap` F6 stops the search.
    /// Written and read by `crate::checking_a_file`.
    pub checks_running: BTreeMap<String, bool>,
    /// **The search folders added while each running check runs**, in the
    /// order they were added — shown at once with *Searched in this check.*
    /// (`Design/Dependency Upload & Remap § The search folders on this panel`,
    /// the Creator's notes on the test copy, second round, note 14). Let go
    /// when the check ends.
    pub folders_added_while_it_runs: BTreeMap<String, Vec<Vec<u8>>>,
    /// **The checks reading the file itself**, by the panel's key, until that
    /// reading lands — `Design/Dependency Upload & Remap § While it is still
    /// reading below a linked file`, its closing paragraph: *Reading the
    /// file…*, and no table, no tools and no foot. Put in by
    /// [`the_file_is_about_to_be_read`] when a check is asked for, and by
    /// `crate::checking_a_file` when its sitting starts; taken off there
    /// when the root's reading lands and on every way out. **It stands over
    /// whatever the run held before**, since a fresh sitting rebuilds and
    /// never carries (`Dependency Upload & Remap` G17). The Creator's note 8
    /// on the test copy.
    pub files_being_read: BTreeSet<String>,
    #[cfg(target_os = "macos")]
    pub macos_reads: BTreeMap<String, Vec<Arc<crate::platform::macos_file_access::ReadStatus>>>,
    /// **`Dependency Upload & Remap` G17a: how many search folders have been
    /// added to each check's sitting**, which a reading compares when its rows
    /// are about to land.
    pub the_adds_taken: BTreeMap<String, u32>,
    /// **The frames each check's job renders**, as `Render Settings` held them
    /// when the check was asked for (`Dependency Upload & Remap`, *Colour spaces
    /// and image sequences*). None kept where they are not known yet.
    pub the_jobs_frames: BTreeMap<String, Vec<i64>>,
    /// **`Dependency Upload & Remap` G17b: the readings this run keeps**, in
    /// memory alone.
    pub the_kept_readings: crate::kept_readings::TheKeptReadings,
    /// **`Dependency Upload & Remap` G17b: files going up to each machine**, which
    /// decides whether a reading may be kept.
    pub the_files_going_up: crate::kept_readings::TheFilesGoingUp,
    /// **`Dependency Upload & Remap` A9c: what a press that sent nothing said**,
    /// said once and let go of at the next act.
    pub what_a_send_said: BTreeMap<String, WhatASendSaid>,
    /// **`Dependency Upload & Remap` G14a: the checks a send ended during**, which
    /// go round once more when their walk ends.
    pub a_round_is_owed: BTreeSet<String>,
    /// **`Dependency Upload & Remap` A9e: the presses of the upload control whose
    /// send has not ended and whose check after it has not begun**, by check.
    pub the_sends_in_hand: BTreeMap<String, u32>,
    /// **`Dependency Upload & Remap` A9e's (b): the linked `.blend`s landed on each
    /// check, and how many of them a sitting has answered.**
    pub the_libraries_landed: BTreeMap<String, TheLibrariesLanded>,
    /// **`Dependency Upload & Remap` G14b: the checks whose upload ended with
    /// what a linked file needs not known** — one failed, was stopped or could
    /// not be read, or the upload was stopped — so the summary keeps *, found so
    /// far.* until a check of the file is run again. The twenty-eighth notes,
    /// note 11.
    pub the_uploads_left_something_unknown: BTreeSet<String>,
    /// **`Dependency Upload & Remap` A9h: the checks owed a round by another
    /// file's send that ended while their own press or send was in flight** —
    /// taken when that press ends, where nothing of its own started one.
    pub the_rounds_owed_after_a_send: BTreeSet<String>,
    /// **`Dependency Upload & Remap` A9j: the pre-flight *may not fit*
    /// question** waiting for the user's answer, by check.
    pub may_not_fit: BTreeMap<String, AMayNotFit>,
    /// **`Dependency Upload & Remap` A9j: the checks whose next send already
    /// answered *Upload anyway*** (or *Replace* on a joined box).
    pub send_anyway: BTreeSet<String>,
}

/// **`Dependency Upload & Remap` A9e's (b).**
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TheLibrariesLanded {
    pub landed: u64,
    pub answered: u64,
}

/// **`Dependency Upload & Remap` A9e: why *Render* makes no job now.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyRenderIsHeld {
    /// A send of this file's check is counted, running or waiting.
    ASendIsGoing,
    /// A linked `.blend` landed, and the check that fixes it is running.
    ItsCheckIsRunning,
    /// A linked `.blend` landed, and no check is running or coming.
    CheckFirst,
    /// **`Dependency Upload & Remap` A9h: a file this check's rows send is on its
    /// way in another file's send** — a job made now would go without it.
    ItsFilesAreUploadingWithAnotherFile,
    /// **This very file is going up through Files** (`Design/Whole app §
    /// While other work runs`, the Creator's notes on the test copy, second
    /// round, note 17): a job sent now could take the old file or the new.
    ThisFileIsUploading,
}

/// **`Dependency Upload & Remap` A9e: whether this file's check holds *Render* on
/// this server**, read at the page's drawing and again at the press. **The send is
/// read before what it leaves behind**, and a library's landing is counted before
/// its file reads ended, so a press never finds a gap between the two.
pub fn what_holds_render(
    held: &Mutex<WhatTheRunHolds>,
    server: &str,
    file: &str,
) -> Option<WhyRenderIsHeld> {
    let key = keyed(server, file);
    let a_send_goes = crate::the_found_files_sent::a_send_is_going(server, file);
    // **`Dependency Upload & Remap` G14b: every file landed and a linked file
    // still read** — the upload, and Render's hold on it, end only when its
    // last reading ends; meanwhile the control says the check is running.
    let a_reading_is_owed = !a_send_goes && crate::the_found_files_sent::a_send_owes_a_reading(server, file);
    // **`Dependency Upload & Remap` A9h: every file on its way to this server,
    // another file's send's included**, read from the register before the hold.
    // **Looked up, not walked, for every row** (`Dependency Upload & Remap` G14e), and built before the
    // hold is taken.
    let on_its_way = TheWayLookedUp::of(&crate::the_found_files_sent::the_files_on_their_way_to(server));
    let held = held.lock().ok()?;
    if held.the_files_going_up.this_file_is_going_up(server, file.as_bytes()) {
        return Some(WhyRenderIsHeld::ThisFileIsUploading);
    }
    if a_reading_is_owed {
        return Some(WhyRenderIsHeld::ItsCheckIsRunning);
    }
    if a_send_goes || held.the_sends_in_hand.contains_key(&key) {
        return Some(WhyRenderIsHeld::ASendIsGoing);
    }
    // **A file this check's rows send, going with another file** (the Creator's
    // note 6 on the 0.4.0 test copy, round 4, fix 1): until then *Render* made
    // a job with no fixed copy for a library another file's send still carried.
    if let Some(sitting) = held.sittings.get(&key) {
        let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
        let left_out = the_rows_left_out(sitting);
        if sitting.rows.iter().enumerate().any(|(at, one)| {
            !left_out.contains(&at) && crate::the_found_files_sent::the_row_is_on_its_way_by(one, layout, &on_its_way)
        }) {
            return Some(WhyRenderIsHeld::ItsFilesAreUploadingWithAnotherFile);
        }
    }
    let libraries = held.the_libraries_landed.get(&key)?;
    (libraries.landed > libraries.answered).then(|| {
        if held.checks_running.contains_key(&key) || held.files_being_read.contains(&key) {
            WhyRenderIsHeld::ItsCheckIsRunning
        } else {
            WhyRenderIsHeld::CheckFirst
        }
    })
}

/// **`Dependency Upload & Remap` A9e's (b): a linked `.blend` of this check was
/// published.**
pub fn a_library_landed(held: &Mutex<WhatTheRunHolds>, key: &str) {
    if let Ok(mut held) = held.lock() {
        held.the_libraries_landed.entry(key.to_string()).or_default().landed += 1;
    }
}

/// **The other checks on this server**, by their keys and files — every check
/// the run holds a sitting, a run, a send or a question for, but this one.
fn the_other_checks_on(held: &WhatTheRunHolds, server: &str, but_key: &str) -> Vec<(String, String)> {
    let prefix = keyed(server, "");
    let mut keys: BTreeSet<&String> = BTreeSet::new();
    keys.extend(held.sittings.keys());
    keys.extend(held.checks_running.keys());
    keys.extend(held.files_being_read.iter());
    keys.extend(held.overwrites.keys());
    keys.extend(held.may_not_fit.keys());
    keys.extend(held.the_sends_in_hand.keys());
    keys.into_iter()
        .filter(|key| key.as_str() != but_key)
        .filter_map(|key| key.strip_prefix(prefix.as_str()).map(|file| (key.clone(), file.to_string())))
        .filter(|(_, file)| !file.is_empty())
        .collect()
}

/// **`Dependency Upload & Remap` A9h: the other checks on this server holding a
/// row that sends any of these files**, by their files — told when a send
/// enters them, so their panels and Render Settings ask again.
pub fn the_other_checks_holding(
    held: &Mutex<WhatTheRunHolds>,
    server: &str,
    but_key: &str,
    landings: &[MachineLocation],
) -> Vec<String> {
    let landings = TheWayLookedUp::of(landings);
    let Ok(held) = held.lock() else {
        return Vec::new();
    };
    the_other_checks_on(&held, server, but_key)
        .into_iter()
        .filter(|(key, _)| {
            held.sittings.get(key).is_some_and(|sitting| {
                let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
                sitting
                    .rows
                    .iter()
                    .any(|one| crate::the_found_files_sent::the_row_is_on_its_way_by(one, layout, &landings))
            })
        })
        .map(|(_, file)| file)
        .collect()
}

/// **`Dependency Upload & Remap` A9h: a file of another check's send on this
/// server ended at `landing`.** Every other check holding a row that sends it
/// is answered, by its file. **Where it published**, every one-file row of it
/// there takes *already on the machine* — told before the register lets the
/// file off its way (`Dependency Upload & Remap` A9g) — and a linked `.blend` among them counts as landed on
/// that check (`Dependency Upload & Remap` A9e (b)), so its *Render* waits for its own round. A set or
/// folder row keeps its state until that round. The Creator's note 6 on the
/// 0.4.0 test copy, round 4, fix 3.
pub fn a_landing_reaches_the_other_checks(
    held: &Mutex<WhatTheRunHolds>,
    server: &str,
    but_key: &str,
    landing: &[u8],
    published: bool,
) -> Vec<String> {
    let Ok(mut held) = held.lock() else {
        return Vec::new();
    };
    let at = [MachineLocation::composed(landing.to_vec())];
    let mut reached = Vec::new();
    for (key, file) in the_other_checks_on(&held, server, but_key) {
        let mut a_library = false;
        let mut holds_it = false;
        if let Some(sitting) = held.sittings.get_mut(&key) {
            let Some(layout) = sitting.of.as_ref().and_then(|of| of.layout.clone()) else {
                continue;
            };
            for one in sitting.rows.iter_mut() {
                if !crate::the_found_files_sent::the_row_is_on_its_way(one, Some(&layout), &at) {
                    continue;
                }
                holds_it = true;
                if published && crate::the_found_files_sent::the_row_is_one_file_landing_at(one, &layout, landing) {
                    one.state = RowState::AlreadyOnTheMachine;
                    one.why_it_did_not_go_up = None;
                    one.its_failure_was_cleared = false;
                    one.its_remap_waits_for_its_linked_files = false;
                    one.during_the_upload.a_different_file_is_there = false;
                    a_library |= one.kind == Kind::Library;
                }
            }
        }
        if a_library {
            held.the_libraries_landed.entry(key.clone()).or_default().landed += 1;
        }
        if holds_it {
            reached.push(file);
        }
    }
    reached
}

/// **`Dependency Upload & Remap` A9h: the other checks a send's published files
/// reached, and the root each is read from**, for their rounds after the send.
/// **Not a check whose replace-or-stop question waits** (Q8): a round would
/// rebuild the rows the question names one of by its place; the send its
/// answer starts gives the round, and `Dependency Upload & Remap` A9e (b) holds *Render* meanwhile. **Not a
/// check whose own press or send is in flight either**: it is owed the round,
/// which that press takes when it ends, whatever it came to (the fresh look of
/// round 4's note 6, points 1 and 2).
pub fn the_other_checks_that_go_round(
    held: &mut WhatTheRunHolds,
    server: &str,
    files: &[String],
    in_flight: impl Fn(&str) -> bool,
) -> Vec<(String, Vec<u8>)> {
    let mut rounds = Vec::new();
    for file in files {
        let key = keyed(server, file);
        if held.overwrites.contains_key(&key) || held.may_not_fit.contains_key(&key) {
            continue;
        }
        if in_flight(file.as_str()) || held.the_sends_in_hand.contains_key(&key) {
            held.the_rounds_owed_after_a_send.insert(key);
            continue;
        }
        if let Some(of) = held.sittings.get(&key).and_then(|sitting| sitting.of.as_ref()) {
            rounds.push((file.clone(), of.root.as_bytes().to_vec()));
        }
    }
    rounds
}

/// **`Dependency Upload & Remap` A9e's (a): a press of the upload control, held
/// until its send has ended and the check after it has begun**, however the press
/// ends.
struct TheSendInHand(String);

impl TheSendInHand {
    fn of(key: &str) -> TheSendInHand {
        if let Ok(mut held) = the_run_holds().lock() {
            *held.the_sends_in_hand.entry(key.to_string()).or_default() += 1;
        }
        TheSendInHand(key.to_string())
    }
}

impl Drop for TheSendInHand {
    fn drop(&mut self) {
        if let Ok(mut held) = the_run_holds().lock() {
            if let Some(count) = held.the_sends_in_hand.get_mut(&self.0) {
                *count -= 1;
                if *count == 0 {
                    held.the_sends_in_hand.remove(&self.0);
                }
            }
        }
    }
}

/// **`Dependency Upload & Remap` A9c: why a press of the upload control sent
/// nothing.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhatASendSaid {
    /// Every file was found on the server already.
    TheyAreAlreadyOnTheServer(usize),
    /// Every file is on its way already.
    TheyAreAlreadyUploading,
}

/// **A check of this file is about to read it**, so the panel says so from
/// the moment it is asked for rather than from the moment the machine
/// answers its first question. **Answers whether this call put the mark
/// in**: a check already running owns its own mark, and one whose file is
/// already read is not marked again.
pub fn the_file_is_about_to_be_read(held: &mut WhatTheRunHolds, key: &str) -> bool {
    if held.checks_running.contains_key(key) {
        return false;
    }
    held.files_being_read.insert(key.to_string())
}

/// One of `Render Settings` Q8's four endings, with the Blender Smoozy's own
/// record says it ran where it ran one.
pub struct AnEnding {
    pub ending: Ending,
    pub read_with: Option<BlenderIdentity>,
    /// **The server took no reading and this server's setup stands stopped**, read
    /// off the machine as the ending landed — `§ When the file could not be read
    /// at all`, 2026-11-04.
    pub the_setup_stands_stopped: bool,
}

/// **One check sitting over one file on one server.**
pub struct ASitting {
    /// `Dependency Upload & Remap` G2: the version the check read with.
    pub read_with: BlenderIdentity,
    /// How many linked `.blend` files the loop has read so far.
    pub linked_files_read: usize,
    /// `Dependency Upload & Remap` G15: the actual machine path of the linked
    /// file being read, cleared before searching its returned rows.
    pub still_reading_below: Option<RecordedLocation>,
    /// **`Dependency Upload & Remap` Q5a: how far the walk over a reading's files
    /// has got** — done, of whole — while it runs.
    pub the_walk: Option<(usize, usize)>,
    /// `Dependency Upload & Remap` V10's three endings, or nothing while the
    /// sitting runs.
    pub completion: Option<Completion>,
    /// `Dependency Upload & Remap` G6a.
    pub linked_items: Vec<LinkedItemStatement>,
    /// `Dependency Upload & Remap` G9a.
    pub the_bake_folders_not_worked_out: Vec<smoozy_dependencies::check::TheBakeFolderNotWorkedOut>,
    /// **A colour name the server's Blender said it does not have**, one
    /// statement each (`Dependency Upload & Remap`, *Colour spaces and image
    /// sequences*).
    pub the_colour_names_not_found: Vec<smoozy_dependencies::check::AColourNameNotFound>,
    pub the_search: Option<TheSearchInHand>,
    pub the_shift: Option<TheShiftInHand>,
    pub the_once: Option<SeveralForOneReason>,
    pub rows: Vec<ACheckedRow>,
    /// **The folder chosen in the add box and not yet added** —
    /// `Design/Dependency Upload & Remap § The search folders on this panel`.
    pub the_chosen_search_folder: Option<Vec<u8>>,
    /// **Settings' list of search folders as this sitting read it**, in that
    /// list's order — what the folders line is compared with when the panel
    /// is drawn, so a list changed in Settings since is said (`Design/Dependency
    /// Upload & Remap § The search folders on this panel`). A folder added from
    /// the panel is added here too. The Creator's note 5 on 0.1.8.
    pub the_list_it_searched: Vec<Vec<u8>>,
    /// **What the last *Add* found**, said once in front of the statements and
    /// let go of at the user's next act on this panel. Run-held, never
    /// durable. The Creator's note 5 on 0.1.8.
    pub the_folder_added: Option<TheFolderAdded>,
    /// **What the sitting is of** — the root, its holding file, the machine
    /// and its layout — which the acts that need the server send from. Step
    /// 10c's dependency wave piece 6.
    pub of: Option<crate::checking_a_file::TheSittingIsOf>,
    /// **`Dependency Upload & Remap` G17c: when the sitting ended, and whether
    /// something changed on the server since**, read at a press that opened
    /// it (the Creator's ruling 4 on the 0.4.0 test copy, round 5).
    pub since_it_ended: SinceItEnded,
    /// **The `.blend` each bake folder and colour name came from** — `§ Round
    /// 5 on the 0.4.0 test copy`, the lines of *Notes* (ruling 6).
    pub where_the_notes_came_from: WhereTheNotesCameFrom,
}

/// **`Dependency Upload & Remap` G17c: when a sitting ended, on this computer's
/// clock, and whether a press found the server changed since.**
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SinceItEnded {
    pub at: Option<std::time::SystemTime>,
    pub the_server_changed: bool,
}

/// **The `.blend` files whose reading named each bake folder and each colour
/// name**, by the file's last part, so a line of *Notes* names where each came
/// from (`§ Round 5 on the 0.4.0 test copy`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhereTheNotesCameFrom {
    pub bake_folders: Vec<(Vec<u8>, Vec<Vec<u8>>)>,
    pub colour_names: Vec<(smoozy_dependencies::check::AColourNameNotFound, Vec<Vec<u8>>)>,
}

impl WhereTheNotesCameFrom {
    /// **One reading named these**, read from `file` on the server.
    pub fn a_reading_named(
        &mut self,
        file: &[u8],
        bake_folders: &[smoozy_dependencies::check::TheBakeFolderNotWorkedOut],
        colour_names: &[smoozy_dependencies::check::AColourNameNotFound],
    ) {
        let name = the_last_part(file).into_bytes();
        for one in bake_folders {
            let at = match self.bake_folders.iter().position(|(said, _)| said.as_slice() == one.recorded.as_bytes()) {
                Some(at) => at,
                None => {
                    self.bake_folders.push((one.recorded.as_bytes().to_vec(), Vec::new()));
                    self.bake_folders.len() - 1
                }
            };
            if !self.bake_folders[at].1.contains(&name) {
                self.bake_folders[at].1.push(name.clone());
            }
        }
        for one in colour_names {
            let at = match self.colour_names.iter().position(|(said, _)| said == one) {
                Some(at) => at,
                None => {
                    self.colour_names.push((one.clone(), Vec::new()));
                    self.colour_names.len() - 1
                }
            };
            if !self.colour_names[at].1.contains(&name) {
                self.colour_names[at].1.push(name.clone());
            }
        }
    }
}

/// `Dependency Upload & Remap` F7: the search's per-folder outcome, run-held.
pub struct TheSearchInHand {
    pub folders: Vec<(Vec<u8>, Option<FolderVerdict>)>,
    /// **No longer said.** *The matches came from …* was struck on 2026-10-04
    /// (the Creator's note 5 on the test copy); the search still hands it in,
    /// and nothing on this panel reads it.
    pub the_matches_came_from: Option<Vec<u8>>,
    pub running: bool,
    /// **The moment of the search these verdicts came from** — `Dependency
    /// Upload & Remap` F1a: *"Where the verdict is drawn it carries the moment
    /// of the search it came from"* (`State, identity and recovery` D5). It is
    /// the search's own report's reading (`PerFolderOutcome::at`), carried
    /// here rather than taken a second time; `None` where the search reported
    /// no folder. Settings draws it beside *could not be read* (step 10c's
    /// piece 17 of the 38).
    pub searched_at: Option<std::time::SystemTime>,
}

/// **A search folder added from the panel, and what its search came to** —
/// the rows that were *Not found* when it was added, counted as the ones it
/// found and the ones still not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheFolderAdded {
    pub folder: Vec<u8>,
    pub found: usize,
    pub still_not_found: usize,
}

/// `Dependency Upload & Remap` F19's move, as it stands on screen.
pub struct TheShiftInHand {
    pub old_root: Vec<u8>,
    pub new_root: Vec<u8>,
    /// `Dependency Upload & Remap` K6's key, which F20's undo enumerates by.
    pub key: ShiftKey,
}

/// **Several rows failing for one reason** — `Design/Whole app`'s once rule, as
/// `§ The seven states` applies it.
pub struct SeveralForOneReason {
    pub folder: Vec<u8>,
    pub rows: Vec<usize>,
    pub cleared: bool,
}

/// **Why a row did not go up** — the row's own reason (`Dependency Upload &
/// Remap` V3a names it a statement and not a warning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyItDidNotGoUp {
    TheServerRefusedTheWrite,
    SmoozyCouldNotOpenItToRemapItsPaths,
    /// **A linked `.blend` opened, and not every path in it could be pointed at
    /// the server** — the fixing's own report (`Dependency Upload & Remap`
    /// M14), the second of the spec's two reasons a row is *could not be
    /// fixed*. The 38's piece 7.
    SmoozyCouldNotRemapItsPaths,
    /// **`Dependency Upload & Remap` A5**: the mirror will not fit the
    /// machine's byte budgets. Step 10c's dependency wave piece 6.
    ThePathIsTooLong,
    /// The file could not be read on the user's computer.
    ItCouldNotBeReadHere,
    /// Zero free space on the server where the file lands.
    TheServerDiskIsFull,
    /// Any other ending that did not publish.
    TheUploadFailed,
}

/// **One row as the sitting holds it.** Every field is another module's own
/// type where one exists.
#[derive(Clone)]
pub struct ACheckedRow {
    /// `Dependency Upload & Remap` G10: the references it stands for.
    pub row: Row,
    pub kind: Kind,
    /// `Dependency Upload & Remap` G20a.
    pub scenes: Attribution,
    /// **Which group the row sits in**, which does not move under the user's
    /// hand — `§ How the rows are grouped and sorted`.
    pub state_when_the_check_ran: RowState,
    pub state: RowState,
    /// **`Dependency Upload & Remap` K3's holding file** the row's references
    /// sit in.
    pub holding: HoldingFile,
    /// **`Dependency Upload & Remap` K4's located answer for every reference
    /// behind the row**, in the order of `row.references` — the record stays
    /// per reference while the row is per thing (`Dependency Upload & Remap`
    /// G10), so a decision on the row writes each of them.
    pub answers: Vec<LocatedAnswer>,
    /// What each reference is looked for as (`Dependency Upload & Remap` F28),
    /// in the same order.
    pub wanted: Vec<Outstanding>,
    /// `Dependency Upload & Remap` F10's capitals-only proposal.
    pub proposal: Option<StoredLocation>,
    /// `Dependency Upload & Remap` G23: how many files a set row stands for, and
    /// `Dependency Upload & Remap` F28's line of 2026-11-02: how many a
    /// folder-shaped row sends.
    pub members: Option<usize>,
    pub size: Option<u64>,
    /// **A picture stored as a sequence: the files the job's frames need**, or
    /// nothing where the frames are not known or the row is no such picture —
    /// and **those its folder does not hold**, said on the row and counted as
    /// missing (`Dependency Upload & Remap`, *Colour spaces and image sequences*).
    pub the_files_the_jobs_frames_need: Option<Vec<Vec<u8>>>,
    pub the_files_not_in_its_folder: Vec<Vec<u8>>,
    pub why_it_did_not_go_up: Option<WhyItDidNotGoUp>,
    pub its_failure_was_cleared: bool,
    /// **`Dependency Upload & Remap` M14a of 2026-11-07: a library on the
    /// server whose remap missed a path while a file it links is still to
    /// upload.** The row stays on the server and says its remap waits; the
    /// round an upload starts tries it again.
    pub its_remap_waits_for_its_linked_files: bool,
    /// **`Dependency Upload & Remap` Q5a: the files and bytes of a set or folder row
    /// Q5 found already up**, which the send will not take.
    pub the_part_already_up: Option<(usize, u64)>,
    /// **What the check's upload left on the row while it ran** —
    /// `Dependency Upload & Remap` G14b, the twenty-eighth notes, note 11.
    pub during_the_upload: WhatTheUploadLeftOnTheRow,
    /// **`Dependency Upload & Remap` G14f: a linked `.blend` the check did not
    /// read, since it is not where the render would find it on the server** —
    /// no Blender was started for it, and its row says *Will be checked after upload.*
    /// (the Creator's ruling 3 on the 0.4.0 test copy, round 5).
    pub read_after_upload: bool,
}

/// **`Dependency Upload & Remap` G14b: what a reading during the check's upload
/// left on a row.** The twenty-eighth notes, note 11.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhatTheUploadLeftOnTheRow {
    /// **When it arrived**, a reading during the upload having found it — so it
    /// sits at the foot of its group, in the order rows arrived, and nothing
    /// above the user's row moves (`Design/Dependency Upload & Remap § While it
    /// is still reading below a linked file`).
    pub arrived: Option<u64>,
    /// **Its landing place holds a different file** (`Dependency Upload & Remap` Q8): not sent, nothing
    /// asked mid-upload; it stays to upload for the next press, which asks.
    pub a_different_file_is_there: bool,
    /// **A linked file that landed and could not be read**, and why: *Uploaded;
    /// could not be read.* The check after the upload tries it again.
    pub could_not_be_read: Option<WhyItCouldNotBeRead>,
}

/// **Why a linked file that landed during the upload could not be read** — said
/// behind the row's note, on hover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyItCouldNotBeRead {
    /// The Blender the check reads with could not open it (`Render Settings` Q8).
    ThisBlenderCouldNotOpenIt,
    /// The server took no reading of it.
    TheServerTookNoReading,
    /// Smoozy's own record would not read.
    TheRecordWouldNotRead,
}

/// **`Dependency Upload & Remap` G14b: the rows one reading during the upload
/// found join the sitting standing, at the foot of their groups**, in the order
/// they arrived. **Not where a check is walking the tree**, which reads the file
/// itself, nor where the sitting already holds that file's rows: a file found
/// twice is not drawn twice. Answers every row with its place, or `usize::MAX`
/// where it did not land.
pub fn the_rows_of_a_reading_land(
    held: &Mutex<WhatTheRunHolds>,
    key: &str,
    rows: Vec<ACheckedRow>,
    linked_items: Vec<LinkedItemStatement>,
    the_bake_folders_not_worked_out: Vec<smoozy_dependencies::check::TheBakeFolderNotWorkedOut>,
    stopped: &mut dyn FnMut() -> bool,
) -> Vec<(usize, ACheckedRow)> {
    static ARRIVALS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let not_landed = |rows: Vec<ACheckedRow>| rows.into_iter().map(|row| (usize::MAX, row)).collect();
    let Ok(mut held) = held.lock() else {
        return not_landed(rows);
    };
    // **Nor once Stop is pressed**, read with the run's memory held (Sol's
    // fresh look, 2026-11-09, finding 5).
    if held.checks_running.contains_key(key) || held.files_being_read.contains(key) || stopped() {
        return not_landed(rows);
    }
    let Some(sitting) = held.sittings.get_mut(key) else {
        return not_landed(rows);
    };
    if rows.first().is_some_and(|first| sitting.rows.iter().any(|one| one.holding == first.holding)) {
        return not_landed(rows);
    }
    let mut placed = Vec::with_capacity(rows.len());
    for mut row in rows {
        row.during_the_upload.arrived = Some(ARRIVALS.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
        placed.push((sitting.rows.len(), row.clone()));
        sitting.rows.push(row);
    }
    for one in linked_items {
        if !sitting.linked_items.contains(&one) {
            sitting.linked_items.push(one);
        }
    }
    for one in the_bake_folders_not_worked_out {
        if !sitting.the_bake_folders_not_worked_out.iter().any(|said| said.recorded == one.recorded) {
            sitting.the_bake_folders_not_worked_out.push(one);
        }
    }
    placed
}

/// **`Dependency Upload & Remap` G14b: a linked file landed during the upload and
/// could not be read** — every row of that real file says so.
pub fn a_library_could_not_be_read(held: &Mutex<WhatTheRunHolds>, key: &str, the_real_file: &[u8], why: WhyItCouldNotBeRead) {
    if let Ok(mut held) = held.lock() {
        if let Some(sitting) = held.sittings.get_mut(key) {
            for one in sitting.rows.iter_mut().filter(|one| one.the_real_file() == the_real_file) {
                one.during_the_upload.could_not_be_read = Some(why);
            }
        }
    }
}

/// **`Dependency Upload & Remap` G14b and `Dependency Upload & Remap` Q8: a row found during the upload whose
/// landing place holds a different file** — every row of that real file says so,
/// and stays to upload for the next press.
pub fn a_different_file_is_there(held: &Mutex<WhatTheRunHolds>, key: &str, the_real_file: &[u8]) {
    if let Ok(mut held) = held.lock() {
        if let Some(sitting) = held.sittings.get_mut(key) {
            for one in sitting.rows.iter_mut().filter(|one| one.the_real_file() == the_real_file) {
                one.during_the_upload.a_different_file_is_there = true;
            }
        }
    }
}

/// **`Dependency Upload & Remap` G11b: the rows standing for one real file, in
/// the same state when the check ran, the first of each at its head.** In the
/// order the rows first name them.
pub fn the_real_files(rows: &[ACheckedRow]) -> Vec<Vec<usize>> {
    let mut places: std::collections::HashMap<Vec<u8>, Vec<(RowState, usize)>> =
        std::collections::HashMap::new();
    let mut files: Vec<Vec<usize>> = Vec::new();
    for (at, one) in rows.iter().enumerate() {
        let of_this_file = places.entry(one.the_real_file()).or_default();
        match of_this_file.iter().find(|(state, _)| *state == one.state_when_the_check_ran) {
            Some((_, place)) => files[*place].push(at),
            None => {
                of_this_file.push((one.state_when_the_check_ran, files.len()));
                files.push(vec![at]);
            }
        }
    }
    files
}

/// **`Dependency Upload & Remap` M14a of 2026-11-07: a row the check found
/// inside `library` is still to upload** — found on this computer and not
/// sent. A file missing, ignored or failed is not on its way, so a remap that
/// misses with only those left is a failure as before.
pub fn a_file_it_links_is_still_to_upload(rows: &[ACheckedRow], library: &ACheckedRow) -> bool {
    let Some(ResolvedTo::AWholeLocation(source)) = library
        .the_answer()
        .and_then(|answer| answer.resolution.as_ref())
        .map(|resolution| &resolution.to)
    else {
        return false;
    };
    let inside = HoldingFile::OnTheUsersComputer(source.clone());
    rows.iter()
        .any(|one| one.holding == inside && one.state == RowState::FoundOnYourComputer)
}

/// **Every figure counts a real file once** (`Dependency Upload & Remap` G11b):
/// the rows matching, the first of each real file.
pub fn one_row_per_real_file(rows: &[ACheckedRow], wanted: impl Fn(&ACheckedRow) -> bool) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    rows.iter()
        .enumerate()
        .filter(|(_, one)| wanted(one) && seen.insert(one.the_real_file()))
        .map(|(at, _)| at)
        .collect()
}

/// **Every figure counts a real file once, over the rows `wanted` takes by
/// their place** — [`one_row_per_real_file`] where the place matters, as it
/// does for a row left out (the twenty-eighth notes, note 14).
pub fn one_row_per_real_file_where(rows: &[ACheckedRow], wanted: impl Fn(usize, &ACheckedRow) -> bool) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    rows.iter()
        .enumerate()
        .filter(|(at, one)| wanted(*at, one) && seen.insert(one.the_real_file()))
        .map(|(at, _)| at)
        .collect()
}

/// **The rows left out of the upload because no scene uses them** —
/// `Dependency Upload & Remap` A9 as narrowed 2026-11-09, `Specs/Dependency
/// Upload & Remap` *Checking a file*, Creator-stated (the twenty-eighth notes,
/// note 14).
///
/// **A real file is left out where every row standing for it was under *To
/// upload* or *Missing* when the check ran, no scene uses it
/// ([`no_scene_uses`]), and none of its answers carries K4's *included*
/// mark.** Every row of that real file is left out with it.
pub fn the_rows_left_out(sitting: &ASitting) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for file in the_real_files(&sitting.rows) {
        let rows: Vec<&ACheckedRow> = file.iter().map(|at| &sitting.rows[*at]).collect();
        // **Under *To upload* or *Missing* when the check ran, and neither
        // sent nor failed since** — a row the user ignores there stays there.
        let to_upload_or_missing = rows.iter().all(|one| {
            matches!(one.state_when_the_check_ran, RowState::FoundOnYourComputer | RowState::NotFound)
                && matches!(one.state, RowState::FoundOnYourComputer | RowState::NotFound | RowState::SetAside)
        });
        if to_upload_or_missing && no_scene_uses(sitting, &rows) && !it_was_included(&rows) {
            out.extend(file);
        }
    }
    out
}

/// **The spec's one exception to saying nothing about scenes** — `Specs/
/// Dependency Upload & Remap` *Checking a file*: the reading finished for
/// every reference the rows stand for (`Dependency Upload & Remap` G20a's
/// *established*) and reached no scene, and the walk starts from something it
/// could reach a scene from. **Only on rows of the file being checked**
/// (2026-11-09, the builder's ruling under note 14): a row found inside a
/// linked `.blend` was read in that file, whose scenes are not the job's.
pub fn no_scene_uses(sitting: &ASitting, of_this_file: &[&ACheckedRow]) -> bool {
    !of_this_file.is_empty()
        && of_this_file.iter().all(|row| {
            sitting.of.as_ref().is_none_or(|of| of.holding == row.holding)
                && matches!(&row.scenes, Attribution::Established(scenes) if scenes.is_empty())
                && the_walk_starts_where_a_scene_can_be_reached(row.kind)
        })
}

/// **`Dependency Upload & Remap` K4's included mark on any answer of the
/// real file** — the user put it back among the files that upload.
fn it_was_included(of_this_file: &[&ACheckedRow]) -> bool {
    of_this_file.iter().any(|row| row.answers.iter().any(|answer| answer.included))
}

/// **The state a row stands at in the check standing** — `Dependency Upload
/// & Remap` V11 and V12: a row left out counts as set aside (2026-11-09).
pub fn the_state_the_standing_counts(sitting: &ASitting, at: usize) -> RowState {
    if the_rows_left_out(sitting).contains(&at) {
        RowState::SetAside
    } else {
        sitting.rows[at].state
    }
}

/// **[`the_state_the_standing_counts`] for every row, the rows left out worked
/// out once** — `Dependency Upload & Remap` G14e. The end of a check and the
/// end of an upload count every row; asked one row at a time, each worked out
/// every row left out again, about 8.5 minutes at 16,600 rows (the Creator's
/// note 5 on the 0.4.0 test copy, round 5).
pub fn the_states_the_standing_counts(sitting: &ASitting) -> Vec<RowState> {
    let left_out = the_rows_left_out(sitting);
    sitting
        .rows
        .iter()
        .enumerate()
        .map(|(at, one)| if left_out.contains(&at) { RowState::SetAside } else { one.state })
        .collect()
}

/// `Dependency Upload & Remap` G11b and `Dependency Upload & Remap` V12:
/// the warning uses the panel's file count in each state.
/// Confirmation still checks every reference and its holding file.
pub(crate) fn the_warning_counts(
    sitting: &ASitting,
    mut counts: smoozy_dependencies::standing::Counts,
) -> smoozy_dependencies::standing::Counts {
    let rows = &sitting.rows;
    // **A row left out counts nowhere here** — V11 and V12 of 2026-11-09.
    let left_out = the_rows_left_out(sitting);
    let count = |state| one_row_per_real_file_where(rows, |at, one| one.state == state && !left_out.contains(&at)).len();
    counts.not_found = count(RowState::NotFound);
    counts.could_not_be_sent = 0;
    counts.could_not_be_fixed = 0;
    // The panel has one failed group for both kinds of failure.
    for at in one_row_per_real_file_where(rows, |at, one| is_a_failure(one.state) && !left_out.contains(&at)) {
        match rows[at].state {
            RowState::CouldNotBeSent => counts.could_not_be_sent += 1,
            RowState::CouldNotBeFixed => counts.could_not_be_fixed += 1,
            _ => unreachable!(),
        }
    }
    counts.found_but_not_sent = count(RowState::FoundOnYourComputer);
    counts
}

impl ACheckedRow {
    /// **`Dependency Upload & Remap` Q5a: the files and bytes a send of this row
    /// will take.**
    pub fn what_a_send_would_take(&self) -> (usize, u64) {
        let (files, bytes) = self.the_part_already_up.unwrap_or((0, 0));
        (
            self.members.unwrap_or(1).saturating_sub(files),
            self.size.unwrap_or(0).saturating_sub(bytes),
        )
    }

    /// **`Dependency Upload & Remap` G11b: what makes two rows one real file** —
    /// the location found, a set's with its pattern; with nothing found, the
    /// whole location the render reads, and where that cannot be worked out, the
    /// holding file's own text of it.
    pub fn the_real_file(&self) -> Vec<u8> {
        // **A search's arbitrary pick names no real file** (batch 3 of the Bad
        // what-if answers, 455): two references handed the same first-met
        // file of a shared name stay two, so locating one leaves the other.
        let resolved = self
            .the_answer()
            .and_then(|answer| answer.resolution.as_ref())
            .filter(|resolution| !resolution.is_an_arbitrary_pick());
        if let Some(resolution) = resolved {
            let mut file = b"found ".to_vec();
            file.extend_from_slice(resolution.to.location().as_bytes());
            if matches!(resolution.to, ResolvedTo::AFolderForASetRow(_)) {
                file.push(0);
                if let Some(pattern) = self.wanted.first().and_then(|wanted| wanted.the_sets_pattern()) {
                    file.extend_from_slice(pattern);
                }
            }
            return file;
        }
        let source = crate::checking_a_file::the_source_folder(&self.holding);
        let whole = self.wanted.first().and_then(|wanted| {
            smoozy_dependencies::shift::the_full_old_location(&wanted.the_location_read, source.as_deref())
        });
        match whole {
            Some(whole) => {
                let mut file = b"asked ".to_vec();
                file.extend_from_slice(&whole);
                file
            }
            None => format!("{:?} {:?}", self.holding, self.row.ordering_key()).into_bytes(),
        }
    }

    /// **The answer the row shows** — its ordering key's (`Dependency Upload &
    /// Remap` G11a), which is the reference the column draws.
    pub fn the_answer(&self) -> Option<&LocatedAnswer> {
        let key = self.row.ordering_key();
        self.answers
            .iter()
            .find(|answer| &answer.key.reference == key)
            .or_else(|| self.answers.first())
    }
}

/// **The overwrite question** — `Dependency Upload & Remap` Q8, over one row.
pub struct AnOverwrite {
    pub row: usize,
    pub location: Vec<u8>,
    pub jobs: Vec<AJobNamed>,
    pub labels: Vec<(String, String)>,
    pub the_folder: Option<TheFolderDiffers>,
}

/// **`Dependency Upload & Remap` A9j: the pre-flight *may not fit* question**,
/// held per check when the upload's total is known and larger than free space
/// at the assets area (`Server protocol and transfers` F16).
pub struct AMayNotFit {
    pub rows: Vec<usize>,
    pub replacing: bool,
    pub bytes_to_write: u64,
    pub available_bytes: u64,
}

/// Q8's widening over a set row: the members a send would write over, and the
/// members the local folder does not hold (`Dependency Upload & Remap` Q8).
pub struct TheFolderDiffers {
    pub differ: usize,
    pub members: usize,
    pub only_on_the_server: usize,
}

/// The one of these there is.
pub fn the_run_holds() -> &'static Mutex<WhatTheRunHolds> {
    static HELD: OnceLock<Mutex<WhatTheRunHolds>> = OnceLock::new();
    HELD.get_or_init(|| Mutex::new(WhatTheRunHolds::default()))
}

/// The one key every map above is keyed by. **A rendering and never a meaning**.
pub(crate) fn keyed(server: &str, file: &str) -> String {
    format!("{server}\u{1f}{file}")
}

// ════════════════════════════════════════════════════════════════════════════
// What the page is handed
// ════════════════════════════════════════════════════════════════════════════

/// **The whole panel, in one answer** — H34's closed response type.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheCheck {
    pub server: Verbatim,
    /// **The file as this panel keys it**; an act's event carries the same
    /// text, which is how the page tells its own acts apart.
    pub file: Verbatim,
    /// **The file's exact bytes**, which every act hands back (`File Browser`
    /// L1a, must-do 22).
    pub file_bytes: Vec<u8>,
    pub title: Words,
    pub header_status: Option<Prose>,
    /// **The file's name in the title is a link into Files** — the folder and
    /// the name it hands over, composed the way Render Settings composes its
    /// own (`render_settings::the_file_in_files`). The ninth notes, note 5.
    pub show_in_files: Option<crate::surface::render_settings::TheFileInFiles>,
    /// **What is said in place of the check**, where there is nothing to check.
    pub instead: Option<Prose>,
    /// **The header's one line** — *Checked at 14:02 with Blender 5.2.3*, the
    /// linked files read, and *10 linked files not checked yet* where some
    /// are — `§ Tabs`, the second pass after the Creator's review
    /// (2026-11-28): one *Checked* line, not two.
    pub the_reading_line: Vec<Words>,
    /// ***Changed on the server since this check.***, bold, after the line's
    /// parts, where a press found it so (`Dependency Upload & Remap` G17c).
    pub changed_on_the_server: Option<Prose>,
    /// ***Check again* beside the header's line**, where a check ran and no
    /// *Stop* stands in its place — moved from the folders line on
    /// 2026-11-28 (`§ Tabs`, the second pass). Unavailable with why on hover
    /// as [`Self::why_a_check_waits`] says.
    pub the_check_again: Option<AControl>,
    pub still_reading: Option<Words>,
    /// **The summary sentence**, which no screen draws since the Creator's
    /// review of the tabs design (2026-11-28: *say it once* — the group
    /// headings and the button carry its figures, the header its verdict).
    /// Composed still, because the header's *Needs attention* is read off its
    /// colours, and never sent to the page.
    #[serde(skip)]
    pub the_summary: Option<TheSummary>,
    pub the_statements: Vec<AStatement>,
    pub the_once: Option<TheFailure>,
    pub the_ending: Option<TheFailure>,
    /// ***Stop* beside the header's line** — the walk's count, and since
    /// 2026-11-13 every line of a running check (`§ While it is still reading
    /// below a linked file`, after Sol's look at reading the file past a
    /// minute, point 1).
    pub the_walks_stop: Option<Prose>,
    /// **The search folders added while this check runs**, at once: *Added
    /// Archive.* and, in grey, *Searched in this check.* Nothing where none was.
    pub the_added_while_it_runs: Option<TheAddedWhileItRuns>,
    /// **Why *Check again* and *Check dependencies* cannot be pressed now,
    /// shown on hover, and the two drawn unavailable** — `Design/Whole app §
    /// While other work runs` (the Creator's notes on the test copy, second
    /// round, note 17): this check is running, or the file itself is going up.
    pub why_a_check_waits: Option<Prose>,
    /// **Whether the header's line is the walk's count**, whose figures are
    /// the sentence's own; any other line's value is a file's name.
    pub the_line_counts: bool,
    pub nothing_was_read: Option<Prose>,
    /// **The one button under *File not checked yet* where no check of the file
    /// is held** — *Check dependencies*, the drawing's `.btn` in `.cnone`
    /// (`chk-none`). There is no folders line then, since nothing was
    /// searched, and *Check again* is only for a check that ran. The
    /// Creator's thirteenth notes, note 2.
    pub the_check_to_start: Option<AControl>,
    pub the_tools: Option<TheTools>,
    pub the_selection: Option<TheSelectionBar>,
    pub the_shift: Option<TheShift>,
    pub the_table: Option<TheTable>,
    pub the_foot: Option<TheFoot>,
    pub the_overwrite: Option<TheOverwrite>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub the_may_not_fit: Option<crate::surface::files::TheMayNotFitQuestion>,
    pub the_folder_box: TheFolderBox,
    /// **Which of `State, identity and recovery` §8.7's durable subjects the
    /// machine's own words are asked for**, so the page names none itself.
    pub the_machines_words_subject: Verbatim,
    pub the_strip_title: AStripsWords,
    /// **What the strip says, in parts drawn side by side** — *Uploading 4 of
    /// 12* while the check's uploads run (the Creator's note 6 on 0.1.8), or
    /// the connection (`§ When the connection drops mid-check`). **Never the
    /// summary sentence** since the Creator's ruling on folding (2026-11-28):
    /// the strip is the way back to the tabs. Empty where there is nothing
    /// to say.
    pub the_strip_reading: Vec<AStripsWords>,
    /// This check's fixed upload bar, read the same way as in Transfers (`Dependency Upload & Remap` G14c).
    pub the_upload_bar: Option<crate::surface::transfers::ABar>,
    /// **The upload's count beside its bar** — *12 of 41 files*, *12 of 41
    /// files so far* while a linked file of the upload can still add to it.
    /// The header already says *Uploading…*, so the bar does not (`§ Tabs`,
    /// the second pass, 2026-11-28). Nothing where no upload of the check runs.
    pub the_upload_count: Option<Words>,
    /// **`Dependency Upload & Remap` G14d: the mark of the send register's
    /// state for this server and file**, the same the progress ask carries
    /// ([`the_sends_stand`]). A progress answer with another mark makes the
    /// page ask for the whole panel.
    pub the_sends_stand: Verbatim,
    /// **The tab's mark, following its header** — `§ Tabs`, 2026-11-28:
    /// `run` while it checks, uploads, stops or reconnects; `ask` while its
    /// replace-or-stop question waits; `bad` on *Needs attention*; empty
    /// otherwise.
    pub the_tabs_mark: Verbatim,
    /// ***No dependencies.***, where a finished check found no rows — `§ Tabs`,
    /// the second pass: the summary sentence that said it is gone.
    pub no_dependencies: Option<Prose>,
    /// **The folded *Notes* group, one line per kind** — the same section.
    /// Nothing where there is no note.
    pub the_notes: Option<TheNotes>,
}

/// **The folded *Notes* group**: its heading, how many lines it holds, and one
/// line per kind.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheNotes {
    pub heading: Prose,
    pub how_many: Verbatim,
    pub lines: Vec<ANotesLine>,
}

/// **One kind of note**, said once, opening to its items where it has any —
/// each bake folder or colour name with the `.blend` it came from, each folder
/// by its full path.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ANotesLine {
    pub which: Verbatim,
    pub said: Words,
    pub items: Vec<Words>,
}

/// **The tab row's names and words** — `Design/Dependency Upload & Remap §
/// Tabs`, 2026-11-28 (the Creator's note 1 on the Mac test copy). One tab
/// for each file the page holds open on a server, in the order it hands
/// them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheTabs {
    pub tabs: Vec<ATab>,
    /// The × on a tab, on hover and to a screen reader.
    pub close: Prose,
    /// ***N more***: the page puts the count before it, as a value.
    pub more: Prose,
    /// **The key that closes the shown tab with W** — `meta` (Cmd) on a Mac,
    /// `ctrl` elsewhere, as [`TheTable::adds_a_row_with`] says its own key.
    pub closes_with: Verbatim,
}

/// **One tab**: the file's name, cut in the middle where it is long so the
/// version and *.blend* at its end stay; in grey, the nearest folder where
/// its path differs from another open tab's of the same name; and the whole
/// path on the server, on hover.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ATab {
    /// The file's name, whole.
    pub name: Verbatim,
    /// **Where a long name is cut**: what may give way, and the end that
    /// stays. Both empty where the name is short and never cut.
    pub the_names_start: Verbatim,
    pub the_names_end: Verbatim,
    /// The folder that tells two same-named tabs apart, only while another
    /// open tab has the same name.
    pub folder: Option<Verbatim>,
    /// **Where that folder is cut, so the part that differs stays** — with
    /// `folder`, and only with it (the UI review of 2026-12-17, UI_O3).
    pub the_folders_cut: Option<TheFoldersCut>,
    pub hover: Verbatim,
}

/// **A folder in three parts**: what may give way before the part that
/// differs from the other tabs' folders, that part, and what may give way
/// after it. *lighting_sequence_* · *001* · nothing, beside *…002*. The three
/// read whole are the folder.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheFoldersCut {
    pub before: Verbatim,
    pub the_part_that_differs: Verbatim,
    pub after: Verbatim,
}

/// **`Dependency Upload & Remap` G14d: the progress ask's answer** — each
/// uploading row's bar, by its place, and the register's mark.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheBars {
    pub rows: Vec<ARowsBar>,
    pub the_upload_bar: Option<crate::surface::transfers::ABar>,
    pub the_sends_stand: Verbatim,
}

/// One row's bar on the progress ask's answer.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ARowsBar {
    pub at: Verbatim,
    pub bar: crate::surface::transfers::ABar,
}

/// One statement above the rows — not a row, not a warning, no action.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AStatement {
    pub which: Verbatim,
    pub said: Words,
    /// The drawing bolds the first sentence of the dropped-connection band.
    pub its_first_sentence_is_bold: bool,
    /// **The drawing bolds the last sentence of the folders line** where it
    /// says the search folders changed since this search.
    pub its_last_sentence_is_bold: bool,
    /// **The full path of each of the first values, in order**, which the page
    /// shows on hover — the folders line names a folder by its last folder
    /// name (`Design/Dependency Upload & Remap § The search folders on this
    /// panel`). Empty where nothing is shown on hover.
    pub the_full_paths: Vec<Verbatim>,
    /// **The act each named folder is a link to**, handed back with the
    /// folder's place in the line as its row — on the folders line, opening
    /// it in the computer's own file manager (the Creator's note 5 on the
    /// test copy). `None` where the names are not links.
    pub its_folders_open_with: Option<Verbatim>,
    /// **The one control on the line** — *Check again* on the folders line.
    pub control: Option<AControl>,
}

/// **A search folder added while the check runs** — `§ The search folders on
/// this panel`, as changed 2026-11-13: the names, each with its full path on
/// hover, and the grey words after them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheAddedWhileItRuns {
    pub said: Words,
    pub the_full_paths: Vec<Verbatim>,
    pub quiet: Prose,
}

/// A statement with no hover, no control and nothing bold but what is asked.
fn a_statement(which: &str, said: Words, its_first_sentence_is_bold: bool) -> AStatement {
    AStatement {
        which: Verbatim::new(which),
        said,
        its_first_sentence_is_bold,
        its_last_sentence_is_bold: false,
        the_full_paths: Vec::new(),
        its_folders_open_with: None,
        control: None,
    }
}

/// **The one failure shape's parts, composed here and drawn by
/// `theFailureShape`.** The order of the controls is this list's.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheFailure {
    pub which: Verbatim,
    /// **The plain sentence, and it is whole.** X7: a name, a version or a path
    /// never travels inside it; they sit under it, each under its own name.
    pub sentence: Prose,
    pub the_second_sentence: Option<Prose>,
    pub values: Vec<AValue>,
    pub controls: Vec<AShapesControl>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AValue {
    pub name: Prose,
    pub value: Verbatim,
}

/// One control in the failure shape's own order. `is` is the token
/// `web/the-failure-shape.js` routes on.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AShapesControl {
    pub is: Verbatim,
    pub label: Prose,
    pub act: Verbatim,
}

/// **The folders bar** — `§ Tabs`, the second pass after the Creator's
/// review (2026-11-28): the folders line and the bar holding *Search
/// folders…* became one bar. *Searched Current, HDRI, Textures.* (or the
/// search's progress and *Stop* while it runs), *Search folders changed since
/// this search.* where true, and in red where files are missing, *2 search
/// folders could not be read; is a drive disconnected?*; *Search folders…* at
/// its right.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheTools {
    pub how_far: Option<Words>,
    pub stop: Option<Prose>,
    /// ***Searched …***, the folders named by their last folder name, each a
    /// link that opens it ([`Self::its_folders_open_with`]) with its full
    /// path on hover. Nothing while the search runs or where nothing was
    /// searched.
    pub searched: Option<Words>,
    pub the_full_paths: Vec<Verbatim>,
    pub its_folders_open_with: Option<Verbatim>,
    /// ***Search folders changed since this search.***, bold.
    pub the_folders_changed: Option<Prose>,
    /// **The search folders that could not be read, in red, where files are
    /// missing** — their paths on hover. Where nothing is missing it is a
    /// line of *Notes*.
    pub not_read: Option<Words>,
    pub the_folders_not_read: Vec<Verbatim>,
    pub search_folders: Prose,
}

/// **The bar over a selection of two or more rows** — `§ Acting on many
/// rows`: *20 selected · Accept 3 · Choose a folder… · Ignore · Reject
/// match*. **It shows only the acts that apply to at least one chosen row**,
/// so an act that applies to none is `None` and is not drawn.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheSelectionBar {
    pub how_many: Words,
    /// *Accept K*, K the chosen rows with a proposal standing.
    pub accept: Option<Words>,
    pub choose_a_folder: Option<Prose>,
    pub ignore: Option<Prose>,
    pub undo_the_guess: Option<Prose>,
    /// ***Retry* and *Verify* over the chosen rows** — `§ Acting on many
    /// rows`, added 2026-11-12 (the four questions, scout 4.9): each takes
    /// every chosen row its own row's control would.
    pub retry: Option<Prose>,
    pub verify: Option<Prose>,
}

/// **A shift, stated once, in one sentence counting files** — and *Undo this
/// change* only where it found any (the twenty-eighth notes, note 15).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheShift {
    pub said: Words,
    pub undo: Option<Prose>,
}

/// **The summary sentence — the answer to the whole check** — `§ Above the
/// rows`, the first line under the title. **In stretches, each in its own
/// colour** (failed and missing red, not verified amber, already on the
/// server green, the rest none), drawn side by side with a space between
/// them unless a stretch joins the one before it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheSummary {
    pub parts: Vec<AFigure>,
}

/// **One stretch of the summary sentence and its colour.**
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AFigure {
    pub said: Words,
    pub colour: Verbatim,
    /// **It follows the stretch before it with nothing between them** — the
    /// comma of *, found so far.* and the closing full stop.
    pub joins: bool,
}

/// **The rows, in their groups.** No column headings and no checkbox since
/// the dependency check's fresh look (`§ A row`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheTable {
    pub groups: Vec<AGroup>,
    /// **The key that adds a row to the chosen ones or takes it away** —
    /// `meta` (Cmd) on a Mac, `ctrl` elsewhere (`§ Acting on many rows`).
    /// Which computer this is is the application's to say, so the page reads
    /// nothing of the window to know it.
    pub adds_a_row_with: Verbatim,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AGroup {
    pub which: Verbatim,
    pub heading: Prose,
    /// **The state's colour, which says what the user has to do** — `bad`,
    /// `busy`, `ok`, `idle`, or empty for *To upload*, which takes no colour
    /// and no dot. `Design/Dependency Upload & Remap § The seven states`,
    /// Creator-stated 2026-10-08 (sixth notes, note 4).
    pub colour: Verbatim,
    /// **How many rows the group holds**, and on *Already on the server* its
    /// size beside: *1 · 128 MB*.
    pub how_many: Words,
    /// **Folded away** — *Already on the server*, *Not used by any scene*
    /// and *Ignored*.
    pub folded: bool,
    /// ***To upload* carries an up arrow in the heading's ink in place of a
    /// dot** — `§ The seven states`, the Creator's twenty-eighth notes, note 8.
    pub marked_with_an_up_arrow: bool,
    /// ***Include all*, on the heading of *Not used by any scene*** — the
    /// twenty-eighth notes, note 14.
    pub include_all: Option<Prose>,
    /// ***Uploading*, where any row of the group is uploading** — the page
    /// draws a thin back-and-forth bar on the heading while the group is
    /// folded, named with these words. `Design/Dependency Upload & Remap § A
    /// folded group with an upload running`, the Creator's note 4 on the 0.4.0
    /// test copy. Nothing where no row of the group is uploading.
    pub uploading: Option<Prose>,
    pub rows: Vec<ARow>,
}

/// **One row, naming the file once** — `§ A row` since 2026-10-18.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ARow {
    /// The row's place in the sitting, which is what an act hands back.
    pub at: Verbatim,
    /// **The name** — the last part of what the file records.
    pub name: Verbatim,
    pub show_in_files: Option<crate::surface::render_settings::TheFileInFiles>,
    /// `§ A row`: *a row that is itself another `.blend` is coloured*, on its
    /// name.
    pub a_linked_blend: bool,
    /// **Its kind**, and how many files where it stands for a set:
    /// *Image*, *Cache · 340 files*.
    pub kind: Words,
    /// **One location**: the folder on this computer it uploads from, or *The
    /// file says:* and the folder as the `.blend` writes it.
    pub location: Words,
    /// **`Dependency Upload & Remap` G3a: the reading's own bytes**, shown on
    /// hover over the location, exactly as the `.blend` writes them.
    pub the_file_says: Verbatim,
    /// **Every note that applies, in `§ A row`'s fixed order.**
    pub notes: Vec<ANote>,
    pub size: Option<Verbatim>,
    /// `Dependency Upload & Remap` G14c: this row's own staged and expected bytes.
    pub upload_progress: Option<crate::surface::transfers::ABar>,
    /// **At most one visible action, and only where the state needs one.**
    pub action: Option<AControl>,
    pub more: Prose,
    pub more_items: Vec<AControl>,
    /// **Whether the row is chosen**, which takes the selected ground.
    pub chosen: bool,
    /// **Whether a click chooses it at all** — an ignored row is not in the
    /// list a selection is made from (`§ Acting on many rows`).
    pub choosable: bool,
}

/// **One note on a row**, in its colour, with what it names in full on hover
/// where it names a file by its last part.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ANote {
    pub said: Words,
    pub colour: Verbatim,
    pub hover: Option<Verbatim>,
    /// **A failure still standing**: the note is its reason, in red, and the
    /// row carries a cross last among its buttons, after its action and ⋯ —
    /// the drawing's *Failed* rows. `said` is empty.
    pub failure: Option<TheRowsFailure>,
    /// **An arbitrary pick's matches, after its note** (`§ A row`, the four
    /// questions, scout 2.17, 2026-11-12): the one in use first, then the
    /// others, each pressable. Empty on every other note.
    pub matches: Vec<AMatch>,
}

/// **One of an arbitrary pick's matches** — its place under the searched
/// folder, the whole location on hover, and its place in the answer's
/// candidates, which the press hands back.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AMatch {
    pub place: Verbatim,
    pub whole: Verbatim,
    pub in_use: bool,
    pub at: u32,
}

/// **A failure standing on a row**: the reason, drawn as a red note, and the
/// cross's label, drawn among the row's buttons.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheRowsFailure {
    pub sentence: Prose,
    pub clear_this: Prose,
}

/// **`§ Along the bottom`: only the button** — *Upload 2 files (90 MB)*, or
/// *Upload the 4 found so far*. The figures are the summary sentence's.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheFoot {
    pub upload: Words,
    pub upload_is_unavailable: bool,
    /// **Why it cannot be pressed, on hover** — *A check is running.* while a
    /// sitting runs (`Dependency Upload & Remap` A9i, the Creator's ruling 3 on
    /// the 0.4.0 test copy, round 5). Nothing where nothing is said.
    pub why_it_waits: Option<Prose>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheOverwrite {
    pub title: Prose,
    pub what_was_read: Vec<Prose>,
    pub location: Verbatim,
    /// **The browser's own live-job warning, not a second one** —
    /// `Dependency Upload & Remap` V3 gives its wording to `File Browser`, and
    /// this is that module's composition called.
    pub live_jobs: Option<TheLiveJobWarning>,
    pub the_folder: Option<Words>,
    /// **`Dependency Upload & Remap` A9j: when the same press may also not fit
    /// on the server**, joined into `#ckover` rather than opening a second box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub may_not_fit: Option<TheOverwriteMayNotFit>,
    pub stop: Prose,
    pub replace: Prose,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheOverwriteMayNotFit {
    pub sentence: Prose,
    pub sizes: Words,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TheFolderBox {
    pub opener: Prose,
    pub title: Prose,
    /// **Settings' search folders, listed first**, full paths in Settings'
    /// order, to read and never to edit — `Design/Dependency Upload & Remap §
    /// The search folders on this panel`, the Creator's note 7 on the test
    /// copy. Values (X7, X9). Empty where the list is empty or would not read,
    /// and then none of the three is drawn.
    pub the_folders: Vec<Verbatim>,
    pub your_search_folders: Prose,
    /// ***Change them in Settings***, which opens Settings' own list.
    pub change_them_in_settings: Prose,
    pub choose_a_folder: Prose,
    /// **The folder chosen and not yet added**, a value (X7, X9).
    pub chosen: Option<Verbatim>,
    pub what_adding_does: Vec<Words>,
    pub cancel: Prose,
    pub add: Prose,
}

// ════════════════════════════════════════════════════════════════════════════
// The commands
// ════════════════════════════════════════════════════════════════════════════

/// **The whole panel, in one answer.** A command rather than an event: the page
/// asking for the facts it draws, which is the shape every screen before this
/// one has. **A page that comes back asks again** (P8).
///
/// **`Desktop app and delivery` P5a: off the drawing thread.** It reads the
/// record and composes the panel, so it is an `async` command whose work runs
/// on a blocking worker; the page keeps one ask in flight per server. The
/// Creator's note 1 on the 0.4.0 test copy, round 3.
#[tauri::command]
pub async fn the_dependency_check_panel<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    server: String,
    file: Vec<u8>,
) -> TheCheck {
    let asked_of = server.clone();
    tauri::async_runtime::spawn_blocking(move || the_dependency_check_panel_now(&app, &server, &file))
        .await
        .unwrap_or_else(|_| the_panel_that_would_not_read(&asked_of))
}

/// **[`the_dependency_check_panel`]'s work**, on the blocking worker.
fn the_dependency_check_panel_now<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &[u8],
) -> TheCheck {
    use tauri::Manager as _;
    let file = crate::surface::render_settings::the_path_as_it_is_keyed(file);
    // **What the user calls the server, and Settings' list of search folders**,
    // read once and let go of before the run's own lock is taken (must-do 5).
    // The list is read through its keeper, never here (`Dependency Upload &
    // Remap` F1); where it would not read, nothing is compared.
    let started = app.try_state::<Mutex<crate::start::Started>>();
    let (the_servers_name, the_list_in_settings) = match started.as_ref().map(|started| started.lock()) {
        Some(Ok(started)) => (
            crate::surface::files::what_the_server_is_called(&started, server),
            started.record.as_ref().and_then(|record| {
                crate::record::dependency_records::the_searched_folder_list::read(record.connection())
                    .ok()
                    .map(|list| list.folders)
            }),
        ),
        _ => (None, None),
    };
    let mut known = what_the_run_knows(app, server, &file);
    known.the_list_in_settings = the_list_in_settings;
    match the_run_holds().lock() {
        Ok(held) => the_panel_knowing(&held, server, &file, the_servers_name.as_deref(), &known),
        // **L8a rather than an emptied panel.**
        Err(_) => the_panel_that_would_not_read(server),
    }
}

/// **L8a's panel**, where the run's own lock or the worker would not answer.
fn the_panel_that_would_not_read(server: &str) -> TheCheck {
    let mut panel = the_panel(&WhatTheRunHolds::default(), server, "", None);
    panel.instead = Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
    panel
}

/// **What the run holds about this check's sends**, read with no lock of
/// this panel's held and none of the record's — everything
/// [`WhatElseIsKnown`] carries but Settings' list.
fn what_the_run_knows<R: tauri::Runtime>(app: &tauri::AppHandle<R>, server: &str, file: &str) -> WhatElseIsKnown {
    use tauri::Manager as _;
    // **A press still counting, read before the files on their way**: a send is
    // counted before it enters the register and stops counting after, so read
    // in this order a drawing never finds neither and offers *Upload* again
    // (round 4 on the 0.4.0 test copy, note 2, the fresh look's point 5).
    let a_send_is_being_counted = crate::the_found_files_sent::a_send_is_being_counted(server, file);
    // **And which files are already on their way to this server, file by
    // file** — every time the panel is shown, so coming back to it from
    // Transfers shows which are going (`Dependency Upload & Remap` A9a, the
    // Creator's eighteenth notes, note 6).
    let on_its_way = crate::the_found_files_sent::the_files_on_their_way_to(server);
    // **`Dependency Upload & Remap` G14b: the readings the check's upload owes.**
    let the_send = crate::the_found_files_sent::the_readings_of_the_send(server, file);
    let moving = app.try_state::<std::sync::Arc<crate::downloading::TheRunsTransfers>>()
        .map(|run| run.what_is_under_way()).unwrap_or_default();
    // One byte snapshot for both the Transfers bar and per-row bars
    // (`Dependency Upload & Remap` G14c and `Dependency Upload & Remap` G14d).
    let (uploading, the_upload_bar) =
        crate::surface::transfers::the_checks_uploads_and_bar_held(&moving, server, file);
    let upload_progress = crate::the_found_files_sent::the_files_progress_on(server, &moving);
    let upload_size = crate::the_found_files_sent::the_checks_upload_size(server, file);
    // **`Dependency Upload & Remap` A9h: the other files' sends on this server.**
    let the_other_sends = crate::the_found_files_sent::the_other_files_sends_on(server, file);
    // **The server's connection, and whether it cut this check's upload** —
    // `§ When the connection drops mid-check`, 2026-11-28 (the Creator's note
    // 10 on the Mac test copy). Read on every ask, the progress ask's too, so
    // its mark moves with the connection and the page asks for the whole panel.
    let the_connection = app
        .try_state::<std::sync::Arc<crate::servers::a_period::ThePeriodsThisRun>>()
        .map(|periods| the_connection_reads(periods.what_is_true_of(server), periods.the_users_disconnect_is_closing(server)))
        .unwrap_or_default();
    let the_upload_was_cut = app
        .try_state::<std::sync::Arc<crate::downloading::TheRunsTransfers>>()
        .is_some_and(|run| crate::the_found_files_sent::the_last_send_was_cut(server, file, &run));
    WhatElseIsKnown {
        the_upload_bar,
        upload_progress,
        upload_size,
        the_list_in_settings: None,
        uploading,
        on_its_way,
        a_send_is_being_counted,
        the_send,
        the_other_sends,
        the_connection,
        the_upload_was_cut,
    }
}

/// **`Dependency Upload & Remap` G14d: the progress ask** — each uploading
/// row's bar and the register's mark, read from what the run holds alone. No
/// record lock is taken and nothing else is composed, so a byte report costs
/// the bars and no more. Off the drawing thread (`Desktop app and delivery`
/// P5a). The Creator's note 1 on the 0.4.0 test copy, round 3.
#[tauri::command]
pub async fn the_dependency_check_progress<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    server: String,
    file: Vec<u8>,
) -> TheBars {
    tauri::async_runtime::spawn_blocking(move || {
        let file = crate::surface::render_settings::the_path_as_it_is_keyed(&file);
        let known = what_the_run_knows(&app, &server, &file);
        match the_run_holds().lock() {
            Ok(held) => the_bars_knowing(&held, &server, &file, &known),
            Err(_) => TheBars { rows: Vec::new(), the_upload_bar: None, the_sends_stand: Verbatim::new("") },
        }
    })
    .await
    .unwrap_or_else(|_| TheBars { rows: Vec::new(), the_upload_bar: None, the_sends_stand: Verbatim::new("") })
}

/// **The tab row's names and words** — `Design/Dependency Upload & Remap §
/// Tabs`, 2026-11-28 (the Creator's note 1 on the Mac test copy). **The page
/// holds which files are open** — run-held, and nothing comes back after a
/// restart — and hands their exact bytes in the order they were opened; this
/// names them. It reads nothing but the bytes, so it runs where it is asked.
/// Each tab's mark comes with its own panel ([`TheCheck::the_tabs_mark`]).
#[tauri::command]
pub fn the_dependency_check_tabs(files: Vec<Vec<u8>>) -> TheTabs {
    the_tabs_named(&files)
}

/// **[`the_dependency_check_tabs`]'s work.**
pub fn the_tabs_named(files: &[Vec<u8>]) -> TheTabs {
    let paths: Vec<String> = files.iter().map(|file| crate::surface::render_settings::the_path_as_it_is_keyed(file)).collect();
    let names: Vec<String> = paths.iter().map(|path| the_last_part(path.as_bytes())).collect();
    let tabs = paths
        .iter()
        .enumerate()
        .map(|(at, path)| {
            let (start, end) = the_name_cut_in_the_middle(&names[at]);
            let folder = the_folder_that_tells_it_apart(at, &paths, &names);
            ATab {
                name: Verbatim::new(names[at].clone()),
                the_names_start: Verbatim::new(start),
                the_names_end: Verbatim::new(end),
                the_folders_cut: folder.as_ref().map(|(folder, others)| the_folder_cut_around_what_differs(folder, others)),
                folder: folder.map(|(folder, _)| Verbatim::new(folder)),
                hover: Verbatim::new(path.clone()),
            }
        })
        .collect();
    TheTabs {
        tabs,
        close: Prose::new(words::CLOSE),
        more: Prose::new(words::MORE_TABS),
        closes_with: Verbatim::new(if cfg!(target_os = "macos") { "meta" } else { "ctrl" }),
    }
}

/// **A long name cut in the middle, so the version and *.blend* at its end
/// stay** — `§ Tabs`: *hallwa…d_v3.blend*. The start gives way with an
/// ellipsis and the last ten letters never do, moved on past a separator so
/// the end does not open with one. **A name of fourteen letters or fewer is
/// never cut**, and both parts are empty.
fn the_name_cut_in_the_middle(name: &str) -> (String, String) {
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= 14 {
        return (String::new(), String::new());
    }
    let mut cut = letters.len() - 10;
    while matches!(letters[cut], '_' | '-' | '.' | ' ') && cut < letters.len() - 7 {
        cut += 1;
    }
    (letters[..cut].iter().collect(), letters[cut..].iter().collect())
}

/// **The nearest folder where this tab's path differs from every other open
/// tab of the same name** — `§ Tabs`: *shot.blend seq010* beside *shot.blend
/// seq020*, whose parent folders are both *lighting*. **Only while another
/// open tab has the same name**, compared byte for byte, so two names that
/// differ only in capitals are two names. Where no one folder differs from
/// all of them, the nearest that differs from any.
/// Returned with the other tabs' folders at the same depth, for
/// [`the_folder_cut_around_what_differs`]; a tab with no folder there has
/// none.
fn the_folder_that_tells_it_apart(at: usize, paths: &[String], names: &[String]) -> Option<(String, Vec<Option<String>>)> {
    let folders = |path: &str| -> Vec<String> {
        let mut parts: Vec<String> = path.split(['/', '\\']).filter(|part| !part.is_empty()).map(str::to_string).collect();
        parts.pop();
        parts
    };
    let others: Vec<Vec<String>> = (0..paths.len())
        .filter(|other| *other != at && names[*other] == names[at])
        .map(|other| folders(&paths[other]))
        .collect();
    if others.is_empty() {
        return None;
    }
    let mine = folders(&paths[at]);
    let up = |of: &[String], steps: usize| -> Option<String> { of.len().checked_sub(steps).and_then(|place| of.get(place)).cloned() };
    let deepest = others.iter().map(Vec::len).chain([mine.len()]).max().unwrap_or(0);
    let differs_from = |steps: usize, all: bool| -> Option<(String, Vec<Option<String>>)> {
        let folder = up(&mine, steps)?;
        let differ = |other: &Vec<String>| up(other, steps).as_ref() != Some(&folder);
        let it_does = if all { others.iter().all(differ) } else { others.iter().any(differ) };
        it_does.then(|| (folder, others.iter().map(|other| up(other, steps)).collect()))
    };
    (1..=deepest)
        .find_map(|steps| differs_from(steps, true))
        .or_else(|| (1..=deepest).find_map(|steps| differs_from(steps, false)))
}

/// **The folder cut around the part that differs from the other tabs'
/// folders at its depth** — the UI review of 2026-12-17, UI_O3: two tabs read
/// *shot.blend lighting_seq…* because the folder gave way from its end, where
/// *lighting_sequence_001* and *…002* differ. The part runs from the first
/// letter that differs from any of them to the last, widened to the
/// separators (`_`, `-`, `.`, space) around it, so *001* stays whole. A folder
/// the same as another's is passed over; where another tab has no folder at
/// that depth, the whole folder is the part that differs.
fn the_folder_cut_around_what_differs(folder: &str, others: &[Option<String>]) -> TheFoldersCut {
    let letters: Vec<char> = folder.chars().collect();
    let whole = TheFoldersCut {
        before: Verbatim::new(""),
        the_part_that_differs: Verbatim::new(folder),
        after: Verbatim::new(""),
    };
    let mut first = letters.len();
    let mut last = 0;
    for other in others {
        let Some(other) = other else { return whole };
        let theirs: Vec<char> = other.chars().collect();
        if theirs == letters {
            continue;
        }
        let same_start = letters.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
        let room = letters.len().min(theirs.len()) - same_start;
        let same_end = letters.iter().rev().zip(theirs.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
        first = first.min(same_start);
        last = last.max(letters.len() - same_end);
    }
    if first >= last {
        return whole;
    }
    let separator = |letter: &char| matches!(letter, '_' | '-' | '.' | ' ');
    while first > 0 && !separator(&letters[first - 1]) {
        first -= 1;
    }
    while last < letters.len() && !separator(&letters[last]) {
        last += 1;
    }
    let part = |from: usize, to: usize| -> Verbatim { Verbatim::new(letters[from..to].iter().collect::<String>()) };
    TheFoldersCut { before: part(0, first), the_part_that_differs: part(first, last), after: part(last, letters.len()) }
}

/// **The progress ask's answer, over what the run holds** — the same bar the
/// whole panel gives each row ([`the_rows_bar`]), and the same mark.
pub fn the_bars_knowing(held: &WhatTheRunHolds, server: &str, file: &str, known: &WhatElseIsKnown) -> TheBars {
    let known = &as_this_panel_reads_the_way(known);
    let ways = TheWaysLookedUp::of(known);
    let rows = held
        .sittings
        .get(&keyed(server, file))
        .map(|sitting| {
            let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
            sitting
                .rows
                .iter()
                .enumerate()
                .filter_map(|(at, one)| {
                    the_rows_bar(one, layout, known, &ways).map(|bar| ARowsBar { at: Verbatim::new(at.to_string()), bar })
                })
                .collect()
        })
        .unwrap_or_default();
    TheBars { rows, the_upload_bar: known.the_upload_bar.clone(), the_sends_stand: the_sends_stand(known) }
}

/// **The two readings every row's bar is matched against, looked up** —
/// `Dependency Upload & Remap` G14e: built once per answer, so each row costs a
/// lookup rather than a pass over every file of the upload.
pub struct TheWaysLookedUp {
    /// [`WhatElseIsKnown::on_its_way`].
    pub on_its_way: TheWayLookedUp,
    /// The landing places of [`WhatElseIsKnown::upload_progress`], in its order.
    pub the_reports: TheWayLookedUp,
}

impl TheWaysLookedUp {
    pub fn of(known: &WhatElseIsKnown) -> TheWaysLookedUp {
        let reported: Vec<MachineLocation> = known.upload_progress.iter().map(|(landing, ..)| landing.clone()).collect();
        TheWaysLookedUp {
            on_its_way: TheWayLookedUp::of(&known.on_its_way),
            the_reports: TheWayLookedUp::of(&reported),
        }
    }
}

/// **One row's byte bar** (`Dependency Upload & Remap` G14c): its files'
/// reports, or nought of what it sends while it waits on its way.
fn the_rows_bar(
    one: &ACheckedRow,
    layout: Option<&smoozy_job_files::layout::TheLayout>,
    known: &WhatElseIsKnown,
    ways: &TheWaysLookedUp,
) -> Option<crate::surface::transfers::ABar> {
    crate::the_found_files_sent::the_rows_upload_progress_by(one, layout, &known.upload_progress, &ways.the_reports).or_else(|| {
        crate::the_found_files_sent::the_row_is_on_its_way_by(one, layout, &ways.on_its_way)
            .then(|| crate::surface::transfers::ABar { value: 0, max: one.what_a_send_would_take().1 })
    })
}

/// **`Dependency Upload & Remap` G14d: the mark of the send register's state
/// for this server and file** — the files on their way, the upload's own
/// count and size, a press still counting and the send's readings. Bytes
/// moving change none of them; a file ending, a file joining or a reading
/// moving changes at least one.
pub fn the_sends_stand(known: &WhatElseIsKnown) -> Verbatim {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    // **Hashed as they stand, never printed first** (`Dependency Upload & Remap` G14e): printing every
    // landing place on every byte report grew with the file count.
    (&known.on_its_way, known.uploading, known.a_send_is_being_counted, known.upload_size, &known.the_other_sends, known.the_upload_bar.is_some())
        .hash(&mut hasher);
    // **And the connection** (the Creator's note 10 on the Mac test copy): a
    // byte report that lands as the line goes asks for the whole panel, never
    // only the bars under a header still saying *Uploading…*.
    (known.the_connection, known.the_upload_was_cut).hash(&mut hasher);
    format!("{:?}", &known.the_send).hash(&mut hasher);
    Verbatim::new(format!("{:016x}", hasher.finish()))
}

/// **The check is asked for** — the user asked for it by opening it.
///
/// **`Dependency Upload & Remap` G1 and `Dependency Upload & Remap` G14, driven**: the sitting runs off the
/// drawing thread (P5) in `crate::checking_a_file`, and the page is told each
/// time it has something new to draw (P7). **What this answers at once** is
/// only what stops a check before anything is asked of the machine — no live
/// connection, no placement, no Blender to read with (`Dependency Upload &
/// Remap` G2) — and nothing else. **Where the Blender cannot be resolved
/// without asking the machine for its list, the answer comes from the
/// sitting's thread** (step 10c's twelfth-pass fix piece 6).
///
/// **Off the drawing thread** (`Desktop app and delivery` P5a): the press
/// takes the check's own lock, and on the drawing thread it froze the window
/// for as long as anything else held it (the Creator's note 5 on the 0.4.0
/// test copy, round 5). The page waits for it before it opens the panel, as
/// before.
///
/// **`Dependency Upload & Remap` G17c: a press that is not `fresh` opens a
/// completed sitting of the file and starts none** — Files' *Check
/// dependencies…* (the Creator's ruling 4 on the 0.4.0 test copy, round 5).
/// Render Settings' links, offered only where that page finds the check stale,
/// and a send from Files through the check ask `fresh`.
#[tauri::command]
pub async fn the_check_is_started<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    server: String,
    file: Vec<u8>,
    fresh: Option<bool>,
) {
    let fresh = fresh.unwrap_or(false);
    let _ = tauri::async_runtime::spawn_blocking(move || the_check_is_started_now(app, server, file, fresh)).await;
}

/// **[`the_check_is_started`]'s work**, on the blocking worker.
pub fn the_check_is_started_now<R: tauri::Runtime>(app: tauri::AppHandle<R>, server: String, file: Vec<u8>, fresh: bool) {
    let keyed_as = crate::surface::render_settings::the_path_as_it_is_keyed(&file);
    let said = if keyed_as.is_empty() {
        None
    } else {
        a_check_is_pressed(&app, &server, &keyed_as, &file, fresh)
    };
    if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
        the_queue_is_told(&queue, an_act_said(&server, &keyed_as, said));
    }
}

/// **The local record, reached by the sitting off the drawing thread** — the
/// application's lock taken for each act alone.
struct TheApplicationsRecord<R: tauri::Runtime> {
    app: tauri::AppHandle<R>,
}

impl<R: tauri::Runtime> crate::uploading::TheRecordAnUploadWrites for TheApplicationsRecord<R> {
    fn with_the_record(&self, act: &mut dyn FnMut(&rusqlite::Connection)) -> bool {
        use tauri::Manager;
        let Some(started) = self.app.try_state::<Mutex<crate::start::Started>>() else {
            return false;
        };
        let Ok(started) = started.lock() else {
            return false;
        };
        match started.record.as_ref() {
            Some(record) => {
                act(record.connection());
                true
            }
            None => false,
        }
    }
}

/// **What a user's press of *Check dependencies…* or *Check again* finds**
/// before any check is begun — `Dependency Upload & Remap` A9f: a check of the
/// file running, or a send of its check in flight, and then the press opens
/// the panel on it and starts nothing (the Creator's notes 3 and 5 on the
/// 0.4.0 test copy, round 4). A running check is said first: the check after
/// an upload marks itself before the press of *Upload* is let go.
pub fn the_press_finds(held: &WhatTheRunHolds, server: &str, file: &str, known: &WhatElseIsKnown) -> Option<Prose> {
    let key = keyed(server, file);
    the_running_check_says(held, &key).or_else(|| {
        a_send_of_the_check_is_in_flight(held, &key, known)
            .then(|| Prose::new(crate::surface::render_settings::words::DEPENDENCIES_ARE_UPLOADING))
    })
}

/// **`Dependency Upload & Remap` A9f: the span of `Dependency Upload & Remap` A9e (a)** — the press of the
/// upload control held in hand until its send has ended and the check after it
/// has begun, a press still counting, a file of the send running or waiting,
/// or a reading it owes. `known` is read from the register before `held` is
/// taken, as every drawing reads them.
pub fn a_send_of_the_check_is_in_flight(held: &WhatTheRunHolds, key: &str, known: &WhatElseIsKnown) -> bool {
    known.a_send_is_being_counted || known.the_send.is_some() || held.the_sends_in_hand.contains_key(key)
}

/// **A user's press that starts a check** — Files' and Render Settings'
/// *Check dependencies…*, and the panel's *Check again* and *Check
/// dependencies*. **`Dependency Upload & Remap` A9f: it starts nothing while a
/// check of the file runs or a send of its check is in flight**, and says
/// which. The register is read first, then the run's hold. The check after an
/// upload is no press, and begins through [`the_check_is_begun`] directly.
///
/// **`Dependency Upload & Remap` G17c: a press that is not `fresh`, on a
/// completed sitting, opens it and starts none** ([`a_finished_check_opens`]),
/// and whether the server changed since is read beside it.
fn a_check_is_pressed<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    bytes: &[u8],
    fresh: bool,
) -> Option<Prose> {
    let known = WhatElseIsKnown {
        a_send_is_being_counted: crate::the_found_files_sent::a_send_is_being_counted(server, file),
        the_send: crate::the_found_files_sent::the_readings_of_the_send(server, file),
        ..WhatElseIsKnown::default()
    };
    // **The Blender the job would read with now, where the page can say it
    // without asking the server**, read before the check's own lock.
    let the_blender_now = (!fresh)
        .then(|| {
            crate::surface::render_settings::the_run_holds().lock().ok().and_then(|page| {
                match crate::surface::render_settings::the_version_resolved(&page, server, file) {
                    smoozy_render_settings::version::Resolution::NoVersionResolves(_) => None,
                    resolution => the_blender_resolved_on(&page, server, &resolution).ok(),
                }
            })
        })
        .flatten();
    let opened = match the_run_holds().lock() {
        Ok(held) => {
            if let Some(said) = the_press_finds(&held, server, file, &known) {
                return Some(said);
            }
            (!fresh)
                .then(|| a_finished_check_opens(&held, server, file, the_blender_now.as_ref()))
                .flatten()
        }
        Err(_) => return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
    };
    if let Some(of) = opened {
        whether_the_server_changed_is_read(app, server, file, of);
        return None;
    }
    the_check_is_begun(app, server, file, bytes)
}

/// **`Dependency Upload & Remap` G17c: a completed sitting of this file that a
/// press opens rather than checks again**, and what it is of. **None where it
/// runs, where an ending stands over it, where it was stopped or cut, or where
/// the Blender the job reads with now is not the one it read with** — a press
/// then checks again, as before. After a restart the run holds no sitting, so
/// a press checks again too (the Creator's ruling 4 on the 0.4.0 test copy,
/// round 5).
pub fn a_finished_check_opens(
    held: &WhatTheRunHolds,
    server: &str,
    file: &str,
    the_blender_now: Option<&BlenderIdentity>,
) -> Option<(crate::checking_a_file::TheSittingIsOf, std::time::SystemTime)> {
    let key = keyed(server, file);
    if held.checks_running.contains_key(&key) || held.files_being_read.contains(&key) || held.endings.contains_key(&key) {
        return None;
    }
    let sitting = held.sittings.get(&key)?;
    if sitting.completion != Some(Completion::Completed) || the_blender_now.is_some_and(|now| *now != sitting.read_with) {
        return None;
    }
    Some((sitting.of.clone()?, sitting.since_it_ended.at?))
}

/// **`Dependency Upload & Remap` G17c: whether something changed on the server
/// since the sitting ended** — the standing's marks (`Dependency Upload & Remap` V13, `Dependency Upload & Remap` V13a), and the
/// root's four values now against the standing's. A read that does not answer
/// claims nothing.
pub fn it_changed_since(standing: &CheckStanding, the_root_now: Option<&SourceReading>) -> bool {
    standing.replaced_since_check
        || standing.disturbed
        || the_root_now.is_some_and(|now| *now != standing.root_four_values)
}

/// **The sitting a press opened is marked changed, where it is still the one
/// that ended then.**
pub fn the_server_changed_since(held: &Mutex<WhatTheRunHolds>, key: &str, ended_at: std::time::SystemTime) -> bool {
    let Ok(mut held) = held.lock() else {
        return false;
    };
    match held.sittings.get_mut(key) {
        Some(sitting) if sitting.since_it_ended.at == Some(ended_at) => {
            sitting.since_it_ended.the_server_changed = true;
            true
        }
        _ => false,
    }
}

/// **`Dependency Upload & Remap` G17c's read at the press**: the standing from the record, then, where its
/// marks say nothing, the root's four values off this thread. The panel is told
/// where it changed.
fn whether_the_server_changed_is_read<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    (of, ended_at): (crate::checking_a_file::TheSittingIsOf, std::time::SystemTime),
) {
    use tauri::Manager;
    let key = keyed(server, file);
    let Some(started) = app.try_state::<Mutex<crate::start::Started>>() else {
        return;
    };
    let standing = {
        let Ok(started) = started.lock() else {
            return;
        };
        let Some(record) = started.record.as_ref() else {
            return;
        };
        crate::record::dependency_records::TheDependencyRecord::over(record.connection())
            .the_standing(&of.root, &of.machine)
            .ok()
            .flatten()
    };
    let Some(standing) = standing else {
        return;
    };
    let queue = app.try_state::<Arc<TheOneQueue>>().map(|queue| Arc::clone(queue.inner()));
    let told = {
        let (server, file) = (server.to_string(), file.to_string());
        move || {
            if let Some(queue) = &queue {
                the_queue_is_told(queue, an_act_said(&server, &file, None));
            }
        }
    };
    if it_changed_since(&standing, None) {
        if the_server_changed_since(the_run_holds(), &key, ended_at) {
            told();
        }
        return;
    }
    let Some(point) = app
        .try_state::<Arc<crate::servers::a_period::ThePeriodsThisRun>>()
        .and_then(|periods| periods.the_sessions_of(server))
        .filter(crate::servers::sessions::ThisServersSessions::a_connection_is_live)
    else {
        return;
    };
    let server = server.to_string();
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
            return;
        };
        let now = match runtime.block_on(crate::submitting::the_four_values_of(&point, &server, &of.file)) {
            smoozy_render_settings::readings::FourValuesNow::Answered(now) => Some(now),
            smoozy_render_settings::readings::FourValuesNow::TheChannelCannotAnswer => None,
        };
        if it_changed_since(&standing, now.as_ref()) && the_server_changed_since(the_run_holds(), &key, ended_at) {
            told();
        }
    });
}

/// `Design/Dependency Upload & Remap § A slow local read on macOS`:
/// every system answers a second press, including before the sitting starts.
fn the_running_check_says(held: &WhatTheRunHolds, key: &str) -> Option<Prose> {
    (held.checks_running.contains_key(key) || held.files_being_read.contains(key))
        .then(|| Prose::new(words::A_CHECK_IS_ALREADY_RUNNING))
}

#[cfg(target_os = "macos")]
fn the_macos_read_watch_is_forgotten(
    held: &mut WhatTheRunHolds,
    key: &str,
    status: &Arc<crate::platform::macos_file_access::ReadStatus>,
) {
    // A check and its upload can read at once, or the next check can start
    // while this one's worker ends. Remove only this worker's status.
    if let Some(reads) = held.macos_reads.get_mut(key) {
        reads.retain(|current| !Arc::ptr_eq(current, status));
        if reads.is_empty() { held.macos_reads.remove(key); }
    }
}

/// `Design/Dependency Upload & Remap § A slow local read on macOS`.
/// Shared by the check, linked readings during its upload, and folder decisions.
#[cfg(target_os = "macos")]
struct TheMacosReads {
    key: String,
    watching: crate::platform::macos_file_access::Watching,
}
#[cfg(target_os = "macos")]
impl Drop for TheMacosReads {
    fn drop(&mut self) {
        if let Ok(mut held) = the_run_holds().lock() {
            the_macos_read_watch_is_forgotten(&mut held, &self.key, &self.watching.status);
        }
    }
}
#[cfg(target_os = "macos")]
fn watch_local_reads<R: tauri::Runtime>(app: &tauri::AppHandle<R>, server: &str, file: &str) -> TheMacosReads {
    let queue = app.try_state::<Arc<TheOneQueue>>().map(|queue| Arc::clone(queue.inner()));
    let (server, file) = (server.to_string(), file.to_string());
    let key = keyed(&server, &file);
    let focus_app = app.clone();
    let watching = crate::platform::macos_file_access::Watching::start(
        std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default(),
        std::time::Duration::from_secs(2),
        Arc::new(move || {
            if let Some(queue) = &queue { the_queue_is_told(queue, an_act_said(&server, &file, None)); }
        }),
        Arc::new(move || crate::platform::macos_file_access::request_activation(&focus_app)),
    );
    if let Ok(mut held) = the_run_holds().lock() {
        held.macos_reads.entry(key.clone()).or_default().push(watching.status.clone());
    }
    TheMacosReads { key, watching }
}

/// **Everything a sitting starts from**, gathered with the application's lock
/// held for the gathering alone, and the sitting started.
fn the_check_is_begun<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    bytes: &[u8],
) -> Option<Prose> {
    use crate::checking_a_file::{TheSittingIsOf, TheUsersOwnComputer};
    // Answer before gathering anything that could ask the server again.
    if let Ok(held) = the_run_holds().lock() {
        if let Some(said) = the_running_check_says(&held, &keyed(server, file)) {
            return Some(said);
        }
        // **This very file going up: no check now** (`Design/Whole app § While
        // other work runs`, 2026-11-13) — it would describe a file about to be
        // replaced.
        if held.the_files_going_up.this_file_is_going_up(server, file.as_bytes()) {
            return Some(Prose::new(words::THIS_FILE_IS_UPLOADING));
        }
    }

    use smoozy_dependencies::bytes::{MachineLocation, StoredLocation};
    use smoozy_dependencies::record::MachineKey;
    use smoozy_file_browser::request::KeepsTheRequest as _;
    use smoozy_file_browser::uploading::{where_it_came_from, WhereItCameFrom};
    use tauri::Manager;

    let queue = app.try_state::<Arc<TheOneQueue>>().map(|queue| Arc::clone(queue.inner()))?;
    let point = app
        .try_state::<Arc<crate::servers::a_period::ThePeriodsThisRun>>()
        .and_then(|periods| periods.the_sessions_of(server))
        .filter(crate::servers::sessions::ThisServersSessions::a_connection_is_live);

    // **The application's own lock, for the gathering alone.**
    let started = app.try_state::<Mutex<crate::start::Started>>()?;
    let (row, requests, name) = {
        let Ok(started) = started.lock() else {
            return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
        };
        let name = crate::surface::files::what_the_server_is_called(&started, server);
        let Some(record) = started.record.as_ref() else {
            return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
        };
        let row = crate::record::server_rows::all(record.connection())
            .ok()
            .and_then(|rows| rows.into_iter().find(|row| row.local_server_identifier == server));
        let requests = crate::record::upload_requests::UploadRequests::over(record.connection())
            .every_request_for(&an_identity(server));
        (row, requests, name)
    };

    // **No live connection: `Render Settings` Q8's first ending, and nothing
    // asked** — handed to the diary once, the way every ending is.
    let Some(point) = point else {
        the_ending_lands(app, server, file, Ending::TheMachineCouldNotBeReached, None, false, name.as_deref());
        return None;
    };
    let Some(row) = row else {
        return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
    };
    let crate::servers::installation::WhereThePackageAreaIs::At(package_area) =
        crate::servers::installation::where_the_package_area_is(&row)
    else {
        return Some(Prose::new(words::NOT_SET_UP_ON_THIS_SERVER));
    };
    let Some(installation) = row
        .last_confirmed_installation_identity
        .as_deref()
        .and_then(|text| Identity::read_back(IdentityKind::Installation, text))
    else {
        return Some(Prose::new(words::NOT_SET_UP_ON_THIS_SERVER));
    };
    let server_row = an_identity(server);
    // **`Server Setup` B9: Smoozy's own Blender area is not a candidate**, at
    // the exact path the row's recorded layout composes — what the render
    // settings page passes to the same ask.
    let layout = crate::servers::installation::the_layout_recorded_for(&row);
    let own_area = layout.as_ref().map(smoozy_server_setup::blender::the_blender_area);

    // **`Dependency Upload & Remap` G2: the Blender the job will render with**,
    // resolved at once where the page holds the server's list, and answered at
    // once where none resolves. **Where no list is held, or no saved-with
    // version, it is resolved on the sitting's thread**, because that asks the
    // machine ([`the_blender_the_check_reads_with`]).
    // **The frames the job renders, as the page holds them now**
    // (`Dependency Upload & Remap`, *Colour spaces and image sequences*): what a
    // picture stored as a sequence needs is worked out over them.
    let the_jobs_frames = crate::surface::render_settings::the_run_holds()
        .lock()
        .ok()
        .and_then(|page| crate::surface::render_settings::the_frames_this_files_jobs_render(&page, server, file));
    let with_now = match crate::surface::render_settings::the_run_holds().lock() {
        Ok(page) => match crate::surface::render_settings::the_version_resolved(&page, server, file) {
            smoozy_render_settings::version::Resolution::NoVersionResolves(
                smoozy_render_settings::version::WhyNone::NoMachineInHand
                | smoozy_render_settings::version::WhyNone::NoSavedWithVersionToMatchOn,
            ) => None,
            resolution => Some(the_blender_resolved_on(&page, server, &resolution)),
        },
        Err(_) => return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
    };
    let with_now = match with_now {
        Some(Ok(with)) => Some(with),
        Some(Err(NoBlenderToReadWith::Said(said))) => return Some(Prose::new(said)),
        Some(Err(NoBlenderToReadWith::TheServerCouldNotBeAsked)) | None => None,
    };

    // **`Dependency Upload & Remap` K3's holding file: `File Browser` N6's
    // answer**, or K5's machine location where it has none (`File Browser`
    // N7a's third state). A request record that would not read is K5's case
    // too: nothing is guessed.
    let holding = match requests
        .ok()
        .map(|requests| where_it_came_from(&requests, &server_row, bytes, Some(&installation)))
    {
        Some(WhereItCameFrom::TheSourcePath(source)) => {
            HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(&source))
        }
        _ => HoldingFile::OnTheMachineWithNoKnownLocalOrigin {
            machine: MachineKey::of(server_row.clone(), installation.clone()),
            location: MachineLocation::composed(bytes.to_vec()),
        },
    };
    let machine = MachineKey::of(server_row, installation);
    let bytes = bytes.to_vec();
    let the_files_bytes = bytes.clone();

    // **From here the check is reading the file, and the panel says so** —
    // before the Blender is resolved and before the machine answers its first
    // question, so the panel asked for next never draws *nothing was read*
    // over a check that is starting. The Creator's note 8 on the test copy.
    let key = keyed(server, file);
    let this_press_marked_it = the_run_holds()
        .lock()
        .map(|mut held| {
            match &the_jobs_frames {
                Some(frames) => held.the_jobs_frames.insert(key.clone(), frames.clone()),
                None => held.the_jobs_frames.remove(&key),
            };
            the_file_is_about_to_be_read(&mut held, &key)
        })
        .unwrap_or(false);
    // Another press may have claimed the check during the gathering above.
    if !this_press_marked_it {
        return Some(Prose::new(words::A_CHECK_IS_ALREADY_RUNNING));
    }
    // **A check that ends before its sitting starts takes the mark off**;
    // once it starts, `crate::checking_a_file` owns the mark.
    let no_longer_read = move || {
        if this_press_marked_it {
            if let Ok(mut held) = the_run_holds().lock() {
                held.files_being_read.remove(&key);
            }
        }
    };

    // **P5: the sitting runs off the drawing thread**, and the page is told
    // each time it has something new to draw. **The Blender is resolved there
    // too**, since resolving it may ask the machine for its list.
    let app = app.clone();
    let (server, file) = (server.to_string(), file.to_string());
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok();
        // **`Dependency Upload & Remap` G2: the Blender the job will render
        // with**, and where there is none, why — said the way every answer
        // an act cannot give is said.
        let with = match with_now {
            Some(with) => Ok(with),
            None => the_blender_the_check_reads_with(
                crate::surface::render_settings::the_run_holds(),
                &server,
                &file,
                || {
                    let (asked, the_disk_reads_full) = match &runtime {
                        Some(runtime) => {
                            runtime.block_on(crate::submitting::the_blenders_on_the_machine_and_its_disk(
                                &point,
                                &server,
                                own_area.as_deref(),
                            ))
                        }
                        None => (
                            smoozy_render_settings::acting::versions::TheVersionListAsk::TheMachineCouldNotBeAsked,
                            false,
                        ),
                    };
                    // **`Server Setup` R1b's comparison, at `Server Setup`
                    // B12's moment of `Render Settings` asking for the version
                    // list**, which this check asks on that page's behalf.
                    // Added 2026-10-12.
                    crate::servers::the_driver_swap::the_search_is_compared(&app, &server, &asked);
                    (asked, the_disk_reads_full)
                },
                || {
                    runtime.as_ref().and_then(|runtime| {
                        runtime.block_on(crate::surface::files::the_saved_with_version_of(
                            &point,
                            &server,
                            &the_files_bytes,
                            true,
                        ))
                    })
                },
            ),
        };
        let with = match with {
            Ok(with) => with,
            Err(NoBlenderToReadWith::Said(said)) => {
                no_longer_read();
                the_queue_is_told(&queue, an_act_said(&server, &file, Some(Prose::new(said))));
                return;
            }
            Err(NoBlenderToReadWith::TheServerCouldNotBeAsked) => {
                the_ending_lands(&app, &server, &file, Ending::TheMachineCouldNotBeReached, None, false, name.as_deref());
                no_longer_read();
                the_queue_is_told(&queue, an_act_said(&server, &file, None));
                return;
            }
        };
        let sitting = TheSittingIsOf {
            server: server.clone(),
            file: file.clone(),
            root: MachineLocation::composed(bytes.clone()),
            holding,
            with: with.clone(),
            machine,
            layout,
        };
        let told = {
            let (queue, server, file) = (Arc::clone(&queue), server.clone(), file.clone());
            move || the_queue_is_told(&queue, an_act_said(&server, &file, None))
        };
        let door = TheApplicationsRecord { app: app.clone() };
        let came_to = match &runtime {
            Some(runtime) => {
                let mut machine = crate::reading_the_file::ThisServersMachine {
                    sessions: &point,
                    package_area: &package_area,
                    server: &server,
                };
                let checking = crate::checking_a_file::the_check_runs(
                    &mut machine, &door, &TheUsersOwnComputer, the_run_holds(), &sitting, &told,
                );
                // Windows and Linux keep their existing reads and focus.
                #[cfg(target_os = "macos")]
                let access = watch_local_reads(&app, &server, &file);
                #[cfg(target_os = "macos")]
                let checking = access.watching.status.clone().while_polled(checking);
                runtime.block_on(checking)
            }
            // **No sitting ran, so its mark is taken off here**; a sitting
            // that ran takes its own off, and one that joined a running check
            // leaves that check's mark alone.
            None => {
                no_longer_read();
                crate::checking_a_file::TheCheckCameTo::ItGaveNothing(Ending::TheMachineCouldNotBeReached)
            }
        };
        // **`§ When the file could not be read at all`, 2026-11-04: where the server
        // took no reading, the Set up tab's own reading says whether this server's
        // setup stands stopped.** A Blender that ran says nothing about a setup.
        let the_setup_stands_stopped = matches!(
            came_to,
            crate::checking_a_file::TheCheckCameTo::ItGaveNothing(Ending::NotAReadingAndNoneOfTheThreeEndingsFits)
        ) && crate::setting_up::the_setup_on(&app, &point, &server)
            .is_some_and(|read| crate::surface::set_up::a_stopped_setup_stands(&read));
        let said = the_sitting_came_to(&app, &server, &file, came_to, &with, name.as_deref(), the_setup_stands_stopped);
        the_queue_is_told(&queue, an_act_said(&server, &file, said));
    });
    None
}

/// **Why no check runs, where no Blender resolves for this file.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoBlenderToReadWith {
    /// Said at once, in the render settings panel's own words.
    Said(&'static str),
    /// **The server could not be asked for its Blenders**, so the check ends
    /// the way a check that could not reach the server ends (`Render Settings`
    /// Q8's first ending).
    TheServerCouldNotBeAsked,
}

/// **`Dependency Upload & Remap` G2: the Blender the job will render with**,
/// resolved by `Render Settings` B2a whether or not that page is open.
///
/// **Where no page holds the server's list, the check asks for it** —
/// `Render Settings` B2a's own *"a fresh … list … the same list ask"*,
/// through the one ask the page uses — and the list it gets is
/// landed where the page keeps its own (`Server Setup` B12: period-held), so
/// the two cannot resolve differently. *(Until step 10c's twelfth-pass fix
/// piece 6 a check started from Files on a server whose render settings had
/// not been opened resolved over no list, and said* This server has no
/// Blender. *on a server holding two.)*
///
/// **Where no page holds the file's saved-with version, the check reads it** —
/// `Render Settings` B2's one source, `File Browser` L7's reading of the file's
/// opening bytes, the same reading the page takes — and lands it where the
/// page keeps its own. *(Until step 10c's twelfth-pass fix piece 6b nothing in
/// the application took that reading, so a check with no Blender picked said*
/// This file does not say which Blender saved it *of every file.)*
///
/// **Where none resolves, the reason is named in the render settings panel's
/// own words** (`Render Settings` B5; `Render Settings` B5a; met at the check): *This server
/// has no Blender.* only where the list is empty.
pub fn the_blender_the_check_reads_with<A: Into<TheListAndItsDisk>>(
    page: &Mutex<crate::surface::render_settings::WhatTheRunHolds>,
    server: &str,
    file: &str,
    ask_for_the_list: impl FnOnce() -> A,
    read_the_saved_with_version: impl FnOnce() -> Option<String>,
) -> Result<BlenderIdentity, NoBlenderToReadWith> {
    use smoozy_render_settings::version::{Resolution, WhyNone};
    let resolved = || match page.lock() {
        Ok(page) => Ok(crate::surface::render_settings::the_version_resolved(&page, server, file)),
        Err(_) => Err(NoBlenderToReadWith::Said(words::THE_RECORD_WOULD_NOT_READ)),
    };
    let mut resolution = resolved()?;
    if resolution == Resolution::NoVersionResolves(WhyNone::NoMachineInHand) {
        // **The ask runs with no lock held**: it reads the machine.
        let TheListAndItsDisk(asked, the_disk_reads_full) = ask_for_the_list().into();
        match page.lock() {
            Ok(mut page) => crate::surface::render_settings::the_version_list_came_back_with_the_disk(
                &mut page,
                server,
                asked,
                the_disk_reads_full,
            ),
            Err(_) => return Err(NoBlenderToReadWith::Said(words::THE_RECORD_WOULD_NOT_READ)),
        }
        resolution = resolved()?;
    }
    if resolution == Resolution::NoVersionResolves(WhyNone::NoSavedWithVersionToMatchOn) {
        // **`Render Settings` B2's one source, read where no page handed it**
        // — `File Browser` L7's reading, taken with no lock held, and landed
        // where the page keeps its own so the two cannot resolve differently.
        if let Some(version) = read_the_saved_with_version() {
            match page.lock() {
                Ok(mut page) => crate::surface::render_settings::the_saved_with_version_lands(
                    &mut page, server, file, &version,
                ),
                Err(_) => return Err(NoBlenderToReadWith::Said(words::THE_RECORD_WOULD_NOT_READ)),
            }
            resolution = resolved()?;
        }
    }
    // **`Render Settings` B5 as added 2026-11-11: where no build answered
    // and the server's disk reads full, the check says so**, and never that
    // the server has no Blender.
    match page.lock() {
        Ok(page) => the_blender_resolved_on(&page, server, &resolution),
        Err(_) => Err(NoBlenderToReadWith::Said(words::THE_RECORD_WOULD_NOT_READ)),
    }
}

/// **[`the_blender_resolved`], on the page's own word about the server's
/// disk** (`Render Settings` B5 as added 2026-11-11): where no build answered
/// and the disk reads full, the reason is that, and never that the server has
/// no Blender. Both of the check's routes to a Blender end here (Sol's third
/// point on the full disk).
fn the_blender_resolved_on(
    page: &crate::surface::render_settings::WhatTheRunHolds,
    server: &str,
    resolution: &smoozy_render_settings::version::Resolution,
) -> Result<BlenderIdentity, NoBlenderToReadWith> {
    match the_blender_resolved(resolution) {
        Err(NoBlenderToReadWith::Said(said))
            if said == words::NO_BLENDER_ON_THIS_SERVER && page.the_disk_reads_full_on.contains(server) =>
        {
            Err(NoBlenderToReadWith::Said(words::THE_SERVERS_DISK_IS_FULL))
        }
        resolved => resolved,
    }
}

/// **A list the check asked for, and what the same search read of the
/// server's disk** — a list alone says nothing of the disk.
pub struct TheListAndItsDisk(pub smoozy_render_settings::acting::versions::TheVersionListAsk, pub bool);

impl From<smoozy_render_settings::acting::versions::TheVersionListAsk> for TheListAndItsDisk {
    fn from(asked: smoozy_render_settings::acting::versions::TheVersionListAsk) -> Self {
        TheListAndItsDisk(asked, false)
    }
}

impl From<(smoozy_render_settings::acting::versions::TheVersionListAsk, bool)> for TheListAndItsDisk {
    fn from((asked, the_disk_reads_full): (smoozy_render_settings::acting::versions::TheVersionListAsk, bool)) -> Self {
        TheListAndItsDisk(asked, the_disk_reads_full)
    }
}

/// **The resolution, read as the Blender to read with or the reason there is
/// none.**
fn the_blender_resolved(
    resolution: &smoozy_render_settings::version::Resolution,
) -> Result<BlenderIdentity, NoBlenderToReadWith> {
    use smoozy_render_settings::version::WhyNone;
    match smoozy_dependencies::check::the_version_to_read_with(resolution) {
        Ok(with) => Ok(with),
        Err(smoozy_dependencies::check::NoCheckRuns::NoVersionResolves(why)) => Err(match why {
            WhyNone::TheListIsEmpty => NoBlenderToReadWith::Said(words::NO_BLENDER_ON_THIS_SERVER),
            WhyNone::NoSavedWithVersionToMatchOn => NoBlenderToReadWith::Said(words::NOTHING_TO_MATCH_ON),
            WhyNone::NothingButBuildsBelowTheFloor => {
                NoBlenderToReadWith::Said(words::SMOOZY_DOES_NOT_CHOOSE_BELOW_THE_FLOOR)
            }
            // **No list, after the ask: the machine could not be asked.**
            WhyNone::NoMachineInHand => NoBlenderToReadWith::TheServerCouldNotBeAsked,
        }),
    }
}

/// **Where a sitting's ending lands, and what the panel is told.**
fn the_sitting_came_to<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    came_to: crate::checking_a_file::TheCheckCameTo,
    with: &BlenderIdentity,
    name: Option<&str>,
    the_setup_stands_stopped: bool,
) -> Option<Prose> {
    use crate::checking_a_file::TheCheckCameTo;
    match came_to {
        TheCheckCameTo::TheSittingStands(_) => None,
        TheCheckCameTo::ItJoinedTheOneRunning => Some(Prose::new(words::A_CHECK_IS_ALREADY_RUNNING)),
        TheCheckCameTo::ItGaveNothing(ending) => {
            the_ending_lands(app, server, file, ending, Some(with.clone()), the_setup_stands_stopped, name);
            None
        }
        TheCheckCameTo::TheRecordRefusedAWrite => Some(Prose::new(words::THE_CHANGE_WAS_NOT_SAVED)),
        TheCheckCameTo::TheRecordWouldNotRead => Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
    }
}

/// **An ending, landed in the one place endings land** — the application's
/// lock before the run's.
fn the_ending_lands<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    ending: Ending,
    read_with: Option<BlenderIdentity>,
    the_setup_stands_stopped: bool,
    name: Option<&str>,
) {
    use tauri::Manager;
    let started = app.try_state::<Mutex<crate::start::Started>>();
    let started = started.as_ref().and_then(|started| started.lock().ok());
    let Ok(mut held) = the_run_holds().lock() else {
        return;
    };
    let _ = an_ending_is_held(
        &mut held,
        server,
        file,
        ending,
        read_with,
        the_setup_stands_stopped,
        &crate::surface::render_settings::TheDiaryInHand {
            diary: started.as_ref().and_then(|started| started.diary.as_ref()),
            run: started.as_ref().and_then(|started| started.run.as_ref()),
            the_servers_name: name.unwrap_or_default(),
        },
    );
}

/// **What an act on this panel is.** H34: a closed request type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TheAct {
    CheckAgain,
    // **The same act as *Check again*, under the check's own name**, where no
    // check of the file is held — the Creator's thirteenth notes, note 2.
    CheckDependencies,
    ClearTheEnding,
    ClearTheStatement,
    ClearARowsFailure,
    // **Choosing rows the way a file manager does** — `§ Acting on many
    // rows`, the dependency check's fresh look, decision 2: a click chooses
    // that row alone, Shift-click the range from the last one clicked, and
    // Cmd-click (Ctrl-click on Windows) adds a row or takes it away. Until
    // then each row had a checkbox (`select-a-row`, `select-every-row`).
    ChooseARow,
    ChooseARange,
    AddOrTakeARow,
    // **The chosen rows of folded groups let go** — `§ Acting on many rows`,
    // 2026-12-19.
    LetGoOfFoldedRows,
    StopTheSearch,
    StopTheOverwrite,
    CancelMayNotFit,
    // A decision about the user's own computer — `Dependency Upload & Remap` K4.
    Locate,
    // **One of an arbitrary pick's matches, pressed** — *Locate…*'s own
    // decision with that file (`§ A row`, scout 2.17). `pick` names it.
    PickAMatch,
    SetAside,
    Restore,
    // **A row no scene uses put back among the files that upload, or all of
    // them** — `Dependency Upload & Remap` K4's included mark, the
    // twenty-eighth notes, note 14.
    Include,
    IncludeAll,
    UndoTheGuess,
    Accept,
    UseIt,
    ChooseAFolder,
    UndoTheShift,
    ChooseASearchFolder,
    AddASearchFolder,
    // A searched folder's name on the folders line, opened in the computer's
    // own file manager — the Creator's note 5 on the test copy. `row` is its
    // place in the line.
    OpenASearchedFolder,
    // An act that needs the server.
    TryAgain,
    Confirm,
    Upload,
    AdminAccess,
    Replace,
    UploadAnyway,
}

/// Check a revealed path on the normal file-reading session before opening Files.
#[tauri::command]
pub async fn the_dependency_reveal_is_checked<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    server: String,
    mut folder: Vec<u8>,
    name: Vec<u8>,
) -> Result<(), Prose> {
    use crate::servers::a_period::ThePeriodsThisRun;
    use smoozy_server_protocol::subsystem::{StatusCode, SubsystemFailure};
    use tauri::Manager;

    let unavailable = || Prose::new(words::REVEAL_UNAVAILABLE);
    if !folder.starts_with(b"/") || name.is_empty() || name.contains(&b'/') {
        return Err(unavailable());
    }
    if !folder.ends_with(b"/") {
        folder.push(b'/');
    }
    folder.extend_from_slice(&name);
    let point = app
        .try_state::<Arc<ThePeriodsThisRun>>()
        .and_then(|periods| periods.the_sessions_of(&server))
        .ok_or_else(unavailable)?;
    let result = point.a_reading(true, move |subsystem| {
        Box::pin(async move { subsystem.stat(&folder).await.map(|_| ()) })
    }).await;
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(SubsystemFailure::TheServerRefused(StatusCode::NoSuchFile))) => {
            Err(Prose::new(words::REVEAL_MISSING))
        }
        _ => Err(unavailable()),
    }
}

/// **An act on this panel.** The answer comes back as an event and the page asks
/// again (P6).
///
/// **`async`, because three acts put the system's own picker up first** — see
/// [`crate::picker::asked`].
#[tauri::command]
pub async fn an_act_on_the_check<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    server: String,
    file: Vec<u8>,
    act: TheAct,
    row: Option<u32>,
    pick: Option<u32>,
    folded: Option<Vec<String>>,
) {
    use tauri::Manager;
    let bytes = file;
    let file = crate::surface::render_settings::the_path_as_it_is_keyed(&bytes);
    let row = row.map(|at| at as usize);
    if let (Some(folded), Ok(mut held)) = (folded, the_run_holds().lock()) {
        held.folded.insert(keyed(&server, &file), folded);
    }
    let said = match act {
        // **No press of the panel's own**, so what the last one said stays.
        TheAct::LetGoOfFoldedRows => {
            the_run_holds().lock().ok().and_then(|mut held| the_act_is_taken(&mut held, &server, &file, act, None))
        }
        TheAct::PickAMatch => match the_match_picked(server.as_str(), &file, row, pick) {
            Some(path) => a_decision_looks_at_the_disk(&app, &server, &file, crate::checking_a_file::ADecision::Locate(path), row).await,
            None => None,
        },
        _ => the_act_is_answered(&app, &server, &file, &bytes, act, row).await,
    };
    if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
        the_queue_is_told(&queue, an_act_said(&server, &file, said));
    }
}

/// **The match a press names** — the whole location of the `pick`th of the
/// row's arbitrary pick, as the answer holds it. Nothing where the row no
/// longer carries one (its answer changed since it was drawn).
fn the_match_picked(server: &str, file: &str, row: Option<usize>, pick: Option<u32>) -> Option<Vec<u8>> {
    let held = the_run_holds().lock().ok()?;
    let one = held.sittings.get(&keyed(server, file)).and_then(|sitting| sitting.rows.get(row?))?;
    the_match_on(one, pick? as usize)
}

fn the_match_on(one: &ACheckedRow, pick: usize) -> Option<Vec<u8>> {
    match &one.the_answer()?.resolution.as_ref()?.how {
        HowResolved::TheSearch { arbitrary: Some(arbitrary), .. } => {
            arbitrary.among.get(pick).map(|one| one.as_bytes().to_vec())
        }
        _ => None,
    }
}

/// **A decision, taken with the application's lock before the run's**, over
/// the connection that lock holds.
fn a_decision_is_saved<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    decision: crate::checking_a_file::ADecision,
    row: Option<usize>,
) -> Option<Prose> {
    use crate::checking_a_file::{a_decision_is_taken, OverOneConnection, TheUsersOwnComputer, WhatADecisionCameTo};
    use tauri::Manager;
    let started = app.try_state::<Mutex<crate::start::Started>>()?;
    let Ok(started) = started.lock() else {
        return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
    };
    let Some(record) = started.record.as_ref() else {
        return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
    };
    let Ok(mut held) = the_run_holds().lock() else {
        return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
    };
    match a_decision_is_taken(
        &mut held,
        &keyed(server, file),
        decision,
        row,
        &OverOneConnection(record.connection()),
        &TheUsersOwnComputer,
    ) {
        WhatADecisionCameTo::Taken | WhatADecisionCameTo::NothingToTake => None,
        WhatADecisionCameTo::NotSaved => Some(Prose::new(words::THE_CHANGE_WAS_NOT_SAVED)),
    }
}

/// **`Dependency Upload & Remap` G14e: a send's file endings are told at most
/// twice a second**, and the last of them always within that half second. Small
/// files end by the dozen each second, and each ending told the panel, Render
/// Settings and Transfers to ask again (the Creator's note 5 on the 0.4.0 test
/// copy, round 5).
pub const A_SENDS_ENDINGS_ARE_TOLD_AT_MOST_EVERY: std::time::Duration = std::time::Duration::from_millis(500);

/// **What a file's ending comes to**: told now, told once the half second is
/// up, or already owed by an earlier ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnEndingIsTold {
    Now,
    After(std::time::Duration),
    AlreadyOwed,
}

/// **When a send last told the page, and whether a tell is owed** — held for
/// the send alone.
#[derive(Debug, Default)]
pub struct TheEndingsTold {
    last: Option<std::time::Instant>,
    owed: bool,
}

impl TheEndingsTold {
    /// **A file ended at `now`.**
    pub fn a_file_ended(&mut self, now: std::time::Instant) -> AnEndingIsTold {
        if self.owed {
            return AnEndingIsTold::AlreadyOwed;
        }
        match self.last.map(|at| now.saturating_duration_since(at)) {
            Some(since) if since < A_SENDS_ENDINGS_ARE_TOLD_AT_MOST_EVERY => {
                self.owed = true;
                AnEndingIsTold::After(A_SENDS_ENDINGS_ARE_TOLD_AT_MOST_EVERY - since)
            }
            _ => {
                self.last = Some(now);
                AnEndingIsTold::Now
            }
        }
    }

    /// **The owed tell is made at `now`.**
    pub fn the_owed_tell_is_made(&mut self, now: std::time::Instant) {
        self.owed = false;
        self.last = Some(now);
    }
}

/// **The door a send writes through**: the application's own record, one short
/// act at a time, and **the panel and Transfers told** as its files move —
/// `Desktop app and delivery` P7 and P8.
struct TheSendsDoor<R: tauri::Runtime> {
    app: tauri::AppHandle<R>,
    server: String,
    file: String,
    /// **`Dependency Upload & Remap` G14e: the endings told at most twice a second.**
    told: Arc<Mutex<TheEndingsTold>>,
    /// **And another check's, each on its own** (`Dependency Upload & Remap` A9h).
    told_to_others: Arc<Mutex<BTreeMap<String, TheEndingsTold>>>,
}

impl<R: tauri::Runtime> TheSendsDoor<R> {
    /// **Transfers and this panel told that a file ended.**
    fn an_ending_is_told(app: &tauri::AppHandle<R>, server: &str, file: &str) {
        use tauri::Manager;
        crate::surface::transfers::the_transfers_moved(app);
        if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
            the_queue_is_told(&queue, an_act_said(server, file, None));
        }
    }

    /// **Another check told that a file it holds ended**, on its own act event.
    fn another_check_is_told(app: &tauri::AppHandle<R>, server: &str, file: &str) {
        use tauri::Manager;
        if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
            the_queue_is_told(&queue, an_act_said(server, file, None));
        }
    }
}

impl<R: tauri::Runtime> crate::uploading::TheRecordAnUploadWrites for TheSendsDoor<R> {
    fn with_the_record(&self, act: &mut dyn FnMut(&rusqlite::Connection)) -> bool {
        crate::uploading::TheRecordAnUploadWrites::with_the_record(&TheApplicationsRecord { app: self.app.clone() }, act)
    }

    /// The run's own reading, for the overwrite box's live-job line (`File
    /// Browser` W5a). Step 10c's Files' owed acts piece 1.
    fn the_last_queue_reading(
        &self,
        server: &str,
    ) -> Option<smoozy_queue_history::acting::adoption::TheMachinesWorkingState> {
        crate::surface::files::the_last_queue_reading(&self.app, server)
    }

    /// **`Dependency Upload & Remap` G14e: at most twice a second, the last ending always told** — a delay
    /// inside the send's own run (`Desktop app and delivery` P10b), which tells
    /// the page once and asks nothing.
    fn a_transfer_moved(&self) {
        let told = self
            .told
            .lock()
            .map(|mut told| told.a_file_ended(std::time::Instant::now()))
            .unwrap_or(AnEndingIsTold::Now);
        match told {
            AnEndingIsTold::Now => Self::an_ending_is_told(&self.app, &self.server, &self.file),
            AnEndingIsTold::AlreadyOwed => {}
            AnEndingIsTold::After(wait) => {
                let (app, server, file, held) = (self.app.clone(), self.server.clone(), self.file.clone(), Arc::clone(&self.told));
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(wait).await;
                    if let Ok(mut held) = held.lock() {
                        held.the_owed_tell_is_made(std::time::Instant::now());
                    }
                    Self::an_ending_is_told(&app, &server, &file);
                });
            }
        }
    }

    /// **Bytes moved inside a file: Transfers is told and this panel is
    /// not**, since nothing it draws moves with them.
    fn a_transfer_is_moving(&self) {
        crate::surface::transfers::the_transfers_moved(&self.app);
    }

    /// **`Dependency Upload & Remap` A9h: another check on this server is told**
    /// on its own act event, which its panel and Render Settings ask again on.
    /// **At most twice a second for each other check, the last always told**
    /// (`Dependency Upload & Remap` G14e), as this send's own endings are.
    fn another_check_moved(&self, file: &str) {
        let told = self
            .told_to_others
            .lock()
            .map(|mut told| told.entry(file.to_string()).or_default().a_file_ended(std::time::Instant::now()))
            .unwrap_or(AnEndingIsTold::Now);
        match told {
            AnEndingIsTold::Now => Self::another_check_is_told(&self.app, &self.server, file),
            AnEndingIsTold::AlreadyOwed => {}
            AnEndingIsTold::After(wait) => {
                let (app, server, file, held) = (self.app.clone(), self.server.clone(), file.to_string(), Arc::clone(&self.told_to_others));
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(wait).await;
                    if let Ok(mut held) = held.lock() {
                        held.entry(file.clone()).or_default().the_owed_tell_is_made(std::time::Instant::now());
                    }
                    Self::another_check_is_told(&app, &server, &file);
                });
            }
        }
    }
}

/// **The acts that need the server** — *Upload*, a row's *Try again*, the
/// overwrite box's *Replace* and a row's *Confirm* — taken through
/// `crate::the_found_files_sent` off the drawing thread (P5). Step 10c's
/// dependency wave piece 6.
///
/// **What this answers at once** is only what stops the act before anything is
/// asked of the machine: no sitting to send from, no live connection, no
/// placement recorded.
fn a_send_is_asked_for<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    act: TheAct,
    row: Option<usize>,
) -> Option<Prose> {
    use crate::the_found_files_sent::{a_row_is_confirmed, the_found_files_go_up, the_rows_the_upload_sends, WhatIsSent};
    let key = keyed(server, file);
    let (of, rows, replacing) = {
        let Ok(mut held) = the_run_holds().lock() else {
            return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ));
        };
        // **`Dependency Upload & Remap` A9i: no upload while a sitting of the
        // file runs**, the check after a send included — a press that reaches
        // here past the unavailable control sends nothing (the Creator's ruling
        // 3 on the 0.4.0 test copy, round 5).
        if act == TheAct::Upload && (held.checks_running.contains_key(&key) || held.files_being_read.contains(&key)) {
            return Some(Prose::new(words::A_CHECK_IS_RUNNING));
        }
        if act == TheAct::UploadAnyway && (held.checks_running.contains_key(&key) || held.files_being_read.contains(&key)) {
            return Some(Prose::new(words::A_CHECK_IS_RUNNING));
        }
        let replacing_row = match act {
            TheAct::Replace => {
                if held.may_not_fit.remove(&key).is_some() {
                    held.send_anyway.insert(key.clone());
                }
                held.overwrites.remove(&key).map(|asked| asked.row)
            }
            _ => None,
        };
        // **With no row named, *Retry* and *Verify* take the chosen rows** —
        // the bar's (`§ Acting on many rows`, the four questions, scout 4.9).
        let chosen = held.selections.get(&key).cloned().unwrap_or_default();
        let waiting_for_space = match act {
            TheAct::UploadAnyway => held.may_not_fit.remove(&key),
            _ => None,
        };
        if waiting_for_space.is_some() {
            held.send_anyway.insert(key.clone());
        }
        let sitting = held.sittings.get(&key)?;
        let of = sitting.of.clone()?;
        let (rows, replacing): (Vec<usize>, bool) = match act {
            TheAct::Upload => (the_rows_the_upload_sends(sitting), false),
            TheAct::Replace => (replacing_row.into_iter().collect(), true),
            TheAct::UploadAnyway => match waiting_for_space {
                Some(waiting) => {
                    let len = sitting.rows.len();
                    (waiting.rows.into_iter().filter(|at| *at < len).collect(), waiting.replacing)
                }
                None => (Vec::new(), false),
            },
            _ => (
                match row {
                    Some(at) => std::iter::once(at).filter(|at| *at < sitting.rows.len()).collect(),
                    None => the_chosen_rows_the_act_takes(sitting, &chosen, act),
                },
                false,
            ),
        };
        (of, rows, replacing)
    };
    if rows.is_empty() {
        return None;
    }
    if of.layout.is_none() {
        return Some(Prose::new(words::NOT_SET_UP_ON_THIS_SERVER));
    }
    let point = app
        .try_state::<Arc<crate::servers::a_period::ThePeriodsThisRun>>()
        .and_then(|periods| periods.the_sessions_of(server))
        .filter(crate::servers::sessions::ThisServersSessions::a_connection_is_live);
    let Some(point) = point else {
        return Some(Prose::new(words::COULD_NOT_REACH_THE_SERVER));
    };
    let the_run = app
        .try_state::<Arc<crate::downloading::TheRunsTransfers>>()
        .map(|the_run| Arc::clone(the_run.inner()))?;
    let run = app
        .try_state::<Mutex<crate::start::Started>>()
        .and_then(|started| started.lock().ok().and_then(|started| started.run.clone()))?;
    let door: Arc<dyn crate::uploading::TheRecordAnUploadWrites> = Arc::new(TheSendsDoor {
        app: app.clone(),
        server: server.to_string(),
        file: file.to_string(),
        told: Arc::default(),
        told_to_others: Arc::default(),
    });
    let asked = WhatIsSent {
        of,
        run,
        rows,
        replacing,
    };
    let app = app.clone();
    // **`Dependency Upload & Remap` A9e: from the press, *Render* is held.**
    let in_hand = (act != TheAct::Confirm).then(|| TheSendInHand::of(&key));
    // Windows and Linux retain their existing upload and read route.
    #[cfg(target_os = "macos")]
    let access = watch_local_reads(&app, server, file);
    let task = async move {
        let mut it_ran = false;
        if act == TheAct::Confirm {
            // **Every row asked, not the first** — the bar's *Verify* asks
            // several (the four questions, scout 4.9).
            for at in &asked.rows {
                a_row_is_confirmed(&point, door.as_ref(), the_run_holds(), &asked.of, *at).await;
            }
        } else {
            let came_to =
                the_found_files_go_up(&asked, &point, &the_run, Arc::clone(&door), the_run_holds()).await;
            // **`Dependency Upload & Remap` G14: an upload that ends with files
            // arrived runs the check again**, the same act as *Check again* —
            // see [`the_check_runs_again_after`] for when.
            the_check_runs_again_after(&came_to, || {
                it_ran = true;
                // **`Dependency Upload & Remap` G14a: a check running goes round
                // once more**, and the press below joins it.
                crate::checking_a_file::a_send_ended(the_run_holds(), &keyed(&asked.of.server, &asked.of.file));
                let bytes = asked.of.root.as_bytes().to_vec();
                if let Some(said) = the_check_is_begun(&app, &asked.of.server, &asked.of.file, &bytes) {
                    if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
                        the_queue_is_told(&queue, an_act_said(&asked.of.server, &asked.of.file, Some(said)));
                    }
                }
                // **`Dependency Upload & Remap` A9h: every other check on this
                // server holding a row of a file this send published gets its
                // round too**, the same act (the Creator's note 6 on the 0.4.0
                // test copy, round 4, fix 3). Its own answer is not said on it:
                // nobody pressed anything there.
                let server = &asked.of.server;
                let rounds = match the_run_holds().lock() {
                    Ok(mut held) => the_other_checks_that_go_round(&mut held, server, &came_to.the_other_checks, |file| {
                        crate::the_found_files_sent::a_send_is_going(server, file)
                            || crate::the_found_files_sent::a_send_owes_a_reading(server, file)
                    }),
                    Err(_) => Vec::new(),
                };
                for (file, root) in rounds {
                    crate::checking_a_file::a_send_ended(the_run_holds(), &keyed(server, &file));
                    let _ = the_check_is_begun(&app, server, &file, &root);
                    if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
                        the_queue_is_told(&queue, an_act_said(server, &file, None));
                    }
                }
            });
        }
        drop(in_hand);
        // **`Dependency Upload & Remap` A9h: a round another file's send left
        // owed to this check while this press ran**, taken now where nothing of
        // this press's own started one — its last look may have left nothing to
        // send, or its send ended stopped (the fresh look of round 4's note 6,
        // point 2). Not under a replace-or-stop question.
        let key = keyed(&asked.of.server, &asked.of.file);
        let owed = act != TheAct::Confirm
            && the_run_holds()
                .lock()
                .map(|mut held| {
                    held.the_rounds_owed_after_a_send.remove(&key) && !held.overwrites.contains_key(&key)
                        && !held.may_not_fit.contains_key(&key)
                })
                .unwrap_or(false);
        if owed && !it_ran {
            crate::checking_a_file::a_send_ended(the_run_holds(), &key);
            let _ = the_check_is_begun(&app, &asked.of.server, &asked.of.file, &asked.of.root.as_bytes().to_vec());
            if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
                the_queue_is_told(&queue, an_act_said(&asked.of.server, &asked.of.file, None));
            }
        }
        door.a_transfer_moved();
    };
    #[cfg(target_os = "macos")]
    let task = async move {
        access.watching.status.clone().while_polled(task).await;
        drop(access);
    };
    tauri::async_runtime::spawn(task);
    None
}

/// **When an upload the check started runs the check again by itself, and
/// it does so once** — `Specs/Dependency Upload & Remap` *Checking a file*'s
/// one exception and `Dependency Upload & Remap` G14, both widened
/// 2026-10-17 (the Creator's tenth notes, note 4, Creator-stated): *"when an
/// upload the check started ends with files arrived, the check runs again by
/// itself"*. **It is the same act as *Check again*** — the caller hands
/// [`the_check_is_begun`] in — so a linked `.blend` the upload put on the
/// machine is read by it, its own reading, as `Dependency Upload & Remap`
/// G14 has always asked; until
/// that day the check ran again only where a linked `.blend` had gone up (the
/// 38's piece 7).
///
/// - **At least one file arrived**: published at its mirror. Rows found
///   already on the server, or tried again on their own
///   (`Dependency Upload & Remap` M16a), are not an
///   arrival.
/// - **Nothing was stopped or cut**: an upload the user stopped, or one a lost
///   connection cut, starts none, since nothing resumes on its own (the spec's
///   own line, and `Design/Dependency Upload & Remap`'s *nothing searches by
///   itself*). A file that did not finish is either.
/// - **No row is waiting on the overwrite box.** *Replace or stop* is a
///   question the upload is still asking, so it has not ended; and a check
///   run under the box would rebuild the rows the box names one of by its
///   place. The send *Replace* starts ends on its own and is judged here
///   again. The builder's reading, 2026-10-17: the plans do not say.
pub fn the_check_runs_again_after(
    came_to: &crate::the_found_files_sent::WhatTheSendCameTo,
    check_again: impl FnOnce(),
) {
    if came_to.published > 0 && came_to.did_not_finish == 0 && came_to.asks_to_replace.is_none() {
        check_again();
    }
}

/// **The system's own picker, for one file or one folder.** Nothing where the
/// user closed it, which is an ordinary answer.
async fn one_picked<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    what: crate::picker::WhatMayBeChosen,
    title: Prose,
    the_value_after_the_title: Option<Verbatim>,
) -> Option<Vec<u8>> {
    use crate::picker::{asked, Asking, HowMany, Picked};
    let Picked::TheUserChose(chosen) = asked(
        app,
        Asking {
            what,
            how_many: HowMany::One,
            starting_at: None,
            title,
            the_value_after_the_title,
        },
    )
    .await
    else {
        return None;
    };
    chosen
        .first()
        .map(|one| one.as_the_user_gave_it().as_os_str().as_encoded_bytes().to_vec())
}

/// **The picker's title for *Locate…* on one row** — `Desktop app and
/// delivery` X5's sentence of 2026-11-09: *Locate* and the row's own name as
/// the row shows it, a value on the verbatim route (the twenty-eighth notes,
/// note 13).
fn what_locate_asks(one: &ACheckedRow) -> (Prose, Option<Verbatim>) {
    (Prose::new(words::LOCATE_TITLE), Some(Verbatim::new(the_rows_name(one))))
}

/// **The row's name as the row shows it** — the last part of the location
/// the render reads (`Dependency Upload & Remap` G9a), while *The file says*
/// keeps the recorded bytes.
fn the_rows_name(one: &ACheckedRow) -> String {
    let recorded = one.row.ordering_key().as_bytes();
    lossy(the_name_in(
        one.wanted
            .iter()
            .find(|wanted| wanted.reference.as_bytes() == recorded)
            .map_or(recorded, |wanted| wanted.the_location_read.as_bytes()),
    ))
}

/// **`Dependency Upload & Remap` F1c: *Locate…* and *Choose a folder…*, off the
/// drawing thread, with no lock held while they look at the disk.**
async fn a_decision_looks_at_the_disk<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    decision: crate::checking_a_file::ADecision,
    row: Option<usize>,
) -> Option<Prose> {
    use crate::checking_a_file::{a_decision_that_looks_is_taken, TheUsersOwnComputer, WhatADecisionCameTo};
    let (app, key) = (app.clone(), keyed(server, file));
    #[cfg(target_os = "macos")]
    let access = watch_local_reads(&app, &server, &file);
    tauri::async_runtime::spawn_blocking(move || {
        // Windows and Linux keep their existing folder reads.
        #[cfg(target_os = "macos")]
        let _scope = access.watching.status.enter();
        match a_decision_that_looks_is_taken(the_run_holds(), &key, &decision, row, &TheApplicationsRecord { app }, &TheUsersOwnComputer) {
            WhatADecisionCameTo::Taken | WhatADecisionCameTo::NothingToTake => None,
            WhatADecisionCameTo::NotSaved => Some(Prose::new(words::THE_CHANGE_WAS_NOT_SAVED)),
        }
    })
    .await
    .ok()
    .flatten()
}

/// **What each act does.** The acts that stay in the run's memory are
/// [`the_act_is_taken`]'s; every decision about the user's own computer is
/// saved through `crate::checking_a_file`; checking again starts a sitting.
async fn the_act_is_answered<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    server: &str,
    file: &str,
    bytes: &[u8],
    act: TheAct,
    row: Option<usize>,
) -> Option<Prose> {
    use crate::checking_a_file::ADecision;
    use crate::picker::WhatMayBeChosen;
    // **What *Add* said is said once**: the next act lets it go.
    if let Ok(mut held) = the_run_holds().lock() {
        the_added_statement_is_let_go(&mut held, server, file, act);
    }
    let decision = match act {
        TheAct::CheckAgain | TheAct::CheckDependencies => return a_check_is_pressed(app, server, file, bytes, true),
        TheAct::OpenASearchedFolder => {
            let folder = match the_run_holds().lock() {
                Ok(held) => the_searched_folder_at(&held, server, file, row),
                Err(_) => return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
            };
            return a_searched_folder_is_opened(folder.as_deref(), crate::reveal::a_folder);
        }
        // **The acts that need the server** — step 10c's dependency wave
        // piece 6.
        TheAct::Upload | TheAct::TryAgain | TheAct::Replace | TheAct::UploadAnyway | TheAct::Confirm => {
            return a_send_is_asked_for(app, server, file, act, row)
        }
        TheAct::SetAside => ADecision::SetAside,
        TheAct::Restore => ADecision::Restore,
        TheAct::Include => ADecision::Include,
        TheAct::IncludeAll => ADecision::IncludeAll,
        TheAct::UndoTheGuess => ADecision::UndoTheGuess,
        TheAct::Accept => ADecision::Accept,
        TheAct::UseIt => ADecision::UseIt,
        TheAct::UndoTheShift => ADecision::UndoTheShift,
        // **`Dependency Upload & Remap` F1b: off the drawing thread, and no lock
        // held while it searches.**
        TheAct::AddASearchFolder => {
            let (app, server, file) = (app.clone(), server.to_string(), file.to_string());
            return tauri::async_runtime::spawn_blocking(move || {
                use crate::checking_a_file::{the_chosen_folder_is_added, TheUsersOwnComputer, WhatADecisionCameTo};
                use tauri::Manager;
                let door = TheApplicationsRecord { app: app.clone() };
                let told = || {
                    if let Some(queue) = app.try_state::<Arc<TheOneQueue>>() {
                        the_queue_is_told(&queue, an_act_said(&server, &file, None));
                    }
                };
                match the_chosen_folder_is_added(
                    the_run_holds(),
                    &keyed(&server, &file),
                    &door,
                    &TheUsersOwnComputer,
                    &told,
                ) {
                    WhatADecisionCameTo::Taken | WhatADecisionCameTo::NothingToTake => None,
                    WhatADecisionCameTo::NotSaved => Some(Prose::new(words::THE_CHANGE_WAS_NOT_SAVED)),
                }
            })
            .await
            .ok()
            .flatten();
        }
        // **`Dependency Upload & Remap` F28 and `Dependency Upload & Remap` G23: a set row, or a
        // folder-shaped one, is pointed at a folder**; everything else at a
        // file.
        TheAct::Locate => {
            let (what, (title, the_name)) = match the_run_holds().lock() {
                Ok(held) => {
                    let Some(one) = held
                        .sittings
                        .get(&keyed(server, file))
                        .and_then(|sitting| row.and_then(|at| sitting.rows.get(at)))
                    else {
                        return None;
                    };
                    let what = match one.wanted.first().map(|wanted| wanted.shape) {
                        Some(smoozy_dependencies::search::WantedShape::AFile) => WhatMayBeChosen::Files,
                        Some(_) => WhatMayBeChosen::Folders,
                        None => return None,
                    };
                    (what, what_locate_asks(one))
                }
                Err(_) => return Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
            };
            let path = one_picked(app, what, title, the_name).await?;
            return a_decision_looks_at_the_disk(app, server, file, ADecision::Locate(path), row).await;
        }
        TheAct::ChooseAFolder => {
            let folder = one_picked(app, WhatMayBeChosen::Folders, Prose::new(words::CHOOSE_A_FOLDER), None).await?;
            return a_decision_looks_at_the_disk(app, server, file, ADecision::ChooseAFolder(folder), row).await;
        }
        // **The folder is held until Add**, and the box shows it.
        TheAct::ChooseASearchFolder => {
            let chosen = one_picked(app, WhatMayBeChosen::Folders, Prose::new(words::ADD_A_SEARCH_FOLDER), None).await?;
            if let Ok(mut held) = the_run_holds().lock() {
                if let Some(sitting) = held.sittings.get_mut(&keyed(server, file)) {
                    sitting.the_chosen_search_folder = Some(chosen);
                }
            }
            return None;
        }
        _ => {
            return match the_run_holds().lock() {
                Ok(mut held) => the_act_is_taken(&mut held, server, file, act, row),
                Err(_) => Some(Prose::new(words::THE_RECORD_WOULD_NOT_READ)),
            }
        }
    };
    a_decision_is_saved(app, server, file, decision, row)
}

// ════════════════════════════════════════════════════════════════════════════
// The acts, with the state handed in so the whole of each can be tested
// ════════════════════════════════════════════════════════════════════════════

/// **Where a real check's ending lands, and the one place it is handed to the
/// diary** — `Dependency Upload & Remap` §11's declaration, through `Desktop app
/// and delivery` §16.8 M32's second limb (the upstream must-do of the step 10a round 1
/// audit of these pieces).
///
/// **No record is raised** — `Render Settings` Q9, as this panel applies it: a
/// read that gave nothing changes nothing — so the ending is held beside the
/// panel. **What the user met still reaches the diary, once for this request**:
/// the sentence this panel composes for the ending, before the typography point,
/// with the server row, the user's label for it and the file's recorded path.
/// **It is called where the request's ending first lands and never on a
/// redraw.** A reading is not an ending and hands nothing over.
pub fn the_check_gave_nothing(
    held: &mut WhatTheRunHolds,
    server: &str,
    file: &str,
    ending: Ending,
    read_with: Option<BlenderIdentity>,
    the_diary: &crate::surface::render_settings::TheDiaryInHand<'_>,
) -> crate::presentation::the_two_hooks::TheDiaryWasHanded {
    an_ending_is_held(held, server, file, ending, read_with, false, the_diary)
}

/// **The same, knowing whether this server's setup stands stopped** —
/// [`AnEnding::the_setup_stands_stopped`], whose sentence the diary is handed.
fn an_ending_is_held(
    held: &mut WhatTheRunHolds,
    server: &str,
    file: &str,
    ending: Ending,
    read_with: Option<BlenderIdentity>,
    the_setup_stands_stopped: bool,
    the_diary: &crate::surface::render_settings::TheDiaryInHand<'_>,
) -> crate::presentation::the_two_hooks::TheDiaryWasHanded {
    use crate::presentation::the_two_hooks::{
        the_diary_is_handed_a_sentence_with_no_record, APresentationWithNoRecord, TheDiaryWasHanded,
        WhoseSentenceItIs,
    };
    let sentence = if the_setup_stands_stopped {
        Some(words::SETUP_STOPPED)
    } else {
        the_endings_sentence(&ending)
    };
    held.endings.insert(keyed(server, file), AnEnding { ending, read_with, the_setup_stands_stopped });
    let Some(sentence) = sentence else {
        return TheDiaryWasHanded::Nothing {
            reported: "a reading is not an ending".to_string(),
        };
    };
    let server_row = an_identity(server);
    the_diary_is_handed_a_sentence_with_no_record(
        the_diary.diary,
        the_diary.run,
        &APresentationWithNoRecord {
            server_row: &server_row,
            the_users_label: the_diary.the_servers_name,
            the_files_recorded_path: file,
        },
        WhoseSentenceItIs::TheComposersOwn(sentence),
    )
}

/// **The acts that stay in the run's memory, and the acts that need the
/// server.** A decision about the user's own computer is not taken here — it
/// is saved through `crate::checking_a_file` by [`an_act_on_the_check`] — and
/// neither is checking again, which starts a sitting.
pub fn the_act_is_taken(
    held: &mut WhatTheRunHolds,
    server: &str,
    file: &str,
    act: TheAct,
    row: Option<usize>,
) -> Option<Prose> {
    let key = keyed(server, file);
    match act {
        TheAct::ClearTheEnding => {
            held.endings.remove(&key);
            None
        }
        TheAct::ClearTheStatement => {
            if let Some(once) = held.sittings.get_mut(&key).and_then(|s| s.the_once.as_mut()) {
                once.cleared = true;
            }
            None
        }
        TheAct::ClearARowsFailure => {
            if let (Some(sitting), Some(at)) = (held.sittings.get_mut(&key), row) {
                if let Some(one) = sitting.rows.get_mut(at) {
                    one.its_failure_was_cleared = true;
                }
            }
            None
        }
        // **`Dependency Upload & Remap` F22: a selection is run-held**, so
        // choosing rows works whole. **Only a row in the list a selection is
        // made from is chosen** — an ignored row is not (`§ Acting on many
        // rows`).
        TheAct::ChooseARow | TheAct::ChooseARange | TheAct::AddOrTakeARow => {
            let (Some(at), Some(sitting)) = (row, held.sittings.get(&key)) else {
                return None;
            };
            let order = the_order_a_selection_runs_in(sitting, held.folded.get(&key));
            let Some(here) = order.iter().position(|one| *one == at) else {
                return None;
            };
            let chosen = held.selections.entry(key.clone()).or_default();
            let anchor = held
                .anchors
                .get(&key)
                .and_then(|anchor| order.iter().position(|one| one == anchor))
                .filter(|_| !chosen.is_empty());
            match (act, anchor) {
                (TheAct::ChooseARange, Some(from)) => {
                    let (low, high) = (from.min(here), from.max(here));
                    *chosen = order[low..=high].iter().copied().collect();
                    return None;
                }
                (TheAct::AddOrTakeARow, _) => {
                    if !chosen.remove(&at) {
                        chosen.insert(at);
                    }
                }
                _ => {
                    chosen.clear();
                    chosen.insert(at);
                }
            }
            held.anchors.insert(key, at);
            None
        }
        TheAct::LetGoOfFoldedRows => {
            if let (Some(sitting), Some(chosen)) = (held.sittings.get(&key), held.selections.get_mut(&key)) {
                let order = the_order_a_selection_runs_in(sitting, held.folded.get(&key));
                chosen.retain(|at| order.contains(at));
            }
            None
        }
        // **`Dependency Upload & Remap` F6 and F7: a stopped search keeps what
        // it has**, and a folder the stopped walk had not finished was stopped
        // part-way. **`Dependency Upload & Remap` G15: the sitting running is
        // told to stop**, which it reads between readings and inside the walk;
        // a reading already on the machine is not ended (see
        // `crate::checking_a_file`'s head).
        TheAct::StopTheSearch => {
            if let Some(stop) = held.checks_running.get_mut(&key) {
                *stop = true;
            }
            // **A Stop that arrives once the search has ended changes it not**
            // (`Dependency Upload & Remap` G15 as changed 2026-11-16): no folder
            // of a finished search is marked stopped part-way.
            if let Some(search) = held
                .sittings
                .get_mut(&key)
                .and_then(|s| s.the_search.as_mut())
                .filter(|search| search.running)
            {
                search.running = false;
                for (_, verdict) in search.folders.iter_mut() {
                    if verdict.is_none() {
                        *verdict = Some(FolderVerdict::StoppedPartWay);
                    }
                }
            }
            None
        }
        TheAct::StopTheOverwrite => {
            held.overwrites.remove(&key);
            held.may_not_fit.remove(&key);
            None
        }
        TheAct::CancelMayNotFit => {
            held.may_not_fit.remove(&key);
            None
        }
        // **Saved through `crate::checking_a_file`**, never here.
        TheAct::CheckAgain
        | TheAct::CheckDependencies
        | TheAct::Locate
        | TheAct::PickAMatch
        | TheAct::SetAside
        | TheAct::Restore
        | TheAct::Include
        | TheAct::IncludeAll
        | TheAct::UndoTheGuess
        | TheAct::Accept
        | TheAct::UseIt
        | TheAct::ChooseAFolder
        | TheAct::UndoTheShift
        | TheAct::ChooseASearchFolder
        | TheAct::AddASearchFolder => None,
        // **Sent through `crate::the_found_files_sent`**, never here — step
        // 10c's dependency wave piece 6.
        TheAct::TryAgain | TheAct::Confirm | TheAct::Upload | TheAct::Replace | TheAct::UploadAnyway => None,
        // **Opened by the existing reveal** in [`an_act_on_the_check`], never
        // here — the Creator's note 5 on the test copy.
        TheAct::OpenASearchedFolder => None,
        // **No admin-access offer is drawn any longer** (`File Browser` P6a,
        // and this panel's own once statement), so a page drawn before that
        // is the only way here, and it says so and no more — `Servers`' own
        // *not finished* words, as Transfers says them.
        TheAct::AdminAccess => Some(Prose::new(crate::surface::servers::words::NOT_BUILT_YET)),
    }
}

// ════════════════════════════════════════════════════════════════════════════
// The event, which is what an act answers with
// ════════════════════════════════════════════════════════════════════════════

fn the_queue_is_told(queue: &TheOneQueue, event: Event) {
    let _ = queue.read_then_post::<Event, std::convert::Infallible>(
        || Ok(event.clone()),
        |event| event.clone(),
    );
}

/// **What an act says.** The page asks for the panel again; this carries only
/// what the panel cannot — the answer, where the act could not happen.
pub fn an_act_said(server: &str, file: &str, said: Option<Prose>) -> Event {
    let event = Event::about(Subject::TheRun, AN_ACT_ON_THIS_PANEL)
        .saying("server", Said::Value(Verbatim::new(server.to_string())))
        .saying("file", Said::Value(Verbatim::new(file.to_string())));
    match said {
        // **`§ When the file could not be read at all`: *This server has no
        // Blender.* comes with *Install Blender…***, which the page draws beside
        // it and which opens the Set up tab at its Blender section (the demo's
        // fault 4, 2026-11-07).
        Some(said) if said == Prose::new(words::NO_BLENDER_ON_THIS_SERVER) => event
            .saying("said", Said::Prose(said))
            .saying("install_blender", Said::Prose(Prose::new(words::INSTALL_BLENDER))),
        Some(said) => event.saying("said", Said::Prose(said)),
        None => event,
    }
}

// ════════════════════════════════════════════════════════════════════════════
// Composing the panel
// ════════════════════════════════════════════════════════════════════════════

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// The last component of a path, which is what the header and the strip name.
fn the_last_part(bytes: &[u8]) -> String {
    let text = lossy(bytes);
    let trimmed = text.trim_end_matches('/');
    trimmed
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(trimmed)
        .to_string()
}

/// **The size, in the industry's own units** — the same composition
/// `src/surface/files.rs` uses for a listed size, whose own function is private
/// to a file this piece may not edit. **Nothing decides anything from it.**
fn the_size(bytes: u64) -> String {
    use crate::typography::a_figure_with_its_unit;
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return a_figure_with_its_unit(bytes, UNITS[0]);
    }
    let mut value = bytes as f64;
    let mut at = 0;
    while value >= 1024.0 && at + 1 < UNITS.len() {
        value /= 1024.0;
        at += 1;
    }
    if value < 10.0 {
        a_figure_with_its_unit(format!("{value:.1}"), UNITS[at])
    } else {
        a_figure_with_its_unit(value.round() as u64, UNITS[at])
    }
}

fn an_identity(server: &str) -> Identity {
    Identity::read_back(IdentityKind::LocalServer, server).unwrap_or_else(|| {
        Identity::read_back(IdentityKind::LocalServer, &"0".repeat(32))
            .expect("thirty-two zeroes are an identity's own rendering")
    })
}

/// **Whether a row's state is a failure of the upload rather than of the
/// search** — `§ The seven states`: *the last two*.
fn is_a_failure(state: RowState) -> bool {
    matches!(state, RowState::CouldNotBeSent | RowState::CouldNotBeFixed)
}

/// **One group as `§ How the rows are grouped and sorted` sets it out** — its
/// key, its screen name, its colour, and whether it is folded away.
struct AGroupsPlace {
    which: &'static str,
    heading: &'static str,
    colour: &'static str,
    folded: bool,
}

/// **`§ How the rows are grouped and sorted`, since the dependency check's
/// fresh look (2026-10-18): Failed, Missing, Uploaded before not verified, To
/// upload, Already on the server (folded, its size on the heading), Not used
/// by any scene (folded, its size on the heading; the twenty-eighth notes,
/// note 14), Ignored (folded).** Each with its colour: red to act, amber to look, green when
/// done, grey where the user has answered, and none where Smoozy uploads the
/// file itself. The keys are the ones the page and the tests have always used.
const THE_GROUPS: [AGroupsPlace; 7] = [
    AGroupsPlace { which: "failed", heading: words::FAILED, colour: "bad", folded: false },
    AGroupsPlace { which: "not-found", heading: words::MISSING, colour: "bad", folded: false },
    AGroupsPlace {
        which: "uploaded-before",
        heading: words::UPLOADED_BEFORE_NOT_VERIFIED,
        colour: "busy",
        folded: false,
    },
    AGroupsPlace { which: "found", heading: words::TO_UPLOAD_HEADING, colour: "", folded: false },
    AGroupsPlace { which: "already-there", heading: words::ALREADY_ON_THE_SERVER, colour: "ok", folded: true },
    // **The rows no scene uses, folded above *Ignored*, in its grey** — the
    // Creator's twenty-eighth notes, note 14.
    AGroupsPlace { which: "not-used", heading: words::NOT_USED_BY_ANY_SCENE, colour: "idle", folded: true },
    AGroupsPlace { which: "ignored", heading: words::IGNORED, colour: "idle", folded: true },
];

/// The place in [`THE_GROUPS`] of *To upload*, whose heading carries the up
/// arrow (the twenty-eighth notes, note 8).
const THE_TO_UPLOAD_GROUP: usize = 3;

/// The place in [`THE_GROUPS`] of *Not used by any scene*, whose rows are not
/// in the list a selection is made from either (note 14).
const THE_NOT_USED_GROUP: usize = 5;

/// The place in [`THE_GROUPS`] of the Ignored group, whose rows are not in
/// the list a selection is made from.
const THE_IGNORED_GROUP: usize = 6;

/// **Which of [`THE_GROUPS`] a row sits in**: the group of its state when the
/// check ran (`§ How the rows are grouped and sorted`: nothing re-sorts under
/// the user's hand), except a row whose upload has ended, which is on the
/// server — the second exception, the Creator's note 5 on the 0.4.0 test copy,
/// 2026-11-17.
fn the_group_of_the_row(one: &ACheckedRow) -> usize {
    if its_upload_has_ended(one) {
        the_group_of(RowState::AlreadyOnTheMachine)
    } else {
        the_group_of(one.state_when_the_check_ran)
    }
}

/// **Whether a row's upload has ended since the check ran, and it is on the
/// server** — from a state an upload leaves (to upload, missing then found,
/// failed then sent again, or ignored then included). Not a row verified from
/// *Uploaded before*, which is no upload, nor a fixed copy retried, nor one
/// whose remap still waits for its linked files. Added 2026-11-17, the
/// Creator's note 5 on the 0.4.0 test copy.
fn its_upload_has_ended(one: &ACheckedRow) -> bool {
    one.state == RowState::AlreadyOnTheMachine
        && !one.its_remap_waits_for_its_linked_files
        && matches!(
            one.state_when_the_check_ran,
            RowState::FoundOnYourComputer | RowState::NotFound | RowState::CouldNotBeSent | RowState::SetAside
        )
}

/// Which of [`THE_GROUPS`] a state sits in.
fn the_group_of(state: RowState) -> usize {
    match state {
        RowState::CouldNotBeSent | RowState::CouldNotBeFixed => 0,
        RowState::NotFound => 1,
        RowState::SentBeforeNotConfirmed => 2,
        RowState::FoundOnYourComputer => 3,
        RowState::AlreadyOnTheMachine => 4,
        RowState::SetAside => THE_IGNORED_GROUP,
    }
}

/// **The action that fits the state is `Dependency Upload & Remap`'s own**,
/// read through `RowState::the_action_that_fits`, and only the words are this
/// page's — *Verify* for the module's Confirm (`§ The seven states`, from
/// 2026-10-18).
fn the_action(state: RowState, the_connection_dropped: bool) -> Option<AControl> {
    let (label, act, needs_the_server) = match state.the_action_that_fits() {
        Action::Locate => (words::LOCATE, "locate", false),
        Action::Nothing => return None,
        Action::Confirm => (words::VERIFY, "confirm", true),
        Action::BringBack => (words::RESTORE, "restore", false),
        Action::TryAgainTheSend | Action::TryAgainTheFixing => (words::TRY_AGAIN, "try-again", true),
    };
    Some(a_control(label, act, needs_the_server && the_connection_dropped))
}

/// **The one action a row shows, where its state needs one** — `§ A row`:
/// *Locate…* on a missing row, *Accept* where only the capitals differ, *Use
/// it* where the user rejected Smoozy's guess, *Verify*, *Try again*,
/// *Restore*. **A row Smoozy will upload, or has on the server already, shows
/// none**: the module's *Locate…* on a found row sits behind its ⋯.
fn the_visible_action(one: &ACheckedRow, the_connection_dropped: bool) -> Option<AControl> {
    match one.state {
        RowState::FoundOnYourComputer | RowState::AlreadyOnTheMachine => None,
        RowState::NotFound => {
            if the_rejected_guess(one).is_some() {
                Some(a_control(words::USE_IT, "use-it", false))
            } else if one.proposal.is_some() && the_qualifiers(one).contains(&Qualifier::ACaseNearMissProposal) {
                Some(a_control(words::ACCEPT, "accept", false))
            } else {
                the_action(one.state, the_connection_dropped)
            }
        }
        _ => the_action(one.state, the_connection_dropped),
    }
}

/// The guess the user rejected on this row, where one stands (`Dependency
/// Upload & Remap` K4).
fn the_rejected_guess(one: &ACheckedRow) -> Option<&StoredLocation> {
    one.the_answer().and_then(|answer| answer.rejected_guess.as_ref())
}

/// **Whether Smoozy guessed this row's location** — the search or a shift
/// supplied it (`Dependency Upload & Remap` K4), which is what *Reject match*
/// undoes.
fn a_guess(one: &ACheckedRow) -> bool {
    matches!(
        one.the_answer()
            .and_then(|answer| answer.resolution.as_ref())
            .map(|resolution| &resolution.how),
        Some(HowResolved::TheSearch { .. }) | Some(HowResolved::AShift(_))
    )
}

fn a_control(label: &str, act: &str, unavailable: bool) -> AControl {
    AControl {
        label: Prose::new(label),
        act: Verbatim::new(act),
        unavailable,
        on_hover: None,
    }
}

/// **What the panel is told beside what the run holds**, read by the command
/// before the run's lock is taken.
#[derive(Debug, Clone, Default)]
pub struct WhatElseIsKnown {
    /// **Settings' list of search folders as it stands now**, which the
    /// folders line is compared with (`Design/Dependency Upload & Remap § The
    /// search folders on this panel`). `None` where it would not read, and
    /// then nothing is said about it.
    pub the_list_in_settings: Option<Vec<Vec<u8>>>,
    /// **How far this check's uploads have got** — files uploaded, of files
    /// being sent — read from what Transfers lists
    /// (`crate::surface::transfers::the_checks_uploads_on`), the same reading
    /// Render Settings counts by Render. `None` where nothing is going.
    pub uploading: Option<(usize, usize)>,
    /// The fixed request's shared Transfers bar, when its total is known.
    pub the_upload_bar: Option<crate::surface::transfers::ABar>,
    /// **The landing place of every file a send of this run is carrying to
    /// this server, running or waiting** — `Dependency Upload & Remap` A9a's
    /// per-file reading (`crate::the_found_files_sent::the_files_on_their_way_to`).
    /// A row any of whose files is among them says *Uploading* and the foot
    /// leaves it out. Empty where nothing is going.
    pub on_its_way: Vec<MachineLocation>,
    /// `Dependency Upload & Remap` G14c: transfer reports, read before the panel lock.
    pub upload_progress: Vec<(MachineLocation, u64, u64, bool)>,
    pub upload_size: Option<u64>,
    /// **`Dependency Upload & Remap` A9c: a press of this check's upload control
    /// is still counting what goes.**
    pub a_send_is_being_counted: bool,
    /// **`Dependency Upload & Remap` G14b: the readings this check's upload
    /// owes**, where one is running or owes a reading
    /// (`crate::the_found_files_sent::the_readings_of_the_send`).
    pub the_send: Option<crate::the_found_files_sent::TheSendsReadings>,
    /// **`Dependency Upload & Remap` A9h: every other file's send in flight on
    /// this server** — its files, counted as uploading where this check's rows
    /// send them, and its file named on the way back.
    pub the_other_sends: Vec<crate::the_found_files_sent::AnotherFilesSend>,
    /// **The server's connection as the panel says it** (`§ When the
    /// connection drops mid-check`, 2026-11-28; the Creator's note 10 on the
    /// Mac test copy). Connected where nothing was read.
    pub the_connection: TheConnectionNow,
    /// **This check's last send ended because the server's period ended under
    /// it, with a file not landed** —
    /// [`crate::the_found_files_sent::the_last_send_was_cut`].
    pub the_upload_was_cut: bool,
}

/// **The server's connection, as this panel says it** — `Servers` K8a's
/// presentation, read for one server, with the user's own *Disconnect* read as
/// not connected from the press, while its period is still closing. The
/// Creator's note 10 on the Mac test copy, 2026-11-27: the check said it was
/// uploading after the user disconnected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TheConnectionNow {
    /// Connected, or nothing to say: `Servers` K8's *restarting* is the server
    /// row's to say, as Transfers leaves it.
    #[default]
    Connected,
    /// **`Servers` K8a's *repairing*: the line went and the repair is trying**,
    /// or the user's reconnect is closing the old period. An upload waits and
    /// carries on by itself.
    Reconnecting,
    /// **No period stands, or the user's *Disconnect* is closing it.** An
    /// upload it cut does not carry on by itself; *Upload* does, once
    /// connected again (`Dependency Upload & Remap` A10).
    NotConnected,
}

/// **[`TheConnectionNow`] from what is true of the server**, and whether the
/// user's *Disconnect* is closing its period
/// (`ThePeriodsThisRun::the_users_disconnect_is_closing`).
pub fn the_connection_reads(
    of: smoozy_servers::condition::WhatIsTrueOfTheServer,
    the_users_disconnect: Option<bool>,
) -> TheConnectionNow {
    use smoozy_servers::condition::{presentation, Presentation};
    match the_users_disconnect {
        Some(false) => return TheConnectionNow::NotConnected,
        Some(true) => return TheConnectionNow::Reconnecting,
        None => {}
    }
    match presentation(of) {
        Presentation::Connected | Presentation::Restarting => TheConnectionNow::Connected,
        Presentation::Repairing => TheConnectionNow::Reconnecting,
        Presentation::Disconnected => TheConnectionNow::NotConnected,
    }
}

impl TheConnectionNow {
    /// **The header's word, the strip's and the one beside an unavailable
    /// *Upload***, where it is not connected.
    fn the_word(self) -> Option<(&'static str, &'static str)> {
        match self {
            TheConnectionNow::Connected => None,
            TheConnectionNow::Reconnecting => Some((words::RECONNECTING, words::RECONNECTING)),
            TheConnectionNow::NotConnected => Some((words::HEADER_NOT_CONNECTED, words::NOT_CONNECTED)),
        }
    }
}

/// **The line above the rows while the server is not connected** — `§ When the
/// connection drops mid-check`, 2026-11-28: *Connection lost. Reconnecting…*,
/// or *Not connected.*, with *Upload incomplete.* where this check's upload was
/// cut. The check's own *Connection lost. Check incomplete.* says it where the
/// check itself was cut, so this line is not said beside it.
fn the_connection_line(the_connection: TheConnectionNow, the_upload_was_cut: bool) -> Option<AStatement> {
    let said = match the_connection {
        TheConnectionNow::Connected => return None,
        TheConnectionNow::Reconnecting => Words::plain(words::THE_CONNECTION_DROPPED).then(words::RECONNECTING),
        TheConnectionNow::NotConnected if the_upload_was_cut => {
            Words::plain(words::NOT_CONNECTED).then(words::UPLOAD_INCOMPLETE)
        }
        TheConnectionNow::NotConnected => Words::plain(words::NOT_CONNECTED),
    };
    Some(a_statement("the-connection", said, true))
}

/// **The whole panel, composed from what the run holds and from nothing else.**
pub fn the_panel(
    held: &WhatTheRunHolds,
    server: &str,
    file: &str,
    the_servers_name: Option<&str>,
) -> TheCheck {
    the_panel_knowing(held, server, file, the_servers_name, &WhatElseIsKnown::default())
}

/// **The whole panel, composed from what the run holds and what the command
/// read beside it.**
pub fn the_panel_knowing(
    held: &WhatTheRunHolds,
    server: &str,
    file: &str,
    the_servers_name: Option<&str>,
    known: &WhatElseIsKnown,
) -> TheCheck {
    let mut check = the_panel_without_access_hint(held, server, file, the_servers_name, known);
    let key_here = keyed(server, file);
    check.the_tabs_mark = Verbatim::new(the_tabs_mark(
        held.overwrites.contains_key(&key_here) || held.may_not_fit.contains_key(&key_here),
        check.header_status.as_ref(),
    ));
    #[cfg(target_os = "macos")]
    let check = {
        let mut check = check;
        let key = keyed(server, file);
        if let Some(folder) = held.macos_reads.get(&key).and_then(|reads| reads.iter().find_map(|read| read.hint())) {
            check.still_reading = Some(Words::plain(words::MACOS_MAY_BE_ASKING)
                .and_a_path(folder).then(words::LOOK_FOR_ITS_QUESTION).joined());
        }
        check
    };
    check
}

/// **A tab's mark follows its own header** — `Design/Dependency Upload &
/// Remap § Tabs`, 2026-11-28: turning while *Checking…*, *Uploading…* or
/// *Stopping…*, and while *Reconnecting…* stands in their place, since the
/// work carries on by itself; amber while its replace-or-stop question
/// waits; red on *Needs attention*; nothing on *Not checked*, *Stopped*,
/// *Ready to upload*, *Check complete* or *Not connected*.
pub fn the_tabs_mark(a_question_waits: bool, header: Option<&Prose>) -> &'static str {
    if a_question_waits {
        return "ask";
    }
    // **The header as the typography point wrote it**, so each word is
    // compared in the same form.
    let is = |word: &str| header.is_some_and(|header| header == &Prose::new(word));
    if [words::HEADER_CHECKING, words::HEADER_UPLOADING, words::STOPPING, words::RECONNECTING].into_iter().any(is) {
        "run"
    } else if is(words::HEADER_NEEDS_ATTENTION) {
        "bad"
    } else {
        ""
    }
}

fn the_panel_without_access_hint(
    held: &WhatTheRunHolds,
    server: &str,
    file: &str,
    the_servers_name: Option<&str>,
    known: &WhatElseIsKnown,
) -> TheCheck {
    let known = &as_this_panel_reads_the_way(known);
    let key = keyed(server, file);
    let name = the_last_part(file.as_bytes());
    let mut check = TheCheck {
        server: Verbatim::new(server.to_string()),
        file: Verbatim::new(file.to_string()),
        file_bytes: file.as_bytes().to_vec(),
        title: Words::plain(words::DEPENDENCIES).and(name.clone()),
        header_status: None,
        show_in_files: crate::surface::render_settings::the_file_in_files(file.as_bytes()),
        instead: None,
        the_reading_line: Vec::new(),
        changed_on_the_server: None,
        the_check_again: None,
        still_reading: None,
        the_summary: None,
        the_statements: Vec::new(),
        the_once: None,
        the_ending: None,
        the_walks_stop: None,
        the_added_while_it_runs: None,
        why_a_check_waits: None,
        the_line_counts: false,
        nothing_was_read: None,
        the_check_to_start: None,
        the_tools: None,
        the_selection: None,
        the_shift: None,
        the_table: None,
        the_foot: None,
        the_overwrite: None,
        the_may_not_fit: None,
        the_folder_box: the_folder_box(),
        the_machines_words_subject: Verbatim::new(
            crate::record::failure_records::DurableSubject::ServerRow(an_identity(server))
                .kind_as_text(),
        ),
        the_strip_title: AStripsWords {
            lead: Prose::new(words::DEPENDENCIES),
            values: vec![Verbatim::new(name)],
            rest: None,
            the_rest_joins: false,
        },
        the_strip_reading: Vec::new(),
        the_upload_bar: None,
        the_upload_count: None,
        the_sends_stand: the_sends_stand(known),
        the_tabs_mark: Verbatim::new(""),
        no_dependencies: None,
        the_notes: None,
    };

    if file.is_empty() {
        check.instead = Some(Prose::new(words::OPENED_WITHOUT_A_FILE));
        return check;
    }
    // *(The way back — one line naming every other file at work on this
    // server — went on 2026-11-28: the tabs and their marks carry it, the
    // Creator's ruling on the tabs design.)*

    // **The box lists Settings' folders first, in Settings' order** — the
    // Creator's note 7 on the test copy. Read through the list's keeper by the
    // command (`Dependency Upload & Remap` F1), shown and never changed here.
    check.the_folder_box.the_folders = known
        .the_list_in_settings
        .iter()
        .flatten()
        .map(|folder| Verbatim::new(lossy(folder)))
        .collect();
    // **A search folder added while this check runs is shown at once**, even
    // while the file itself is read (the Creator's notes on the test copy,
    // second round, note 14).
    check.the_added_while_it_runs = the_added_while_it_runs(held, &key);
    // **Why a check cannot start now** (`Design/Whole app § While other work
    // runs`, 2026-11-13): one is running, or this very file is going up, so a
    // check would describe a file about to be replaced.
    // **And while a send of this check is in flight** — the Creator's note 3
    // on the 0.4.0 test copy, round 4 (`Dependency Upload & Remap` A9f).
    check.why_a_check_waits = if held.checks_running.contains_key(&key) || held.files_being_read.contains(&key) {
        Some(Prose::new(words::A_CHECK_IS_RUNNING))
    } else if held.the_files_going_up.this_file_is_going_up(server, file.as_bytes()) {
        Some(Prose::new(words::THIS_FILE_IS_UPLOADING))
    } else if a_send_of_the_check_is_in_flight(held, &key, known) {
        Some(Prose::new(crate::surface::render_settings::words::DEPENDENCIES_ARE_UPLOADING))
    } else {
        None
    };

    // **While the file itself is being read: *Reading the file…* on the
    // header's own line, with the underway mark the page puts on that line,
    // and no table, no tools and no foot until its reading lands** —
    // `Design/Dependency Upload & Remap § While it is still reading below a
    // linked file`, its closing paragraph. An empty table there is the empty
    // list `Dependency Upload & Remap` G3 forbids. **It stands over whatever
    // the run held before** — an earlier sitting's rows or an earlier ending —
    // because the fresh sitting rebuilds and carries none of it (`Dependency
    // Upload & Remap` G17). The Creator's note 8 on the test copy.
    // ***Stop* beside the line for the whole check**, until it is pressed
    // (`§ While it is still reading below a linked file`, 2026-11-13, after
    // Sol's look at reading the file past a minute, point 1): the file's own
    // reading and a linked file's can be stopped as the walk can.
    let it_can_be_stopped = held.checks_running.get(&key) == Some(&false);
    // **Pressed, and not ended yet: *Stopping…* in place of whatever the line
    // said, and no Stop** (`Design/Dependency Upload & Remap § Stop, pressed`,
    // 2026-11-16).
    let it_is_stopping = held.checks_running.get(&key) == Some(&true);
    // **A sitting of this file runs** — `Dependency Upload & Remap` A9i: the
    // upload control waits for it, and `Dependency Upload & Remap` G17c's *Checked* is not said over it.
    let running = held.checks_running.contains_key(&key) || held.files_being_read.contains(&key);
    let uploading_now = a_send_of_the_check_is_in_flight(held, &key, known)
        || held.the_files_going_up.this_file_is_going_up(server, file.as_bytes());
    let status = if it_is_stopping {
        words::STOPPING
    } else if running {
        words::HEADER_CHECKING
    } else if uploading_now {
        words::HEADER_UPLOADING
    } else {
        words::HEADER_NOT_CHECKED
    };
    // **Not connected, the header says so in place of what needs the server**
    // — *Checking…* and *Uploading…* (`§ When the connection drops mid-check`,
    // 2026-11-28; the Creator's note 10 on the Mac test copy).
    let offline = known.the_connection.the_word();
    check.header_status = Some(Prose::new(match offline {
        Some((header, _)) if status == words::HEADER_CHECKING || status == words::HEADER_UPLOADING => header,
        _ => status,
    }));
    if held.files_being_read.contains(&key) && it_is_stopping {
        check.still_reading = Some(Words::plain(words::STOPPING));
        return check;
    }
    if held.files_being_read.contains(&key) {
        check.still_reading = Some(Words::plain(words::READING_THE_FILE));
        // **`Dependency Upload & Remap` Q5a's walk over the file's own rows counts in its place**, with
        // *Stop* beside it (`§ While it is still reading below a linked file`).
        if let Some(walk) = held.sittings.get(&key).and_then(|sitting| sitting.the_walk) {
            check.still_reading = Some(the_walks_line(walk));
            check.the_walks_stop = Some(Prose::new(words::STOP));
            check.the_line_counts = true;
        } else if it_can_be_stopped {
            check.the_walks_stop = Some(Prose::new(words::STOP));
        }
        return check;
    }

    // **`Dependency Upload & Remap` G3: a read that gave nothing is no rows and
    // never an empty list**, and it stands over any sitting there was.
    if let Some(ending) = held.endings.get(&key) {
        if status == words::HEADER_NOT_CHECKED {
            check.header_status = Some(Prose::new(if ending.ending == Ending::SmoozyStoppedIt {
                words::HEADER_STOPPED
            } else {
                words::HEADER_NEEDS_ATTENTION
            }));
        }
        if let Some(read_with) = &ending.read_with {
            check.the_reading_line =
                vec![Words::with(words::READ_WITH_BLENDER, version_text(read_with.version))];
        }
        check.the_ending = if ending.the_setup_stands_stopped {
            Some(the_ending_of_a_stopped_setup())
        } else {
            the_ending(&ending.ending, the_servers_name, ending.read_with.as_ref())
        };
        check.nothing_was_read = Some(Prose::new(words::NOTHING_WAS_READ));
        return check;
    }

    // **No check of this file held — after a restart, or the strip pressed on
    // a file never checked since Smoozy opened: nothing was read, and under it
    // one *Check dependencies*, which starts the check.** No folders line and
    // no tools bar, since nothing was searched; *Check again* is only for a
    // check that ran (`Design/Dependency Upload & Remap § The search folders
    // on this panel`, the drawing's `chk-none`; the Creator's thirteenth
    // notes, note 2). Opening the panel starts nothing (`Dependency Upload &
    // Remap` G17; `Design/Transfers`, the way back). The map's hole 3 for the
    // Creator's note 8 on the test copy.
    let Some(sitting) = held.sittings.get(&key) else {
        check.nothing_was_read = Some(Prose::new(words::NOTHING_WAS_READ));
        check.the_check_to_start = Some(a_control(words::CHECK_DEPENDENCIES, "check-dependencies", false));
        return check;
    };

    let dropped = sitting.completion == Some(Completion::TheConnectionDropped);
    // **A total that reads as final on a check that is not finished is the lie
    // an empty list would tell, one number smaller** — `§ When the connection
    // drops mid-check` and `§ While it is still reading below a linked file`.
    let so_far = sitting.completion != Some(Completion::Completed);

    // **One *Checked* line** — `§ Tabs`, the second pass after the Creator's
    // review (2026-11-28): *Checked at 14:02 with Blender 5.2.3*, the moment
    // the folders line said apart until then. **The moment only where the
    // sitting completed and none runs over it** (`Dependency Upload & Remap`
    // G17c), rendered by the page on the 24-hour clock.
    let ended_at = the_moment_it_ended(sitting, running);
    check.the_reading_line = vec![match ended_at {
        Some(at) => Words::plain(words::CHECKED_AT)
            .and_a_moment(at)
            .then(words::WITH_BLENDER)
            .and(version_text(sitting.read_with.version)),
        None => Words::with(words::READ_WITH_BLENDER, version_text(sitting.read_with.version)),
    }];
    // **And where a press found the server changed since**, bold, beside it.
    check.changed_on_the_server = (ended_at.is_some() && sitting.since_it_ended.the_server_changed)
        .then(|| Prose::new(words::CHANGED_ON_THE_SERVER_SINCE));
    // **The linked files read, where there were any** — the drawing's
    // `chk-clean`, a file that links none, reads *Checked with Blender 5.2.2*
    // and nothing after it.
    if sitting.linked_files_read > 0 {
        check.the_reading_line.push(Words::after(
            sitting.linked_files_read.to_string(),
            if sitting.linked_files_read == 1 {
                words::LINKED_FILE
            } else {
                words::LINKED_FILES
            },
        ));
    }
    // **A dropped connection is reading nothing**, whatever the drawing leaves
    // standing in that state.
    if !dropped {
        check.still_reading = sitting.still_reading_below.as_ref().map(|library| {
            Words::with(words::STILL_READING_BELOW, the_last_part(library.as_bytes()))
                .then(words::ON_THE_SERVER)
        });
        // **`Dependency Upload & Remap` Q5a's walk counts in its place**, with *Stop* beside it.
        if let Some(walk) = sitting.the_walk {
            check.still_reading = Some(the_walks_line(walk));
            check.the_walks_stop = Some(Prose::new(words::STOP));
            check.the_line_counts = true;
        }
    }

    // **`Dependency Upload & Remap` G14b: while the check's upload owes
    // readings, the header's line says which linked file is read, and how many
    // are** — where no walk of a check says its own.
    let the_send = known.the_send.as_ref().filter(|send| send.linked > 0);
    if check.still_reading.is_none() && !dropped {
        check.still_reading = the_send.and_then(the_sends_line);
    }
    // **A check running with no other line to say says *Checking
    // dependencies…***, the words Render Settings shows meanwhile — `§ While it
    // is still reading below a linked file`, 2026-11-10. On a real line the
    // check after an upload remapped ten linked files for 76 s with nothing
    // running shown, its summary reading as an answer (the twenty-eighth notes,
    // piece 12).
    if check.still_reading.is_none() && !dropped && held.checks_running.contains_key(&key) {
        check.still_reading = Some(Words::plain(words::CHECKING_DEPENDENCIES));
    }
    if check.still_reading.is_some() && check.the_walks_stop.is_none() && it_can_be_stopped {
        check.the_walks_stop = Some(Prose::new(words::STOP));
    }
    if it_is_stopping && !dropped {
        check.still_reading = Some(Words::plain(words::STOPPING));
        check.the_walks_stop = None;
        check.the_line_counts = false;
    }
    // **And the summary keeps *, found so far.* while what a linked file of the
    // upload needs is not known** — for good after one failed, was stopped or
    // could not be read.
    let unknown = known.the_send.as_ref().is_some_and(|send| send.it_can_grow() || send.unknown_for_good)
        || held.the_uploads_left_something_unknown.contains(&key);

    // ***Check again* beside the header's line, where *Stop* is not** — the
    // existing act, which starts a sitting (`§ Tabs`, the second pass).
    if check.the_walks_stop.is_none() {
        check.the_check_again = Some(a_control(words::CHECK_AGAIN, "check-again", false));
    }
    check.the_statements = the_statements(
        sitting,
        dropped,
        (!dropped).then(|| the_connection_line(known.the_connection, known.the_upload_was_cut)).flatten(),
    );
    // **The one sentence from the moment a linked file is to upload until every
    // linked file of that upload is read** — `§ Above the rows`, 2026-11-09 —
    // **a line of *Notes* since round 5** (the Creator's ruling 6).
    let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
    let a_linked_file_is_to_upload = crate::the_found_files_sent::the_rows_left_to_upload(sitting, layout, &known.on_its_way)
        .iter()
        .any(|at| sitting.rows[*at].kind == Kind::Library);
    let linked_files_go_first =
        known.the_send.as_ref().is_some_and(|send| send.it_can_grow()) || a_linked_file_is_to_upload;
    let missing = the_missing_count(sitting);
    check.the_notes = the_notes(sitting, linked_files_go_first, missing);
    check.the_once = sitting
        .the_once
        .as_ref()
        .filter(|once| !once.cleared)
        .map(the_once);
    check.the_tools = Some(the_tools(sitting, known.the_list_in_settings.as_deref(), missing));
    check.the_folder_box.chosen = sitting
        .the_chosen_search_folder
        .as_ref()
        .map(|folder| Verbatim::new(lossy(folder)));
    let chosen = held.selections.get(&key).cloned().unwrap_or_default();
    check.the_selection = the_selection_bar(sitting, &chosen);
    check.the_shift = sitting.the_shift.as_ref().map(|shift| the_shift(sitting, shift));
    // **Every row matched once, through lookups built for this answer**
    // (`Dependency Upload & Remap` G14e).
    let ways = TheWaysLookedUp::of(known);
    // **The acts that need the server go unavailable while it is not
    // connected**, as after a dropped check (`§ When the connection drops
    // mid-check`, 2026-11-28).
    let mut table = the_table(sitting, &chosen, dropped || offline.is_some(), &ways.on_its_way);
    for row in table.groups.iter_mut().flat_map(|group| &mut group.rows) {
        if let Ok(at) = row.at.as_str().parse::<usize>() {
            let one = &sitting.rows[at];
            row.upload_progress = the_rows_bar(one, layout, known, &ways);
        }
        // **A row drawing its own bar does not also say *Uploading***: the bar
        // says it (`§ Tabs`, the second pass, 2026-11-28). A row with no bar
        // of its own keeps the word.
        if row.upload_progress.is_some() {
            let uploading = Words::plain(words::UPLOADING);
            row.notes.retain(|note| !(note.said == uploading && note.colour.as_str() == "busy"));
        }
    }
    // ***No dependencies.***, where a finished check found no rows.
    if table.groups.is_empty() && !so_far && !running {
        check.no_dependencies = Some(Prose::new(words::NO_DEPENDENCIES));
    }
    // **A group any of whose rows shows its own bar says it is uploading**, so
    // its heading can show that while it is folded (note 4 on the 0.4.0 test
    // copy). It goes with the last of those bars.
    for group in table.groups.iter_mut() {
        group.uploading = group
            .rows
            .iter()
            .any(|row| row.upload_progress.is_some())
            .then(|| Prose::new(words::UPLOADING));
    }
    check.the_table = Some(table);
    check.the_upload_bar = known.the_upload_bar.clone();
    check.the_foot = the_foot(
        sitting,
        dropped,
        so_far,
        &known.on_its_way,
        known.a_send_is_being_counted,
        running,
        offline.map(|(_, why)| why),
    );
    if let Some(said) = held.what_a_send_said.get(&key) {
        // **An answer to the user's press, said first** (`§ Round 5 on the 0.4.0
        // test copy`, the lines above the rows).
        check.the_statements.insert(0, what_the_send_said(*said));
    }
    check.the_overwrite = held
        .overwrites
        .get(&key)
        .map(|asked| the_overwrite_knowing_space(asked, held.may_not_fit.get(&key)));
    if check.the_overwrite.is_none() {
        check.the_may_not_fit = held.may_not_fit.get(&key).map(|asked| {
            crate::surface::files::the_upload_may_not_fit_question(asked.bytes_to_write, asked.available_bytes)
        });
    }

    // **`Dependency Upload & Remap` A9h: this check's files another file's send
    // carries count as uploading** (the Creator's note 6 on the 0.4.0 test copy,
    // round 4, fix 5): until then the strip said *3 files to upload* while the
    // control offered none.
    let (uploading, upload_size) = with_the_files_riding(sitting, known);
    // **The upload's count beside its bar** — *12 of 41 files*, and *so far*
    // while a linked file of it can still add to it (`§ Tabs`, the second
    // pass, 2026-11-28: the summary sentence that counted it is gone).
    check.the_upload_count = uploading.map(|(done, whole)| {
        let said = Words::plain("")
            .and(done.to_string())
            .then(words::OF)
            .and(whole.to_string())
            .then(if whole == 1 { words::FILE_AFTER_A_COUNT } else { words::FILES_AFTER_A_COUNT });
        if known.the_send.as_ref().is_some_and(|send| send.it_can_grow()) {
            said.then(words::SO_FAR)
        } else {
            said
        }
    });
    // **The linked files to upload that nobody has read, on the header's
    // line** — *10 linked files not checked yet* (`§ Tabs`, the second pass:
    // the one fact of the summary sentence said nowhere else). Not while the
    // check reads or its upload runs, as the sentence had it.
    if !(so_far || unknown) && uploading.is_none() {
        let left_out = the_rows_left_out(sitting);
        let not_checked = one_row_per_real_file_where(&sitting.rows, |at, one| {
            one.kind == Kind::Library && one.state == RowState::FoundOnYourComputer && !left_out.contains(&at)
        })
        .len();
        if not_checked > 0 {
            check.the_reading_line.push(Words::after(
                not_checked.to_string(),
                if not_checked == 1 {
                    words::LINKED_FILE_NOT_CHECKED_YET_ON_THE_LINE
                } else {
                    words::LINKED_FILES_NOT_CHECKED_YET_ON_THE_LINE
                },
            ));
        }
    }
    // **The summary sentence, composed for the header's verdict alone** —
    // drawn nowhere since the Creator's review of the tabs design.
    let stretches = the_summary_of(
        sitting,
        so_far || unknown,
        uploading.map(|uploading| (uploading, known.on_its_way.as_slice())),
        upload_size,
    );
    // The header uses the same unresolved figures and upload controls as the panel.
    // **Not connected, the header says so wherever it would have said what
    // needs the server** — checking, uploading, an upload cut, or files ready
    // to upload (`§ When the connection drops mid-check`, 2026-11-28).
    let offline_header = offline.map(|(header, _)| header).filter(|_| {
        status == words::HEADER_CHECKING
            || status == words::HEADER_UPLOADING
            || uploading.is_some()
            || known.the_upload_was_cut
            || check.the_foot.is_some()
    });
    let header = if check.the_overwrite.is_some() || check.the_may_not_fit.is_some() || dropped {
        words::HEADER_NEEDS_ATTENTION
    } else if let Some(header) = offline_header.filter(|_| status != words::STOPPING) {
        header
    } else if status != words::HEADER_NOT_CHECKED {
        status
    } else if uploading.is_some() {
        words::HEADER_UPLOADING
    } else if sitting.completion == Some(Completion::StoppedByTheUser) {
        words::HEADER_STOPPED
    } else if unknown || stretches.iter().any(|part| matches!(part.colour, "bad" | "busy")) {
        words::HEADER_NEEDS_ATTENTION
    } else if check.the_foot.as_ref().is_some_and(|foot| !foot.upload_is_unavailable) {
        words::READY_TO_UPLOAD
    } else if so_far {
        words::HEADER_NEEDS_ATTENTION
    } else {
        words::HEADER_COMPLETE
    };
    check.header_status = Some(Prose::new(header));
    check.the_summary = (!stretches.is_empty()).then(|| TheSummary {
        parts: stretches.iter().map(AStretch::on_the_panel).collect(),
    });
    check.the_strip_reading = match uploading {
        // **While the check's uploads run, the strip says so** — files
        // uploaded so far, of all it is sending, as Transfers lists them. The
        // Creator's note 6 on 0.1.8. **Otherwise it says nothing but its
        // title**: the Creator's ruling on folding (2026-11-28) took the
        // summary sentence off it.
        Some((done, whole)) => vec![
            AStripsWords {
                lead: Prose::new(words::UPLOADING),
                values: vec![Verbatim::new(done.to_string())],
                rest: Some(Prose::new(words::OF)),
                the_rest_joins: false,
            },
            AStripsWords {
                lead: Prose::new(""),
                values: vec![Verbatim::new(whole.to_string())],
                rest: None,
                the_rest_joins: false,
            },
        ],
        None => Vec::new(),
    };
    // **Not connected, the strip says so first** — *Reconnecting… 4 of 12*
    // while the upload waits, *Not connected.* alone once nothing goes (`§
    // When the connection drops mid-check`, 2026-11-28).
    match (known.the_connection, uploading) {
        (TheConnectionNow::Connected, _) => {}
        (TheConnectionNow::Reconnecting, Some(_)) => {
            if let Some(first) = check.the_strip_reading.first_mut() {
                first.lead = Prose::new(words::RECONNECTING);
            }
        }
        (the_connection, _) => {
            let word = if the_connection == TheConnectionNow::Reconnecting { words::RECONNECTING } else { words::NOT_CONNECTED };
            check.the_strip_reading = vec![AStripsWords {
                lead: Prose::new(word),
                values: Vec::new(),
                rest: None,
                the_rest_joins: false,
            }];
        }
    }
    check
}

/// **`Dependency Upload & Remap` A9h: the way as this panel draws it** — every
/// file on its way to this server, and every file another file's send in flight
/// has already landed. So a set or folder row whose files that send carried
/// reads *Uploading* until that send ends and this check's round comes, rather
/// than going back to *To upload* with the control offering it (the fresh look
/// of round 4's note 6, point 3). A one-file row has already taken the landing
/// by then (`Dependency Upload & Remap` A9h's ending), and what a press sends is decided at the press (`Dependency Upload & Remap` A9a).
fn as_this_panel_reads_the_way(known: &WhatElseIsKnown) -> WhatElseIsKnown {
    let mut read = known.clone();
    // **Each landing once, looked up rather than searched for** (`Dependency Upload & Remap` G14e).
    let mut there: std::collections::HashSet<&MachineLocation> = known.on_its_way.iter().collect();
    for (landing, _, published) in known.the_other_sends.iter().flat_map(|send| send.files.iter()) {
        if *published && there.insert(landing) {
            read.on_its_way.push(landing.clone());
        }
    }
    read
}

/// **`Dependency Upload & Remap` A9h: the upload's figure and size, with this
/// check's files another file's send carries** — files published of files
/// carried, each landing once, while that send runs. A row the send carried
/// still counts its file after it lands, as this check's own upload does.
fn with_the_files_riding(sitting: &ASitting, known: &WhatElseIsKnown) -> (Option<(usize, usize)>, Option<u64>) {
    let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
    let left_out = the_rows_left_out(sitting);
    let carried: Vec<&(MachineLocation, u64, bool)> = known.the_other_sends.iter().flat_map(|send| send.files.iter()).collect();
    // **Which of the carried files any row of this check sends, each row asked
    // once through one lookup** (`Dependency Upload & Remap` G14e), rather than every row asked for every
    // carried file.
    let landings: Vec<MachineLocation> = carried.iter().map(|(landing, ..)| landing.clone()).collect();
    let looked_up = TheWayLookedUp::of(&landings);
    let mut this_checks = vec![false; carried.len()];
    if !carried.is_empty() {
        for (at, one) in sitting.rows.iter().enumerate() {
            if !left_out.contains(&at)
                && (matches!(one.state, RowState::FoundOnYourComputer | RowState::CouldNotBeSent) || its_upload_has_ended(one))
            {
                for place in crate::the_found_files_sent::the_files_the_row_sends_to(one, layout, &looked_up) {
                    this_checks[place] = true;
                }
            }
        }
    }
    let mut seen: BTreeSet<&[u8]> = BTreeSet::new();
    let (mut done, mut whole, mut size) = (0usize, 0usize, 0u64);
    for (place, (landing, bytes, published)) in carried.iter().map(|one| (&one.0, one.1, one.2)).enumerate() {
        if this_checks[place] && seen.insert(landing.as_bytes()) {
            whole += 1;
            size += bytes;
            if published {
                done += 1;
            }
        }
    }
    if whole == 0 {
        return (known.uploading, known.upload_size);
    }
    let (own_done, own_whole) = known.uploading.unwrap_or((0, 0));
    (Some((own_done + done, own_whole + whole)), Some(known.upload_size.unwrap_or(0) + size))
}

/// **`§ When the file could not be read at all`: the read ends four ways, and
/// they are the four `Render Settings` sets out.** Only the second carries a
/// second sentence, and the version named is Smoozy's own record of the build
/// it ran.
/// **The plain sentence each ending is said with**, before the typography
/// point — **one composition**, so what the panel shows and what the diary is
/// handed (M32's second limb) cannot differ.
fn the_endings_sentence(ending: &Ending) -> Option<&'static str> {
    match ending {
        Ending::AReading(_) => None,
        Ending::TheMachineCouldNotBeReached => Some(words::COULD_NOT_REACH_THE_SERVER),
        Ending::TheFileCouldNotBeOpenedByThisVersion => Some(words::THIS_BLENDER_COULD_NOT_OPEN),
        Ending::TheReadRanAndSomethingInItFailed | Ending::NotAReadingAndNoneOfTheThreeEndingsFits => {
            Some(words::THE_READ_DID_NOT_FINISH)
        }
        Ending::SmoozyStoppedIt => Some(words::THE_CHECK_WAS_STOPPED),
    }
}

/// **`Dependency Upload & Remap` G14b: the header's line while the check's
/// upload owes readings** — *Reading shelf.blend · 4 of 11 linked files checked*,
/// or, where nothing is read because the next has not landed, *Waiting for
/// linked files to upload · 4 of 11 checked*. Nothing once every linked file of
/// the upload is read.
fn the_sends_line(send: &crate::the_found_files_sent::TheSendsReadings) -> Option<Words> {
    if !send.it_can_grow() {
        return None;
    }
    let counted = |said: Words, rest: &'static str| {
        said.then(words::BETWEEN_ON_THE_LINE)
            .and(send.read.to_string())
            .then(words::OF)
            .and(send.linked.to_string())
            .then(rest)
    };
    Some(match &send.reading_now {
        Some(at) => counted(
            Words::with(words::READING, the_last_part(at)),
            if send.linked == 1 { words::LINKED_FILE_READ } else { words::LINKED_FILES_READ },
        ),
        None => counted(Words::plain(words::WAITING_FOR_LINKED_FILES_TO_UPLOAD), words::READ),
    })
}

/// ***Checking files on the server: 120 of 480***, the walk's own count.
fn the_walks_line((done, whole): (usize, usize)) -> Words {
    Words::plain(words::CHECKING_FILES_ON_THE_SERVER)
        .and(done.to_string())
        .then(words::OF)
        .and(whole.to_string())
}

/// **`§ When the file could not be read at all`, 2026-11-04.** No read ran, so
/// none of the four endings is true. *Set up again* is the page's: it opens the
/// Set up tab and asks for the ready action there, as that tab's own does.
fn the_ending_of_a_stopped_setup() -> TheFailure {
    TheFailure {
        which: Verbatim::new("setup-stopped"),
        sentence: Prose::new(words::SETUP_STOPPED),
        the_second_sentence: Some(Prose::new(words::FINISH_SETUP_THEN_CHECK_AGAIN)),
        values: Vec::new(),
        controls: vec![
            AShapesControl {
                is: Verbatim::new("retry"),
                label: Prose::new(words::SET_UP_AGAIN),
                act: Verbatim::new("set-up-again"),
            },
            AShapesControl {
                is: Verbatim::new("retry"),
                label: Prose::new(words::CHECK_AGAIN),
                act: Verbatim::new("check-again"),
            },
            AShapesControl {
                is: Verbatim::new("cross"),
                label: Prose::new(crate::presentation::the_failure_shape::CLEAR_THIS),
                act: Verbatim::new("clear-the-ending"),
            },
        ],
    }
}

fn the_ending(
    ending: &Ending,
    the_servers_name: Option<&str>,
    read_with: Option<&BlenderIdentity>,
) -> Option<TheFailure> {
    let check_again = AShapesControl {
        is: Verbatim::new("retry"),
        label: Prose::new(words::CHECK_AGAIN),
        act: Verbatim::new("check-again"),
    };
    let cross = AShapesControl {
        is: Verbatim::new("cross"),
        label: Prose::new(crate::presentation::the_failure_shape::CLEAR_THIS),
        act: Verbatim::new("clear-the-ending"),
    };
    let sentence = the_endings_sentence(ending)?;
    let (which, second, values, raw) = match ending {
        Ending::AReading(_) => return None,
        // **The value beside it is what the user calls the server**, never the
        // local identifier, which is a key (must-do 5); where the record would
        // not give the name, no value is drawn.
        Ending::TheMachineCouldNotBeReached => (
            "the-machine",
            None,
            the_servers_name
                .map(|name| AValue {
                    name: Prose::new(words::SERVER),
                    value: Verbatim::new(name.to_string()),
                })
                .into_iter()
                .collect(),
            false,
        ),
        Ending::TheFileCouldNotBeOpenedByThisVersion => (
            "the-version",
            Some(Prose::new(words::PICK_A_DIFFERENT_BLENDER)),
            read_with
                .map(|read_with| {
                    vec![AValue {
                        name: Prose::new(words::BLENDER),
                        value: Verbatim::new(version_text(read_with.version)),
                    }]
                })
                .unwrap_or_default(),
            false,
        ),
        Ending::TheReadRanAndSomethingInItFailed | Ending::NotAReadingAndNoneOfTheThreeEndingsFits => {
            ("the-read", None, Vec::new(), true)
        }
        Ending::SmoozyStoppedIt => ("smoozy-stopped-it", None, Vec::new(), false),
    };
    let mut controls = vec![check_again];
    if raw {
        controls.push(AShapesControl {
            is: Verbatim::new("raw-text"),
            label: Prose::new(words::BLENDER_OUTPUT),
            act: Verbatim::new("blender-output"),
        });
    }
    controls.push(cross);
    Some(TheFailure {
        which: Verbatim::new(which),
        sentence: Prose::new(sentence),
        the_second_sentence: second,
        values,
        controls,
    })
}

/// **The statements above the rows**, in the drawing's order.
fn the_statements(
    sitting: &ASitting,
    dropped: bool,
    the_connection: Option<AStatement>,
) -> Vec<AStatement> {
    let mut out = Vec::new();
    // **What the last *Add* found, said once** — `§ The search folders on
    // this panel`: *"Add closes the box, and the panel says once what it
    // did"*. The Creator's note 5 on 0.1.8.
    if let Some(added) = &sitting.the_folder_added {
        out.push(the_folder_added(added));
    }
    // `Dependency Upload & Remap` G16.
    if dropped {
        out.push(a_statement(
            "the-connection-dropped",
            Words::plain(words::THE_CONNECTION_DROPPED).then(words::THERE_MAY_BE_MORE),
            true,
        ));
    }
    // **The server's connection, in the same place** (`§ When the connection
    // drops mid-check`, 2026-11-28).
    out.extend(the_connection);
    // *(The folders line was the last of them until 2026-11-28; it is the
    // folders bar's now, [`the_tools`], and its *Check again* the header's.)*
    out
}

/// **`§ Round 5 on the 0.4.0 test copy`: the folded *Notes* group, one line per
/// kind, never one per item** (the Creator's ruling 6, round 5: *"This torrent
/// of information contains genuinely useful things, but it is just impossible
/// to read at a glance"*). A line with items opens to them, each bake folder
/// and colour name with the `.blend` it came from. **Every fact the block above
/// the rows said before is here or on one of its lines**; nothing where no
/// note applies.
fn the_notes(sitting: &ASitting, linked_files_go_first: bool, missing: usize) -> Option<TheNotes> {
    let mut lines = Vec::new();
    let came_from = |files: Option<&Vec<Vec<u8>>>, said: Words| -> Words {
        match files.filter(|files| !files.is_empty()) {
            Some(files) => {
                let mut said = said.then(words::IN);
                for (at, file) in files.iter().enumerate() {
                    if at > 0 {
                        said = said.then(words::COMMA).joined();
                    }
                    said = said.and(lossy(file));
                }
                said
            }
            None => said,
        }
    };
    if linked_files_go_first {
        lines.push(ANotesLine {
            which: Verbatim::new("linked-files-go-first"),
            said: Words::plain(words::LINKED_FILES_GO_FIRST),
            items: Vec::new(),
        });
    }
    // **`Dependency Upload & Remap` K5: where Smoozy has no record of where the
    // file came from on this computer**, said once (step 10c's twelfth-pass fix
    // piece 6).
    if sitting.of.as_ref().is_some_and(|of| {
        matches!(of.holding, HoldingFile::OnTheMachineWithNoKnownLocalOrigin { .. })
    }) {
        lines.push(ANotesLine {
            which: Verbatim::new("no-record-of-where-it-came-from"),
            said: Words::plain(words::NO_RECORD_OF_WHERE_IT_CAME_FROM),
            items: Vec::new(),
        });
    }
    // `Dependency Upload & Remap` G9a: never *Missing*, since no folder is
    // predicted.
    let bakes = &sitting.the_bake_folders_not_worked_out;
    if !bakes.is_empty() {
        lines.push(ANotesLine {
            which: Verbatim::new("a-bake-folder-not-worked-out"),
            said: Words::after(
                bakes.len().to_string(),
                if bakes.len() == 1 { words::BAKE_FOLDER_NOT_RESOLVED } else { words::BAKE_FOLDERS_NOT_RESOLVED },
            ),
            items: bakes
                .iter()
                .map(|bake| {
                    let files = sitting
                        .where_the_notes_came_from
                        .bake_folders
                        .iter()
                        .find(|(said, _)| said.as_slice() == bake.recorded.as_bytes())
                        .map(|(_, files)| files);
                    came_from(files, Words::plain("").and(lossy(bake.recorded.as_bytes())))
                })
                .collect(),
        });
    }
    // `Dependency Upload & Remap`, *Colour spaces and image sequences*: a colour
    // name the server's Blender lacks — nothing to press, nothing to dismiss.
    let colours = &sitting.the_colour_names_not_found;
    if !colours.is_empty() {
        lines.push(ANotesLine {
            which: Verbatim::new("a-colour-name-not-on-the-server"),
            said: Words::with(words::THIS_SERVERS_BLENDER_LACKS, colours.len().to_string()).then(
                if colours.len() == 1 { words::COLOUR_NAME_IT_LACKS } else { words::COLOUR_NAMES_IT_LACKS },
            ),
            items: colours
                .iter()
                .map(|one| {
                    let which = match one.which {
                        WhichColourName::ColourSpace => words::COLOUR_SPACE,
                        WhichColourName::ViewTransform => words::VIEW_TRANSFORM,
                        WhichColourName::Display => words::DISPLAY,
                    };
                    let files = sitting
                        .where_the_notes_came_from
                        .colour_names
                        .iter()
                        .find(|(said, _)| said == one)
                        .map(|(_, files)| files);
                    came_from(files, Words::with(which, one.name.clone()))
                })
                .collect(),
        });
    }
    // `Dependency Upload & Remap` G6a: names the library, never the item.
    let linked = &sitting.linked_items;
    if !linked.is_empty() {
        lines.push(ANotesLine {
            which: Verbatim::new("a-linked-item"),
            said: Words::after(
                linked.len().to_string(),
                if linked.len() == 1 { words::LINKED_FILE_MISSES_DATA } else { words::LINKED_FILES_MISS_DATA },
            ),
            items: linked
                .iter()
                .map(|one| Words::plain("").and(the_last_part(one.library.as_bytes())))
                .collect(),
        });
    }
    // **A search folder that could not be read sits here where no file is
    // missing**; where files are missing it is the red line's hint.
    let not_read = the_folders_not_read(sitting);
    if !not_read.is_empty() && missing == 0 {
        lines.push(ANotesLine {
            which: Verbatim::new("search-folders-not-read"),
            said: Words::after(
                not_read.len().to_string(),
                if not_read.len() == 1 { words::SEARCH_FOLDER_COULD_NOT_BE_READ } else { words::SEARCH_FOLDERS_COULD_NOT_BE_READ },
            ),
            items: not_read.iter().map(|folder| Words::plain("").and(lossy(folder))).collect(),
        });
    }
    (!lines.is_empty()).then(|| TheNotes {
        heading: Prose::new(words::NOTES),
        how_many: Verbatim::new(lines.len().to_string()),
        lines,
    })
}

/// **The search folders this sitting's search could not read**, in Settings'
/// order.
fn the_folders_not_read(sitting: &ASitting) -> Vec<Vec<u8>> {
    sitting
        .the_search
        .as_ref()
        .map(|search| {
            search
                .folders
                .iter()
                .filter(|(_, verdict)| *verdict == Some(FolderVerdict::CouldNotBeRead))
                .map(|(folder, _)| folder.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// **How many folders the line names before it says how many more** — the
/// runner's ruling on the map's hole 5: three.
const FOLDERS_NAMED: usize = 3;

/// **`Dependency Upload & Remap` G17c: when a sitting that completed ended**,
/// in seconds, for the header's *Checked at 14:02* — the moment rendered by
/// the page on the 24-hour clock. Not over a sitting that runs, and not for
/// one stopped or cut (the Creator's ruling 4 on the 0.4.0 test copy, round 5).
fn the_moment_it_ended(sitting: &ASitting, running: bool) -> Option<i64> {
    sitting
        .since_it_ended
        .at
        .filter(|_| !running && sitting.completion == Some(Completion::Completed))
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|at| i64::try_from(at.as_secs()).unwrap_or(i64::MAX))
}

/// **The folders this search used, named** — `§ The search folders on this
/// panel`, on the folders bar since 2026-11-28 (`§ Tabs`, the second pass).
///
/// - **The folders are named by their last folder name**, in Settings' order,
///   three and then how many more, and **each carries its full path for
///   hover**. Only where a search ran: a sitting with nothing to look for, or
///   no folders to look in, searched nothing and says nothing about it.
/// - **Each name is a link that opens its folder in the computer's own file
///   manager** ([`TheAct::OpenASearchedFolder`], through `crate::reveal`) —
///   the Creator's note 5 on the test copy.
///
/// The Creator's note 5 on 0.1.8.
fn the_folders_searched(sitting: &ASitting) -> Option<(Words, Vec<Verbatim>)> {
    let search = sitting.the_search.as_ref().filter(|search| !search.folders.is_empty())?;
    let mut said = Words::plain(words::SEARCHED);
    let mut the_full_paths = Vec::new();
    let named = search.folders.len().min(FOLDERS_NAMED);
    for (at, (folder, _)) in search.folders.iter().take(named).enumerate() {
        if at > 0 {
            said = said.then(words::COMMA).joined();
        }
        said = said.and(the_last_part(folder));
        the_full_paths.push(Verbatim::new(lossy(folder)));
    }
    let more = search.folders.len() - named;
    said = if more > 0 {
        said.then(words::AND).and(more.to_string()).then(words::MORE_FOLDERS)
    } else {
        said.then(words::FULL_STOP).joined()
    };
    Some((said, the_full_paths))
}

/// **Where Settings has added or removed a folder since this sitting** — it
/// ignores order for this comparison and leaves both search orders intact.
/// The comparison runs when the panel is drawn.
fn the_search_folders_changed(sitting: &ASitting, the_list_in_settings: Option<&[Vec<u8>]>) -> bool {
    let searched_list = sitting.the_list_it_searched.as_slice();
    the_list_in_settings.filter(|now| *now != searched_list).is_some_and(|now| {
        // Compare the same paths in a common order, retaining their multiplicity.
        let mut before = searched_list.iter().collect::<Vec<_>>();
        let mut after = now.iter().collect::<Vec<_>>();
        before.sort_unstable();
        after.sort_unstable();
        before != after
    })
}

/// **The folder a searched folder's link names**: the one at `row` in the
/// list this sitting's search used, which is the order the folders line names
/// them in. Nothing where there is no such folder.
fn the_searched_folder_at(held: &WhatTheRunHolds, server: &str, file: &str, row: Option<usize>) -> Option<Vec<u8>> {
    let search = held.sittings.get(&keyed(server, file))?.the_search.as_ref()?;
    search.folders.get(row?).map(|(folder, _)| folder.clone())
}

/// **A searched folder, opened by the existing reveal's second act**
/// (`Desktop app and delivery` K20 to K24), **and a refusal said, not
/// dropped** — K22, and the sentence `Download` H8 says for a job's files.
/// The folder's bytes become a path by `crate::checking_a_file::a_path`, the
/// rule the search itself was given them by.
fn a_searched_folder_is_opened(
    folder: Option<&[u8]>,
    open: impl FnOnce(&std::path::Path) -> crate::reveal::Revealed,
) -> Option<Prose> {
    let opened = folder
        .and_then(crate::checking_a_file::a_path)
        .is_some_and(|path| open(&path).it_opened());
    (!opened).then(|| Prose::new(words::COULD_NOT_OPEN_THE_FOLDER))
}

/// ***Added Assets. 4 found, 3 still missing.*** — or *Nothing more was
/// found.*, or no *still missing* where none is left (the screen's word since
/// 2026-10-18).
fn the_folder_added(added: &TheFolderAdded) -> AStatement {
    let said = Words::plain(words::ADDED)
        .and(the_last_part(&added.folder))
        .then(words::FULL_STOP)
        .joined();
    let said = match (added.found, added.still_not_found) {
        (0, _) => said.then(words::NOTHING_MORE_WAS_FOUND),
        (found, 0) => said.and(found.to_string()).then(words::FOUND_AND_NO_MORE),
        (found, still) => said
            .and(found.to_string())
            .then(words::FOUND_AND_MORE)
            .and(still.to_string())
            .then(words::STILL_MISSING),
    };
    AStatement {
        which: Verbatim::new("a-folder-added"),
        said,
        its_first_sentence_is_bold: true,
        its_last_sentence_is_bold: false,
        the_full_paths: vec![Verbatim::new(lossy(&added.folder))],
        its_folders_open_with: None,
        control: None,
    }
}

/// **`Dependency Upload & Remap` A9c: a press that sent nothing says why, once.**
fn what_the_send_said(said: WhatASendSaid) -> AStatement {
    let said = match said {
        WhatASendSaid::TheyAreAlreadyOnTheServer(files) => Words::plain(words::NOTHING_TO_UPLOAD)
            .and(files.to_string())
            .then(if files == 1 { words::FILE_IS_ALREADY_THERE } else { words::FILES_ARE_ALREADY_THERE }),
        WhatASendSaid::TheyAreAlreadyUploading => {
            Words::plain(words::NOTHING_TO_UPLOAD).then(words::THEY_ARE_ALREADY_UPLOADING)
        }
    };
    AStatement {
        which: Verbatim::new("a-send-sent-nothing"),
        said,
        its_first_sentence_is_bold: true,
        its_last_sentence_is_bold: false,
        the_full_paths: Vec::new(),
        its_folders_open_with: None,
        control: None,
    }
}

/// **The search folders added while this check runs** (`§ The search folders
/// on this panel`, as changed 2026-11-13): *Added Archive, Textures.* by their
/// last folder names, the full paths on hover, then *Searched in this check.*
fn the_added_while_it_runs(held: &WhatTheRunHolds, key: &str) -> Option<TheAddedWhileItRuns> {
    let running = held.checks_running.contains_key(key) || held.files_being_read.contains(key);
    let added = held.folders_added_while_it_runs.get(key).filter(|added| running && !added.is_empty())?;
    let mut said = Words::plain(words::ADDED);
    for (at, folder) in added.iter().enumerate() {
        if at > 0 {
            said = said.then(words::COMMA).joined();
        }
        said = said.and(the_last_part(folder));
    }
    Some(TheAddedWhileItRuns {
        said: said.then(words::FULL_STOP).joined(),
        the_full_paths: added.iter().map(|folder| Verbatim::new(lossy(folder))).collect(),
        quiet: Prose::new(words::SEARCHED_IN_THIS_CHECK),
    })
}

/// **What *Add* said is let go of at the user's next act on this panel**, so
/// it is said once — every act but the add itself, which says it anew.
pub fn the_added_statement_is_let_go(held: &mut WhatTheRunHolds, server: &str, file: &str, act: TheAct) {
    held.what_a_send_said.remove(&keyed(server, file));
    // **Opening a searched folder is not an act on the check**: it leaves the
    // panel as it was.
    if act == TheAct::AddASearchFolder || act == TheAct::OpenASearchedFolder {
        return;
    }
    if let Some(sitting) = held.sittings.get_mut(&keyed(server, file)) {
        sitting.the_folder_added = None;
    }
}

/// **Several refused for one reason, said once above the group** — each row
/// keeps its own state and its own *Try again*.
fn the_once(once: &SeveralForOneReason) -> TheFailure {
    TheFailure {
        which: Verbatim::new("several-for-one-reason"),
        sentence: Prose::new(words::THESE_FILES_COULD_NOT_BE_WRITTEN),
        the_second_sentence: Some(Prose::new(words::NO_PERMISSION_THERE)),
        values: vec![
            AValue {
                name: Prose::new(words::FILES),
                value: Verbatim::new(once.rows.len().to_string()),
            },
            AValue {
                name: Prose::new(words::FOLDER),
                value: Verbatim::new(lossy(&once.folder)),
            },
        ],
        // **No admin-access offer** — `Design/Dependency Upload & Remap § The
        // seven states`, conformed 2026-09-27 under Rule 10: these files are
        // uploads, and `File Browser` P6a gives admin access no upload to
        // retry. The drawing's own statement carries none either.
        controls: vec![
            AShapesControl {
                is: Verbatim::new("raw-text"),
                label: Prose::new(words::WHAT_THE_SERVER_SAID),
                act: Verbatim::new("what-the-server-said"),
            },
            AShapesControl {
                is: Verbatim::new("cross"),
                label: Prose::new(crate::presentation::the_failure_shape::CLEAR_THIS),
                act: Verbatim::new("clear-the-statement"),
            },
        ],
    }
}

/// **The folders bar** — `§ Tabs`, the second pass after the Creator's review
/// (2026-11-28): the search's progress and *Stop* while it runs, or the
/// folders it searched; *Search folders changed since this search.* where
/// true; and, **in red, the search folders that could not be read where files
/// are missing** — *2 search folders could not be read; is a drive
/// disconnected?*, their paths on hover (Carbon's point in that pass: folded
/// into *Notes*, an unplugged drive behind 80 missing files would be hidden).
/// Where nothing is missing the same fact is a line of *Notes*, as before.
fn the_tools(sitting: &ASitting, the_list_in_settings: Option<&[Vec<u8>]>, missing: usize) -> TheTools {
    let running = sitting.the_search.as_ref().is_some_and(|search| search.running);
    let (how_far, stop) = match sitting.the_search.as_ref().filter(|search| search.running) {
        Some(search) => {
            let done = search.folders.iter().filter(|(_, verdict)| verdict.is_some()).count();
            (
                Some(
                    Words::plain(words::SEARCHING_YOUR_FOLDERS)
                        .and(done.to_string())
                        .then(words::OF)
                        .and(search.folders.len().to_string())
                        .then(words::DONE),
                ),
                Some(Prose::new(words::STOP)),
            )
        }
        None => (None, None),
    };
    let (searched, the_full_paths) = match the_folders_searched(sitting).filter(|_| !running) {
        Some((said, paths)) => (Some(said), paths),
        None => (None, Vec::new()),
    };
    let not_read = the_folders_not_read(sitting);
    let (not_read_said, the_folders_not_read) = if missing > 0 && !not_read.is_empty() {
        (
            Some(Words::after(
                not_read.len().to_string(),
                if not_read.len() == 1 {
                    words::SEARCH_FOLDER_COULD_NOT_BE_READ_HINT
                } else {
                    words::SEARCH_FOLDERS_COULD_NOT_BE_READ_HINT
                },
            )),
            not_read.iter().map(|folder| Verbatim::new(lossy(folder))).collect(),
        )
    } else {
        (None, Vec::new())
    };
    TheTools {
        how_far,
        stop,
        its_folders_open_with: searched.is_some().then(|| Verbatim::new("open-a-searched-folder")),
        searched,
        the_full_paths,
        the_folders_changed: the_search_folders_changed(sitting, the_list_in_settings)
            .then(|| Prose::new(words::YOUR_SEARCH_FOLDERS_CHANGED)),
        not_read: not_read_said,
        the_folders_not_read,
        search_folders: Prose::new(words::SEARCH_FOLDERS),
    }
}

/// **The bar over the chosen rows, at two or more** — `§ Acting on many
/// rows`. **It shows only the acts that apply to at least one chosen row**:
/// *Accept* where a chosen row has a proposal, *Choose a folder…* where one is
/// missing (`crate::checking_a_file` points only those), *Ignore* where one is
/// not ignored, *Reject match* where Smoozy guessed one it will
/// upload. **The count on Accept says how many will be accepted**, and the
/// bar says how many are chosen apart from it.
fn the_selection_bar(sitting: &ASitting, chosen: &BTreeSet<usize>) -> Option<TheSelectionBar> {
    if chosen.len() < 2 {
        return None;
    }
    let rows: Vec<&ACheckedRow> = chosen.iter().filter_map(|at| sitting.rows.get(*at)).collect();
    let proposals = rows
        .iter()
        .filter(|one| one.state == RowState::NotFound && one.proposal.is_some())
        .count();
    let missing = rows.iter().any(|one| one.state == RowState::NotFound);
    let ignorable = rows.iter().any(|one| one.state != RowState::SetAside);
    let guessed = rows
        .iter()
        .any(|one| one.state == RowState::FoundOnYourComputer && a_guess(one));
    Some(TheSelectionBar {
        how_many: Words::after(chosen.len().to_string(), words::SELECTED),
        accept: (proposals > 0).then(|| Words::with(words::ACCEPT, proposals.to_string())),
        choose_a_folder: missing.then(|| Prose::new(words::CHOOSE_A_FOLDER)),
        ignore: ignorable.then(|| Prose::new(words::IGNORE)),
        undo_the_guess: guessed.then(|| Prose::new(words::UNDO_SMOOZYS_GUESS)),
        retry: (!the_chosen_rows_the_act_takes(sitting, chosen, TheAct::TryAgain).is_empty())
            .then(|| Prose::new(words::TRY_AGAIN)),
        verify: (!the_chosen_rows_the_act_takes(sitting, chosen, TheAct::Confirm).is_empty())
            .then(|| Prose::new(words::VERIFY)),
    })
}

/// **The chosen rows a bar's *Retry* or *Verify* takes**: those whose own
/// row shows that control (`RowState::the_action_that_fits`), in the list's
/// order. The four questions, scout 4.9.
fn the_chosen_rows_the_act_takes(sitting: &ASitting, chosen: &BTreeSet<usize>, act: TheAct) -> Vec<usize> {
    chosen
        .iter()
        .copied()
        .filter(|at| {
            sitting.rows.get(*at).is_some_and(|one| match (act, one.state.the_action_that_fits()) {
                (TheAct::TryAgain, Action::TryAgainTheSend | Action::TryAgainTheFixing) => true,
                (TheAct::Confirm, Action::Confirm) => true,
                _ => false,
            })
        })
        .collect()
}

/// **`Dependency Upload & Remap` F19's move, said once, in one sentence that
/// counts files as the summary does** — a set or folder row by its files —
/// and ***Undo this change* only where it found any** (F20's undo has
/// nothing to undo otherwise). The Creator's twenty-eighth notes, note 15.
fn the_shift(sitting: &ASitting, shift: &TheShiftInHand) -> TheShift {
    let files: usize = one_row_per_real_file(&sitting.rows, |one| the_qualifiers(one).contains(&Qualifier::FromAShift))
        .into_iter()
        .map(|at| sitting.rows[at].members.unwrap_or(1))
        .sum();
    let said = match files {
        0 => Words::plain(words::NO_OTHER_MISSING_FILES_UNDER),
        1 => Words::after(files.to_string(), words::MORE_FILE_UNDER),
        _ => Words::after(files.to_string(), words::MORE_FILES_UNDER),
    };
    TheShift {
        said: said
            .and(lossy(&shift.old_root))
            .then(if files == 1 { words::WAS_FOUND_UNDER } else { words::WERE_FOUND_UNDER })
            .and(lossy(&shift.new_root))
            .then(words::FULL_STOP)
            .joined(),
        undo: (files > 0).then(|| Prose::new(words::UNDO_THIS_CHANGE)),
    }
}

/// **The qualifiers are `Dependency Upload & Remap`'s own**, read off the
/// located answer and the proposal by `the_qualifiers_of`.
fn the_qualifiers(one: &ACheckedRow) -> Vec<Qualifier> {
    match one.the_answer() {
        Some(answer) => the_qualifiers_of(answer, one.proposal.is_some()),
        None if one.proposal.is_some() => vec![Qualifier::ACaseNearMissProposal],
        None => Vec::new(),
    }
}

/// **The rows as they are drawn, group by group** — [`THE_GROUPS`]' order,
/// each row in the group it was in when the check ran (`§ How the rows are
/// grouped and sorted`: nothing re-sorts under the user's hand), except a
/// finished upload, which is on the server ([`the_group_of_the_row`]). **Inside a
/// group: a row that is itself another `.blend` at its head, then the location
/// the file records** — `Dependency Upload & Remap` G11a's comparison, the
/// module's own.
fn the_rows_in_their_groups(sitting: &ASitting) -> Vec<Vec<usize>> {
    // **`Dependency Upload & Remap` G11b: one real file, one row.**
    let mut order: Vec<usize> = the_real_files(&sitting.rows).into_iter().map(|file| file[0]).collect();
    // **Rows a reading during the check's upload found sit at the foot of their
    // group, in the order they arrived** (`Dependency Upload & Remap` G14b), so
    // nothing above the user's row moves.
    order.sort_by(|one, other| {
        let (a, b) = (&sitting.rows[*one], &sitting.rows[*other]);
        a.during_the_upload
            .arrived
            .is_some()
            .cmp(&b.during_the_upload.arrived.is_some())
            .then_with(|| a.during_the_upload.arrived.cmp(&b.during_the_upload.arrived))
            .then_with(|| (b.kind == Kind::Library).cmp(&(a.kind == Kind::Library)))
            .then_with(|| compare_recorded(a.row.ordering_key(), b.row.ordering_key()))
    });
    // **A row left out sits in *Not used by any scene*** (note 14), and an
    // *Include* moves it back to its own group at once.
    let left_out = the_rows_left_out(sitting);
    let mut groups = vec![Vec::new(); THE_GROUPS.len()];
    for at in order {
        let place = if left_out.contains(&at) {
            THE_NOT_USED_GROUP
        } else {
            the_group_of_the_row(&sitting.rows[at])
        };
        groups[place].push(at);
    }
    groups
}

/// **The order a Shift-click's range runs in**: the rows as they are drawn,
/// less the Ignored group, which is not in the list a selection is made from
/// (`§ Acting on many rows`), **and less the groups the user has folded**.
fn the_order_a_selection_runs_in(sitting: &ASitting, folded: Option<&Vec<String>>) -> Vec<usize> {
    the_rows_in_their_groups(sitting)
        .into_iter()
        .enumerate()
        .filter(|(place, _)| *place != THE_IGNORED_GROUP && *place != THE_NOT_USED_GROUP)
        .filter(|(place, _)| !folded.is_some_and(|folded| folded.iter().any(|which| which == THE_GROUPS[*place].which)))
        .flat_map(|(_, rows)| rows)
        .collect()
}

fn the_table(
    sitting: &ASitting,
    chosen: &BTreeSet<usize>,
    dropped: bool,
    on_its_way: &TheWayLookedUp,
) -> TheTable {
    let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
    let real_files: std::collections::HashMap<usize, Vec<usize>> = the_real_files(&sitting.rows)
        .into_iter()
        .map(|file| (file[0], file))
        .collect();
    let groups = the_rows_in_their_groups(sitting)
        .into_iter()
        .enumerate()
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(place, rows)| {
            let group = &THE_GROUPS[place];
            let choosable = place != THE_IGNORED_GROUP && place != THE_NOT_USED_GROUP;
            // **A heading counts files, as the summary does** — a set or
            // folder row as its member files, a file two rows name once
            // (`Dependency Upload & Remap` G11b) — and its size is those same
            // files': *1 · 128 MB*. The Creator's note 2 on the 0.4.0 test
            // copy, round 3: it counted rows, and read 21 where the summary
            // read 4 files.
            let in_it: std::collections::HashSet<usize> = rows.iter().copied().collect();
            let its_files = one_row_per_real_file_where(&sitting.rows, |at, _| in_it.contains(&at));
            let files: usize = its_files.iter().map(|at| sitting.rows[*at].members.unwrap_or(1)).sum();
            let mut how_many = Words::plain("").and(files.to_string());
            if group.which != "not-found" {
                let size: u64 = its_files.iter().filter_map(|at| sitting.rows[*at].size).sum();
                if its_files.iter().any(|at| sitting.rows[*at].size.is_some()) {
                    how_many = how_many.then(words::BETWEEN).and(the_size(size));
                }
            }
            AGroup {
                which: Verbatim::new(group.which),
                heading: Prose::new(group.heading),
                colour: Verbatim::new(group.colour),
                how_many,
                folded: group.folded,
                marked_with_an_up_arrow: place == THE_TO_UPLOAD_GROUP,
                include_all: (place == THE_NOT_USED_GROUP).then(|| Prose::new(words::INCLUDE_ALL)),
                uploading: None,
                rows: rows
                    .iter()
                    .map(|at| {
                        let of_this_file = real_files
                            .get(at)
                            .into_iter()
                            .flatten()
                            .map(|one| &sitting.rows[*one])
                            .collect::<Vec<_>>();
                        let scenes = TheScenesNote {
                            no_scene_uses: no_scene_uses(sitting, &of_this_file),
                            left_out: place == THE_NOT_USED_GROUP,
                            included: it_was_included(&of_this_file),
                        };
                        let one = &sitting.rows[*at];
                        let mut row = a_row(
                            *at,
                            one,
                            &of_this_file,
                            choosable && chosen.contains(at),
                            choosable,
                            dropped,
                            sitting.the_shift.as_ref(),
                            crate::the_found_files_sent::the_row_is_on_its_way_by(
                                &sitting.rows[*at],
                                layout,
                                on_its_way,
                            ),
                            scenes,
                        );
                        if one.state == RowState::AlreadyOnTheMachine {
                            row.show_in_files = layout
                                .zip(one.the_answer().and_then(|answer| answer.resolution.as_ref()))
                                .and_then(|(layout, resolution)| smoozy_dependencies::landing::mirror_of(layout, resolution.to.location()).ok())
                                .and_then(|mirror| crate::surface::render_settings::the_file_in_files(mirror.as_bytes()));
                        }
                        row
                    })
                    .collect(),
            }
        })
        .collect();
    TheTable {
        groups,
        adds_a_row_with: Verbatim::new(if cfg!(target_os = "macos") { "meta" } else { "ctrl" }),
    }
}

// ── A location's parts, read off its bytes ──────────────────────────────────

/// A separator between the steps of a location — either system's, since a
/// `.blend` saved on Windows records its own (step 10c's dependency wave
/// piece 10b).
fn a_separator(byte: &u8) -> bool {
    *byte == b'/' || *byte == b'\\'
}

/// The location with any separator at its end let go of.
fn without_the_last_separator(bytes: &[u8]) -> &[u8] {
    let mut end = bytes.len();
    while end > 0 && a_separator(&bytes[end - 1]) {
        end -= 1;
    }
    &bytes[..end]
}

/// **The name**: the last step of a location. Where it has no step at all
/// (`//`), the location as it is.
fn the_name_in(bytes: &[u8]) -> &[u8] {
    let trimmed = without_the_last_separator(bytes);
    if trimmed.is_empty() {
        return bytes;
    }
    match trimmed.iter().rposition(a_separator) {
        Some(at) => &trimmed[at + 1..],
        None => trimmed,
    }
}

/// **The folder a file sits in**, as stored on this computer.
fn the_folder_holding(bytes: &[u8]) -> &[u8] {
    let trimmed = without_the_last_separator(bytes);
    match trimmed.iter().rposition(a_separator) {
        Some(0) => &trimmed[..1],
        Some(at) => &trimmed[..at],
        None => trimmed,
    }
}

/// **The folder as the `.blend` writes it**, separator and all — *//lib/* of
/// *//lib/props.blend*. A location recorded as a folder is that folder.
fn the_recorded_folder(bytes: &[u8]) -> &[u8] {
    if bytes.last().is_some_and(a_separator) {
        return bytes;
    }
    match bytes.iter().rposition(a_separator) {
        Some(at) => &bytes[..=at],
        None => bytes,
    }
}

/// **A row's kind, in the industry's own words, and how many files where it
/// stands for a set** — `§ A row`: *Image*, *Linked .blend*, *Sequence · 240
/// files*, *Cache · 340 files*. Every kind the reading names has a word, so a
/// kind added there fails here to compile rather than reaching the screen
/// unnamed.
fn the_kind(kind: Kind, members: Option<usize>) -> Words {
    let word = match kind {
        Kind::Library => words::LINKED_BLEND,
        Kind::Image | Kind::MovieClip if members.is_some() => words::SEQUENCE,
        Kind::Image => words::IMAGE,
        Kind::MovieClip => words::MOVIE_CLIP,
        Kind::Sound => words::SOUND,
        Kind::Font => words::FONT,
        Kind::Volume => words::VOLUME,
        Kind::CacheArchive
        | Kind::CacheLayer
        | Kind::PhysicsPointCache
        | Kind::FluidCacheFolder
        | Kind::DynamicPaintOutputFolder
        | Kind::MeshCacheExternalDisplacement => words::CACHE,
        Kind::Text => words::TEXT,
        Kind::OslScript => words::OSL_SCRIPT,
        Kind::IesProfile => words::IES_PROFILE,
        Kind::MultiresExternalDisplacement => words::DISPLACEMENT,
        Kind::GeometryNodeBakeFolder | Kind::BakeFolder | Kind::OceanBakeFolder => words::BAKE,
        Kind::SequencerStripFolder => words::SEQUENCE,
        Kind::SequencerStripFile => words::STRIP,
        Kind::ProxyFolder => words::PROXY,
        Kind::BrushIcon => words::BRUSH_ICON,
        Kind::ImportNodePath => words::IMPORTED_FILE,
        Kind::LibraryWeakReference | Kind::PackedFileRecord => words::A_FILE,
    };
    match members {
        Some(members) => Words::plain(word)
            .then(words::BETWEEN)
            .and(members.to_string())
            .then(if members == 1 { words::FILE_WORD } else { words::FILES_WORD }),
        None => Words::plain(word),
    }
}

/// **Where the reading's scene walk starts from a data-block that Blender's
/// record of what uses what holds as a key** (`bpy.data.user_map()`, the
/// walk `Dependency Upload & Remap` G19 takes outwards), so that reaching no
/// scene is a finding about use and not about where the walk began.
///
/// **Observed at the desk on 2026-10-18, Blender 5.1.2 headless, on a copy of
/// the Creator's `liquid in a pipe.blend`**: the walk counts as a scene using
/// a file every `Scene` it reaches by stepping from the file's data-block to
/// whatever uses it, and on to whatever uses that — `pipe_00001.png` is used
/// by the node group *Compositor Nodes*, which `Scene.001` uses as its
/// compositor, so it reaches `Scene.001`. **And three starts can never reach
/// one**: a material's own node tree is not a key in that record at all, a
/// `Library` is used only by other libraries there, and a mark a `Scene`
/// itself owns starts the walk at that scene, which is never its own user.
/// So a linked `.blend`, an OSL script, an IES profile, an imported file, and
/// the scene's own bake folder, rigid-body cache, strips and proxies would
/// each read *no scene* whatever the file does with them. **For those the
/// note says nothing**, which is what an incomplete walk does
/// (`Dependency Upload & Remap` G20).
fn the_walk_starts_where_a_scene_can_be_reached(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Image
            | Kind::MovieClip
            | Kind::Sound
            | Kind::Font
            | Kind::Volume
            | Kind::CacheArchive
            | Kind::CacheLayer
            | Kind::Text
            | Kind::FluidCacheFolder
            | Kind::GeometryNodeBakeFolder
            | Kind::OceanBakeFolder
            | Kind::MultiresExternalDisplacement
            | Kind::MeshCacheExternalDisplacement
            | Kind::DynamicPaintOutputFolder
    )
}

/// **How many files a sequence needs and its folder does not hold, and the
/// first three by name** — *3 files missing: b_0004.png, b_0010.png,
/// b_0011.png.*, *37 files missing: … and 34 more.* (`Design/Dependency Upload &
/// Remap § Colour spaces and image sequences, 2026-11-15`).
fn the_files_missing(files: &[&Vec<u8>]) -> Words {
    const NAMED: usize = 3;
    let mut said = Words::after(
        files.len().to_string(),
        if files.len() == 1 { words::FILE_MISSING } else { words::FILES_MISSING },
    );
    let named = files.len().min(NAMED);
    for (at, file) in files.iter().take(named).enumerate() {
        said = said.and(lossy(file));
        if at + 1 < named {
            said = said.then(words::COMMA).joined();
        }
    }
    if files.len() > NAMED {
        said.then(words::AND).and((files.len() - NAMED).to_string()).then(words::MORE_AT_THE_END)
    } else {
        said.then(words::FULL_STOP).joined()
    }
}

/// A note in its colour, with what it names in full on hover.
fn a_note(said: Words, colour: &str, hover: Option<&[u8]>) -> ANote {
    ANote {
        said,
        colour: Verbatim::new(colour),
        hover: hover.map(|bytes| Verbatim::new(lossy(bytes))),
        failure: None,
        matches: Vec::new(),
    }
}

/// **An arbitrary pick's matches, as the row lists them** — the one in use
/// first, then the rest in the answer's order, each by its place under the
/// searched folder (scout 2.17).
fn the_matches(from_folder: &[u8], pick: &smoozy_dependencies::record::ArbitraryPick) -> Vec<AMatch> {
    let under = |whole: &[u8]| -> String {
        let folder = without_the_last_separator(from_folder);
        match whole.strip_prefix(folder) {
            Some(rest) if !folder.is_empty() && rest.first().is_some_and(a_separator) => lossy(&rest[1..]),
            _ => lossy(the_name_in(whole)),
        }
    };
    let mut every: Vec<AMatch> = pick
        .among
        .iter()
        .enumerate()
        .map(|(at, one)| AMatch {
            place: Verbatim::new(under(one.as_bytes())),
            whole: Verbatim::new(lossy(one.as_bytes())),
            in_use: *one == pick.taken,
            at: at as u32,
        })
        .collect();
    every.sort_by_key(|one| !one.in_use);
    every
}

/// **A failure's own reason** — `§ A row`'s second note, in red.
/// **Why a linked file that landed during the upload could not be read**, in
/// words the panel already says for the file itself.
fn the_reason_it_could_not_be_read(why: WhyItCouldNotBeRead) -> &'static str {
    match why {
        WhyItCouldNotBeRead::ThisBlenderCouldNotOpenIt => words::THIS_BLENDER_COULD_NOT_OPEN,
        WhyItCouldNotBeRead::TheServerTookNoReading => words::THE_READ_DID_NOT_FINISH,
        WhyItCouldNotBeRead::TheRecordWouldNotRead => words::THE_RECORD_WOULD_NOT_READ,
    }
}

fn the_reason(why: Option<WhyItDidNotGoUp>) -> &'static str {
    match why {
        // **`Dependency Upload & Remap` M14a: a failed row says which.**
        Some(WhyItDidNotGoUp::SmoozyCouldNotOpenItToRemapItsPaths) => words::COULD_NOT_OPEN_IT_TO_REMAP,
        Some(WhyItDidNotGoUp::SmoozyCouldNotRemapItsPaths) => words::COULD_NOT_UPDATE_ITS_FILE_PATHS,
        Some(WhyItDidNotGoUp::ThePathIsTooLong) => words::UPLOAD_FAILED_THE_PATH_IS_TOO_LONG,
        Some(WhyItDidNotGoUp::ItCouldNotBeReadHere) => words::COULD_NOT_READ_ON_YOUR_COMPUTER,
        Some(WhyItDidNotGoUp::TheServerDiskIsFull) => crate::surface::transfers::words::THE_SERVER_DISK_IS_FULL,
        Some(WhyItDidNotGoUp::TheUploadFailed) => words::UPLOAD_FAILED,
        Some(WhyItDidNotGoUp::TheServerRefusedTheWrite) | None => words::UPLOAD_FAILED_NO_PERMISSION,
    }
}

/// **One row, naming the file once** — `§ A row`, rewritten 2026-10-18.
///
/// **`on_its_way`: a file of it is already uploading** — `§ The seven
/// states`' paragraph of 2026-10-24 and `Dependency Upload & Remap` A9a: the
/// row says *Uploading* among its notes, in `busy`, and stays in its group.
/// **What a row says about scenes, worked out over the sitting** — the
/// note, whether the row is left out, and whether the user included it (the
/// twenty-eighth notes, note 14).
struct TheScenesNote {
    no_scene_uses: bool,
    left_out: bool,
    included: bool,
}

#[allow(clippy::too_many_arguments)]
fn a_row(
    at: usize,
    one: &ACheckedRow,
    of_this_file: &[&ACheckedRow],
    chosen: bool,
    choosable: bool,
    dropped: bool,
    shift: Option<&TheShiftInHand>,
    on_its_way: bool,
    scenes: TheScenesNote,
) -> ARow {
    let recorded = one.row.ordering_key().as_bytes();
    let resolution = one.the_answer().and_then(|answer| answer.resolution.as_ref());
    // **`Dependency Upload & Remap` G6d: *The file says* reads as the file does.**
    // Blender writes a library's relative location again as the file loads, so
    // for a library the file's own text is what was first looked for.
    let the_file_says = if one.kind == Kind::Library {
        one.wanted
            .iter()
            .find(|wanted| wanted.reference.as_bytes() == recorded)
            .map_or(recorded, |wanted| wanted.the_location_read.as_bytes())
    } else {
        recorded
    };

    // **One location: the folder on this computer it uploads from** — a
    // file's folder, or the folder itself where the row is a folder or a set;
    // **where nothing was found, *The file says:* and the folder as the
    // `.blend` writes it.**
    let location = match resolution {
        Some(resolution) => {
            let whole = resolution.to.location().as_bytes();
            let a_file = matches!(resolution.to, ResolvedTo::AWholeLocation(_))
                && one.wanted.first().is_none_or(|wanted| wanted.shape == WantedShape::AFile);
            let folder = if a_file {
                the_folder_holding(whole)
            } else {
                without_the_last_separator(whole)
            };
            Words::plain("").and(lossy(folder))
        }
        None => Words::plain(words::THE_FILE_SAYS).and(lossy(the_recorded_folder(the_file_says))),
    };

    // **The notes, every one that applies, in `§ A row`'s fixed order.**
    let mut notes = Vec::new();
    // **A file of it already uploading: *Uploading*, first, in work in
    // progress's colour**, from the moment its send is running or waiting
    // until it ends — when the row takes the state its ending gives. The
    // drawing's `chk-sending`.
    if on_its_way {
        notes.push(a_note(Words::plain(words::UPLOADING), "busy", None));
    }
    // 1. **A change since the check ran, in the new state's colour** — the
    // row stays in its group (nothing re-sorts under the user's hand).
    let the_remap_waits = one.its_remap_waits_for_its_linked_files && one.state == RowState::AlreadyOnTheMachine;
    // **A finished upload has moved to *Already on the server***, whose name
    // it does not repeat (the Creator's note 5 on the 0.4.0 test copy).
    if one.state != one.state_when_the_check_ran && !the_remap_waits && !its_upload_has_ended(one) {
        let now = match (one.state_when_the_check_ran, one.state) {
            (RowState::SetAside, RowState::NotFound) => Some((words::MISSING, "bad")),
            (_, RowState::NotFound) => Some((words::FILE_NO_LONGER_FOUND, "bad")),
            (_, RowState::FoundOnYourComputer) => Some((words::READY_TO_UPLOAD, "")),
            (_, RowState::SetAside) => Some((words::IGNORED, "idle")),
            (_, RowState::AlreadyOnTheMachine) => Some((words::ALREADY_ON_THE_SERVER, "ok")),
            (_, RowState::SentBeforeNotConfirmed) => Some((words::UPLOADED_BEFORE_NOT_VERIFIED, "busy")),
            // A failure's own reason, the next note, says it.
            (_, RowState::CouldNotBeSent | RowState::CouldNotBeFixed) => None,
        };
        if let Some((said, colour)) = now {
            notes.push(a_note(Words::plain(said), colour, None));
        }
    }
    // **`Dependency Upload & Remap` M14a of 2026-11-07: a remap that waits for
    // its linked files**, in the waiting colour and with no *Retry* — the row
    // is on the server, and its state's action is none.
    if the_remap_waits {
        notes.push(a_note(Words::plain(words::THE_REMAP_WAITS_FOR_ITS_LINKED_FILES), "busy", None));
    }
    // **`Dependency Upload & Remap` G14b: a linked file that landed during the
    // upload and could not be read**, in red, the reason on hover, with no new
    // control: the check after the upload tries it again.
    if let Some(why) = one.during_the_upload.could_not_be_read.filter(|_| one.state == RowState::AlreadyOnTheMachine) {
        let mut note = a_note(Words::plain(words::UPLOADED_COULD_NOT_BE_READ), "bad", None);
        note.hover = Some(Verbatim::new(the_reason_it_could_not_be_read(why)));
        notes.push(note);
    }
    // **And a row found during the upload whose place on the server holds a
    // different file** (`Dependency Upload & Remap` Q8): it stays to upload, and the next press asks.
    if one.during_the_upload.a_different_file_is_there && one.state == RowState::FoundOnYourComputer && !on_its_way {
        notes.push(a_note(Words::plain(words::A_DIFFERENT_FILE_IS_ALREADY_THERE), "", None));
    }
    // 2. **A failure's own reason, in red** — with a cross among the row's
    // buttons while it stands, without one once its cross was pressed.
    if is_a_failure(one.state) {
        let reason = the_reason(one.why_it_did_not_go_up);
        if one.its_failure_was_cleared {
            notes.push(a_note(Words::plain(reason), "bad", None));
        } else {
            notes.push(ANote {
                said: Words::plain(""),
                colour: Verbatim::new("bad"),
                hover: None,
                failure: Some(TheRowsFailure {
                    sentence: Prose::new(reason),
                    clear_this: Prose::new(crate::presentation::the_failure_shape::CLEAR_THIS),
                }),
                matches: Vec::new(),
            });
        }
    }
    // **A picture stored as a sequence: the files the job's frames need that its
    // folder does not hold**, in red, after a failure's reason
    // (`Dependency Upload & Remap`, *Colour spaces and image sequences*), over
    // every row of this real file.
    let mut not_there: Vec<&Vec<u8>> = Vec::new();
    for row in of_this_file.iter() {
        for file in &row.the_files_not_in_its_folder {
            if !not_there.contains(&file) {
                not_there.push(file);
            }
        }
    }
    if !not_there.is_empty() {
        notes.push(a_note(the_files_missing(&not_there), "bad", None));
    }
    // 3. **How it was found, where that is not where the file says.** *Also
    // in Textures, later in your search folders* is not drawn: the search's
    // answer keeps no candidate outside the folder that won (`Dependency
    // Upload & Remap` F4), so nothing here could say it.
    match resolution.map(|resolution| &resolution.how) {
        Some(HowResolved::TheSearch { from_folder, arbitrary }) => {
            notes.push(a_note(
                Words::with(words::FOUND_THROUGH_SEARCH_FOLDER, lossy(the_name_in(from_folder)))
                    .then(words::FULL_STOP)
                    .joined()
                    .then(words::THE_FILE_SAYS)
                    .and(lossy(the_recorded_folder(the_file_says))),
                "",
                Some(from_folder),
            ));
            if let Some(pick) = arbitrary {
                let mut note = a_note(
                    Words::after(pick.among.len().to_string(), words::MATCHES_IN)
                        .and(lossy(the_name_in(from_folder)))
                        .then(words::SEMICOLON)
                        .joined()
                        .then(words::SMOOZY_CHOSE_ONE),
                    "",
                    Some(from_folder),
                );
                note.matches = the_matches(from_folder, pick);
                notes.push(note);
            }
        }
        Some(HowResolved::AShift(key)) => {
            let said = match shift.filter(|shift| shift.key == *key) {
                Some(shift) => Words::plain(words::FOUND_BY_YOUR_MOVE)
                    .then(words::FROM)
                    .and(lossy(&shift.old_root))
                    .then(words::TO)
                    .and(lossy(&shift.new_root)),
                None => Words::plain(words::FOUND_BY_YOUR_MOVE),
            };
            notes.push(a_note(said, "", None));
        }
        Some(HowResolved::TheUsersOwnHand) => notes.push(a_note(Words::plain(words::YOU_CHOSE_THIS_FILE), "", None)),
        Some(HowResolved::TheRecordedLocationItself) | None => {}
    }
    if one.state == RowState::NotFound {
        // **A capitals-only proposal is a proposal, not a match** — the
        // found name, its whole location on hover.
        if let (Some(proposal), true) = (&one.proposal, the_qualifiers(one).contains(&Qualifier::ACaseNearMissProposal)) {
            notes.push(a_note(
                Words::with(words::ONLY_THE_CAPITALS_DIFFER, lossy(the_name_in(proposal.as_bytes()))),
                "",
                Some(proposal.as_bytes()),
            ));
        }
        // `§ A guess the user rejected`, in red.
        if let Some(rejected) = the_rejected_guess(one) {
            notes.push(a_note(
                Words::with(words::YOU_REJECTED, lossy(the_name_in(rejected.as_bytes()))),
                "bad",
                Some(rejected.as_bytes()),
            ));
        }
    }
    // 4. **What the row stands for** — `§ When more than one reference points
    // at one thing`, and a missing linked `.blend`.
    // **Counted over every row of this real file** (`Dependency Upload & Remap`
    // G11b): what the row keeps of who wants it.
    let references: usize = of_this_file.iter().map(|row| row.row.references.len()).sum();
    if references > 1 {
        notes.push(a_note(
            Words::with(words::THE_FILE_POINTS_TO_THIS, references.to_string()).then(words::TIMES),
            "",
            None,
        ));
    }
    if one.state == RowState::NotFound && one.kind == Kind::Library {
        notes.push(a_note(Words::plain(words::IT_MAY_ADD_MORE_ROWS), "", None));
    }
    // **`Dependency Upload & Remap` G14f: a linked `.blend` not on the server
    // was not read**, and is read when it lands (the Creator's ruling 3 on the
    // 0.4.0 test copy, round 5).
    if one.state == RowState::FoundOnYourComputer && one.kind == Kind::Library && one.read_after_upload {
        notes.push(a_note(Words::plain(words::READ_AFTER_UPLOAD), "", None));
    }
    // **`Dependency Upload & Remap` G6f: a library linked by a full path says so**,
    // read off the file's own text of it (`Dependency Upload & Remap` G6d). Nothing
    // is blocked.
    if one.kind == Kind::Library
        && of_this_file
            .iter()
            .flat_map(|row| row.wanted.iter())
            .any(|wanted| !wanted.the_location_read.as_bytes().starts_with(b"//"))
    {
        notes.push(a_note(Words::plain(words::LINKED_BY_FULL_PATH), "", None));
    }
    // 5. **The spec's one exception to saying nothing about scenes**: only
    // where the reading finished for every reference the row stands for
    // (`Dependency Upload & Remap` G20a's *established*, which the sitting
    // carries per row) and reached no scene — only where the walk starts
    // from something it could reach a scene from, and only on a row of the
    // file being checked ([`no_scene_uses`]). **Since the twenty-eighth
    // notes, note 14, it acts**: such a row is left out until included, and
    // an included one says so after the note.
    if scenes.no_scene_uses {
        notes.push(a_note(Words::plain(words::NO_SCENE_USES_IT), "", None));
        if scenes.included {
            notes.push(a_note(Words::plain(words::YOU_INCLUDED_THIS), "", None));
        }
    }

    // **At most one visible action**, and **⋯ holding the rest**: *Locate…*,
    // *Ignore*, *Restore*, and *Reject match* where Smoozy guessed. **A row
    // left out shows *Include*** (note 14).
    let action = if scenes.left_out {
        Some(a_control(words::INCLUDE, "include", false))
    } else {
        the_visible_action(one, dropped)
    };
    let visible = action.as_ref().map(|action| action.act.as_str().to_string());
    let mut more_items = Vec::new();
    if visible.as_deref() != Some("locate") {
        more_items.push(a_control(words::LOCATE, "locate", false));
    }
    if one.state == RowState::SetAside {
        if visible.as_deref() != Some("restore") {
            more_items.push(a_control(words::RESTORE, "restore", false));
        }
    } else {
        more_items.push(a_control(words::IGNORE, "set-aside", false));
    }
    if a_guess(one) && one.state == RowState::FoundOnYourComputer {
        more_items.push(a_control(words::UNDO_SMOOZYS_GUESS, "undo-the-guess", false));
    }
    if is_a_failure(one.state) {
        more_items.push(a_control(words::WHAT_THE_SERVER_SAID, "what-the-server-said", false));
    }

    ARow {
        at: Verbatim::new(at.to_string()),
        // `Dependency Upload & Remap` G9a: the folder the render reads, while
        // *The file says* keeps the recorded bytes.
        name: Verbatim::new(the_rows_name(one)),
        show_in_files: None,
        a_linked_blend: one.kind == Kind::Library,
        kind: the_kind(one.kind, one.members),
        location,
        the_file_says: Verbatim::new(lossy(the_file_says)),
        notes,
        size: one.size.map(|bytes| Verbatim::new(the_size(bytes))),
        upload_progress: None,
        action,
        more: Prose::new(words::MORE),
        more_items,
        chosen,
        choosable,
    }
}

/// **What is to upload, in files and bytes** — every row found on this
/// computer, a linked `.blend` among them since the 38's piece 7
/// (`crate::the_found_files_sent`'s head). **Counted in files**, so a folder
/// sent as one counts every file in it (`§ How the rows are grouped and
/// sorted`). **The summary sentence's figure**, which counts a row already
/// uploading too, since nothing of it has landed — the drawing's
/// `chk-sending` keeps *2 files to upload, 90 MB*; the foot counts only the
/// rest ([`the_foot`]).
fn what_the_upload_sends(sitting: &ASitting) -> (usize, u64) {
    let sent = crate::the_found_files_sent::the_rows_the_upload_sends(sitting);
    let files = sent.iter().map(|at| sitting.rows[*at].what_a_send_would_take().0).sum();
    let size = sent.iter().map(|at| sitting.rows[*at].what_a_send_would_take().1).sum();
    (files, size)
}

/// **`§ Along the bottom`: only the button**, naming the number of files and
/// their size — *Upload 2 files (90 MB)*, or *Upload the 4 found so far*
/// while the check is still reading. The figures are the summary sentence's.
///
/// **It counts only the rows not already on their way**, and **where every
/// row under *To upload* is on its way it is not there** — the strip's
/// *Uploading 4 of 12* says what is happening (`§ Along the bottom`'s
/// paragraph of 2026-10-24, `Dependency Upload & Remap` A9a). The press
/// decides again from what is going at that moment.
/// The drawing's `chk-onserver` also has no button when every file is there.
fn the_foot(
    sitting: &ASitting,
    dropped: bool,
    so_far: bool,
    on_its_way: &[MachineLocation],
    being_counted: bool,
    running: bool,
    not_connected: Option<&'static str>,
) -> Option<TheFoot> {
    // **`Dependency Upload & Remap` A9c: a press shows at once.**
    if being_counted {
        return Some(TheFoot {
            upload: Words::plain(crate::surface::transfers::words::COUNTING_FILES),
            upload_is_unavailable: true,
            why_it_waits: None,
        });
    }
    let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
    // **`Dependency Upload & Remap` Q5a: never a file the send will not take.**
    let left: Vec<usize> = crate::the_found_files_sent::the_rows_left_to_upload(sitting, layout, on_its_way)
        .into_iter()
        .filter(|at| sitting.rows[*at].what_a_send_would_take().0 > 0)
        .collect();
    if left.is_empty() {
        return None;
    }
    let files: usize = left.iter().map(|at| sitting.rows[*at].what_a_send_would_take().0).sum();
    let size: u64 = left.iter().map(|at| sitting.rows[*at].what_a_send_would_take().1).sum();
    // **Where a linked file is to upload, the button names what is known and
    // says it is not all**: *Upload the 50 found so far (2.1 GB)* — `§ Along the
    // bottom`, 2026-11-09 (the twenty-eighth notes, note 11).
    let a_linked_file_is_to_upload = left.iter().any(|at| sitting.rows[*at].kind == Kind::Library);
    let upload = if a_linked_file_is_to_upload && files > 0 {
        Words::with(words::UPLOAD_THE, files.to_string())
            .then(words::FOUND_SO_FAR)
            .then(words::OPENS)
            .and(the_size(size))
            .joined()
            .then(words::CLOSES)
            .joined()
    } else if so_far {
        Words::with(words::UPLOAD_THE, files.to_string()).then(words::FOUND_SO_FAR)
    } else {
        let said = Words::with(words::UPLOAD, files.to_string()).then(if files == 1 {
            words::FILE_WORD
        } else {
            words::FILES_WORD
        });
        if files > 0 {
            said.then(words::OPENS).and(the_size(size)).joined().then(words::CLOSES).joined()
        } else {
            said
        }
    };
    Some(TheFoot {
        upload,
        // **Sending needs the machine** — `§ When the connection drops
        // mid-check`. **And waits for a running check** — `Dependency Upload &
        // Remap` A9i (the Creator's ruling 3 on the 0.4.0 test copy, round 5),
        // with why on hover.
        // **And the server connected** (`§ When the connection drops
        // mid-check`, 2026-11-28): shown, not pressable, with why on hover.
        // Connected again, it carries on what the cut upload left (`Dependency
        // Upload & Remap` A10).
        upload_is_unavailable: dropped || files == 0 || running || not_connected.is_some(),
        why_it_waits: not_connected
            .map(Prose::new)
            .or_else(|| running.then(|| Prose::new(words::A_CHECK_IS_RUNNING))),
    })
}

/// **One stretch of the summary sentence**: words, a figure, more words, in
/// one colour — or words alone that join the stretch before.
struct AStretch {
    lead: &'static str,
    value: Option<String>,
    rest: &'static str,
    colour: &'static str,
    joins: bool,
}

impl AStretch {
    fn a_figure(value: String, rest: &'static str, colour: &'static str) -> AStretch {
        AStretch { lead: "", value: Some(value), rest, colour, joins: false }
    }

    fn words(said: &'static str) -> AStretch {
        AStretch { lead: said, value: None, rest: "", colour: "", joins: false }
    }

    fn joined_words(lead: &'static str, rest: &'static str) -> AStretch {
        AStretch { lead, value: None, rest, colour: "", joins: true }
    }

    fn on_the_panel(&self) -> AFigure {
        let mut said = Words::plain(self.lead);
        if let Some(value) = &self.value {
            said = said.and(value.clone());
        }
        AFigure {
            said: said.then(self.rest),
            colour: Verbatim::new(self.colour),
            joins: self.joins,
        }
    }
}

/// **How many files are missing, each real file once and a row left out in
/// none** — the summary's red figure and the red line's count.
fn the_missing_count(sitting: &ASitting) -> usize {
    let left_out = the_rows_left_out(sitting);
    let not_found = one_row_per_real_file_where(&sitting.rows, |at, one| one.state == RowState::NotFound && !left_out.contains(&at))
        .iter()
        .map(|at| sitting.rows[*at].members.unwrap_or(1))
        .sum::<usize>();
    // **And each file a sequence needs that its folder does not hold**
    // (`Dependency Upload & Remap`, *Colour spaces and image sequences*), once
    // for each real file.
    // **Over every row of each real file, as its note says them** (Sol's look,
    // point 3): a linked file's row of the same sequence can lack others.
    let not_in_their_folders: usize = the_real_files(&sitting.rows)
        .into_iter()
        .map(|rows| {
            let mut not_there: Vec<&Vec<u8>> = Vec::new();
            for at in rows {
                let one = &sitting.rows[at];
                if left_out.contains(&at) || one.state == RowState::SetAside {
                    continue;
                }
                for file in &one.the_files_not_in_its_folder {
                    if !not_there.contains(&file) {
                        not_there.push(file);
                    }
                }
            }
            not_there.len()
        })
        .sum();
    not_found + not_in_their_folders
}

/// **The summary sentence, composed once for the panel and the strip** —
/// `§ Above the rows`, since the dependency check's fresh look:
///
/// - **where nothing is open, it says so first**: *Nothing is missing.* —
///   and **never while any row is failed, missing or not verified, or while
///   the check is still reading**;
/// - **then what is open, worst first in the order of the groups**, every zero
///   left out: *2 failed · 3 missing · 1 not verified*;
/// - **then what will upload, counted in files, and its size**, and the size
///   already on the server: *344 files to upload, 2.2 GB · 128 MB already on
///   the server*;
/// - **ending *, found so far.* while the check is still reading.**
///
/// **Ignored rows are not in it**, since ignoring a row is the user's answer.
/// Nothing is said where nothing would be: a check still reading that has
/// found nothing yet.
/// **`the_upload`: while the check's upload runs, its own figure** — files
/// uploaded of its whole — and what is on its way, so the files waiting for
/// another press are said apart (`§ Above the rows`, 2026-11-09).
fn the_summary_of(
    sitting: &ASitting,
    so_far: bool,
    the_upload: Option<((usize, usize), &[MachineLocation])>,
    upload_size: Option<u64>,
) -> Vec<AStretch> {
    // **`Dependency Upload & Remap` G11b: each real file once, in every figure**,
    // and **a row left out in none of them but its own** — the twenty-eighth
    // notes, note 14: a missing one there is not counted red.
    let left_out = the_rows_left_out(sitting);
    let count = |wanted: &dyn Fn(RowState) -> bool| {
        one_row_per_real_file_where(&sitting.rows, |at, one| wanted(one.state) && !left_out.contains(&at)).iter().map(|at| sitting.rows[*at].members.unwrap_or(1)).sum::<usize>()
    };
    let failed = count(&is_a_failure);
    let size_of = |wanted: &dyn Fn(RowState) -> bool| {
        let rows = one_row_per_real_file_where(&sitting.rows, |at, one| wanted(one.state) && !left_out.contains(&at));
        let known: Vec<u64> = rows.iter().filter_map(|at| sitting.rows[*at].size).collect();
        if known.is_empty() { None } else { Some((known.iter().sum::<u64>(), known.len() < rows.len())) }
    };
    let size_figure = |size: Option<(u64, bool)>, colour| -> Vec<AStretch> {
        size.map(|(bytes, partial)| AStretch { lead: if partial { "at least" } else { "" }, value: Some(the_size(bytes)), rest: "", colour, joins: false }).into_iter().collect()
    };
    // **The summary's *missing*, the red line's own count** (`§ Round 5 on
    // the 0.4.0 test copy`).
    let missing = the_missing_count(sitting);
    let not_verified = count(&|state| state == RowState::SentBeforeNotConfirmed);
    let layout = sitting.of.as_ref().and_then(|of| of.layout.as_ref());
    let (files, size) = match the_upload {
        // **Files waiting for another press, said apart**: the button's figure.
        Some((_, on_its_way)) => {
            let left = crate::the_found_files_sent::the_rows_left_to_upload(sitting, layout, on_its_way);
            (
                left.iter().map(|at| sitting.rows[*at].what_a_send_would_take().0).sum(),
                left.iter().map(|at| sitting.rows[*at].what_a_send_would_take().1).sum(),
            )
        }
        None => what_the_upload_sends(sitting),
    };
    // **While the upload runs, a row whose upload has ended is *already on the
    // server* at once**, as it moves to that group at once, so the sentence and
    // the folded heading give the same files (`§ Above the rows`, the
    // Creator's note 2 on the 0.4.0 test copy, round 3). Until then only what
    // was on the server when the check ran was counted here, and the sentence
    // read 4 files where the heading read 21. The upload's own figure still
    // counts it among the files uploaded.
    let on_the_server_rows = one_row_per_real_file_where(&sitting.rows, |at, one| {
        one.state == RowState::AlreadyOnTheMachine
            && !left_out.contains(&at)
            && (the_upload.is_none()
                || one.state_when_the_check_ran == RowState::AlreadyOnTheMachine
                || its_upload_has_ended(one))
    });
    let on_the_server = on_the_server_rows.iter().map(|at| sitting.rows[*at].members.unwrap_or(1)).sum::<usize>();
    let server_sizes: Vec<u64> = on_the_server_rows.iter().filter_map(|at| sitting.rows[*at].size).collect();
    let server_size = (!server_sizes.is_empty()).then(|| (server_sizes.iter().sum::<u64>(), server_sizes.len() < on_the_server_rows.len()));
    // **Counted in files, as every figure is** — a set or folder row as its
    // member files, which its heading counts too (round 3, note 2).
    let not_used = one_row_per_real_file_where(&sitting.rows, |at, _| left_out.contains(&at))
        .iter()
        .map(|at| sitting.rows[*at].members.unwrap_or(1))
        .sum::<usize>();

    let mut figures: Vec<Vec<AStretch>> = Vec::new();
    if failed > 0 {
        let mut figure = vec![AStretch::a_figure(failed.to_string(), words::FAILED_FIGURE, "bad")];
        figure.extend(size_figure(size_of(&is_a_failure), "bad")); figures.push(figure);
    }
    if missing > 0 {
        figures.push(vec![AStretch::a_figure(missing.to_string(), words::MISSING_FIGURE, "bad")]);
    }
    if not_verified > 0 {
        let mut figure = vec![AStretch::a_figure(not_verified.to_string(), words::NOT_VERIFIED_FIGURE, "busy")];
        figure.extend(size_figure(size_of(&|state| state == RowState::SentBeforeNotConfirmed), "busy")); figures.push(figure);
    }
    if let Some(((done, whole), _)) = the_upload {
        let lead = if figures.is_empty() { words::UPLOADING_AT_THE_START } else { words::UPLOADING_AFTER_A_FIGURE };
        let mut figure = vec![
            AStretch { lead, value: Some(done.to_string()), rest: words::OF, colour: "", joins: false },
            AStretch::a_figure(whole.to_string(), if whole == 1 { words::FILE_AFTER_A_COUNT } else { words::FILES_AFTER_A_COUNT }, ""),
        ];
        figure.extend(size_figure(upload_size.map(|size| (size, false)), ""));
        figures.push(figure);
    }
    if files > 0 {
        let mut figure = vec![AStretch::a_figure(files.to_string(), if files == 1 { words::FILE_TO_UPLOAD } else { words::FILES_TO_UPLOAD }, "")];
        let sent = match the_upload {
            Some((_, on_its_way)) => crate::the_found_files_sent::the_rows_left_to_upload(sitting, layout, on_its_way),
            None => crate::the_found_files_sent::the_rows_the_upload_sends(sitting),
        };
        let known_sizes = sent.iter().filter(|at| sitting.rows[**at].size.is_some()).count();
        figure.extend(size_figure((known_sizes > 0).then_some((size, known_sizes < sent.len())), ""));
        figures.push(figure);
    }
    if on_the_server > 0 {
        let mut figure = vec![AStretch::a_figure(on_the_server.to_string(), if on_the_server == 1 { "file already on the server" } else { "files already on the server" }, "ok")];
        figure.extend(size_figure(server_size, "ok")); figures.push(figure);
    }

    // **`§ Above the rows`, 2026-11-04: a linked file going up has not been read**,
    // because one not yet on the server cannot be, so what lies below it is not
    // known and *Nothing is missing* would be false about the file. *, found so
    // far* already says it while the check is reading.
    // **Counted, each real file once** — 2026-11-09, the twenty-eighth notes,
    // note 11.
    let linked_files_not_checked = if so_far || the_upload.is_some() {
        0
    } else {
        one_row_per_real_file_where(&sitting.rows, |at, one| {
            one.kind == Kind::Library && one.state == RowState::FoundOnYourComputer && !left_out.contains(&at)
        })
        .len()
    };
    let linked_files_not_checked_yet = linked_files_not_checked;
    let linked_files_not_checked = linked_files_not_checked > 0;
    let nothing_is_open = failed == 0 && missing == 0 && not_verified == 0 && !so_far && !linked_files_not_checked;
    let mut out = Vec::new();
    if nothing_is_open {
        out.push(AStretch::words(words::NOTHING_IS_MISSING));
    } else if figures.is_empty() && not_used == 0 {
        return out;
    }
    let any = !figures.is_empty();
    for (at, figure) in figures.into_iter().enumerate() {
        if at > 0 {
            out.push(AStretch::words(words::BETWEEN));
        }
        for (part, stretch) in figure.into_iter().enumerate() {
            if part > 0 && stretch.rest.is_empty() { out.push(AStretch::joined_words(words::COMMA, "")); }
            out.push(stretch);
        }
    }
    if any && so_far {
        out.push(AStretch::joined_words(words::COMMA, words::FOUND_SO_FAR_AT_THE_END));
    } else if any {
        out.push(AStretch::joined_words(words::FULL_STOP, ""));
    }
    if linked_files_not_checked {
        out.push(AStretch::a_figure(
            linked_files_not_checked_yet.to_string(),
            if linked_files_not_checked_yet == 1 {
                words::LINKED_FILE_NOT_CHECKED_YET_COUNTED
            } else {
                words::LINKED_FILES_NOT_CHECKED_YET_COUNTED
            },
            "",
        ));
    }
    // **How many were left out, so leaving them out is never silent** —
    // `§ Above the rows`, the twenty-eighth notes, note 14: *14 not used by
    // any scene, not uploaded.*
    if not_used > 0 {
        let rows = one_row_per_real_file_where(&sitting.rows, |at, _| left_out.contains(&at));
        let sizes: Vec<u64> = rows.iter().filter(|at| sitting.rows[**at].state != RowState::NotFound).filter_map(|at| sitting.rows[*at].size).collect();
        let files: usize = rows.iter().map(|at| sitting.rows[*at].members.unwrap_or(1)).sum();
        if sizes.is_empty() {
            out.push(AStretch::a_figure(files.to_string(), words::NOT_USED_FIGURE, ""));
        } else {
            out.push(AStretch::a_figure(files.to_string(), "not used by any scene", ""));
            out.push(AStretch::joined_words(words::COMMA, ""));
            out.extend(size_figure(Some((sizes.iter().sum(), sizes.len() < rows.len())), ""));
            out.push(AStretch::joined_words(words::COMMA, ""));
            out.push(AStretch::words("not uploaded."));
        }
    }
    out
}

#[cfg(test)]
fn the_overwrite(asked: &AnOverwrite) -> TheOverwrite {
    the_overwrite_knowing_space(asked, None)
}

fn the_overwrite_knowing_space(asked: &AnOverwrite, space: Option<&AMayNotFit>) -> TheOverwrite {
    TheOverwrite {
        title: Prose::new(words::A_DIFFERENT_FILE_IS_THERE),
        what_was_read: vec![
            Prose::new(words::SMOOZY_READ_THE_FILE_THERE),
            Prose::new(words::IT_IS_NOT_THE_ONE),
        ],
        location: Verbatim::new(lossy(&asked.location)),
        live_jobs: the_live_job_warning(&asked.jobs, &asked.labels),
        the_folder: asked.the_folder.as_ref().map(|folder| {
            Words::plain(words::THIS_ROW_IS_A_FOLDER)
                .and(folder.differ.to_string())
                .then(words::OF_ITS)
                .and(folder.members.to_string())
                .then(words::FILES_DIFFER_AND_THE_SERVER_HOLDS)
                .and(folder.only_on_the_server.to_string())
                .then(words::FILES_YOURS_DOES_NOT)
        }),
        may_not_fit: space.map(|space| TheOverwriteMayNotFit {
            sentence: Prose::new(words::THIS_UPLOAD_MAY_NOT_FIT_SENTENCE),
            sizes: crate::surface::files::the_upload_may_not_fit_question(
                space.bytes_to_write,
                space.available_bytes,
            )
            .sizes,
        }),
        stop: Prose::new(words::STOP),
        replace: Prose::new(words::REPLACE),
    }
}

fn the_folder_box() -> TheFolderBox {
    TheFolderBox {
        opener: Prose::new(words::SEARCH_FOLDERS),
        title: Prose::new(words::ADD_A_SEARCH_FOLDER),
        the_folders: Vec::new(),
        your_search_folders: Prose::new(words::YOUR_SEARCH_FOLDERS),
        change_them_in_settings: Prose::new(words::CHANGE_THEM_IN_SETTINGS),
        choose_a_folder: Prose::new(words::CHOOSE_A_FOLDER),
        chosen: None,
        what_adding_does: vec![Words::plain(words::IT_IS_ADDED_AND_SEARCHED)],
        cancel: Prose::new(words::CANCEL),
        add: Prose::new(words::ADD),
    }
}

#[cfg(test)]
mod tests {
    /// **The Creator's notes on the test copy, second round, note 17
    /// (`Design/Whole app § While other work runs`): *Check again* and *Check
    /// dependencies* wait while a check runs or while the file itself goes up,
    /// and say why on hover.** ~~Nothing waits while the check's own upload
    /// runs: the check counts those files as uploading.~~ From 2026-11-22 they
    /// wait during it too — the next test.
    #[test]
    fn a_check_waits_while_one_runs_or_the_file_goes_up_and_says_why() {
        use super::*;
        let server = Identity::issue(IdentityKind::LocalServer).unwrap().as_text();
        let file = "/root/kitchen_v14.blend";
        let key = keyed(&server, file);
        let mut held = WhatTheRunHolds::default();
        let why = |held: &WhatTheRunHolds| the_panel(held, &server, file, None).why_a_check_waits.map(|said| said.as_str().replace('\u{a0}', " "));
        assert_eq!(why(&held), None);
        held.checks_running.insert(key.clone(), false);
        assert_eq!(why(&held).as_deref(), Some("A check is running."));
        held.checks_running.clear();
        let machine = smoozy_dependencies::record::MachineKey {
            server_row: Identity::read_back(IdentityKind::LocalServer, &server).unwrap(),
            installation: Identity::issue(IdentityKind::Installation).unwrap(),
        };
        held.the_files_going_up.one_begins(&machine, file.as_bytes());
        assert_eq!(why(&held).as_deref(), Some("This file is uploading."));
        let page = include_str!("../../web/the-dependency-check.js");
        assert!(page.contains("theCheckWaits(button, said);"), "the page does not draw why");
        held.the_files_going_up.one_ends(&machine, file.as_bytes());
        assert_eq!(why(&held), None);
    }

    /// **Round 4 on the 0.4.0 test copy, note 3: no *Check again* during the
    /// check's upload** (`Dependency Upload & Remap` A9f). The Creator: *"why
    /// would anyone want to check dependencies mid-upload?"* Shown and
    /// unavailable, *Dependencies are uploading.* on hover, from the press
    /// (counting, then the register, held in hand throughout) until the send has
    /// ended and the check after it has begun; then as any running check.
    #[test]
    fn round_4_note_3_check_again_waits_while_the_checks_upload_runs() {
        use super::*;
        let (server, file) = ("server", "/shot.blend");
        let key = keyed(server, file);
        let mut held = WhatTheRunHolds::default();
        let why = |held: &WhatTheRunHolds, known: &WhatElseIsKnown| {
            the_panel_knowing(held, server, file, None, known).why_a_check_waits.map(|said| said.as_str().replace('\u{a0}', " "))
        };
        let nothing = WhatElseIsKnown::default();
        let counting = WhatElseIsKnown { a_send_is_being_counted: true, ..WhatElseIsKnown::default() };
        let going = WhatElseIsKnown { the_send: Some(Default::default()), ..WhatElseIsKnown::default() };
        assert_eq!(why(&held, &nothing), None);
        held.the_sends_in_hand.insert(key.clone(), 1);
        assert_eq!(why(&held, &nothing).as_deref(), Some("Dependencies are uploading."), "the press, before anything is counted");
        assert_eq!(why(&held, &counting).as_deref(), Some("Dependencies are uploading."), "counting");
        assert_eq!(why(&held, &going).as_deref(), Some("Dependencies are uploading."), "files going or a reading owed");
        held.files_being_read.insert(key.clone());
        assert_eq!(why(&held, &nothing).as_deref(), Some("A check is running."), "the check after the upload has begun");
        held.the_sends_in_hand.clear();
        held.files_being_read.clear();
        assert_eq!(why(&held, &nothing), None, "the upload ended, finished, failed or stopped");
    }

    /// **Round 4 on the 0.4.0 test copy, note 2, at a send's start** (the fresh
    /// look's point 5): a press is counted before its files enter the register,
    /// and the count ends after. So a drawing reads the count first and the
    /// files on their way after it; read the other way, a drawing whose two
    /// reads fall either side of both found neither, and offered *Upload* again.
    #[test]
    fn round_4_note_2_a_drawing_reads_the_count_before_the_files_on_their_way() {
        let knows = the_working_half()
            .split("fn what_the_run_knows<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("what the run knows");
        let counted = knows.find("a_send_is_being_counted(server, file)").expect("the count is read");
        let on_its_way = knows.find("the_files_on_their_way_to(server)").expect("the way is read");
        assert!(counted < on_its_way, "the files on their way are read before the count");
    }

    /// **Round 4 on the 0.4.0 test copy, note 5: one check per file**
    /// (`Dependency Upload & Remap` A9f). The Creator: *"If I accidentally click check
    /// dependencies in the file browser on a blend whose dependencies are
    /// currently being checked or worse yet uploaded, it actually starts
    /// checking them again."* Every press that starts a check (Files, Render
    /// Settings, the panel) asks [`the_press_finds`] first; the check after an
    /// upload is not a press and is begun directly.
    #[test]
    fn round_4_note_5_a_press_during_a_check_or_its_upload_starts_nothing() {
        use super::*;
        let (server, file) = ("server", "/shot.blend");
        let key = keyed(server, file);
        let mut held = WhatTheRunHolds::default();
        let finds = |held: &WhatTheRunHolds, known: &WhatElseIsKnown| {
            the_press_finds(held, server, file, known).map(|said| said.as_str().replace('\u{a0}', " "))
        };
        let nothing = WhatElseIsKnown::default();
        let going = WhatElseIsKnown { the_send: Some(Default::default()), ..WhatElseIsKnown::default() };
        let mut seen = vec![("idle", finds(&held, &nothing))];
        held.checks_running.insert(key.clone(), false);
        seen.push(("a check runs", finds(&held, &nothing)));
        held.checks_running.clear();
        seen.push(("the check ended as the press came", finds(&held, &nothing)));
        // **Upload pressed; its files go and its linked files are read.**
        held.the_sends_in_hand.insert(key.clone(), 1);
        seen.push(("upload pressed", finds(&held, &nothing)));
        seen.push(("files going", finds(&held, &going)));
        // **The send ended, and the check after it marks itself before the
        // press is let go** — never a moment with neither.
        held.files_being_read.insert(key.clone());
        seen.push(("the check after it begins", finds(&held, &nothing)));
        held.the_sends_in_hand.clear();
        seen.push(("the press let go", finds(&held, &nothing)));
        held.files_being_read.clear();
        seen.push(("all ended", finds(&held, &nothing)));
        let running = Some("A dependency check is already running.".to_string());
        let uploading = Some("Dependencies are uploading.".to_string());
        assert_eq!(
            seen,
            [
                ("idle", None),
                ("a check runs", running.clone()),
                ("the check ended as the press came", None),
                ("upload pressed", uploading.clone()),
                ("files going", uploading),
                ("the check after it begins", running.clone()),
                ("the press let go", running),
                ("all ended", None),
            ]
        );
        // **Every press asks first; the check after an upload does not.**
        let code = include_str!("the_dependency_check.rs");
        let working = code.split("#[cfg(test)]").next().expect("the working half");
        let started = working.split("pub fn the_check_is_started_now<").nth(1).expect("the command").split("\n}\n").next().unwrap();
        assert!(started.contains("a_check_is_pressed("), "Files' and Render Settings' press starts a check unasked");
        assert!(working.contains("TheAct::CheckAgain | TheAct::CheckDependencies => return a_check_is_pressed(app, server, file, bytes, true),"));
        let after = working.split("the_check_runs_again_after(&came_to, ||").nth(1).expect("the check after an upload").split("});").next().unwrap();
        assert!(after.contains("the_check_is_begun(") && !after.contains("a_check_is_pressed("), "the check after an upload would refuse itself");
    }

    #[test]
    fn macos_question_a_second_press_answers_even_before_the_sitting_starts() {
        use super::*;
        let key = keyed("server", "/shot.blend");
        let mut held = WhatTheRunHolds::default();
        assert!(the_running_check_says(&held, &key).is_none());
        held.files_being_read.insert(key.clone());
        let said = the_running_check_says(&held, &key).expect("a press during Blender selection answers");
        assert!(serde_json::to_string(&said).unwrap().replace('\u{a0}', " ").contains("A dependency check is already running."));
        held.files_being_read.clear();
        held.checks_running.insert(key.clone(), false);
        assert!(the_running_check_says(&held, &key).is_some(), "a press during a local read answers");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_question_an_ending_check_cannot_remove_the_next_checks_watch() {
        use crate::platform::macos_file_access::Watching;
        let old = Watching::start("/Users/artist".into(), std::time::Duration::from_secs(2), Arc::new(|| {}), Arc::new(|| {}));
        let next = Watching::start("/Users/artist".into(), std::time::Duration::from_secs(2), Arc::new(|| {}), Arc::new(|| {}));
        let key = keyed("server", "/shot.blend");
        let mut held = WhatTheRunHolds::default();
        held.macos_reads.insert(key.clone(), vec![next.status.clone()]);
        the_macos_read_watch_is_forgotten(&mut held, &key, &old.status);
        assert!(held.macos_reads.contains_key(&key), "the old check erased the next check's watch");
        the_macos_read_watch_is_forgotten(&mut held, &key, &next.status);
        assert!(!held.macos_reads.contains_key(&key));
    }

    use super::*;
    use smoozy_dependencies::check::GroupedBy;
    use smoozy_dependencies::record::{HoldingFile, LocatedAnswerKey, Resolution, ResolvedTo, ShiftKey};
    use smoozy_server_setup::blender::Version;
    use std::fs;
    use std::path::Path;

    /// Everything before the tests. The sweeps read it rather than the whole
    /// file, because the things they forbid are written out here to forbid them.
    fn the_working_half() -> &'static str {
        include_str!("the_dependency_check.rs")
            .split("#[cfg(test)]")
            .next()
            .expect("the file has a working half")
    }

    fn the_page() -> String {
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/the-dependency-check.js"))
            .expect("the page module is readable")
    }

    fn the_mockup() -> String {
        fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Preparation/Design/Mockup/Smoozy.html"),
        )
        .expect("the drawing is readable")
    }

    const SERVER: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const FILE: &str = "/Users/alex/work/kitchen/kitchen_v14.blend";

    fn a_blender() -> BlenderIdentity {
        BlenderIdentity {
            path: "/root/blender/blender-5.1.0/blender".to_string(),
            version: Version { major: 5, minor: 1, patch: 0 },
        }
    }

    fn a_row(reference: &[u8], kind: Kind, state: RowState) -> ACheckedRow {
        ACheckedRow {
            row: Row {
                references: vec![RecordedLocation::as_the_reading_carried_it(reference)],
                grouped_by: GroupedBy::TidiedText(reference.to_vec()),
            },
            kind,
            scenes: Attribution::Established(vec!["Interior".to_string()]),
            state_when_the_check_ran: state,
            state,
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            answers: vec![LocatedAnswer {
                key: LocatedAnswerKey {
                    holding_file: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(
                        FILE.as_bytes(),
                    )),
                    reference: RecordedLocation::as_the_reading_carried_it(reference),
                },
                resolution: None,
                set_aside: state == RowState::SetAside,
                rejected_guess: None,
                included: false,
                read_as: Vec::new(),
            }],
            wanted: vec![Outstanding::a_file(RecordedLocation::as_the_reading_carried_it(reference))],
            proposal: None,
            members: None,
            size: Some(1024 * 1024),
            the_files_the_jobs_frames_need: None,
            the_files_not_in_its_folder: Vec::new(),
            why_it_did_not_go_up: None,
            the_part_already_up: None,
            during_the_upload: Default::default(),
            read_after_upload: false,
            its_failure_was_cleared: false,
            its_remap_waits_for_its_linked_files: false,
        }
    }

    /// **Verify's answer leaves a row set aside meanwhile as it is** — the
    /// Rough what-if answers, share 1 (40). The other rows of the same file
    /// take the answer.
    #[test]
    fn rough_share_1_verify_answering_after_ignore_keeps_the_row_ignored() {
        let mut rows = vec![
            a_row(b"//tex/wood.png", Kind::Image, RowState::SetAside),
            a_row(b"//tex/wood.png", Kind::Image, RowState::SentBeforeNotConfirmed),
        ];
        let file = rows[0].the_real_file();
        for (outcome, became) in [
            (smoozy_dependencies::record::ConfirmationOutcome::Confirmed, RowState::AlreadyOnTheMachine),
            (smoozy_dependencies::record::ConfirmationOutcome::Gone, RowState::NotFound),
        ] {
            rows[1].state = RowState::SentBeforeNotConfirmed;
            crate::the_found_files_sent::verify_answers_the_rows_of(&mut rows, &file, outcome);
            assert_eq!(rows[0].state, RowState::SetAside, "{outcome:?}: the user's Ignore stands");
            assert_eq!(rows[1].state, became);
        }
    }

    fn found_by_a_shift(reference: &[u8]) -> ACheckedRow {
        let mut one = a_row(reference, Kind::Image, RowState::FoundOnYourComputer);
        one.answers = vec![LocatedAnswer {
            key: LocatedAnswerKey {
                holding_file: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
                reference: RecordedLocation::as_the_reading_carried_it(reference),
            },
            resolution: Some(Resolution {
                to: ResolvedTo::AWholeLocation(StoredLocation::as_the_system_returned_it(b"/Users/alex/Archive/x.png")),
                how: HowResolved::AShift(ShiftKey(1)),
            }),
            set_aside: false,
            rejected_guess: None,
            included: false,
            read_as: Vec::new(),
        }];
        one
    }

    fn a_sitting(rows: Vec<ACheckedRow>) -> ASitting {
        ASitting {
            read_with: a_blender(),
            linked_files_read: 2,
            still_reading_below: None,
            the_walk: None,
            completion: Some(Completion::Completed),
            linked_items: Vec::new(),
            the_bake_folders_not_worked_out: Vec::new(),
            the_colour_names_not_found: Vec::new(),
            the_search: None,
            the_shift: None,
            the_once: None,
            rows,
            the_chosen_search_folder: None,
            the_list_it_searched: Vec::new(),
            the_folder_added: None,
            of: None,
            since_it_ended: Default::default(),
            where_the_notes_came_from: Default::default(),
        }
    }

    fn a_run(sitting: ASitting) -> WhatTheRunHolds {
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(SERVER, FILE), sitting);
        held
    }

    fn the_texts(words: &Words) -> String {
        format!("{words:?}")
    }

    /// **The eighteen states are the drawing's own `chk-` set**, read out of
    /// its state list rather than agreed with by hand. *(Nine until the plan
    /// pass for the Creator's notes on 0.1.8 drew `chk-added` and
    /// `chk-folders`; eleven until `chk-reading`; twelve until `chk-clean` and
    /// `chk-sel`; fourteen until `chk-none`; fifteen until `chk-nosearch`;
    /// sixteen until `chk-sending`, built by the eighteenth notes' piece 3.)*
    #[test]
    fn the_eighteen_states_are_the_drawings_own() {
        let drawing = the_mockup();
        let list = drawing
            .split("<select id=\"state\"")
            .nth(1)
            .and_then(|rest| rest.split("</select>").next())
            .expect("the drawing has a state list");
        let mut drawn: Vec<&str> = Vec::new();
        for (at, _) in list.match_indices("<option value=\"chk-") {
            let rest = &list[at + "<option value=\"".len()..];
            drawn.push(&rest[..rest.find('"').expect("the value closes")]);
        }
        let mut ours = THE_STATES_THIS_PIECE_DRAWS.to_vec();
        drawn.sort_unstable();
        ours.sort_unstable();
        assert_eq!(drawn, ours, "the drawing's chk- states and this piece's list have drifted");
    }

    #[test]
    fn the_page_and_this_file_name_the_same_things() {
        let page = the_page();
        for named in [
            "the_dependency_check_panel",
            "the_dependency_check_progress",
            "the_dependency_check_tabs",
            "the_check_is_started",
            "an_act_on_the_check",
            AN_ACT_ON_THIS_PANEL,
            "THE_DEPENDENCY_CHECK",
        ] {
            assert!(page.contains(named), "the page does not name {named}");
        }
        // Every act the page hands back is one the closed request type takes.
        for act in [
            "check-again", "check-dependencies", "clear-the-ending", "clear-the-statement", "clear-a-rows-failure",
            "choose-a-row", "choose-a-range", "add-or-take-a-row", "let-go-of-folded-rows", "stop-the-search", "stop-the-overwrite",
            "locate", "set-aside", "restore", "undo-the-guess", "accept", "use-it",
            "choose-a-folder", "undo-the-shift", "choose-a-search-folder", "add-a-search-folder",
            "try-again", "confirm", "upload", "admin-access", "replace",
        ] {
            let parsed: Result<TheAct, serde::de::value::Error> = serde::Deserialize::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(act));
            assert!(parsed.is_ok(), "{act} is not a closed act");
        }
    }

    /// **The four questions, scout 4.9: *Retry* and *Verify* over a
    /// selection**, each taking every chosen row its own control would take —
    /// `Design/Dependency Upload & Remap § Acting on many rows`, added
    /// 2026-11-12. Before, the bar had neither and *Verify* took the first
    /// row only.
    #[test]
    fn fifth_part_4_9_retry_and_verify_act_on_every_chosen_row() {
        let sitting = a_sitting(vec![
            a_row(b"//tex/a.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//tex/b.png", Kind::Image, RowState::SentBeforeNotConfirmed),
            a_row(b"//tex/c.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//tex/d.png", Kind::Image, RowState::SentBeforeNotConfirmed),
            a_row(b"//tex/e.png", Kind::Image, RowState::AlreadyOnTheMachine),
        ]);
        let every: BTreeSet<usize> = (0..5).collect();
        let bar = the_selection_bar(&sitting, &every).expect("the bar");
        assert_eq!(bar.retry, Some(Prose::new(words::TRY_AGAIN)));
        assert_eq!(bar.verify, Some(Prose::new(words::VERIFY)));
        assert_eq!(the_chosen_rows_the_act_takes(&sitting, &every, TheAct::TryAgain), vec![0, 2]);
        assert_eq!(the_chosen_rows_the_act_takes(&sitting, &every, TheAct::Confirm), vec![1, 3]);

        // Neither where no chosen row needs it.
        let settled: BTreeSet<usize> = [1, 4].into_iter().collect();
        let bar = the_selection_bar(&sitting, &settled).expect("the bar");
        assert!(bar.retry.is_none());
        assert_eq!(bar.verify, Some(Prose::new(words::VERIFY)));

        // The send takes the chosen rows where no row is named, and Verify
        // checks each of them, not the first.
        let this = include_str!("the_dependency_check.rs");
        assert!(this.contains("None => the_chosen_rows_the_act_takes(sitting, &chosen, act),"));
        assert!(this.contains("for at in &asked.rows {"));
        let page = include_str!("../../web/the-dependency-check.js");
        assert!(page.contains("\"retry-over-the-selection\""));
        assert!(page.contains("\"verify-over-the-selection\""));
    }

    /// **The upload control is this panel's act, and the press leaves the user
    /// on the panel** — `Design/Dependency Upload & Remap`, 2026-11-11, the
    /// four questions, scout 1.9: the press took the window to Transfers, away
    /// from Render, the next step. The strip, summary and rows say it runs.
    #[test]
    fn four_questions_1_9_the_upload_leaves_the_user_on_the_panel() {
        let page = the_page();
        assert!(page.contains("upload.addEventListener(\"click\", () => theActIsTaken(server, \"upload\"));"));
        assert!(!page.contains("aTransferIsAskedFor"), "the press still takes the window to Transfers");
        let transfers = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web/transfers.js"),
        )
        .expect("web/transfers.js");
        let asked = transfers
            .split("export function aTransferIsAskedFor(act, whose, picked) {")
            .nth(1)
            .expect("the way in")
            .split("\n}\n")
            .next()
            .unwrap();
        assert!(asked.contains("const theUserStays = act === DOWNLOAD;"), "Files' Download still moves the user");
        assert!(asked.contains("else if (!theUserStays) theCurrentPlaceIs(TRANSFERS);"));
        assert!(
            transfers.contains("answer.what === \"DidNotStart\") {\n        theCurrentPlaceIs(TRANSFERS);"),
            "a download that could not start is said where the user is not"
        );
    }

    /// **Every word is in `mod words`**, and no composition writes one.
    #[test]
    fn every_word_is_in_one_place() {
        let source = the_working_half();
        let after = source.split("mod words {").nth(1).expect("the words are a module");
        let after = after.split("\n}").nth(1).expect("the words module closes");
        let mut faults = Vec::new();
        for opener in ["Prose::new(\"", "plain(\"", "then(\"", "with(\"", "after("] {
            for (at, _) in after.match_indices(opener) {
                let rest = &after[at + opener.len()..];
                let literal = rest.split('"').next().unwrap_or_default();
                if opener.ends_with('"') && literal.chars().any(|c| c.is_ascii_alphabetic()) {
                    faults.push(literal.to_string());
                }
            }
        }
        assert!(faults.is_empty(), "a word is written outside `mod words`: {faults:#?}");
    }

    /// **Asking for a check drives one** — step 10c's dependency wave piece
    /// 5. *(Until then this test asserted that the press answered the
    /// not-built sentence and recorded nothing: the gap, as the page composed
    /// it.)* The command gathers what a sitting starts from and hands it to
    /// `crate::checking_a_file`, and **the run's memory records nothing before
    /// a reading lands**: no ending, no rows, never an empty list.
    #[test]
    fn asking_for_a_check_drives_one_and_nothing_is_drawn_before_a_reading_lands() {
        let mut held = WhatTheRunHolds::default();
        assert!(the_act_is_taken(&mut held, SERVER, FILE, TheAct::CheckAgain, None).is_none());
        assert!(held.endings.is_empty() && held.sittings.is_empty());
        let panel = the_panel(&held, SERVER, FILE, None);
        assert!(panel.the_ending.is_none());
        assert!(panel.nothing_was_read.is_some());
        assert!(panel.the_table.is_none() && panel.the_foot.is_none() && panel.the_tools.is_none());
        let working = the_working_half();
        let begun = working
            .split("fn the_check_is_begun<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the gathering");
        assert!(begun.contains("crate::checking_a_file::the_check_runs("), "the press drives no sitting");
        assert!(!working.contains("A_CONNECTION_IS_NOT_BUILT)\n    }"), "the press answers the not-built sentence");
        let started = working
            .split("pub fn the_check_is_started_now<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the command");
        // **Through the press's own test first**, which then begins it —
        // round 4 on the 0.4.0 test copy, note 5 (`Dependency Upload & Remap` A9f).
        assert!(started.contains("a_check_is_pressed("));
        let pressed = working
            .split("fn a_check_is_pressed<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the press");
        assert!(pressed.contains("the_check_is_begun(app, server, file, bytes)"));
    }

    /// **Where the run holds no check of the file — after a restart, or the
    /// strip pressed on a file never checked since Smoozy opened — there is no
    /// folders line and no tools bar: *File not checked yet*, and under it one
    /// *Check dependencies*, which starts a check; composing it starts
    /// nothing.** *Check again* stays for every state where a check ran.
    /// `Design/Dependency Upload & Remap § The search folders on this panel`
    /// and `Design/Transfers`, both 2026-10-18; the drawing's `chk-none`. The
    /// Creator's thirteenth notes, note 2: *"it's only "again" when it has
    /// been done before"*. *(Until then this test asserted the folders line
    /// with nothing searched and *Check again* on it.)*
    #[test]
    fn with_no_check_held_there_is_no_folders_line_and_check_dependencies_starts_one() {
        let held = WhatTheRunHolds::default();
        let panel = the_panel_knowing(
            &held,
            SERVER,
            FILE,
            None,
            &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: Some(vec![b"/Users/alex/Work".to_vec()]), uploading: None, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() },
        );
        assert_eq!(panel.nothing_was_read, Some(Prose::new(words::NOTHING_WAS_READ)));
        assert!(panel.the_statements.is_empty(), "a folders line where nothing was searched");
        assert!(panel.the_tools.is_none(), "the Search folders… bar where no check is held");
        assert!(panel.the_reading_line.is_empty() && panel.the_summary.is_none(), "a version line before anything was read");
        assert!(panel.the_table.is_none() && panel.the_foot.is_none() && panel.the_ending.is_none());
        let button = panel.the_check_to_start.as_ref().expect("Check dependencies under the sentence");
        assert_eq!(button.label.as_str().replace('\u{a0}', " "), "Check dependencies");
        assert!(!button.unavailable);
        // **It starts the check**: the act the page hands back is the closed
        // request type's `CheckDependencies`, and the dispatch begins a
        // sitting for it exactly as it does for *Check again*.
        let parsed: TheAct = serde::Deserialize::deserialize(serde::de::value::StrDeserializer::<
            serde::de::value::Error,
        >::new(button.act.as_str()))
        .expect("a closed act");
        assert_eq!(parsed, TheAct::CheckDependencies);
        let dispatch = the_working_half()
            .split("let decision = match act {")
            .nth(1)
            .and_then(|rest| rest.split("\n    };").next())
            .expect("the dispatch");
        assert!(
            dispatch.contains("TheAct::CheckAgain | TheAct::CheckDependencies => return a_check_is_pressed(app, server, file, bytes, true),"),
            "Check dependencies does not begin a check"
        );
        // **Composing it started nothing.**
        assert!(held.checks_running.is_empty() && held.sittings.is_empty());

        // **Where a check ran, *Check again* and no *Check dependencies***: a
        // complete sitting keeps its folders line, and an ending keeps the
        // failure shape's own *Check again*.
        let ran = a_run(a_sitting(vec![a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine)]));
        let panel = the_panel(&ran, SERVER, FILE, None);
        assert!(panel.the_check_to_start.is_none(), "Check dependencies over a check that ran");
        assert_eq!(the_folders_line_of(&panel).control.as_ref().map(|c| c.act.as_str()), Some("check-again"));
        let mut ended = WhatTheRunHolds::default();
        ended.endings.insert(keyed(SERVER, FILE), AnEnding { ending: Ending::TheMachineCouldNotBeReached, read_with: None, the_setup_stands_stopped: false });
        let panel = the_panel(&ended, SERVER, FILE, None);
        assert!(panel.the_check_to_start.is_none(), "Check dependencies beside an ending");
        assert!(panel.the_ending.expect("the ending").controls.iter().any(|c| c.act.as_str() == "check-again"));

        // The words are Design's own, and the drawing draws the state.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("***{}***", words::CHECK_DEPENDENCIES)));
        let drawing = the_mockup();
        assert!(drawing.contains("<option value=\"chk-none\">"));
        assert!(drawing.contains(&format!("<button type=\"button\" class=\"btn\" data-go=\"chk-reading\">{}</button>", words::CHECK_DEPENDENCIES)));
    }

    // ── The Creator's notes 8, 6 and 7 on the test copy ─────────────────────

    /// **While the file itself is being read: *Reading the file…* on the
    /// header's own line, and no table, no tools, no foot and nothing else
    /// under the header — over an earlier sitting's rows and an earlier
    /// ending alike**, since the fresh sitting carries neither (`Dependency
    /// Upload & Remap` G17). The drawing's `chk-reading`. Once the mark is
    /// off, the rows. The Creator's note 8 on the test copy; the map's hole 4.
    #[test]
    fn a_check_reading_its_own_file_says_so_over_whatever_was_held() {
        let key = keyed(SERVER, FILE);
        let reading = |held: &WhatTheRunHolds| {
            let panel = the_panel_knowing(
                held,
                SERVER,
                FILE,
                None,
                &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: Some(vec![b"/Users/alex/Work".to_vec()]), uploading: None, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() },
            );
            assert_eq!(panel.still_reading, Some(Words::plain(words::READING_THE_FILE)));
            assert!(panel.the_reading_line.is_empty(), "a reading line before anything was read");
            assert!(panel.the_table.is_none(), "a table while the file itself is read");
            assert!(panel.the_tools.is_none() && panel.the_foot.is_none());
            assert!(panel.the_statements.is_empty() && panel.the_once.is_none());
            assert!(panel.the_selection.is_none() && panel.the_shift.is_none() && panel.the_overwrite.is_none());
            assert!(panel.the_ending.is_none() && panel.nothing_was_read.is_none() && panel.instead.is_none());
            assert!(panel.the_strip_reading.is_empty(), "the strip counts a file not yet read");
        };
        // Nothing held before.
        let mut held = WhatTheRunHolds::default();
        held.files_being_read.insert(key.clone());
        reading(&held);
        // An earlier sitting's rows, an earlier ending and an overwrite asked.
        let mut held = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        held.endings.insert(key.clone(), AnEnding { ending: Ending::TheMachineCouldNotBeReached, read_with: None, the_setup_stands_stopped: false });
        held.files_being_read.insert(key.clone());
        reading(&held);
        // **The mark off: the rows**, as before.
        held.endings.clear();
        held.files_being_read.clear();
        let panel = the_panel(&held, SERVER, FILE, None);
        assert!(panel.still_reading.is_none());
        assert_eq!(panel.the_table.expect("the rows").groups.iter().map(|group| group.rows.len()).sum::<usize>(), 1);
        // **Another file's mark is not this one's.**
        held.files_being_read.insert(keyed(SERVER, "/Users/alex/other.blend"));
        assert!(the_panel(&held, SERVER, FILE, None).the_table.is_some());
        // The words are Design's own, and the drawing draws the state.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("*{}*", words::READING_THE_FILE)));
        assert!(the_mockup().contains("<option value=\"chk-reading\">"));
    }

    /// **A press marks the file read at once, so the panel asked for next
    /// never says *nothing was read* over a check that is starting — unless a
    /// check of it is already running, which owns its own mark.** The command
    /// marks it before the sitting's thread starts and takes it off on each
    /// way out that never reaches a sitting (no Blender resolved, the server
    /// not asked, no runtime); `crate::checking_a_file` owns it from the
    /// sitting's start.
    #[test]
    fn a_press_marks_the_file_read_unless_a_check_of_it_is_running() {
        let key = keyed(SERVER, FILE);
        let mut held = WhatTheRunHolds::default();
        assert!(the_file_is_about_to_be_read(&mut held, &key));
        assert!(held.files_being_read.contains(&key));
        assert!(!the_file_is_about_to_be_read(&mut held, &key), "a mark already there is not this press's");
        let mut held = WhatTheRunHolds::default();
        held.checks_running.insert(key.clone(), false);
        assert!(!the_file_is_about_to_be_read(&mut held, &key));
        assert!(held.files_being_read.is_empty(), "a press joining a running check marked the file");
        let begun = the_working_half()
            .split("fn the_check_is_begun<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the gathering");
        let marked = begun.find("the_file_is_about_to_be_read(&mut held, &key)").expect("the press marks nothing");
        assert!(marked < begun.find("std::thread::spawn").expect("the thread"), "marked after the sitting's thread");
        assert_eq!(begun.matches("no_longer_read();").count(), 3, "a way out that never reaches a sitting keeps its mark");
    }

    /// **The box lists Settings' search folders first, full paths, in
    /// Settings' order, with *Change them in Settings*; none where the list
    /// would not read.** The Creator's note 7 on the test copy.
    #[test]
    fn the_folder_box_lists_settings_folders_in_settings_order() {
        let held = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        let list = vec![b"/Volumes/Archive/2023".to_vec(), b"/Users/alex/Work".to_vec(), b"/Users/alex/Old".to_vec()];
        let panel = the_panel_knowing(
            &held,
            SERVER,
            FILE,
            None,
            &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: Some(list), uploading: None, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() },
        );
        let shown: Vec<&str> = panel.the_folder_box.the_folders.iter().map(Verbatim::as_str).collect();
        assert_eq!(shown, vec!["/Volumes/Archive/2023", "/Users/alex/Work", "/Users/alex/Old"]);
        assert_eq!(panel.the_folder_box.your_search_folders, Prose::new(words::YOUR_SEARCH_FOLDERS));
        assert_eq!(panel.the_folder_box.change_them_in_settings, Prose::new(words::CHANGE_THEM_IN_SETTINGS));
        assert!(the_panel(&held, SERVER, FILE, None).the_folder_box.the_folders.is_empty());
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("*{}*", words::CHANGE_THEM_IN_SETTINGS)));
        let drawing = the_mockup();
        for drawn in [words::YOUR_SEARCH_FOLDERS, words::CHANGE_THEM_IN_SETTINGS] {
            assert!(drawing.contains(&format!(">{drawn}<")), "the drawing's box does not say {drawn}");
        }
    }

    /// **Transfers' *Open the check* shows the check and starts nothing** —
    /// `Design/Transfers`: *"The way back goes to the thing as it stands, and
    /// starts nothing"*; `Dependency Upload & Remap` G17. `web/transfers.js`
    /// and this panel's page run together under Node, the panel answered with
    /// what this file composes where nothing is held (after a restart): *nothing
    /// was read*, and under it, inside the drawing's `.cnone`, ***Check
    /// dependencies*** as the `.btn`, with no folders line and no *Check
    /// again*; **pressing it starts the check** (the Creator's thirteenth
    /// notes, note 2 — until then *Check again* sat on an empty folders line).
    /// Until the Creator's note 8 on the test copy the press started a whole
    /// new check. **Skipped, and says so, where no Node is installed.**
    #[test]
    fn transfers_open_the_check_shows_the_check_and_starts_nothing() {
        const THE_BLEND: &str = "/home/ubuntu/kitchen_v14.blend";
        let nothing_held = the_panel(&WhatTheRunHolds::default(), SERVER, THE_BLEND, None);
        let answers = serde_json::json!({ "panel": nothing_held, "server": SERVER, "the_blend": THE_BLEND });
        let folder = std::env::temp_dir().join(format!("smoozy-check-way-back-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        for page in ["transfers.js", "the-dependency-check.js"] {
            fs::copy(web.join(page), folder.join(page)).expect("the page");
            fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        }
        for (name, text) in THE_WAY_BACKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        let ran = std::process::Command::new("node").arg(folder.join("harness.js")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so Transfers' way back was not run");
            return;
        };
        assert!(ran.status.success(), "the pages did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "went": ["machineview", SERVER],
                "opened": [[SERVER, "chk"]],
                "invoked": [["the_dependency_check_panel", THE_BLEND]],
                "nothingWasRead": Prose::new(words::NOTHING_WAS_READ).as_str(),
                "checkAgain": null,
                "foldersLine": false,
                "checkDependencies": {
                    "label": Prose::new(words::CHECK_DEPENDENCIES).as_str(),
                    "looks": "btn",
                    "inside": "cnone",
                    "after": "cempty"
                },
                "pressed": [["an_act_on_the_check", THE_BLEND, "check-dependencies"]]
            })
        );
    }

    /// What the two pages import beside each other, standing in, and a
    /// document with what both draw into.
    const THE_WAY_BACKS_STAND_INS: [(&str, &str); 12] = [
        ("package.json", r#"{ "type": "module" }"#),
        ("files.js", "export function theBrowserIsOpenedAt() {}"),
        ("event-route.js", "export function whenTold() {}"),
        (
            "the-rail.js",
            "export const TRANSFERS = 'transfersview'; export const A_SERVER = 'machineview'; export const THE_QUEUE = 'queueview'; \
             export function aScreenIsRegistered(screen) { (globalThis.screens ||= new Map()).set(screen.place, screen); } \
             export function theCurrentPlaceIs(place, server) { globalThis.went = [place, server]; } \
             export function theRowsFigureIs() {}",
        ),
        (
            "a-server.js",
            "export const THE_DEPENDENCY_CHECK = 'chk'; export const FILES = 'files'; export const SET_UP = 'setupview'; export const panels = []; \
             export function aPanelIsRegistered(panel) { panels.push(panel); } \
             export function thePanelIsPutAway() {} export function thePanelIsOpenedOver(server, panel) { (globalThis.opened ||= []).push([server, panel]); } \
             export function theStripReads() {} export function theCurrentTabIs() {} \
             export function thePanelCollapsesAsItsChevronDoes() {} \
             export function thePanelOverItIsCollapsed() {} export function theServerWillOpenOn() {}",
        ),
        (
            "the-failure-shape.js",
            "export const A_COLLAPSED_ROW = 'c'; export const EXPANDED = 'e'; \
             export function theFailureShape() { return document.createElement('span'); }",
        ),
        (
            "the-underway-shape.js",
            "export function theMarkOnARow() { return document.createElement('span'); } export function theMarkOnALine() { return document.createElement('i'); } \
             export function theCountdown() { return document.createElement('span'); }",
        ),
        ("the-machines-own-words.js", "export function theMachinesOwnWordsFor() {}"),
        (
            "settings.js",
            "export const TRANSFERS_SECTION = 's-tr'; export const SEARCH_FOLDERS_SECTION = 's-fo'; \
             export function theSettingsSectionIsOpened() {}",
        ),
        ("the-history.js", "export function theHistoryEntryIsOpened() {}"),
        ("the-value-drawn.js", "export function theValueIsDrawnInto(node, value) { node.textContent = value; } \
             export function theValueDrawn(value) { const node = document.createElement('span'); node.textContent = value; return node; }"),
        (
            "harness.js",
            r#"import { readFileSync } from "node:fs";
function anElement(tag) {
  const names = new Set(); const listeners = new Map();
  const e = { tagName: tag.toUpperCase(), children: [], parentNode: null, dataset: {}, hidden: false, text: "", type: "", id: "", title: "",
    classList: { add: (...m) => m.forEach((o) => names.add(o)), remove: (...m) => m.forEach((o) => names.delete(o)), contains: (o) => names.has(o), toggle() {} },
    set className(v) { names.clear(); String(v).split(" ").filter(Boolean).forEach((o) => names.add(o)); }, get className() { return [...names].join(" "); },
    set textContent(v) { e.children = []; e.text = v == null ? "" : String(v); }, get textContent() { return e.text + e.children.map((o) => o.textContent || o.text || "").join(""); },
    appendChild(c) { c.parentNode = e; e.children.push(c); return c; }, removeChild(c) { e.children = e.children.filter((o) => o !== c); return c; },
    replaceChildren(...f) { e.children = []; f.forEach((o) => e.appendChild(o)); }, remove() {}, setAttribute() {},
    addEventListener(k, h) { (listeners.get(k) || listeners.set(k, []).get(k)).push(h); },
    click() { for (const h of listeners.get("click") || []) h({ target: e, preventDefault() {} }); }, focus() {},
    contains(o) { for (let at = o; at; at = at.parentNode) if (at === e) return true; return false; },
    get parentElement() { return e.parentNode; }, get childElementCount() { return e.children.filter((o) => o.tagName).length; },
    querySelector() { return null; }, querySelectorAll() { return []; } };
  return e;
}
const every = (e, into = []) => { into.push(e); for (const c of e.children || []) every(c, into); return into; };
globalThis.document = { createElement: anElement, createElementNS: (_, tag) => anElement(tag), createTextNode: (text) => ({ text, children: [] }), addEventListener() {}, body: anElement("body"), activeElement: null };
const answers = JSON.parse(readFileSync("answers.json", "utf8"));
const words = (s) => ({ pieces: [{ said: s, value: null }] });
const screen = { heading: "Transfers", speeds: null, caps: words(""), settings: "Settings", show: "Show", every_server: "All", servers: [], showing: null, could_not_read: null, nothing_here: null, foot: words(""), the_rails_figure: "",
  requests: [{ id: "op-1", collapsed: true, tag: "Upload", tag_class: "up", arrow: "↑", name: words("kitchen_v14.blend"), count: words("12 of 12"), where_it_goes: words(""), badge: null, bar: null, lines: [], files: [],
    control: { label: "Open dependency check", act: "open-the-check" }, server: answers.server, the_blend: answers.the_blend }] };
let invoked = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  invoked.push(args && args.file ? (args.act ? [command, String.fromCharCode(...args.file), args.act] : [command, String.fromCharCode(...args.file)]) : [command]);
  if (command === "the_transfers_screen") return Promise.resolve(screen);
  if (command === "the_dependency_check_panel") return Promise.resolve(answers.panel);
  return Promise.resolve(null);
} } } };
await import("./transfers.js");
const { panels } = await import("./a-server.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = anElement("div"); const head = sheet.appendChild(anElement("div")); const body = sheet.appendChild(anElement("div"));
const transfers = globalThis.screens.get("transfersview");
const host = anElement("div"); transfers.itIsDrawn(host); transfers.itIsCurrentNow();
await settle();
const control = every(host).find((one) => one.tagName === "BUTTON" && one.textContent === "Open dependency check");
invoked = [];
control.click();
await settle();
panels[0].itIsDrawn({ head, body }, answers.server);
await settle();
const theEmpty = every(body).find((one) => one.classList && one.classList.contains("cempty"));
const again = every(body).find((one) => one.dataset && one.dataset.box === "check-again");
const folders = every(body).some((one) => one.dataset && one.dataset.statement);
const start = every(body).find((one) => one.dataset && one.dataset.box === "check-dependencies");
const wayBack = invoked.filter((one, at) => at === invoked.findIndex((o) => o[0] === one[0]));
let pressed = [];
if (start) {
  invoked = [];
  start.click();
  await settle();
  pressed = invoked.filter((one) => one[0] === "an_act_on_the_check");
}
const holder = start && start.parentNode;
const before = holder && holder.children[holder.children.indexOf(start) - 1];
console.log(JSON.stringify({
  went: globalThis.went, opened: globalThis.opened || [], invoked: wayBack,
  nothingWasRead: theEmpty ? theEmpty.textContent : null,
  checkAgain: again ? { label: again.textContent, looks: again.className } : null,
  foldersLine: folders,
  checkDependencies: start ? { label: start.textContent, looks: start.className, inside: holder ? holder.className : null, after: before ? before.className : null } : null,
  pressed,
}));
"#,
        ),
    ];

    /// **`chk-unsrv` stays drawable, from a real attempt's ending, and the
    /// value beside it is the server's name — never its identifier** (must-dos
    /// 5 and 19).
    #[test]
    fn a_real_attempt_that_could_not_reach_the_server_names_it_by_what_the_user_calls_it() {
        let mut held = WhatTheRunHolds::default();
        let the_diary = crate::surface::render_settings::TheDiaryInHand {
            diary: None,
            run: None,
            the_servers_name: "the big box",
        };
        the_check_gave_nothing(&mut held, SERVER, FILE, Ending::TheMachineCouldNotBeReached, None, &the_diary);
        let panel = the_panel(&held, SERVER, FILE, Some("the big box"));
        let ending = panel.the_ending.expect("the check ended");
        assert_eq!(ending.which.as_str(), "the-machine");
        assert!(ending.the_second_sentence.is_none());
        assert_eq!(ending.values.len(), 1);
        assert_eq!(ending.values[0].value.as_str(), "the big box");
        assert!(!format!("{ending:?}").contains(SERVER), "the local identifier is drawn as the name");
        // With no name read, no value is drawn at all.
        let unnamed = the_panel(&held, SERVER, FILE, None).the_ending.expect("the check ended");
        assert!(unnamed.values.is_empty());
    }

    /// **M32's second limb, from this panel: each real ending is handed to the
    /// diary once per request, and asking for a check that cannot run hands it
    /// nothing** (the Verdict's upstream must-do).
    #[test]
    fn a_checks_ending_reaches_the_diary_once_per_request() {
        let mut area = std::env::temp_dir();
        area.push(format!("smoozy-check-diary-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&area);
        let diary = crate::diary_service::DiaryService::open_at(area.clone()).expect("a diary");
        let run = Identity::issue(IdentityKind::Run).expect("randomness");
        let the_diary = crate::surface::render_settings::TheDiaryInHand {
            diary: Some(&diary),
            run: Some(&run),
            the_servers_name: "the big box",
        };
        let mut held = WhatTheRunHolds::default();
        for _ in 0..2 {
            assert_eq!(
                the_check_gave_nothing(
                    &mut held,
                    SERVER,
                    FILE,
                    Ending::TheFileCouldNotBeOpenedByThisVersion,
                    Some(a_blender()),
                    &the_diary
                ),
                crate::presentation::the_two_hooks::TheDiaryWasHanded::TheSentence
            );
        }
        let _ = the_act_is_taken(&mut held, SERVER, FILE, TheAct::CheckAgain, None);
        let mut kept = String::new();
        for entry in std::fs::read_dir(&area).expect("the area").flatten() {
            kept.push_str(&std::fs::read_to_string(entry.path()).unwrap_or_default());
        }
        assert_eq!(kept.matches(words::THIS_BLENDER_COULD_NOT_OPEN).count(), 2);
        assert!(kept.contains("the big box") && kept.contains("kitchen_v14.blend"));
        assert!(!kept.contains(crate::surface::files::A_CONNECTION_IS_NOT_BUILT), "a cannot-do-this-yet answer was captured");
        let _ = std::fs::remove_dir_all(&area);
    }

    #[test]
    fn the_four_endings_each_say_something_different_and_only_one_carries_a_second_sentence() {
        let endings = [
            Ending::TheMachineCouldNotBeReached,
            Ending::TheFileCouldNotBeOpenedByThisVersion,
            Ending::TheReadRanAndSomethingInItFailed,
            Ending::SmoozyStoppedIt,
        ];
        let mut said = BTreeSet::new();
        let mut seconds = 0;
        for ending in endings {
            let failure = the_ending(&ending, Some("the big box"), Some(&a_blender())).expect("an ending");
            said.insert(failure.sentence.as_str().to_string());
            if failure.the_second_sentence.is_some() {
                seconds += 1;
                assert_eq!(failure.which.as_str(), "the-version");
                assert_eq!(failure.values[0].value.as_str(), "5.1.0");
            }
            let first = &failure.controls[0];
            assert_eq!(first.is.as_str(), "retry");
            assert_eq!(failure.controls.last().expect("a cross").is.as_str(), "cross");
            let raw = failure.controls.iter().any(|one| one.is.as_str() == "raw-text");
            assert_eq!(raw, failure.which.as_str() == "the-read");
        }
        assert_eq!(said.len(), 4);
        assert_eq!(seconds, 1);
    }

    // ── The dependency check's fresh look, 2026-10-18 ───────────────────────
    //
    // `Audits/Build/Step 10c/The dependency check, a fresh look — the
    // proposal.md`, approved by the Creator with both decisions yes, and the
    // plan and drawing passes after it. Pieces 1 to 3.

    /// Every row the table draws, group by group.
    fn every_row(table: &TheTable) -> Vec<&ARow> {
        table.groups.iter().flat_map(|group| group.rows.iter()).collect()
    }

    /// **A sentence as the page draws it** — each piece after the one before
    /// with a space, unless it joins.
    fn reads(words: &Words) -> String {
        let mut out = String::new();
        for (at, piece) in words.pieces.iter().enumerate() {
            if at > 0 && !piece.joins {
                out.push(' ');
            }
            if let Some(said) = &piece.said {
                out.push_str(said.as_str());
            }
            if let Some(value) = &piece.value {
                out.push_str(value.as_str());
            }
        }
        out.replace('\u{a0}', " ")
    }

    /// **The summary sentence as the page draws it.**
    fn the_summary_reads(panel: &TheCheck) -> String {
        let mut out = String::new();
        for (at, part) in panel.the_summary.as_ref().expect("a summary sentence").parts.iter().enumerate() {
            if at > 0 && !part.joins {
                out.push(' ');
            }
            out.push_str(&reads(&part.said));
        }
        out
    }

    /// **The strip as `web/a-server.js` draws it**: each part's lead, values
    /// and rest, the parts side by side with a space.
    fn the_strip_reads(panel: &TheCheck) -> String {
        let parts: Vec<String> = panel
            .the_strip_reading
            .iter()
            .map(|part| {
                let mut out = part.lead.as_str().to_string();
                for value in &part.values {
                    if !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(value.as_str());
                }
                if let Some(rest) = &part.rest {
                    if !part.the_rest_joins && !out.is_empty() {
                        out.push(' ');
                    }
                    out.push_str(rest.as_str());
                }
                out
            })
            .collect();
        parts.join(" ").replace('\u{a0}', " ")
    }

    // ───────── the twenty-eighth notes, note 11: linked files go first

    /// **The words note 11 put on this panel, as Design and the drawing write
    /// them.**
    const THE_SENTENCE: &str =
        "Linked files upload first, to be read on the server. Their dependencies are added, so the total may grow.";

    /// **Before the press: the summary counts the linked files not read, the
    /// sentence says why they go first and why the total may grow, and the
    /// button names what is known and says it is not all** — `§ Above the rows`
    /// and `§ Along the bottom`, 2026-11-09 (the twenty-eighth notes, note 11).
    /// A check with no linked file to upload says none of it.
    #[test]
    fn twenty_eighth_11_before_the_press_the_check_counts_linked_files_and_says_why_they_go_first() {
        let rows = vec![
            a_row(b"//lib/chair.blend", Kind::Library, RowState::FoundOnYourComputer),
            a_row(b"//lib/lamp.blend", Kind::Library, RowState::FoundOnYourComputer),
            a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer),
        ];
        let panel = the_panel(&a_run(a_sitting(rows)), SERVER, FILE, None);
        assert_eq!(the_summary_reads(&panel), "3 files to upload, 3.0 MB. 2 linked files not checked yet.");
        // **A line of *Notes* since round 5 on the 0.4.0 test copy** (ruling 6).
        let notes = panel.the_notes.as_ref().expect("notes");
        assert_eq!(notes.lines[0].which.as_str(), "linked-files-go-first");
        assert_eq!(reads(&notes.lines[0].said), THE_SENTENCE);
        assert_eq!(reads(&panel.the_foot.expect("a foot").upload), "Upload the 3 found so far (3.0 MB)");

        let pictures = the_panel(&a_run(a_sitting(vec![a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer)])), SERVER, FILE, None);
        assert!(pictures.the_notes.iter().flat_map(|notes| notes.lines.iter()).all(|one| one.which.as_str() != "linked-files-go-first"));
        assert_eq!(reads(&pictures.the_foot.expect("a foot").upload), "Upload 1 file (1.0 MB)");

        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("*{THE_SENTENCE}*")));
        assert!(design.contains("*Upload the 50 found so far (2.1 GB)*"));
        assert!(design.contains("*50 files to upload, 2.1 GB. 10 linked files not checked yet.*"));
        let drawing = the_mockup();
        assert!(drawing.contains("Upload the 50 found so far (2.1&#160;GB)"));
        // **On the header's line since 2026-11-28** (`§ Tabs`, the second pass).
        assert!(drawing.contains("&#183; 10 linked files not checked yet</span>"));
        assert!(drawing.contains("Their dependencies are added, so the total may&#160;grow."));
    }

    /// **While the check's upload reads its linked files: the summary's upload
    /// figure is the upload's own, files waiting for another press are said
    /// apart, and *, found so far.* stays while a linked file is unread and, after
    /// one failed, for good; the header's line names the file being read and how
    /// many are, or says it waits for one to land; and a row whose place holds a
    /// different file says so** — `§ Above the rows`, `§ While it is still
    /// reading below a linked file` and `§ A row`, 2026-11-09.
    #[test]
    fn twenty_eighth_11_while_the_upload_reads_the_summary_is_its_own_and_the_header_names_the_reading() {
        use crate::checking_a_file::TheSittingIsOf;
        use crate::the_found_files_sent::TheSendsReadings;
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        let layout = TheLayout::of(MachineRoot::chosen("/ephemeral/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot);
        let chair = a_row_found_at(b"//lib/chair.blend", Kind::Library, b"/Users/a/kitchen/lib/chair.blend", HowResolved::TheRecordedLocationItself);
        let wood = a_row_found_at(b"//tex/wood.png", Kind::Image, b"/Users/a/kitchen/tex/wood.png", HowResolved::TheRecordedLocationItself);
        let mut bark = a_row_found_at(b"//tex/bark.png", Kind::Image, b"/Users/a/kitchen/tex/bark.png", HowResolved::TheRecordedLocationItself);
        bark.during_the_upload.a_different_file_is_there = true;
        let mut sitting = a_sitting(vec![chair, wood, bark, a_row(b"//tex/gone.png", Kind::Image, RowState::NotFound)]);
        sitting.of = Some(TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(b"/ephemeral/smoozy/jobs/kitchen.blend".to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: Some(layout.clone()),
        });
        let held = a_run(sitting);
        let on_its_way: Vec<MachineLocation> = [&b"/Users/a/kitchen/lib/chair.blend"[..], b"/Users/a/kitchen/tex/wood.png"]
            .iter()
            .map(|source| mirror_of(&layout, &StoredLocation::as_the_system_returned_it(source)).expect("fits"))
            .collect();
        let shelf = b"/ephemeral/smoozy/assets/Users/a/kitchen/lib/shelf.blend".to_vec();
        let reading = |send: TheSendsReadings| {
            the_panel_knowing(
                &held,
                SERVER,
                FILE,
                None,
                &WhatElseIsKnown {
                    the_upload_bar: None, upload_progress: Vec::new(), upload_size: None,
                    the_list_in_settings: None,
                    uploading: Some((1, 62)),
                    on_its_way: on_its_way.clone(),
                    a_send_is_being_counted: false,
                    the_send: Some(send), the_other_sends: Vec::new(), ..WhatElseIsKnown::default()
                },
            )
        };

        let panel = reading(TheSendsReadings { owed: 7, linked: 11, read: 4, reading_now: Some(shelf.clone()), unknown_for_good: false, stopped: false, joining: Vec::new() });
        assert_eq!(the_summary_reads(&panel), "1 missing · uploading 1 of 62 files · 1 file to upload, 1.0 MB, found so far.");
        assert_eq!(reads(panel.still_reading.as_ref().expect("the header's line")), "Reading shelf.blend · 4 of 11 linked files checked");
        assert_eq!(panel.the_notes.as_ref().expect("notes").lines[0].which.as_str(), "linked-files-go-first");
        assert_eq!(reads(&panel.the_foot.as_ref().expect("a foot").upload), "Upload 1 file (1.0 MB)");
        let notes: Vec<String> = every_row(panel.the_table.as_ref().expect("a table"))
            .iter()
            .flat_map(|row| row.notes.iter().map(|note| reads(&note.said)))
            .collect();
        assert!(notes.contains(&"A different file is already there.".to_string()), "{notes:?}");
        // **Each row on its way draws its own bar, and no *Uploading* beside it**
        // (`§ Tabs`, the second pass, 2026-11-28).
        assert_eq!(notes.iter().filter(|note| *note == "Uploading").count(), 0, "{notes:?}");
        assert_eq!(every_row(panel.the_table.as_ref().expect("a table")).iter().filter(|row| row.upload_progress.is_some()).count(), 2);

        let waiting = reading(TheSendsReadings { owed: 7, linked: 11, read: 4, reading_now: None, unknown_for_good: false, stopped: false, joining: Vec::new() });
        assert_eq!(reads(waiting.still_reading.as_ref().expect("the header's line")), "Waiting for linked files to upload · 4 of 11 checked");

        let every_one_read = reading(TheSendsReadings { owed: 0, linked: 14, read: 14, reading_now: None, unknown_for_good: false, stopped: false, joining: Vec::new() });
        assert!(every_one_read.still_reading.is_none(), "the line outlived the readings");
        assert!(every_one_read.the_notes.iter().flat_map(|notes| notes.lines.iter()).all(|one| one.which.as_str() != "linked-files-go-first"));
        assert_eq!(the_summary_reads(&every_one_read), "1 missing · uploading 1 of 62 files · 1 file to upload, 1.0 MB.");

        let one_failed = reading(TheSendsReadings { owed: 0, linked: 14, read: 13, reading_now: None, unknown_for_good: true, stopped: false, joining: Vec::new() });
        assert!(the_summary_reads(&one_failed).ends_with(", found so far."));

        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        for said in ["*Reading shelf.blend · 4 of 11 linked files checked*", "*Waiting for linked files to upload · 4 of 11 checked*", "*A different file is already there.*", "*Uploaded; could not be read.*"] {
            assert!(design.contains(said), "{said}");
        }
        let drawing = the_mockup();
        assert!(drawing.contains("Reading <span class=\"mono\">shelf.blend</span> &#183; 4 of 11 linked files checked"));
        // **The upload's bar and its count under the header, since
        // 2026-11-28** (`§ Tabs`, the second pass): the summary sentence that
        // said it is gone.
        assert!(drawing.contains("<span><b>72</b> of <b>214</b> files so&#160;far</span>"));
    }

    /// **The twenty-eighth notes, piece 12: a check that runs says so on its
    /// header's line, whatever it is doing** — `§ While it is still reading
    /// below a linked file`, 2026-11-10. On a real line the check after the
    /// upload remapped ten linked files for 76 s with no line at all, its
    /// summary *279 MB already on the server, found so far.* reading as an
    /// answer, while Render Settings read *Checking dependencies…*. Here a
    /// sitting stands with no reading, no walk and no send: running, it reads
    /// *Checking dependencies…*; once it ends, nothing.
    #[test]
    fn twenty_eighth_12_a_running_check_says_so_whatever_it_is_doing() {
        let mut held = a_run(a_sitting(vec![a_row(b"//lib/lib_00.blend", Kind::Library, RowState::AlreadyOnTheMachine)]));
        let key = keyed(SERVER, FILE);
        held.checks_running.insert(key.clone(), false);
        let running = the_panel(&held, SERVER, FILE, None);
        assert_eq!(running.still_reading.as_ref().map(reads), Some("Checking dependencies…".to_string()));
        held.checks_running.remove(&key);
        assert!(the_panel(&held, SERVER, FILE, None).still_reading.is_none());
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("the header's line reads *Checking dependencies…*"));
    }

    /// **The twenty-eighth notes, piece 12: a file a reading finds during the
    /// upload reads *Uploading* from the moment its row lands, and is never
    /// offered as an upload of its own** — `Design/Dependency Upload & Remap`'s
    /// walkthrough: *They join To upload at the foot of the group, reading
    /// Uploading*. On a real line `lib_07.png` stood outside the upload for about
    /// 10 s, its summary *1 file to upload, 9.3 MB* and its foot *Upload 1 file
    /// (9.3 MB)*, while the send's pre-flight decided it. **The panel reads the
    /// send's register**, which holds the file as joining until the send has
    /// decided it; left out — a different file there, say — it is to upload
    /// again, for the next press.
    #[test]
    fn twenty_eighth_12_a_row_found_during_the_upload_reads_as_joining_it() {
        use crate::checking_a_file::TheSittingIsOf;
        use crate::the_found_files_sent::{the_files_on_their_way_to, the_sends_this_run, ASend, TheSendsReadings};
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        let layout = TheLayout::of(MachineRoot::chosen("/ephemeral/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot);
        let lib = a_row_found_at(b"//lib/lib_07.blend", Kind::Library, b"/Users/a/kitchen/lib/lib_07.blend", HowResolved::TheRecordedLocationItself);
        let mut sitting = a_sitting(vec![lib]);
        sitting.of = Some(TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(b"/ephemeral/smoozy/jobs/kitchen.blend".to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: Some(layout.clone()),
        });
        let held = Mutex::new(a_run(sitting));
        let mirror = |at: &[u8]| mirror_of(&layout, &StoredLocation::as_the_system_returned_it(at)).expect("fits").as_bytes().to_vec();
        let mut found = a_row_found_at(b"//lib_07.png", Kind::Image, b"/Users/a/kitchen/tex/lib_07.png", HowResolved::TheRecordedLocationItself);
        found.holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(b"/Users/a/kitchen/lib/lib_07.blend"));
        let key = keyed(SERVER, FILE);
        let _ = the_rows_of_a_reading_land(&held, &key, vec![found], Vec::new(), Vec::new(), &mut || false);
        // **The register, under a server of this test's own**: the linked file
        // going, and the texture joining.
        let server = format!("piece-12-{}", Identity::issue(IdentityKind::Operation).expect("randomness").as_text());
        let request = Identity::issue(IdentityKind::Operation).expect("randomness");
        let readings = |joining: Vec<Vec<u8>>| TheSendsReadings { owed: 1, linked: 1, read: 0, reading_now: Some(mirror(b"/Users/a/kitchen/lib/lib_07.blend")), unknown_for_good: false, stopped: false, joining };
        the_sends_this_run().lock().expect("the register").push(ASend {
            request: request.clone(),
            server: server.clone(),
            file: FILE.to_string(),
            files: vec![crate::the_found_files_sent::AFileSent { landing: mirror(b"/Users/a/kitchen/lib/lib_07.blend"), size: MB, transfer: None, ended: None }],
            readings: readings(vec![mirror(b"/Users/a/kitchen/tex/lib_07.png")]),
        });
        let drawn = |held: &Mutex<WhatTheRunHolds>| {
            let send = the_sends_this_run().lock().expect("the register").iter().find(|one| one.request == request).map(|one| one.readings.clone());
            the_panel_knowing(
                &held.lock().expect("the run"),
                SERVER,
                FILE,
                None,
                &WhatElseIsKnown {
                    the_upload_bar: None, upload_progress: Vec::new(), upload_size: None,
                    the_list_in_settings: None,
                    uploading: Some((0, 1)),
                    on_its_way: the_files_on_their_way_to(&server),
                    a_send_is_being_counted: false,
                    the_send: send, the_other_sends: Vec::new(), ..WhatElseIsKnown::default()
                },
            )
        };
        // **A row on its way draws its own bar**, and the bar says it is
        // uploading (`§ Tabs`, the second pass, 2026-11-28).
        let uploading_notes = |panel: &TheCheck| {
            let rows = every_row(panel.the_table.as_ref().expect("a table"));
            assert!(rows.iter().all(|row| row.notes.iter().all(|note| reads(&note.said) != "Uploading")));
            rows.iter().filter(|row| row.upload_progress.is_some()).count()
        };

        let joining = drawn(&held);
        assert!(!the_summary_reads(&joining).contains("to upload"), "{}", the_summary_reads(&joining));
        assert!(joining.the_foot.is_none(), "a file joining the upload was offered on its own");
        assert_eq!(uploading_notes(&joining), 2, "the found file does not read Uploading");

        // **Left out by the send**: to upload again.
        for one in the_sends_this_run().lock().expect("the register").iter_mut().filter(|one| one.request == request) {
            one.readings = readings(Vec::new());
        }
        let left = drawn(&held);
        the_sends_this_run().lock().expect("the register").retain(|one| one.request != request);
        assert!(the_summary_reads(&left).contains("1 file to upload"), "{}", the_summary_reads(&left));
        assert_eq!(reads(&left.the_foot.as_ref().expect("a foot").upload), "Upload 1 file (1.0 MB)");
        assert_eq!(uploading_notes(&left), 1);
    }

    /// **The pictures of piece 12 for the Creator** — the check after the
    /// upload, its last check running, before and after; and a file found during
    /// the upload, before and after it reads as joining. Composed by this panel,
    /// kept where `SMOOZY_THE_PIECE_12_CHECK` names a file. The *before* scenes
    /// are this panel fed what the old code held: no running line, and the found
    /// file not on its way.
    #[test]
    fn twenty_eighth_12_the_picture_scenes_compose() {
        use crate::checking_a_file::TheSittingIsOf;
        use crate::the_found_files_sent::TheSendsReadings;
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        let layout = TheLayout::of(MachineRoot::chosen("/root/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot);
        let found = |recorded: String, at: String, kind: Kind, size: u64, state: RowState| {
            let mut one = a_row_found_at(recorded.as_bytes(), kind, at.as_bytes(), HowResolved::TheRecordedLocationItself);
            one.size = Some(size);
            one.state = state;
            one.state_when_the_check_ran = state;
            one
        };
        let sitting_of = |rows: Vec<ACheckedRow>, completion: Option<Completion>| {
            let mut sitting = a_sitting(rows);
            sitting.linked_files_read = 10;
            sitting.completion = completion;
            sitting.of = Some(TheSittingIsOf {
                server: SERVER.to_string(),
                file: FILE.to_string(),
                root: MachineLocation::composed(b"/root/smoozy/jobs/main.blend".to_vec()),
                holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
                with: a_blender(),
                machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
                layout: Some(layout.clone()),
            });
            sitting
        };
        let mut every_one: Vec<ACheckedRow> = (0..10)
            .map(|at| found(format!("//lib/lib_{at:02}.blend"), format!("/Users/alex/work/linked/lib/lib_{at:02}.blend"), Kind::Library, 87 * 1024, RowState::AlreadyOnTheMachine))
            .collect();
        every_one.extend((0..30).map(|at| {
            found(format!("//tex/noise_{at:02}.png"), format!("/Users/alex/work/linked/tex/noise_{at:02}.png"), Kind::Image, 9_300_000, RowState::AlreadyOnTheMachine)
        }));
        let panel = |held: &WhatTheRunHolds, known: &WhatElseIsKnown| serde_json::to_value(the_panel_knowing(held, SERVER, FILE, None, known)).expect("it serialises");
        let mut out = serde_json::Map::new();

        // **The last check, running after the upload.**
        let mut held = a_run(sitting_of(every_one.clone(), None));
        out.insert("rerun-before".into(), panel(&held, &WhatElseIsKnown::default()));
        held.checks_running.insert(keyed(SERVER, FILE), false);
        out.insert("rerun-after".into(), panel(&held, &WhatElseIsKnown::default()));

        // **A file found during the upload**: lib_07.blend read, lib_07.png found.
        let mut rows: Vec<ACheckedRow> = (0..10)
            .map(|at| found(format!("//lib/lib_{at:02}.blend"), format!("/Users/alex/work/linked/lib/lib_{at:02}.blend"), Kind::Library, 87 * 1024, if at < 7 { RowState::AlreadyOnTheMachine } else { RowState::FoundOnYourComputer }))
            .collect();
        rows.extend((0..20).map(|at| {
            found(format!("//tex/noise_{at:02}.png"), format!("/Users/alex/work/linked/tex/noise_{at:02}.png"), Kind::Image, 9_300_000, RowState::FoundOnYourComputer)
        }));
        let mut lib_07 = found("//lib_07.png".into(), "/Users/alex/work/linked/lib/lib_07.png".into(), Kind::Image, 9_300_000, RowState::FoundOnYourComputer);
        lib_07.during_the_upload.arrived = Some(1);
        rows.push(lib_07);
        let mirror = |one: &ACheckedRow| {
            let location = one.the_answer().and_then(|answer| answer.resolution.as_ref()).map(|resolution| resolution.to.location().clone()).expect("an answer");
            mirror_of(&layout, &location).expect("fits")
        };
        let going: Vec<MachineLocation> = rows.iter().filter(|one| one.state == RowState::FoundOnYourComputer && one.row.ordering_key().as_bytes() != b"//lib_07.png").map(mirror).collect();
        let joining = mirror(rows.last().expect("lib_07.png"));
        let held = a_run(sitting_of(rows, None));
        let send = TheSendsReadings { owed: 3, linked: 10, read: 7, reading_now: None, unknown_for_good: false, stopped: false, joining: Vec::new() };
        let known = |on_its_way: Vec<MachineLocation>| WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: None, uploading: Some((30, 36)), on_its_way, a_send_is_being_counted: false, the_send: Some(send.clone()), the_other_sends: Vec::new(), ..WhatElseIsKnown::default() };
        out.insert("joining-before".into(), panel(&held, &known(going.clone())));
        let mut with_it = going;
        with_it.push(joining);
        out.insert("joining-after".into(), panel(&held, &known(with_it)));
        assert!(out["rerun-after"]["still_reading"].is_object());
        if let Some(keep) = std::env::var_os("SMOOZY_THE_PIECE_12_CHECK") {
            fs::write(keep, serde_json::Value::Object(out).to_string()).expect("the scenes are kept");
        }
    }

    /// **Rows a reading during the upload found arrive at the foot of their
    /// group, in the order they arrived, so nothing above the user's row moves;
    /// a file found twice, or while a check walks the tree, is not drawn twice**
    /// — `§ While it is still reading below a linked file`, 2026-11-09.
    #[test]
    fn twenty_eighth_11_rows_a_reading_finds_arrive_at_the_foot_of_their_group() {
        let held = Mutex::new(a_run(a_sitting(vec![
            a_row(b"//tex/a.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//lib/b.blend", Kind::Library, RowState::FoundOnYourComputer),
        ])));
        let below = |recorded: &[u8], kind: Kind| {
            let mut one = a_row(recorded, kind, RowState::FoundOnYourComputer);
            one.holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(b"/Users/a/lib/b.blend"));
            one
        };
        let key = keyed(SERVER, FILE);
        let placed = the_rows_of_a_reading_land(&held, &key, vec![below(b"//tex/z_late.png", Kind::Image), below(b"//c.blend", Kind::Library)], Vec::new(), Vec::new(), &mut || false);
        assert_eq!(placed.iter().map(|(at, _)| *at).collect::<Vec<_>>(), [2, 3]);
        let order: Vec<String> = {
            let held = held.lock().expect("the run");
            let groups = the_rows_in_their_groups(&held.sittings[&key]);
            groups.iter().flatten().map(|at| String::from_utf8_lossy(held.sittings[&key].rows[*at].row.ordering_key().as_bytes()).into_owned()).collect()
        };
        assert_eq!(order, ["//lib/b.blend", "//tex/a.png", "//tex/z_late.png", "//c.blend"]);

        // **The same file's rows again, or a check walking**: nothing lands.
        let again = the_rows_of_a_reading_land(&held, &key, vec![below(b"//tex/z_late.png", Kind::Image)], Vec::new(), Vec::new(), &mut || false);
        assert_eq!(again[0].0, usize::MAX);
        held.lock().expect("the run").checks_running.insert(key.clone(), false);
        let walking = the_rows_of_a_reading_land(&held, &key, vec![a_row(b"//tex/q.png", Kind::Image, RowState::FoundOnYourComputer)], Vec::new(), Vec::new(), &mut || false);
        assert_eq!(walking[0].0, usize::MAX);
        assert_eq!(held.lock().expect("the run").sittings[&key].rows.len(), 4);
    }

    /// **Sol's fresh look, 2026-11-09, finding 5: rows a reading found do not land
    /// once Stop is pressed**, however late in the reading it comes.
    #[test]
    fn twenty_eighth_11_rows_found_after_stop_do_not_land() {
        let held = Mutex::new(a_run(a_sitting(vec![a_row(b"//tex/a.png", Kind::Image, RowState::FoundOnYourComputer)])));
        let key = keyed(SERVER, FILE);
        let mut found = a_row(b"//tex/late.png", Kind::Image, RowState::FoundOnYourComputer);
        found.holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(b"/Users/a/lib/b.blend"));
        let placed = the_rows_of_a_reading_land(&held, &key, vec![found], Vec::new(), Vec::new(), &mut || true);
        assert_eq!(placed[0].0, usize::MAX, "a row landed after Stop");
        assert_eq!(held.lock().expect("the run").sittings[&key].rows.len(), 1);
    }

    /// **A linked file that landed during the upload and could not be read says
    /// *Uploaded; could not be read.*, in red, its reason on hover, with no new
    /// control** — `§ A row`, 2026-11-09.
    #[test]
    fn twenty_eighth_11_a_linked_file_that_could_not_be_read_says_so_on_its_row() {
        let mut props = a_row(b"//lib/props.blend", Kind::Library, RowState::AlreadyOnTheMachine);
        props.during_the_upload.could_not_be_read = Some(WhyItCouldNotBeRead::ThisBlenderCouldNotOpenIt);
        let panel = the_panel(&a_run(a_sitting(vec![props])), SERVER, FILE, None);
        let row = every_row(panel.the_table.as_ref().expect("a table"))[0].clone();
        let note = row.notes.iter().find(|note| reads(&note.said) == "Uploaded; could not be read.").expect("the note");
        assert_eq!(note.colour.as_str(), "bad");
        assert_eq!(note.hover.as_ref().map(|hover| hover.as_str()), Some(words::THIS_BLENDER_COULD_NOT_OPEN));
        assert!(row.action.is_none(), "a new control");
    }

    /// **`Dependency Upload & Remap` G14b and `Dependency Upload & Remap` A9e: every file of the upload landed
    /// and a linked file is still read — *Render* waits for the check**, and the
    /// hold goes when the reading does.
    #[test]
    fn twenty_eighth_11_render_waits_for_the_check_while_the_upload_owes_a_reading() {
        use crate::the_found_files_sent::{the_sends_this_run, AFileSent, ASend, HowItEnded, TheSendsReadings};
        let server = "c0ffee00c0ffee00c0ffee00c0ff1111";
        let request = Identity::issue(IdentityKind::Operation).expect("randomness");
        the_sends_this_run().lock().expect("the register").push(ASend {
            request: request.clone(),
            server: server.to_string(),
            file: FILE.to_string(),
            files: vec![AFileSent { landing: b"/m/props.blend".to_vec(), size: 1, transfer: None, ended: Some(HowItEnded::Published) }],
            readings: TheSendsReadings { owed: 1, linked: 1, read: 0, reading_now: Some(b"/m/props.blend".to_vec()), unknown_for_good: false, stopped: false, joining: Vec::new() },
        });
        let held = Mutex::new(WhatTheRunHolds::default());
        assert_eq!(what_holds_render(&held, server, FILE), Some(WhyRenderIsHeld::ItsCheckIsRunning));
        for send in the_sends_this_run().lock().expect("the register").iter_mut().filter(|one| one.request == request) {
            send.readings.owed = 0;
            send.readings.reading_now = None;
        }
        assert_eq!(what_holds_render(&held, server, FILE), None);
    }

    /// **The pictures of note 11 for the Creator** — kitchen.blend's check at the
    /// design's moments 1, 3, 6 and 8, composed by this panel, kept where
    /// `SMOOZY_THE_LINKED_PICTURES` names a file. Moment 1 before the press; 3,
    /// every file on its way and no linked file landed; 6, four read and shelf.blend
    /// being read, two rows arrived; 8, every linked file read.
    #[test]
    fn twenty_eighth_11_the_picture_scenes_compose() {
        use crate::checking_a_file::TheSittingIsOf;
        use crate::the_found_files_sent::TheSendsReadings;
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        let layout = TheLayout::of(MachineRoot::chosen("/root/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot);
        let linked = ["chair", "dishes", "fridge", "lamp", "oven", "people", "plants", "shelf", "table", "window"];
        let sizes = [64, 48, 120, 22, 140, 210, 96, 80, 110, 134];
        let textures = [("floor_tile.png", 64), ("metal_grid.png", 18), ("wall_plaster.png", 31), ("wood_oak.png", 42)];
        let found = |recorded: String, at: String, kind: Kind, size: u64| {
            let mut one = a_row_found_at(recorded.as_bytes(), kind, at.as_bytes(), HowResolved::TheRecordedLocationItself);
            one.size = Some(size * MB);
            one
        };
        let mut rows: Vec<ACheckedRow> = linked
            .iter()
            .zip(sizes)
            .map(|(name, size)| found(format!("//lib/{name}.blend"), format!("/Users/alex/work/kitchen/lib/{name}.blend"), Kind::Library, size))
            .collect();
        rows.extend(textures.iter().map(|(name, size)| {
            found(format!("//textures/{name}"), format!("/Users/alex/work/kitchen/textures/{name}"), Kind::Image, *size)
        }));
        let sitting_of = |rows: Vec<ACheckedRow>| {
            let mut sitting = a_sitting(rows);
            sitting.linked_files_read = 0;
            sitting.of = Some(TheSittingIsOf {
                server: SERVER.to_string(),
                file: FILE.to_string(),
                root: MachineLocation::composed(b"/root/smoozy/jobs/kitchen.blend".to_vec()),
                holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
                with: a_blender(),
                machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
                layout: Some(layout.clone()),
            });
            sitting
        };
        let mirrors = |rows: &[ACheckedRow]| -> Vec<MachineLocation> {
            rows.iter()
                .filter(|row| matches!(row.state, RowState::FoundOnYourComputer))
                .filter_map(|row| row.the_answer().and_then(|answer| answer.resolution.as_ref()).map(|resolution| resolution.to.location().clone()))
                .map(|source| mirror_of(&layout, &source).expect("fits"))
                .collect()
        };
        let panel = |rows: Vec<ACheckedRow>, uploading: Option<(usize, usize)>, the_send: Option<TheSendsReadings>| {
            let on_its_way = if uploading.is_some() { mirrors(&rows) } else { Vec::new() };
            let held = a_run(sitting_of(rows));
            serde_json::to_value(the_panel_knowing(
                &held,
                SERVER,
                FILE,
                None,
                &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: None, uploading, on_its_way, a_send_is_being_counted: false, the_send, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() },
            ))
            .expect("it serialises")
        };
        let shelf = mirror_of(&layout, &StoredLocation::as_the_system_returned_it(b"/Users/alex/work/kitchen/lib/shelf.blend")).expect("fits");
        let mut out = serde_json::Map::new();
        out.insert("moment-1".into(), panel(rows.clone(), None, None));
        out.insert(
            "moment-3".into(),
            panel(rows.clone(), Some((0, 14)), Some(TheSendsReadings { owed: 10, linked: 10, read: 0, reading_now: None, unknown_for_good: false, stopped: false, joining: Vec::new() })),
        );
        // **Moment 6**: chair, dishes, fridge and lamp landed and read; shelf
        // read now; books.blend and its picture arrived at the foot.
        let mut six = rows.clone();
        for row in six.iter_mut().take(4) {
            row.state = RowState::AlreadyOnTheMachine;
        }
        let mut books = found("//books.blend".into(), "/Users/alex/work/kitchen/lib/books.blend".into(), Kind::Library, 38);
        books.during_the_upload.arrived = Some(1);
        let mut cover = found("//tex/book_cover.png".into(), "/Users/alex/work/kitchen/lib/tex/book_cover.png".into(), Kind::Image, 6);
        cover.during_the_upload.arrived = Some(2);
        six.push(books);
        six.push(cover);
        out.insert(
            "moment-6".into(),
            panel(six.clone(), Some((4, 16)), Some(TheSendsReadings { owed: 7, linked: 11, read: 4, reading_now: Some(shelf.as_bytes().to_vec()), unknown_for_good: false, stopped: false, joining: Vec::new() })),
        );
        // **Moment 8**: every linked file read; three missing arrived.
        let mut eight = six.clone();
        for row in eight.iter_mut().filter(|row| row.kind == Kind::Library) {
            row.state = RowState::AlreadyOnTheMachine;
        }
        for (at, name) in ["hair_mask.png", "soil_dry.png", "leaf_normal.png"].iter().enumerate() {
            let mut gone = a_row(format!("//tex/{name}").as_bytes(), Kind::Image, RowState::NotFound);
            gone.during_the_upload.arrived = Some(3 + at as u64);
            eight.push(gone);
        }
        out.insert(
            "moment-8".into(),
            panel(eight, Some((12, 16)), Some(TheSendsReadings { owed: 0, linked: 14, read: 14, reading_now: None, unknown_for_good: false, stopped: false, joining: Vec::new() })),
        );
        for (name, said) in &out {
            assert!(said["the_table"].is_object(), "{name} drew no table");
        }
        if let Some(keep) = std::env::var_os("SMOOZY_THE_LINKED_PICTURES") {
            fs::write(keep, serde_json::Value::Object(out).to_string()).expect("the scenes are kept");
        }
    }

    fn a_row_found_at(reference: &[u8], kind: Kind, found: &[u8], how: HowResolved) -> ACheckedRow {
        let mut one = a_row(reference, kind, RowState::FoundOnYourComputer);
        one.answers[0].resolution = Some(Resolution {
            to: ResolvedTo::AWholeLocation(StoredLocation::as_the_system_returned_it(found)),
            how,
        });
        one
    }

    const MB: u64 = 1024 * 1024;

    /// **`§ How the rows are grouped and sorted`, since 2026-10-18: Failed,
    /// Missing, Uploaded before not verified, To upload, Already on the
    /// server (folded, its size on the heading), Ignored (folded)**, each in
    /// its colour, and a linked `.blend` at the head of its group. *(Until
    /// then: Not found, Found on your computer, Uploaded before not
    /// confirmed, Already on the server open, Set aside folded.)*
    #[test]
    fn the_groups_are_designs_new_order_with_two_folded_and_a_linked_blend_heads_its_group() {
        let held = a_run(a_sitting(vec![
            a_row(b"//z/aside.png", Kind::Image, RowState::SetAside),
            a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine),
            a_row(b"//a/missing.png", Kind::Image, RowState::NotFound),
            a_row(b"//z/lib.blend", Kind::Library, RowState::NotFound),
            a_row(b"//a/sent.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//a/before.png", Kind::Image, RowState::SentBeforeNotConfirmed),
        ]));
        let table = the_panel(&held, SERVER, FILE, None).the_table.expect("a table");
        let groups: Vec<(String, String, String, bool)> = table
            .groups
            .iter()
            .map(|group| {
                (
                    group.which.as_str().to_string(),
                    group.heading.as_str().replace('\u{a0}', " "),
                    group.colour.as_str().to_string(),
                    group.folded,
                )
            })
            .collect();
        let expected = [
            ("failed", "Failed", "bad", false),
            ("not-found", "Missing", "bad", false),
            ("uploaded-before", "Uploaded before, not verified", "busy", false),
            ("found", "To upload", "", false),
            ("already-there", "Already on the server", "ok", true),
            ("ignored", "Ignored", "idle", true),
        ];
        assert_eq!(
            groups,
            expected
                .iter()
                .map(|(which, heading, colour, folded)| (which.to_string(), heading.to_string(), colour.to_string(), *folded))
                .collect::<Vec<_>>()
        );
        assert_eq!(table.groups[1].rows[0].name.as_str(), "lib.blend");
        assert!(table.groups[1].rows[0].a_linked_blend);
        // **A heading's count is of rows, and Already on the server says its
        // size beside it.**
        assert_eq!(reads(&table.groups[0].how_many), "1 · 1.0 MB");
        assert_eq!(reads(&table.groups[4].how_many), "1 · 1.0 MB");
        // **An ignored row is not in the list a selection is made from.**
        for group in &table.groups {
            for row in &group.rows {
                assert_eq!(row.choosable, group.which.as_str() != "ignored", "{}", group.which.as_str());
            }
        }
        // **The page folds what the application folds**, in the drawing's
        // `details.cside`, its colour on it.
        let page = the_page();
        for drawn in ["group.folded", "\"cside\"", "folded.classList.add(group.colour)", "held.foldedOpen[group.which]"] {
            assert!(page.contains(drawn), "the page does not draw {drawn}");
        }
        // The names are Design's own.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Failed*, *Missing*, *Uploaded before, not verified*, *To upload*, *Already on the server*, *Not used by any scene* (2026-11-09), *Ignored*"));
        assert!(design.contains("*● Already on the server 1 · 128 MB*"));
    }

    /// **The Creator's note 5 on the 0.4.0 test copy: a finished upload moves
    /// to *Already on the server* at once**, and *To upload*'s count and the
    /// folded group's count and size follow — `Design/Dependency Upload &
    /// Remap § How the rows are grouped and sorted`, the second exception of
    /// 2026-11-17. A row verified from *Uploaded before* is not an upload and
    /// stays; a row whose remap waits for its linked files stays until it is
    /// done. **Before the fix** every row stayed in the group it had when the
    /// check ran, with a green note, until the next check.
    #[test]
    fn note_5_a_finished_upload_moves_to_already_on_the_server() {
        let mut held = a_run(a_sitting(vec![
            a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//tex/stone.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//tex/brick.png", Kind::Image, RowState::AlreadyOnTheMachine),
            a_row(b"//tex/old.png", Kind::Image, RowState::SentBeforeNotConfirmed),
            a_row(b"//lib/props.blend", Kind::Library, RowState::FoundOnYourComputer),
        ]));
        let names = |panel: &TheCheck, which: &str| {
            a_group(panel, which)
                .map(|group| group.rows.iter().map(|row| row.name.as_str().to_string()).collect::<Vec<_>>())
                .unwrap_or_default()
        };
        let before = the_panel(&held, SERVER, FILE, None);
        assert_eq!(names(&before, "found").len(), 3);
        {
            let sitting = held.sittings.get_mut(&keyed(SERVER, FILE)).expect("the sitting");
            for one in &mut sitting.rows {
                one.state = RowState::AlreadyOnTheMachine;
            }
            // The library's remap waits for its linked files.
            let props = sitting.rows.iter_mut().find(|one| one.kind == Kind::Library).expect("the library");
            props.its_remap_waits_for_its_linked_files = true;
        }
        let after = the_panel(&held, SERVER, FILE, None);
        assert_eq!(names(&after, "found"), vec!["props.blend".to_string()], "only the row whose remap waits stays");
        let mut on = names(&after, "already-there");
        on.sort();
        assert_eq!(on, vec!["brick.png".to_string(), "stone.png".to_string(), "wood.png".to_string()]);
        assert_eq!(names(&after, "uploaded-before"), vec!["old.png".to_string()], "a verified row is not an upload");
        assert_eq!(reads(&a_group(&after, "found").expect("To upload").how_many), "1 · 1.0 MB");
        assert_eq!(reads(&a_group(&after, "already-there").expect("the fold").how_many), "3 · 3.0 MB");
        // **A row that moved does not repeat its group's name as a note.**
        let wood = a_group(&after, "already-there")
            .expect("the fold")
            .rows
            .iter()
            .find(|row| row.name.as_str() == "wood.png")
            .expect("the wood");
        assert!(
            wood.notes.iter().all(|note| reads(&note.said) != words::ALREADY_ON_THE_SERVER),
            "the moved row says its group's name again"
        );
    }

    /// **Round 3, the Creator's note 2 on the 0.4.0 test copy: the summary and
    /// the *Already on the server* heading count the same files.** The summary
    /// read *4 files already on the server, 9.0 MB, found so far* while the
    /// heading read *21 · 923 MB*: during the upload the summary counted only
    /// what was there when the check ran, and the heading counted rows.
    /// `Design/Dependency Upload & Remap § Above the rows` and `§ How the rows
    /// are grouped and sorted`, as changed 2026-11-21. **Before the fix** the
    /// summary said 1 file and the heading 3.
    #[test]
    fn round_3_note_2_the_summary_and_the_heading_count_the_same_files() {
        let mut landed = a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer);
        landed.state = RowState::AlreadyOnTheMachine;
        let mut a_set = a_row(b"//tex/leaf_###.png", Kind::Image, RowState::FoundOnYourComputer);
        a_set.state = RowState::AlreadyOnTheMachine;
        a_set.members = Some(3);
        a_set.size = Some(3 * 1024 * 1024);
        let held = a_run(a_sitting(vec![
            a_row(b"//tex/brick.png", Kind::Image, RowState::AlreadyOnTheMachine),
            landed,
            a_set,
            a_row(b"//tex/stone.png", Kind::Image, RowState::FoundOnYourComputer),
        ]));
        let during = the_panel_knowing(
            &held,
            SERVER,
            FILE,
            None,
            &WhatElseIsKnown { uploading: Some((4, 5)), ..WhatElseIsKnown::default() },
        );
        let summary = the_summary_reads(&during);
        assert!(summary.contains("5 files already on the server, 5.0 MB"), "{summary}");
        assert_eq!(reads(&a_group(&during, "already-there").expect("the fold").how_many), "5 · 5.0 MB");
        // **And once the upload has ended, the same.**
        let after = the_panel(&held, SERVER, FILE, None);
        assert!(the_summary_reads(&after).contains("5 files already on the server, 5.0 MB"));
        assert_eq!(reads(&a_group(&after, "already-there").expect("the fold").how_many), "5 · 5.0 MB");
        // **Two rows naming one file count it once**, as the summary does.
        let held = a_run(a_sitting(vec![
            a_row(b"//tex/brick.png", Kind::Image, RowState::AlreadyOnTheMachine),
            a_row(b"//tex/brick.png", Kind::Image, RowState::AlreadyOnTheMachine),
        ]));
        let once = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads(&a_group(&once, "already-there").expect("the fold").how_many), "1 · 1.0 MB");
        assert!(the_summary_reads(&once).contains("1 file already on the server, 1.0 MB"));
    }

    /// **Round 3, the Creator's note 1 on the 0.4.0 test copy: a byte report
    /// asks for the bars alone** (`Dependency Upload & Remap` G14d). The
    /// progress ask gives each uploading row the bar the whole panel gives it
    /// and the same mark; bytes moving keep the mark, a file ending on its way
    /// changes it.
    #[test]
    fn round_3_note_1_the_progress_ask_gives_the_panels_bars_and_mark() {
        use crate::checking_a_file::TheSittingIsOf;
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        const THE_HDRI: &[u8] = b"/Users/artist/Documents/Blender/HDRi/studio.exr";
        const THE_FRAME: &[u8] = b"/Users/artist/Downloads/PNG/pipe_00001.png";
        let layout = TheLayout::of(MachineRoot::chosen("/ephemeral/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot);
        let hdri = a_row_found_at(b"//studio.exr", Kind::Image, THE_HDRI, HowResolved::TheRecordedLocationItself);
        let frame = a_row_found_at(b"//pipe_00001.png", Kind::Image, THE_FRAME, HowResolved::TheRecordedLocationItself);
        let mut sitting = a_sitting(vec![hdri, frame]);
        sitting.of = Some(TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(b"/ephemeral/smoozy/jobs/kitchen_v14.blend".to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: Some(layout.clone()),
        });
        let held = a_run(sitting);
        let mirror = |source: &[u8]| mirror_of(&layout, &StoredLocation::as_the_system_returned_it(source)).expect("fits");
        let known = |done: u64, going: &[&[u8]]| WhatElseIsKnown {
            the_upload_bar: Some(crate::surface::transfers::ABar { value: done, max: 300 }),
            upload_progress: vec![(mirror(THE_HDRI), done, 100, true)],
            uploading: Some((0, going.len())),
            on_its_way: going.iter().map(|one| mirror(one)).collect(),
            ..WhatElseIsKnown::default()
        };
        let early = known(40, &[THE_HDRI, THE_FRAME]);
        let panel = the_panel_knowing(&held, SERVER, FILE, None, &early);
        let bars = the_bars_knowing(&held, SERVER, FILE, &early);
        let panels_bars: Vec<(String, crate::surface::transfers::ABar)> = every_row(panel.the_table.as_ref().expect("a table"))
            .iter()
            .filter_map(|row| row.upload_progress.clone().map(|bar| (row.at.as_str().to_string(), bar)))
            .collect();
        let mut asked: Vec<(String, crate::surface::transfers::ABar)> =
            bars.rows.iter().map(|one| (one.at.as_str().to_string(), one.bar.clone())).collect();
        let mut drawn = panels_bars.clone();
        asked.sort_by(|a, b| a.0.cmp(&b.0));
        drawn.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(asked, drawn, "the progress ask's bars are not the panel's");
        assert_eq!(asked.len(), 2);
        assert!(asked.iter().any(|(_, bar)| bar.value == 40 && bar.max == 100));
        assert_eq!(bars.the_sends_stand, panel.the_sends_stand, "the two marks differ for one state");
        assert_eq!(bars.the_upload_bar, panel.the_upload_bar, "the fixed upload bar differs");
        // **Bytes moving keep the mark**, and the bar moves.
        let later = the_bars_knowing(&held, SERVER, FILE, &known(70, &[THE_HDRI, THE_FRAME]));
        assert_eq!(later.the_sends_stand, panel.the_sends_stand, "bytes moving changed the mark");
        assert!(later.rows.iter().any(|one| one.bar.value == 70));
        assert_eq!(later.the_upload_bar.map(|bar| (bar.value, bar.max)), Some((70, 300)));
        // **A file ending changes it**, so the page asks for the whole panel.
        let ended = the_bars_knowing(&held, SERVER, FILE, &known(100, &[THE_FRAME]));
        assert_ne!(ended.the_sends_stand, panel.the_sends_stand, "a file ending kept the mark");
    }

    /// **Round 3, note 1, on the page: a byte report asks for the bars, and
    /// only a moved mark asks for the whole panel** (`Dependency Upload &
    /// Remap` G14d). **Before the fix** every byte report asked for the whole
    /// panel, which composed Transfers from the record under its lock on the
    /// drawing thread. Skipped, and says so, where no Node is installed.
    #[test]
    fn round_3_note_1_a_byte_report_asks_the_page_for_the_bars_alone() {
        let mut held = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        held.sittings.get_mut(&keyed(SERVER, FILE)).expect("the sitting").completion = Some(Completion::Completed);
        let mut panel = the_panel(&held, SERVER, FILE, None);
        assert!(panel.the_table.is_some(), "the panel draws rows");
        panel.the_upload_bar = Some(crate::surface::transfers::ABar { value: 10, max: 100 });
        let mark = panel.the_sends_stand.as_str().to_string();
        let answers = serde_json::json!({
            "panel": panel,
            "same": { "rows": [], "the_upload_bar": { "value": 80, "max": 100 }, "the_sends_stand": mark },
            "moved": { "rows": [], "the_sends_stand": format!("{mark}-moved") },
        });
        let folder = std::env::temp_dir().join(format!("smoozy-check-byte-report-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(
            folder.join("harness.mjs"),
            r#"import "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
let bars = "same";
const asked = [];
globalThis.window = { __TAURI__: { core: { invoke(command) {
  if (command === "the_dependency_check_panel") { asked.push(command); return Promise.resolve(answers.panel); }
  if (command === "the_dependency_check_progress") { asked.push(command); return Promise.resolve(answers[bars]); }
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const summaryBar = () => body.querySelector(".cstate").querySelector("progress");
const initialBar = summaryBar();
const out = { drawn: asked.splice(0), initial: initialBar.value };
globalThis.told["transfers:moved"]({});
await settle();
out.aByteReport = asked.splice(0);
out.during = summaryBar().value;
out.sameElement = initialBar === summaryBar();
bars = "moved";
globalThis.told["transfers:moved"]({});
await settle();
out.aFileEnded = asked.splice(0);
console.log(JSON.stringify(out));
"#,
        )
        .expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "drawn": ["the_dependency_check_panel"],
                "initial": 10,
                "aByteReport": ["the_dependency_check_progress"],
                "during": 80,
                "sameElement": true,
                "aFileEnded": ["the_dependency_check_progress", "the_dependency_check_panel"],
            })
        );
    }

    /// **Round 3, note 1: the check's upload count reads the run's registers
    /// and no record** (`Dependency Upload & Remap` G14d). A send counts while
    /// the run holds its request, and never after.
    #[test]
    fn round_3_note_1_the_checks_upload_count_reads_the_run_alone() {
        use crate::the_found_files_sent::{the_sends_this_run, AFileSent, ASend, HowItEnded};
        let server = "c0ffee00c0ffee00c0ffee00c0ffee21";
        let file = "/root/uploads/round3.blend";
        let request = Identity::issue(IdentityKind::Operation).expect("randomness");
        the_sends_this_run().lock().expect("the register").push(ASend {
            request: request.clone(),
            server: server.to_string(),
            file: file.to_string(),
            files: (0..3)
                .map(|at| AFileSent {
                    landing: format!("/root/smoozy/assets/r3-{at}.png").into_bytes(),
                    size: 10,
                    transfer: None,
                    ended: (at == 0).then_some(HowItEnded::Published),
                })
                .collect(),
            readings: Default::default(),
        });
        let mut under_way = std::collections::HashMap::new();
        under_way.insert(request.as_text(), crate::downloading::ARequestUnderWay::default());
        let going = crate::surface::transfers::the_checks_uploads_held(&under_way, server, file);
        let not_held = crate::surface::transfers::the_checks_uploads_held(&Default::default(), server, file);
        the_sends_this_run().lock().expect("the register").retain(|send| send.request != request);
        assert_eq!(going, Some((1, 3)));
        assert_eq!(not_held, None, "a send the run no longer holds still counted");
        // **And the command takes no lock of the record to count.**
        let transfers = include_str!("transfers.rs");
        let body = transfers
            .split("pub fn the_checks_uploads_on<")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("the command");
        assert!(!body.contains("Started"), "the count still reads the record");
    }

    /// **`§ A row`: the name, then its kind; one location — the folder it
    /// uploads from, or *The file says:* and the folder as the `.blend` writes
    /// it — and the file's own text on hover.** A set says how many files. No
    /// column headings and no checkbox. *(Until 2026-10-18 the row named the
    /// location twice, under *What the file records* and *What Smoozy
    /// found*.)*
    #[test]
    fn a_row_names_the_file_once_with_its_kind_one_location_and_the_files_own_text_on_hover() {
        let mut sequence = a_row(b"//render/frame_####.png", Kind::Image, RowState::FoundOnYourComputer);
        sequence.members = Some(240);
        sequence.answers[0].resolution = Some(Resolution {
            to: ResolvedTo::AFolderForASetRow(StoredLocation::as_the_system_returned_it(b"/Users/alex/render/")),
            how: HowResolved::TheRecordedLocationItself,
        });
        let mut cache = a_row(b"//caches/smoke/", Kind::FluidCacheFolder, RowState::FoundOnYourComputer);
        cache.members = Some(340);
        cache.answers[0].resolution = Some(Resolution {
            to: ResolvedTo::AFolderForASetRow(StoredLocation::as_the_system_returned_it(b"/Users/alex/caches/smoke/")),
            how: HowResolved::TheRecordedLocationItself,
        });
        let held = a_run(a_sitting(vec![
            a_row_found_at(
                b"//../Documents/Blender/HDRi/studio.exr",
                Kind::Image,
                b"/Users/alex/Documents/Blender/HDRi/studio.exr",
                HowResolved::TheRecordedLocationItself,
            ),
            a_row(b"//lib/props.blend", Kind::Library, RowState::NotFound),
            sequence,
            cache,
            a_row(b"C:\\work\\tex\\wood.png", Kind::Image, RowState::NotFound),
        ]));
        let table = the_panel(&held, SERVER, FILE, None).the_table.expect("a table");
        let rows = every_row(&table);
        let mut drawn: Vec<(&str, String, String, &str)> = rows
            .iter()
            .map(|row| (row.name.as_str(), reads(&row.kind), reads(&row.location), row.the_file_says.as_str()))
            .collect();
        drawn.sort();
        assert_eq!(
            drawn,
            vec![
                ("frame_####.png", "Sequence · 240 files".to_string(), "/Users/alex/render".to_string(), "//render/frame_####.png"),
                ("props.blend", "Linked .blend".to_string(), "The file says: //lib/".to_string(), "//lib/props.blend"),
                ("smoke", "Cache · 340 files".to_string(), "/Users/alex/caches/smoke".to_string(), "//caches/smoke/"),
                (
                    "studio.exr",
                    "Image".to_string(),
                    "/Users/alex/Documents/Blender/HDRi".to_string(),
                    "//../Documents/Blender/HDRi/studio.exr"
                ),
                ("wood.png", "Image".to_string(), "The file says: C:\\work\\tex\\".to_string(), "C:\\work\\tex\\wood.png"),
            ]
        );
        let row = |name: &str| *rows.iter().find(|row| row.name.as_str() == name).expect("the row");
        // **No visible action where Smoozy uploads the file itself; Locate…
        // where it is missing; ⋯ holding the rest.**
        let acts = |row: &ARow| -> (Option<String>, Vec<String>) {
            (
                row.action.as_ref().map(|action| action.act.as_str().to_string()),
                row.more_items.iter().map(|item| item.act.as_str().to_string()).collect(),
            )
        };
        assert_eq!(acts(row("props.blend")), (Some("locate".to_string()), vec!["set-aside".to_string()]));
        assert_eq!(acts(row("studio.exr")), (None, vec!["locate".to_string(), "set-aside".to_string()]));
        // **The table names no column and carries no checkbox.**
        let answer = serde_json::to_value(&table).expect("the table serialises").to_string();
        for gone in ["what_the_file_records", "what_smoozy_found", "select_every_row", "select_this_row", "\"records\"", "\"found\":"] {
            assert!(!answer.contains(gone), "the table still carries {gone}");
        }
        let page = the_page();
        for gone in ["\"rhead\"", "aCheckbox", "\"cb", "\"rec ", "\"got", "\"cnow\"", "\"via\"", "\"cnote\"", "\"fig\""] {
            assert!(!page.contains(gone), "the page still draws {gone}");
        }
        for drawn in ["\"nm mono lib\"", "\"kd\"", "\"loc\"", "where.title = row.the_file_says"] {
            assert!(page.contains(drawn), "the page does not draw {drawn}");
        }
        // **Every kind word is the drawing's or Design's own where they name
        // one.**
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        for named in ["*Sequence · 240 files*", "*Cache · 340 files*", "*Linked .blend*", "*The file says:*"] {
            assert!(design.contains(named), "Design does not say {named}");
        }
    }

    /// **An arbitrary pick lists its matches, and a press names one** —
    /// `Design/Dependency Upload & Remap § A row`, added 2026-11-12 (the four
    /// questions, scout 2.17): the one in use first and plain, the others by
    /// their place under the searched folder, the whole location on hover; a
    /// press hands back its place in the answer's candidates, and that is the
    /// file *Locate…* is given. The page draws them after the note and sends
    /// `pick-a-match` with the row and the match.
    #[test]
    fn sixth_part_2_17_an_arbitrary_pick_lists_its_matches_and_one_can_be_chosen() {
        let search = HowResolved::TheSearch {
            from_folder: b"/Volumes/Lib/Textures/".to_vec(),
            arbitrary: Some(smoozy_dependencies::record::ArbitraryPick {
                taken: StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/b/x.png"),
                among: vec![
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/a/x.png"),
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/b/x.png"),
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/x.png"),
                ],
            }),
        };
        let found = a_row_found_at(b"//tex/x.png", Kind::Image, b"/Volumes/Lib/Textures/b/x.png", search);
        let held = a_run(a_sitting(vec![found.clone()]));
        let table = the_panel(&held, SERVER, FILE, None).the_table.expect("a table");
        let x = every_row(&table).into_iter().find(|row| row.name.as_str() == "x.png").expect("the row");
        let note = x.notes.iter().find(|note| reads(&note.said).contains("arbitrary pick")).expect("the note");
        let listed: Vec<(&str, &str, bool, u32)> = note
            .matches
            .iter()
            .map(|one| (one.place.as_str(), one.whole.as_str(), one.in_use, one.at))
            .collect();
        assert_eq!(
            listed,
            vec![
                ("b/x.png", "/Volumes/Lib/Textures/b/x.png", true, 1),
                ("a/x.png", "/Volumes/Lib/Textures/a/x.png", false, 0),
                ("x.png", "/Volumes/Lib/Textures/x.png", false, 2),
            ],
            "the matches are not listed"
        );
        assert!(x.notes.iter().filter(|other| !reads(&other.said).contains("arbitrary pick")).all(|other| other.matches.is_empty()));
        assert_eq!(the_match_on(&found, 2).as_deref(), Some(&b"/Volumes/Lib/Textures/x.png"[..]));
        assert_eq!(the_match_on(&found, 3), None);
        let page = the_page();
        assert!(page.contains("act: \"pick-a-match\"") && page.contains("note.matches"), "the page does not draw or press them");
    }

    /// **The notes: every one that applies, in `§ A row`'s fixed order** —
    /// a change since the check ran; a failure's own reason; how it was found;
    /// what the row stands for; the scene note — each in its colour.
    #[test]
    fn the_notes_come_in_designs_fixed_order_and_colours() {
        let search = HowResolved::TheSearch {
            from_folder: b"/Volumes/Lib/Textures".to_vec(),
            arbitrary: Some(smoozy_dependencies::record::ArbitraryPick {
                taken: StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/a/x.png"),
                among: vec![
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/a/x.png"),
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/b/x.png"),
                    StoredLocation::as_the_system_returned_it(b"/Volumes/Lib/Textures/c/x.png"),
                ],
            }),
        };
        let mut failed = a_row_found_at(b"//tex/x.png", Kind::Image, b"/Volumes/Lib/Textures/a/x.png", search);
        failed.state = RowState::CouldNotBeSent;
        failed.why_it_did_not_go_up = Some(WhyItDidNotGoUp::TheServerRefusedTheWrite);
        failed.row.references = vec![
            RecordedLocation::as_the_reading_carried_it(b"//tex/x.png"),
            RecordedLocation::as_the_reading_carried_it(b"//TEX/x.png"),
            RecordedLocation::as_the_reading_carried_it(b"//tex/./x.png"),
            RecordedLocation::as_the_reading_carried_it(b"//tex//x.png"),
        ];
        failed.scenes = Attribution::Established(Vec::new());
        let the_file_says = format!(
            "Found in search folder Textures. The file says: {}",
            lossy(the_recorded_folder(failed.row.ordering_key().as_bytes()))
        );
        let mut gone = a_row(b"//tex/gone.png", Kind::Image, RowState::FoundOnYourComputer);
        gone.state = RowState::NotFound;
        let mut ignored_since = a_row(b"//tex/later.png", Kind::Image, RowState::FoundOnYourComputer);
        ignored_since.state = RowState::SetAside;
        let mut restored = a_row(b"//tex/back.png", Kind::Image, RowState::SetAside);
        restored.state = RowState::NotFound;
        let mut cleared = a_row(b"//tex/cleared.png", Kind::Image, RowState::CouldNotBeFixed);
        cleared.why_it_did_not_go_up = Some(WhyItDidNotGoUp::SmoozyCouldNotRemapItsPaths);
        cleared.its_failure_was_cleared = true;
        let held = a_run(a_sitting(vec![failed, gone, ignored_since, restored, cleared]));
        let table = the_panel(&held, SERVER, FILE, None).the_table.expect("a table");
        let notes_of = |name: &str| -> Vec<(String, String, bool)> {
            every_row(&table)
                .into_iter()
                .find(|row| row.name.as_str() == name)
                .expect("the row")
                .notes
                .iter()
                .map(|note| {
                    (
                        note.failure
                            .as_ref()
                            .map_or_else(|| reads(&note.said), |failure| failure.sentence.as_str().replace('\u{a0}', " ")),
                        note.colour.as_str().to_string(),
                        note.failure.is_some(),
                    )
                })
                .collect()
        };
        let note = |said: &str, colour: &str, a_failure: bool| (said.to_string(), colour.to_string(), a_failure);
        assert_eq!(
            notes_of("x.png"),
            vec![
                note("Upload failed: permission denied", "bad", true),
                note(&the_file_says, "", false),
                note("3 matches in Textures; arbitrary pick", "", false),
                note("Referenced 4 times", "", false),
                note("Not used by any scene.", "", false),
            ]
        );
        assert_eq!(notes_of("gone.png"), vec![note("File no longer found", "bad", false)]);
        assert_eq!(notes_of("later.png"), vec![note("Ignored", "idle", false)]);
        assert_eq!(notes_of("back.png"), vec![note("Missing", "bad", false)]);
        assert_eq!(notes_of("cleared.png"), vec![note("Uploaded, but its file paths on the server could not be updated", "bad", false)]);
        // **`Dependency Upload & Remap` M14a: a failed row says which of two.**
        assert_eq!(the_reason(Some(WhyItDidNotGoUp::SmoozyCouldNotOpenItToRemapItsPaths)), "Uploaded, but Blender could not open it to update its file paths");
        // **The search folder named by its last part carries its path on
        // hover.**
        let x = every_row(&table).into_iter().find(|row| row.name.as_str() == "x.png").expect("the row");
        assert_eq!(x.notes[1].hover.as_ref().map(Verbatim::as_str), Some("/Volumes/Lib/Textures"));
        // **Each failure keeps its own Try again, and What the server said
        // waits behind ⋯.**
        assert_eq!(x.action.as_ref().map(|action| action.act.as_str()), Some("try-again"));
        assert!(x.more_items.iter().any(|item| item.act.as_str() == "what-the-server-said"));
        // The words are Design's own.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        for said in [
            words::FILE_NO_LONGER_FOUND,
            words::READY_TO_UPLOAD,
            words::UPLOAD_FAILED_NO_PERMISSION,
            words::COULD_NOT_UPDATE_ITS_FILE_PATHS,
            words::YOU_CHOSE_THIS_FILE,
            words::IT_MAY_ADD_MORE_ROWS,
            words::NO_SCENE_USES_IT,
        ] {
            let said = said.trim_end_matches('.');
            assert!(design.contains(&format!("*{said}")), "Design does not say {said}");
        }
        assert!(design.contains("*Referenced 4 times*"));
        assert!(design.contains("*3 matches in Archive; arbitrary pick*"));
    }

    /// **A capitals-only proposal is a note and *Accept* the row's one
    /// action; a rejected guess is a red note with *Use it*; a move and a
    /// hand say how the file was found** — `§ A row`, `§ A guess the user
    /// rejected`. *(Until 2026-10-18: red* Nothing matched *and* Found as …,
    /// which differs only in capitals*.)*
    #[test]
    fn a_proposal_a_rejected_guess_a_move_and_a_hand_each_say_how_and_carry_their_one_action() {
        let mut near = a_row(b"//textures/METallic.png", Kind::Image, RowState::NotFound);
        near.proposal = Some(StoredLocation::as_the_system_returned_it(b"/Users/alex/Archive/textures/metallic.png"));
        let mut turned_down = a_row(b"//textures/wall_plaster.png", Kind::Image, RowState::NotFound);
        turned_down.answers[0].rejected_guess =
            Some(StoredLocation::as_the_system_returned_it(b"/Users/alex/Archive/old/wall_plaster.png"));
        let moved = found_by_a_shift(b"/work/x.png");
        let by_hand = a_row_found_at(b"//tex/y.png", Kind::Image, b"/Users/alex/y.png", HowResolved::TheUsersOwnHand);
        let mut sitting = a_sitting(vec![near, turned_down, moved, by_hand]);
        sitting.the_shift = Some(TheShiftInHand {
            old_root: b"/work/".to_vec(),
            new_root: b"/Users/alex/Archive/".to_vec(),
            key: ShiftKey(1),
        });
        let table = the_panel(&a_run(sitting), SERVER, FILE, None).the_table.expect("a table");
        let row = |name: &str| every_row(&table).into_iter().find(|row| row.name.as_str() == name).expect("the row").clone();

        let near = row("METallic.png");
        assert_eq!(reads(&near.location), "The file says: //textures/");
        assert_eq!(reads(&near.notes[0].said), "Only the case differs: metallic.png");
        assert_eq!(near.notes[0].hover.as_ref().map(Verbatim::as_str), Some("/Users/alex/Archive/textures/metallic.png"));
        assert_eq!(near.action.as_ref().map(|action| action.act.as_str()), Some("accept"));
        assert!(near.more_items.iter().any(|item| item.act.as_str() == "locate"), "Locate… is not behind ⋯");

        let turned_down = row("wall_plaster.png");
        assert_eq!(reads(&turned_down.notes[0].said), "You rejected wall_plaster.png");
        assert_eq!(turned_down.notes[0].colour.as_str(), "bad");
        assert_eq!(turned_down.action.as_ref().map(|action| action.act.as_str()), Some("use-it"));

        let moved = row("x.png");
        assert_eq!(reads(&moved.notes[0].said), "Found by your path change from /work/ to /Users/alex/Archive/");
        assert!(moved.action.is_none());
        assert!(moved.more_items.iter().any(|item| item.act.as_str() == "undo-the-guess"));

        let by_hand = row("y.png");
        assert_eq!(reads(&by_hand.notes[0].said), "You chose this file");
        assert!(!by_hand.more_items.iter().any(|item| item.act.as_str() == "undo-the-guess"), "a hand is not a guess");

        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Only the case differs: metallic.png*"));
        assert!(design.contains("*You rejected METallic.png*"));
        assert!(design.contains("*Found by your path change from /work to /Archive*"));
    }

    /// **The scene note — *Not used by any scene.* — only where
    /// the reading finished for every reference the row stands for and
    /// reached no scene** (`Specs/Dependency Upload & Remap`, *Checking a
    /// file*, Creator-stated 2026-10-18). Not where any reference's walk did
    /// not finish, not where it reached a scene, and **not where the walk
    /// starts from something that can never reach one** — a linked `.blend`,
    /// a scene's own strips and bake folder, a shader node's script — as the
    /// desk's reading of the Creator's file showed (see
    /// `the_walk_starts_where_a_scene_can_be_reached`).
    #[test]
    fn the_scene_note_shows_only_where_the_walk_finished_and_reached_no_scene() {
        let with = |kind: Kind, scenes: Attribution| {
            let mut one = a_row(b"//a/x.png", kind, RowState::FoundOnYourComputer);
            one.scenes = scenes;
            let table = the_panel(&a_run(a_sitting(vec![one])), SERVER, FILE, None).the_table.expect("a table");
            table.groups[0].rows[0].notes.iter().any(|note| reads(&note.said) == words::NO_SCENE_USES_IT)
        };
        let none = || Attribution::Established(Vec::new());
        assert!(with(Kind::Image, none()), "an image no scene uses carries no note");
        assert!(with(Kind::FluidCacheFolder, none()));
        assert!(!with(Kind::Image, Attribution::Established(vec!["Scene.001".to_string()])));
        assert!(!with(Kind::Image, Attribution::NotEstablished), "an unfinished walk said something");
        for kind in [
            Kind::Library,
            Kind::SequencerStripFile,
            Kind::SequencerStripFolder,
            Kind::ProxyFolder,
            Kind::BakeFolder,
            Kind::PhysicsPointCache,
            Kind::OslScript,
            Kind::IesProfile,
            Kind::ImportNodePath,
        ] {
            assert!(!with(kind, none()), "{kind:?}: a walk that cannot reach a scene said none uses it");
        }
        // **And no scene's name ever reaches the screen** — the Creator
        // dropped that line as noise on 2026-10-08 (sixth notes, note 3).
        let table = the_panel(&a_run(a_sitting(vec![a_row(b"//a/x.png", Kind::Image, RowState::FoundOnYourComputer)])), SERVER, FILE, None)
            .the_table
            .expect("a table");
        let answer = serde_json::to_value(&table).expect("it serialises").to_string();
        assert!(!answer.contains("Interior"), "a scene's name reached the screen: {answer}");
        assert!(!answer.contains("\"scenes\""));
    }

    /// **The Creator's own `liquid in a pipe.blend`, as the desk read it on
    /// 2026-10-18** — a copy, one headless Blender 5.1.2, Smoozy's own
    /// reading script (`smoozy_dependencies_machine::check_script`): two
    /// pictures, `studio_white_soft_light_02.exr` reaching `Scene` and
    /// `pipe_00001.png` reaching `Scene.001` through that scene's compositor
    /// (*Compositor Nodes*, its `compositing_node_group`). **Both found where
    /// the file says, so the drawing's `chk-clean`: *Nothing is missing. 2
    /// files to upload, 90 MB.*, two rows under *To upload*, no scene note
    /// on `pipe_00001.png`, and *Upload 2 files (90 MB)*.**
    #[test]
    fn the_creators_pipe_file_reads_nothing_is_missing_and_its_stray_frame_carries_no_scene_note() {
        const THE_PIPE: &str = "/Users/artist/Desktop/liquid in a pipe.blend";
        let mut hdri = a_row_found_at(
            b"//../Documents/Blender/HDRi/studio_white_soft_light_02.exr",
            Kind::Image,
            b"/Users/artist/Documents/Blender/HDRi/studio_white_soft_light_02.exr",
            HowResolved::TheRecordedLocationItself,
        );
        hdri.scenes = Attribution::Established(vec!["Scene".to_string()]);
        hdri.size = Some(89 * MB);
        let mut frame = a_row_found_at(
            b"//../Downloads/pipe_assets/PNG/pipe_00001.png",
            Kind::Image,
            b"/Users/artist/Downloads/pipe_assets/PNG/pipe_00001.png",
            HowResolved::TheRecordedLocationItself,
        );
        frame.scenes = Attribution::Established(vec!["Scene.001".to_string()]);
        frame.size = Some(918 * 1024);
        let mut sitting = a_sitting(vec![hdri, frame]);
        sitting.linked_files_read = 0;
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(SERVER, THE_PIPE), sitting);
        let panel = the_panel(&held, SERVER, THE_PIPE, None);

        assert_eq!(panel.the_reading_line.len(), 1, "a file that links nothing says how many it linked");
        assert_eq!(the_summary_reads(&panel), "Nothing is missing. 2 files to upload, 90 MB.");
        assert_eq!(the_strip_reads(&panel), "", "the strip says no summary since the Creator's ruling on folding");
        let table = panel.the_table.as_ref().expect("a table");
        assert_eq!(table.groups.len(), 1);
        assert_eq!(table.groups[0].heading.as_str().replace('\u{a0}', " "), "To upload");
        let rows = every_row(table);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].name.as_str(), "pipe_00001.png");
        assert_eq!(reads(&rows[1].location), "/Users/artist/Downloads/pipe_assets/PNG");
        assert!(rows.iter().all(|row| row.notes.is_empty()), "a row found where the file says carries a note");
        assert!(rows.iter().all(|row| row.action.is_none()));
        assert_eq!(reads(&panel.the_foot.as_ref().expect("a foot").upload), "Upload 2 files (90 MB)");
        // **The drawing's `chk-clean` says the same.**
        let drawing = the_mockup();
        // **No summary sentence since 2026-11-28** (`§ Tabs`, the second pass):
        // the header says *Check complete* beside *Checked at 14:02 with
        // Blender 5.2.2* and *Check again*.
        assert!(!drawing.contains("<p class=\"csum\" data-ck=\"pipe\""));
        assert!(drawing.contains("<span data-ck=\"pipe\" hidden>Checked at 14:02 with Blender 5.2.2</span><button type=\"button\" class=\"mini inl ckagain\" data-ck=\"pipe\""));
        assert!(drawing.contains(">Upload 2 files (90&#160;MB)</button>"));
    }

    /// **The drawing's `chk-sending`: a row whose file is already uploading
    /// says *Uploading*, the foot counts only the rest, and the foot is gone
    /// once everything is on its way** — `Design/Dependency Upload & Remap §
    /// The seven states`' and `§ Along the bottom`'s paragraphs of 2026-10-24,
    /// `Dependency Upload & Remap` A9a; the Creator's eighteenth notes, note 6.
    /// Before the eighteenth notes' piece 3 the row read as any other and the
    /// button offered both files again.
    #[test]
    fn a_row_on_its_way_says_uploading_and_the_foot_counts_only_the_rest() {
        use crate::checking_a_file::TheSittingIsOf;
        use smoozy_dependencies::landing::mirror_of;
        use smoozy_dependencies::record::MachineKey;
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        const THE_PIPE: &str = "/Users/artist/Desktop/liquid in a pipe.blend";
        const THE_HDRI: &[u8] = b"/Users/artist/Documents/Blender/HDRi/studio_white_soft_light_02.exr";
        const THE_FRAME: &[u8] = b"/Users/artist/Downloads/pipe_assets/PNG/pipe_00001.png";
        let layout = TheLayout::of(
            MachineRoot::chosen("/ephemeral/smoozy").expect("a root"),
            WhereThePackageAreaSits::UnderTheRoot,
        );
        let mut hdri = a_row_found_at(
            b"//../Documents/Blender/HDRi/studio_white_soft_light_02.exr",
            Kind::Image,
            THE_HDRI,
            HowResolved::TheRecordedLocationItself,
        );
        hdri.scenes = Attribution::Established(vec!["Scene".to_string()]);
        hdri.size = Some(89 * MB);
        let mut frame = a_row_found_at(
            b"//../Downloads/pipe_assets/PNG/pipe_00001.png",
            Kind::Image,
            THE_FRAME,
            HowResolved::TheRecordedLocationItself,
        );
        frame.scenes = Attribution::Established(vec!["Scene.001".to_string()]);
        frame.size = Some(918 * 1024);
        let mut sitting = a_sitting(vec![hdri, frame]);
        sitting.linked_files_read = 0;
        sitting.of = Some(TheSittingIsOf {
            server: SERVER.to_string(),
            file: THE_PIPE.to_string(),
            root: MachineLocation::composed(b"/ephemeral/smoozy/jobs/liquid in a pipe.blend".to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(THE_PIPE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(
                an_identity(SERVER),
                Identity::issue(IdentityKind::Installation).expect("an installation"),
            ),
            layout: Some(layout.clone()),
        });
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(SERVER, THE_PIPE), sitting);
        let the_panel_with = |going: &[&[u8]]| {
            the_panel_knowing(
                &held,
                SERVER,
                THE_PIPE,
                None,
                &WhatElseIsKnown {
                    the_upload_bar: None, upload_progress: Vec::new(), upload_size: None,
                    the_list_in_settings: None,
                    uploading: None,
                    on_its_way: going
                        .iter()
                        .map(|source| {
                            mirror_of(&layout, &StoredLocation::as_the_system_returned_it(source)).expect("fits")
                        })
                        .collect(),
                    a_send_is_being_counted: false,
                    the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default()
                },
            )
        };
        let the_notes = |panel: &TheCheck| -> Vec<Vec<(String, String)>> {
            every_row(panel.the_table.as_ref().expect("a table"))
                .iter()
                .map(|row| {
                    row.notes
                        .iter()
                        .map(|note| (reads(&note.said), note.colour.as_str().to_string()))
                        .collect()
                })
                .collect()
        };

        // **Nothing on its way: no note, and the button counts both.**
        let idle = the_panel_with(&[]);
        assert_eq!(the_notes(&idle), vec![vec![], vec![]]);
        assert_eq!(reads(&idle.the_foot.as_ref().expect("a foot").upload), "Upload 2 files (90 MB)");

        // **The HDRI on its way: its own bar, still under *To upload* with no
        // action, and the button counts the frame alone.** *Uploading* is not
        // said beside the bar since 2026-11-28 (`§ Tabs`, the second pass: the
        // bar says it).
        let sending = the_panel_with(&[THE_HDRI]);
        assert_eq!(the_notes(&sending), vec![vec![], vec![]]);
        let table = sending.the_table.as_ref().expect("a table");
        assert_eq!(table.groups.len(), 1);
        assert_eq!(table.groups[0].heading.as_str().replace('\u{a0}', " "), "To upload");
        assert!(every_row(table).iter().all(|row| row.action.is_none()));
        let waiting = every_row(table)[0].upload_progress.as_ref().expect("a file being admitted starts at zero");
        assert_eq!(waiting.value, 0);
        assert!(waiting.max > 0);
        assert_eq!(reads(&sending.the_foot.as_ref().expect("a foot").upload), "Upload 1 file (918 KB)");
        // **The summary sentence still counts both**, since nothing has landed.
        assert_eq!(the_summary_reads(&sending), "Nothing is missing. 2 files to upload, 90 MB.");
        // **Note 4 on the 0.4.0 test copy: the group says it is uploading**, so
        // its folded heading shows the back-and-forth bar; with nothing on its
        // way it says nothing.
        assert_eq!(table.groups[0].uploading.as_ref().map(|said| said.as_str()), Some("Uploading"));
        let idle_table = idle.the_table.as_ref().expect("a table");
        assert!(idle_table.groups.iter().all(|group| group.uploading.is_none()));

        // **A file of the same name going elsewhere is not this row's.**
        let elsewhere = the_panel_with(&[b"/Users/artist/Archive/studio_white_soft_light_02.exr"]);
        assert_eq!(the_notes(&elsewhere), vec![vec![], vec![]]);

        // **Everything on its way: the button is not there.**
        let all = the_panel_with(&[THE_HDRI, THE_FRAME]);
        assert!(all.the_foot.is_none(), "{:?}", all.the_foot);
        assert_eq!(every_row(all.the_table.as_ref().expect("a table")).iter().filter(|row| row.upload_progress.is_some()).count(), 2);
        assert!(the_notes(&all).iter().all(Vec::is_empty));

        // **The drawing's `chk-sending` says the same**: each row its bar, no
        // word beside it.
        let drawing = the_mockup();
        assert!(!drawing.contains("<span class=\"note busy\" data-e18=\"chk-sending\" hidden>Uploading</span>"));
        assert!(drawing.contains("<span class=\"cprogress\" data-e18=\"chk-sending\" hidden><progress"));
        // **Redrawn 2026-11-09 (the twenty-eighth notes, note 11)** as the
        // upload reading its linked files: every row on its way, so no button.
        // Until then it drew one file on its way and *Upload 1 file (918 KB)*
        // for the other, which this test's panels above still compose.
        assert!(!drawing.contains("data-e18=\"chk-sending\" hidden>Upload "));
        // **The panel's command reads the sends file by file, each time it is
        // asked**, so coming back from Transfers shows which are going.
        let command = the_working_half()
            .split("fn what_the_run_knows<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the command");
        assert!(command.contains("crate::the_found_files_sent::the_files_on_their_way_to(server)"));
    }

    /// A sitting with every group in it — the drawing's kitchen file, read
    /// to its end or still reading.

    #[test]
    fn film_page_the_warning_counts_the_same_real_files_as_the_panel() {
        let mut rows = vec![
            a_row(b"/textures/missing.png", Kind::Image, RowState::NotFound),
            a_row(b"/textures/missing.png", Kind::Image, RowState::NotFound),
            a_row(b"/textures/unsent.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"/textures/unsent.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"/textures/failed.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"/textures/failed.png", Kind::Image, RowState::CouldNotBeFixed),
            a_row(b"/textures/ignored.png", Kind::Image, RowState::SetAside),
        ];
        rows[1].holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(b"/project/library.blend"));
        let sitting = a_sitting(rows);
        let counts = the_warning_counts(&sitting, Default::default());
        assert_eq!(counts.not_found, 1);
        assert_eq!(counts.found_but_not_sent, 1);
        assert_eq!(counts.could_not_be_sent, 1);
        assert_eq!(counts.could_not_be_fixed, 0);
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        assert!(the_summary_reads(&panel).contains("1 failed, 1.0 MB · 1 missing"));
    }

    fn the_kitchen(completion: Option<Completion>) -> ASitting {
        let mut rows = vec![
            a_row(b"//lib/rig.blend", Kind::Library, RowState::CouldNotBeFixed),
            a_row(b"//textures/bark_rough.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//lib/props.blend", Kind::Library, RowState::NotFound),
            a_row(b"//textures/METallic.png", Kind::Image, RowState::NotFound),
            a_row(b"//textures/wall_plaster.png", Kind::Image, RowState::NotFound),
            a_row(b"//fonts/NeueHaas.otf", Kind::Font, RowState::SentBeforeNotConfirmed),
            a_row(b"//caches/smoke/", Kind::FluidCacheFolder, RowState::FoundOnYourComputer),
            a_row(b"//textures/floor_tile.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//textures/metal_grid.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//textures/wood_oak.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//ref/old_reference.jpg", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//../hdri/studio_4k.exr", Kind::Image, RowState::AlreadyOnTheMachine),
            a_row(b"//old/backup_plate.png", Kind::Image, RowState::SetAside),
        ];
        rows[6].members = Some(340);
        rows[6].size = Some(2100 * MB);
        for (at, size) in [(7, 64), (8, 18), (9, 42), (10, 3)] {
            rows[at].size = Some(size * MB);
        }
        rows[11].size = Some(128 * MB);
        let mut sitting = a_sitting(rows);
        sitting.completion = completion;
        sitting
    }

    /// **The summary sentence, the answer to the whole check** — `§ Above
    /// the rows`: worst first in the order of the groups, every zero left
    /// out, what will upload counted in files, the size already on the
    /// server kept, *, found so far* while reading, ignored rows not counted,
    /// and **never *Nothing is missing* while anything is open or the check
    /// is still reading.** Its figures keep the foot's old colours. *(Until
    /// 2026-10-18 the figures were along the bottom.)*
    #[test]
    fn the_summary_sentence_is_worst_first_leaves_out_every_zero_and_says_nothing_is_missing_only_when_true() {
        let finished = the_panel(&a_run(the_kitchen(Some(Completion::Completed))), SERVER, FILE, None);
        let sentence = the_summary_reads(&finished);
        assert_eq!(sentence, "2 failed, 2.0 MB · 3 missing · 1 not verified, 1.0 MB · 344 files to upload, 2.2 GB · 1 file already on the server, 128 MB.");
        // **Design's own example, word for word.**
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("*{sentence}*")), "Design's example and the composition differ: {sentence}");
        let colours: Vec<(String, &str)> = finished
            .the_summary
            .as_ref()
            .expect("a sentence")
            .parts
            .iter()
            .filter(|part| !part.colour.as_str().is_empty())
            .map(|part| (reads(&part.said), part.colour.as_str()))
            .collect();
        assert_eq!(
            colours,
            vec![
                ("2 failed".to_string(), "bad"),
                ("2.0 MB".to_string(), "bad"),
                ("3 missing".to_string(), "bad"),
                ("1 not verified".to_string(), "busy"),
                ("1.0 MB".to_string(), "busy"),
                ("1 file already on the server".to_string(), "ok"),
                ("128 MB".to_string(), "ok"),
            ]
        );
        // **Still reading: the same, ending *, found so far.*** — the
        // drawing's own kitchen line.
        let reading = the_panel(&a_run(the_kitchen(None)), SERVER, FILE, None);
        assert_eq!(
            the_summary_reads(&reading),
            "2 failed, 2.0 MB · 3 missing · 1 not verified, 1.0 MB · 344 files to upload, 2.2 GB · 1 file already on the server, 128 MB, found so far."
        );
        // **The drawing's kitchen draws `old_reference.jpg` as used by no
        // scene**, so it sits in its own fold and the strip says so (the
        // twenty-eighth notes, note 14).
        let mut drawn = the_kitchen(None);
        drawn.rows[10].scenes = Attribution::Established(Vec::new());
        let drawn = the_summary_reads(&the_panel(&a_run(drawn), SERVER, FILE, None));
        assert_eq!(
            drawn,
            "2 failed, 2.0 MB · 3 missing · 1 not verified, 1.0 MB · 343 files to upload, 2.2 GB · 1 file already on the server, 128 MB, found so far. 1 not used by any scene, 3.0 MB, not uploaded."
        );
        // **The drawing draws it nowhere now** — the Creator's ruling on
        // folding, 2026-11-28 — and the header's verdict is still read off it.
        assert!(!the_mockup().contains("343 files to upload, 2.2\\u00a0GB \\u00b7 1 file already on the server"));

        let said = |rows: Vec<ACheckedRow>, completion: Option<Completion>| {
            let mut sitting = a_sitting(rows);
            sitting.completion = completion;
            let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
            panel.the_summary.as_ref().map(|_| the_summary_reads(&panel))
        };
        let done = Some(Completion::Completed);
        let found = || a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer);
        // **Ignored rows are the user's answer and are not counted.**
        assert_eq!(
            said(vec![found(), a_row(b"//a/aside.png", Kind::Image, RowState::SetAside)], done),
            Some("Nothing is missing. 1 file to upload, 1.0 MB.".to_string())
        );
        assert_eq!(
            said(vec![a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine)], done),
            Some("Nothing is missing. 1 file already on the server, 1.0 MB.".to_string())
        );
        assert_eq!(said(vec![], done), Some("Nothing is missing.".to_string()));
        // **Never *Nothing is missing* with anything open, or while reading.**
        for (rows, why) in [
            (vec![found(), a_row(b"//a/gone.png", Kind::Image, RowState::NotFound)], "missing"),
            (vec![found(), a_row(b"//a/sent.png", Kind::Image, RowState::CouldNotBeSent)], "failed"),
            (vec![found(), a_row(b"//a/before.png", Kind::Image, RowState::SentBeforeNotConfirmed)], "not verified"),
        ] {
            let sentence = said(rows, done).expect("a sentence");
            assert!(!sentence.contains(words::NOTHING_IS_MISSING), "{why}: {sentence}");
            assert!(sentence.starts_with(&format!("1 {why}")), "{sentence}");
        }
        assert_eq!(said(vec![found()], None), Some("1 file to upload, 1.0 MB, found so far.".to_string()));
        assert_eq!(said(vec![found()], Some(Completion::TheConnectionDropped)), Some("1 file to upload, 1.0 MB, found so far.".to_string()));
        assert_eq!(said(vec![], None), None, "a check still reading that found nothing said something");
        assert!(design.contains(&format!("*{}*", "Nothing is missing. 90 MB already on the server.")));
    }

    /// **Collapsed, the strip shows no summary sentence** — the Creator's
    /// ruling on folding, 2026-11-28: *"Collapsing the dependency checker,
    /// however many tabs are open, should just reveal the file browser just as
    /// it does today."* It names the tab shown; *Uploading 4 of 12* stays
    /// while the check's uploads run. *(From 2026-10-18 it showed the summary
    /// sentence; before that* 6 of 12 found · 2.2 GB to upload · 3 not found*.)*
    #[test]
    fn the_strip_shows_the_summary_sentence() {
        for completion in [Some(Completion::Completed), None] {
            let panel = the_panel(&a_run(the_kitchen(completion)), SERVER, FILE, None);
            assert_eq!(the_strip_reads(&panel), "");
            assert_eq!(panel.the_strip_title.values[0].as_str(), "kitchen_v14.blend");
            let sent = serde_json::to_value(&panel).expect("the panel serializes");
            assert!(sent.get("the_summary").is_none(), "the summary sentence is still sent to the page");
        }
        let held = a_run(the_kitchen(None));
        let sending = the_panel_knowing(&held, SERVER, FILE, None, &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: None, uploading: Some((4, 12)), on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() });
        assert_eq!(the_strip_reads(&sending), "Uploading 4 of 12");
    }

    /// **`§ Along the bottom`: only the button, naming the files and their
    /// size** — *Upload 2 files (90 MB)*, *Upload the 344 found so far*.
    /// Nothing else is in the foot. *(Until 2026-10-18 the figures sat there
    /// too.)*
    #[test]
    fn along_the_bottom_is_only_the_button_naming_the_files_and_their_size() {
        let foot = |sitting: ASitting| the_panel(&a_run(sitting), SERVER, FILE, None).the_foot.expect("a foot");
        assert_eq!(reads(&foot(the_kitchen(None)).upload), "Upload the 344 found so far");
        assert_eq!(reads(&foot(the_kitchen(Some(Completion::Completed))).upload), "Upload 344 files (2.2 GB)");
        let one = foot(a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer)]));
        assert_eq!(reads(&one.upload), "Upload 1 file (1.0 MB)");
        assert!(!one.upload_is_unavailable);
        let nothing = the_panel(&a_run(a_sitting(vec![a_row(b"//a/gone.png", Kind::Image, RowState::NotFound)])), SERVER, FILE, None);
        assert!(nothing.the_foot.is_none());
        let answer = serde_json::to_value(&one).expect("it serialises");
        let fields: Vec<&String> = answer.as_object().expect("an object").keys().collect();
        assert_eq!(fields, vec!["upload", "upload_is_unavailable", "why_it_waits"]);
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Upload 2 files (90 MB)*") && design.contains("*Upload the 4 found so far*"));
    }

    #[test]
    fn every_file_already_on_the_server_leaves_no_upload_button() {
        let mut row = a_row(b"//a/found.png", Kind::Image, RowState::AlreadyOnTheMachine);
        row.size = Some(195 * 1024);
        let panel = the_panel(&a_run(a_sitting(vec![row])), SERVER, FILE, None);
        assert_eq!(the_summary_reads(&panel), "Nothing is missing. 1 file already on the server, 195 KB.");
        assert!(panel.the_foot.is_none(), "{:?}", panel.the_foot);
        let table = panel.the_table.as_ref().expect("the server's file still has a row");
        assert_eq!(every_row(table).len(), 1);
    }

    #[test]
    fn the_header_follows_the_check_and_its_upload() {
        let status = |run: &WhatTheRunHolds, known: &WhatElseIsKnown| {
            the_panel_knowing(run, SERVER, FILE, None, known).header_status
        };
        let idle = WhatElseIsKnown::default();
        let assert_status = |run: &WhatTheRunHolds, known: &WhatElseIsKnown, label| {
            assert_eq!(status(run, known), Some(Prose::new(label)));
        };
        let mut run = WhatTheRunHolds::default();
        assert_status(&run, &idle, words::HEADER_NOT_CHECKED);
        let key = keyed(SERVER, FILE);
        run.files_being_read.insert(key.clone());
        assert_status(&run, &idle, words::HEADER_CHECKING);
        run.files_being_read.remove(&key);
        assert_status(&run, &WhatElseIsKnown { a_send_is_being_counted: true, ..idle.clone() }, words::HEADER_UPLOADING);
        for (state, label) in [
            (RowState::NotFound, words::HEADER_NEEDS_ATTENTION),
            (RowState::SentBeforeNotConfirmed, words::HEADER_NEEDS_ATTENTION),
            (RowState::FoundOnYourComputer, words::READY_TO_UPLOAD),
            (RowState::AlreadyOnTheMachine, words::HEADER_COMPLETE),
        ] {
            let run = a_run(a_sitting(vec![a_row(b"//a/check.png", Kind::Image, state)]));
            assert_status(&run, &idle, label);
        }
    }

    #[test]
    fn a_server_dependency_reveals_its_mirror_using_exact_bytes() {
        let local = b"/Users/alex/Archive/wood\xff.png";
        let mut there = a_row_found_at(b"//original.png", Kind::Image, local, HowResolved::TheUsersOwnHand);
        there.state = RowState::AlreadyOnTheMachine;
        there.state_when_the_check_ran = there.state;
        let missing = a_row(b"//missing.png", Kind::Image, RowState::NotFound);
        let held = a_run(a_sitting_on(SERVER, FILE, vec![there, missing]));
        let panel = the_panel(&held, SERVER, FILE, None);
        let rows = every_row(panel.the_table.as_ref().expect("a table"));
        let landed = rows.iter().find(|row| row.at.as_str() == "0").expect("the file on the server");
        let mirror = the_landing_of(local);
        assert_eq!(landed.show_in_files, crate::surface::render_settings::the_file_in_files(mirror.as_bytes()));
        assert!(landed.show_in_files.is_some());
        assert!(rows.iter().find(|row| row.at.as_str() == "1").expect("the missing file").show_in_files.is_none());
    }

    /// **Every row's action that fits its state is the module's own**, and
    /// only the words are this page's — *Verify* for the module's Confirm.
    #[test]
    fn every_rows_action_is_the_modules_own() {
        for state in RowState::ALL {
            let drawn = the_action(state, false);
            let expected = match state.the_action_that_fits() {
                Action::Nothing => None,
                Action::Locate => Some(("locate", words::LOCATE)),
                Action::Confirm => Some(("confirm", words::VERIFY)),
                Action::BringBack => Some(("restore", words::RESTORE)),
                Action::TryAgainTheSend | Action::TryAgainTheFixing => Some(("try-again", words::TRY_AGAIN)),
            };
            assert_eq!(
                drawn.map(|one| (one.act.as_str().to_string(), one.label.as_str().to_string())),
                expected.map(|(act, label)| (act.to_string(), Prose::new(label).as_str().to_string())),
                "{state:?}"
            );
        }
        // **The one visible on the row is Design's**: none where Smoozy
        // uploads the file or has it, the module's Locate… behind ⋯.
        for state in RowState::ALL {
            let shown = the_visible_action(&a_row(b"//a/x.png", Kind::Image, state), false).map(|one| one.act.as_str().to_string());
            let expected = match state {
                RowState::FoundOnYourComputer | RowState::AlreadyOnTheMachine => None,
                RowState::NotFound => Some("locate"),
                RowState::SentBeforeNotConfirmed => Some("confirm"),
                RowState::SetAside => Some("restore"),
                RowState::CouldNotBeSent | RowState::CouldNotBeFixed => Some("try-again"),
            };
            assert_eq!(shown, expected.map(str::to_string), "{state:?}");
        }
    }

    /// **`§ When the connection drops mid-check`**: the acts that need the
    /// server go unavailable, the local ones stay, and the upload and the
    /// summary say they are a total so far.
    #[test]
    fn a_dropped_connection_takes_the_server_acts_and_the_upload_says_so_far() {
        let mut sitting = a_sitting(vec![
            a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//a/sent.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//a/before.png", Kind::Image, RowState::SentBeforeNotConfirmed),
            a_row(b"//a/missing.png", Kind::Image, RowState::NotFound),
        ]);
        sitting.completion = Some(Completion::TheConnectionDropped);
        sitting.still_reading_below = Some(RecordedLocation::as_the_reading_carried_it(b"//lib/props.blend"));
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        assert!(panel.still_reading.is_none(), "a dropped connection is reading nothing");
        assert!(panel.the_statements.iter().any(|one| one.which.as_str() == "the-connection-dropped"));
        assert!(the_summary_reads(&panel).ends_with(", found so far."));
        let table = panel.the_table.as_ref().expect("a table");
        for row in every_row(table) {
            if let Some(action) = &row.action {
                let needs_the_server = matches!(action.act.as_str(), "try-again" | "confirm");
                assert_eq!(action.unavailable, needs_the_server, "{}", action.act.as_str());
            }
        }
        let foot = panel.the_foot.expect("a foot");
        assert!(foot.upload_is_unavailable);
        assert_eq!(reads(&foot.upload), "Upload the 1 found so far");

        // **The Creator's note 10 on the Mac test copy, 2026-11-27: a check
        // that finished, whose upload then loses its connection** (`§ When the
        // connection drops mid-check`, 2026-11-28). After a Disconnect the
        // check still said it was uploading: the panel read no connection.
        the_connection_is_read_as_the_server_row_reads_it();
        let finished = || {
            let mut sitting = a_sitting(vec![
                a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer),
                a_row(b"//a/sent.png", Kind::Image, RowState::CouldNotBeSent),
                a_row(b"//a/before.png", Kind::Image, RowState::SentBeforeNotConfirmed),
                a_row(b"//a/landed.png", Kind::Image, RowState::AlreadyOnTheMachine),
            ]);
            sitting.completion = Some(Completion::Completed);
            a_run(sitting)
        };
        let held = finished();
        let bar = crate::surface::transfers::ABar { value: 3 * MB, max: 9 * MB };
        let uploading = WhatElseIsKnown { uploading: Some((1, 3)), the_upload_bar: Some(bar.clone()), ..WhatElseIsKnown::default() };
        let with = |known: &WhatElseIsKnown, the_connection, the_upload_was_cut| {
            the_panel_knowing(&held, SERVER, FILE, None, &WhatElseIsKnown { the_connection, the_upload_was_cut, ..known.clone() })
        };
        let the_line = |panel: &TheCheck| {
            panel.the_statements.iter().find(|one| one.which.as_str() == "the-connection").map(|one| (reads(&one.said), one.its_first_sentence_is_bold))
        };
        let the_server_acts = |panel: &TheCheck| -> Vec<(String, bool)> {
            every_row(panel.the_table.as_ref().expect("a table"))
                .iter()
                .filter_map(|row| row.action.as_ref())
                .filter(|action| matches!(action.act.as_str(), "try-again" | "confirm"))
                .map(|action| (action.act.as_str().to_string(), action.unavailable))
                .collect()
        };
        let header = |panel: &TheCheck| panel.header_status.as_ref().expect("a header").as_str().replace('\u{a0}', " ");
        let the_upload = |panel: &TheCheck| {
            let foot = panel.the_foot.as_ref().expect("a foot");
            (reads(&foot.upload), foot.upload_is_unavailable, foot.why_it_waits.as_ref().map(|why| why.as_str().replace('\u{a0}', " ")))
        };

        // Connected, uploading: as before.
        let going = with(&uploading, TheConnectionNow::Connected, false);
        assert_eq!(header(&going), words::HEADER_UPLOADING);
        assert_eq!(the_strip_reads(&going), "Uploading 1 of 3");
        assert_eq!(the_line(&going), None);
        assert!(the_server_acts(&going).iter().all(|(_, unavailable)| !unavailable));

        // **A lost line, or the repair trying**: the upload waits and carries
        // on by itself. The header and the strip say so, with how far it got;
        // the bar stays; the acts that need the server and *Upload* wait.
        let waiting = with(&uploading, TheConnectionNow::Reconnecting, false);
        assert_eq!(header(&waiting), words::RECONNECTING);
        assert_eq!(the_strip_reads(&waiting), "Reconnecting… 1 of 3");
        assert_eq!(the_line(&waiting), Some(("Connection lost. Reconnecting…".to_string(), true)));
        assert_eq!(waiting.the_upload_bar, Some(bar.clone()), "how far it got stays");
        assert_eq!(the_summary_reads(&waiting), the_summary_reads(&going), "what the check found stays");
        assert_eq!(the_server_acts(&waiting).len(), 2);
        assert!(the_server_acts(&waiting).iter().all(|(_, unavailable)| *unavailable));
        assert_eq!(the_upload(&waiting), (the_upload(&going).0, true, Some(words::RECONNECTING.to_string())));
        assert!(!waiting.the_statements.iter().any(|one| one.which.as_str() == "the-connection-dropped"), "the check itself was not cut");

        // **The user's Disconnect, from the press**: the upload ends where
        // its period does and says so; what it carried stays on the rows.
        let closing = with(&uploading, TheConnectionNow::NotConnected, false);
        assert_eq!(header(&closing), words::HEADER_NOT_CONNECTED);
        assert_eq!(the_line(&closing), Some(("Not connected.".to_string(), true)));
        let cut = with(&WhatElseIsKnown::default(), TheConnectionNow::NotConnected, true);
        assert_eq!(header(&cut), words::HEADER_NOT_CONNECTED);
        assert_eq!(the_line(&cut), Some(("Not connected. Upload incomplete.".to_string(), true)));
        assert_eq!(the_strip_reads(&cut), "Not connected.", "the strip carries no summary since the Creator's ruling on folding");
        assert!(the_summary_reads(&cut).contains("already on the server"), "the rows it landed stay landed");
        assert!(!the_strip_reads(&cut).contains("Uploading"), "no stale count");
        assert_eq!(cut.the_upload_bar, None, "no stale bar once nothing goes");
        assert!(the_server_acts(&cut).iter().all(|(_, unavailable)| *unavailable));
        let (label, unavailable, why) = the_upload(&cut);
        assert!(label.starts_with("Upload 1 file"), "{label}");
        assert!(unavailable);
        assert_eq!(why.as_deref(), Some(words::NOT_CONNECTED));

        // **The user's Stop is not a disconnect**: nothing about the
        // connection, and *Upload* is there to press.
        let stopped = with(&WhatElseIsKnown::default(), TheConnectionNow::Connected, false);
        assert_eq!(the_line(&stopped), None);
        assert_ne!(header(&stopped), words::HEADER_NOT_CONNECTED);
        assert_eq!(the_upload(&stopped), (label.clone(), false, None));

        // **Connected again: the existing way on.** The line goes, the acts
        // come back, and *Upload* carries on what the cut upload left
        // (`Dependency Upload & Remap` A10), whatever cut it.
        let back = with(&WhatElseIsKnown::default(), TheConnectionNow::Connected, true);
        assert_eq!(the_line(&back), None);
        assert!(the_server_acts(&back).iter().all(|(_, unavailable)| !unavailable));
        assert_eq!(the_upload(&back), (label, false, None));
        assert_ne!(header(&back), words::HEADER_NOT_CONNECTED);

        // **Stale progress**: the progress ask's mark moves with the
        // connection, so a byte report that lands as the line goes asks for
        // the whole panel rather than redrawing the bars under *Uploading…*.
        let mark = |the_connection, cut| the_sends_stand(&WhatElseIsKnown { the_connection, the_upload_was_cut: cut, ..uploading.clone() });
        assert_ne!(mark(TheConnectionNow::Connected, false), mark(TheConnectionNow::Reconnecting, false));
        assert_ne!(mark(TheConnectionNow::Reconnecting, false), mark(TheConnectionNow::NotConnected, false));
        assert_ne!(mark(TheConnectionNow::NotConnected, false), mark(TheConnectionNow::NotConnected, true));
        assert_eq!(mark(TheConnectionNow::Connected, false), the_sends_stand(&uploading), "connected reads as before");

        // **Another server's connection, or another file's upload, relabels
        // nothing here**: what is known is read for this server and file
        // alone (`what_the_run_knows`), and the page asks only the panel of
        // the server the event names (`mac_note_10_a_connection_event_asks_only_its_servers_check`).
        let other_file = the_panel_knowing(&held, SERVER, "/Users/alex/work/kitchen/other.blend", None, &WhatElseIsKnown::default());
        assert_eq!(the_line(&other_file), None);
        let command = the_working_half().split("fn what_the_run_knows<").nth(1).and_then(|rest| rest.split("\n}").next()).expect("the command");
        assert!(command.contains("periods.what_is_true_of(server), periods.the_users_disconnect_is_closing(server)"));
        assert!(command.contains("the_last_send_was_cut(server, file, &run)"));

        // **A check cut by the line says it once**: its own band, and no
        // second line about the connection.
        let mut sitting = a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer)]);
        sitting.completion = Some(Completion::TheConnectionDropped);
        let both = the_panel_knowing(&a_run(sitting), SERVER, FILE, None, &WhatElseIsKnown { the_connection: TheConnectionNow::NotConnected, ..WhatElseIsKnown::default() });
        assert!(both.the_statements.iter().any(|one| one.which.as_str() == "the-connection-dropped"));
        assert_eq!(the_line(&both), None);
    }

    /// **What the connection reads as on this panel**, from what is true of the
    /// server and the user's own Disconnect — the Creator's note 10 on the Mac
    /// test copy. Called from the test above.
    fn the_connection_is_read_as_the_server_row_reads_it() {
        use smoozy_servers::condition::WhatIsTrueOfTheServer;
        let of = |a_period_stands, live, attempts, restart| WhatIsTrueOfTheServer {
            a_period_stands,
            the_primary_connection_is_live: live,
            a_run_of_attempts_is_in_flight: attempts,
            the_restart_mark_stands: restart,
        };
        // Connected.
        assert_eq!(the_connection_reads(of(true, true, false, false), None), TheConnectionNow::Connected);
        // A lost line: the period stands and the repair tries, or waits between tries.
        assert_eq!(the_connection_reads(of(true, false, true, false), None), TheConnectionNow::Reconnecting);
        assert_eq!(the_connection_reads(of(true, false, false, false), None), TheConnectionNow::Reconnecting);
        // A manual Disconnect: from the press, while its period still stands
        // and reads as repairing, and once the period has gone.
        assert_eq!(the_connection_reads(of(true, false, false, false), Some(false)), TheConnectionNow::NotConnected);
        assert_eq!(the_connection_reads(of(true, true, false, false), Some(false)), TheConnectionNow::NotConnected);
        assert_eq!(the_connection_reads(of(false, false, false, false), None), TheConnectionNow::NotConnected);
        // The user's reconnect: the old period closing, one Connect owed.
        assert_eq!(the_connection_reads(of(true, false, false, false), Some(true)), TheConnectionNow::Reconnecting);
        // Smoozy's own restart is the server row's to say, as Transfers leaves it.
        assert_eq!(the_connection_reads(of(true, false, false, true), None), TheConnectionNow::Connected);
    }

    /// **The Creator's note 10 on the Mac test copy: the server's connection
    /// events ask its check again**, the whole panel, folded to its strip too —
    /// and **only that server's**. Before, the page heard no connection event,
    /// so after a Disconnect the check kept saying it was uploading until
    /// something else asked. Skipped, and says so, where no Node is installed.
    #[test]
    fn mac_note_10_a_connection_event_asks_only_its_servers_check() {
        let folder = std::env::temp_dir().join(format!("smoozy-check-connection-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        let answer = the_panel(&a_run(a_sitting(vec![])), SERVER, FILE, None);
        fs::write(folder.join("answer.json"), serde_json::json!(answer).to_string()).expect("the answer");
        fs::write(folder.join("harness.mjs"), THE_CONNECTION_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "observed": ["S"],
                "condition": ["S"],
                "folded": ["S"],
                "another": ["T"],
                "unknown": [],
            }),
            "a connection event asked the wrong check, or none"
        );
        // **The two kinds are `Servers`' own**, as `web/a-server.js` hears them.
        let page = the_page();
        assert!(page.contains(&format!("const WHAT_IS_OBSERVED = \"{}\";", crate::servers::published::WHAT_IS_OBSERVED)));
        assert!(page.contains(&format!("const THE_CONNECTION_CONDITION = \"{}\";", crate::servers::published::THE_CONNECTION_CONDITION)));
        // **The connection's line sits where the cut band does**, after the
        // red missing line (`§ Round 5 on the 0.4.0 test copy`, line 4).
        // **The connection's line is a statement, drawn in the statements'
        // order**, where the cut band is.
        assert!(page.contains("for (const one of said.the_statements) {"));
    }

    /// Draws a check over two servers, then delivers each connection event and
    /// reads which servers' panels were asked for.
    const THE_CONNECTION_HARNESS: &str = r#"import "./document.mjs";
import { readFileSync } from "node:fs";
const answer = JSON.parse(readFileSync("./answer.json", "utf8"));
let asked = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") { asked.push(args.server); return Promise.resolve(answer); }
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const drawn = {};
for (const server of ["S", "T"]) {
  const sheet = document.createElement("div");
  const head = sheet.appendChild(document.createElement("div"));
  const body = sheet.appendChild(document.createElement("div"));
  panels[0].itIsDrawn({ head, body }, server);
  drawn[server] = sheet;
}
await settle();
const out = {};
const deliver = async (name, kind, subject) => {
  asked = [];
  globalThis.told[kind]({ kind, subject, said: { theConditionsValue: "disconnected" } });
  await settle();
  out[name] = asked;
};
await deliver("observed", "servers:what-is-observed", "S");
await deliver("condition", "servers:the-connection-condition", "S");
drawn.S.hidden = true;
await deliver("folded", "servers:what-is-observed", "S");
await deliver("another", "servers:what-is-observed", "T");
await deliver("unknown", "servers:what-is-observed", "U");
console.log(JSON.stringify(out));
"#;

    /// **`§ While it is still reading below a linked file`, 2026-11-04: the walk's
    /// count takes the place of both lines, with *Stop* beside it, the search's own
    /// act**, and a dropped connection is counting nothing.
    #[test]
    fn the_walk_counts_in_place_of_either_line_with_stop_beside_it() {
        let reads_line = |panel: &TheCheck| reads(panel.still_reading.as_ref().expect("a line"));
        // Below a linked file.
        let mut sitting = a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer)]);
        sitting.completion = None;
        sitting.still_reading_below = Some(RecordedLocation::as_the_reading_carried_it(b"//lib/props.blend"));
        let mut held = a_run(sitting);
        let before = the_panel(&held, SERVER, FILE, None);
        assert!(reads_line(&before).contains(words::STILL_READING_BELOW));
        assert!(before.the_walks_stop.is_none());
        held.sittings.get_mut(&keyed(SERVER, FILE)).expect("it").the_walk = Some((120, 480));
        let walking = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads_line(&walking), "Checking files on the server: 120 of 480");
        assert_eq!(walking.the_walks_stop, Some(Prose::new(words::STOP)));
        assert!(walking.the_table.is_some(), "the rows on screen are true and stay usable");

        // On the file itself: no table, no tools, no foot, as under the line it replaced.
        held.files_being_read.insert(keyed(SERVER, FILE));
        let the_root = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads_line(&the_root), "Checking files on the server: 120 of 480");
        assert_eq!(the_root.the_walks_stop, Some(Prose::new(words::STOP)));
        assert!(the_root.the_table.is_none() && the_root.the_tools.is_none() && the_root.the_foot.is_none());
        held.files_being_read.clear();

        // A dropped connection is counting nothing.
        let standing = held.sittings.get_mut(&keyed(SERVER, FILE)).expect("it");
        standing.completion = Some(Completion::TheConnectionDropped);
        let dropped = the_panel(&held, SERVER, FILE, None);
        assert!(dropped.still_reading.is_none() && dropped.the_walks_stop.is_none());

        // Design's words, the drawing's state, and the page's one act.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Checking files on the server: 120 of 480*"));
        assert!(the_mockup().contains("<option value=\"chk-walk\">"));
        assert!(the_mockup().contains("Checking files on the server: 120 of 480"));
        let page = include_str!("../../web/the-dependency-check.js");
        assert!(page.contains("said.the_walks_stop, \"stop-the-search\""));
    }

    /// ***Stop* stands beside the header's line for the whole check** — `§ While
    /// it is still reading below a linked file`, 2026-11-13, after Sol's look at
    /// reading the file past a minute, point 1. While the file itself is read,
    /// while a linked file is read, and while the check runs with no other line,
    /// the check can be stopped; until then *Stop* came only with the walk's
    /// count, so a Blender stuck reading the file held the check with no way to
    /// end it. **Once pressed, it is not offered again**, and a check that is
    /// not running offers none.
    #[test]
    fn stop_stands_beside_the_line_for_the_whole_check() {
        let key = keyed(SERVER, FILE);
        let mut sitting = a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer)]);
        sitting.completion = None;
        let mut held = a_run(sitting);
        held.checks_running.insert(key.clone(), false);

        // The file itself, being read.
        held.files_being_read.insert(key.clone());
        let the_file = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads(the_file.still_reading.as_ref().expect("a line")), "Reading the file…");
        assert_eq!(the_file.the_walks_stop, Some(Prose::new(words::STOP)), "the file's own reading");
        held.files_being_read.clear();

        // A linked file, being read.
        held.sittings.get_mut(&key).expect("it").still_reading_below =
            Some(RecordedLocation::as_the_reading_carried_it(b"//lib/props.blend"));
        let below = the_panel(&held, SERVER, FILE, None);
        assert!(reads(below.still_reading.as_ref().expect("a line")).contains(words::STILL_READING_BELOW));
        assert_eq!(below.the_walks_stop, Some(Prose::new(words::STOP)), "a linked file's reading");
        held.sittings.get_mut(&key).expect("it").still_reading_below = None;

        // Running, with no other line.
        let checking = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads(checking.still_reading.as_ref().expect("a line")), words::CHECKING_DEPENDENCIES);
        assert_eq!(checking.the_walks_stop, Some(Prose::new(words::STOP)), "a running check");

        // Pressed: the check is ending, and Stop is not offered again. **The
        // line says *Stopping…* until it has ended** (`Dependency Upload & Remap` G15 as changed
        // 2026-11-16, the Creator's note 10 on 0.4.0), whatever it said.
        held.checks_running.insert(key.clone(), true);
        held.files_being_read.insert(key.clone());
        let pressed = the_panel(&held, SERVER, FILE, None);
        assert!(pressed.the_walks_stop.is_none(), "Stop offered after it was pressed");
        assert_eq!(reads(pressed.still_reading.as_ref().expect("a line")), words::STOPPING);
        held.files_being_read.clear();
        let pressed = the_panel(&held, SERVER, FILE, None);
        assert!(pressed.the_walks_stop.is_none());
        assert_eq!(reads(pressed.still_reading.as_ref().expect("a line")), words::STOPPING);
        held.sittings.get_mut(&key).expect("it").the_walk = Some((3, 40));
        assert_eq!(reads(the_panel(&held, SERVER, FILE, None).still_reading.as_ref().expect("a line")), words::STOPPING);
        held.sittings.get_mut(&key).expect("it").the_walk = None;

        // Not running: no Stop.
        held.checks_running.clear();
        assert!(the_panel(&held, SERVER, FILE, None).the_walks_stop.is_none());
    }

    /// **`Dependency Upload & Remap` G15 as changed 2026-11-16: a Stop that
    /// arrives once the check and its search have ended changes nothing** —
    /// never half-stopped (the Creator's note 10 on 0.4.0); one pressed while a
    /// search runs still ends it.
    #[test]
    fn a_stop_after_the_check_ended_changes_nothing() {
        let key = keyed(SERVER, FILE);
        let mut sitting = a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer)]);
        let mut finished = a_search_over(&[b"/Users/a/one", b"/Users/a/two"]);
        finished.running = false;
        finished.folders[1].1 = None;
        sitting.the_search = Some(finished);
        let mut held = a_run(sitting);
        the_act_is_taken(&mut held, SERVER, FILE, TheAct::StopTheSearch, None);
        let left = held.sittings[&key].the_search.as_ref().expect("the search");
        assert_eq!(left.folders[1].1, None, "a finished search is left as it ended");
        assert!(held.checks_running.is_empty(), "no check is made to look stopped");
        let mut running = a_search_over(&[b"/Users/a/one"]);
        running.running = true;
        running.folders[0].1 = None;
        held.sittings.get_mut(&key).expect("it").the_search = Some(running);
        the_act_is_taken(&mut held, SERVER, FILE, TheAct::StopTheSearch, None);
        let after = held.sittings[&key].the_search.as_ref().expect("a search");
        assert!(!after.running);
        assert_eq!(after.folders[0].1, Some(FolderVerdict::StoppedPartWay));
    }

    /// **`§ Above the rows`, 2026-11-04: a row to upload that is a linked file nobody
    /// has read: the summary says so and never *Nothing is missing*** — the film's
    /// *Nothing is missing. 5 files to upload*, with 500 more in the next round.
    #[test]
    fn a_linked_file_going_up_unread_is_said_and_nothing_is_missing_is_not() {
        let mut library = a_row(b"//lib/fx.blend", Kind::Library, RowState::FoundOnYourComputer);
        library.size = Some(1024 * 1024);
        let panel = the_panel(&a_run(a_sitting(vec![library.clone()])), SERVER, FILE, None);
        // **Counted since the twenty-eighth notes, note 11** (`§ Above the rows`).
        assert_eq!(the_summary_reads(&panel), "1 file to upload, 1.0 MB. 1 linked file not checked yet.");
        assert_eq!(the_strip_reads(&panel), "", "the strip says no summary since the Creator's ruling on folding");
        // **On the header's line instead** (`§ Tabs`, the second pass).
        assert_eq!(panel.the_reading_line.iter().map(reads).last().as_deref(), Some("1 linked file not checked yet"));

        // A picture going up has nothing below it.
        let picture = a_row(b"//a/wood.png", Kind::Image, RowState::FoundOnYourComputer);
        let panel = the_panel(&a_run(a_sitting(vec![picture])), SERVER, FILE, None);
        assert_eq!(the_summary_reads(&panel), "Nothing is missing. 1 file to upload, 1.0 MB.");

        // A linked file already on the server has been read.
        let read = a_row(b"//lib/fx.blend", Kind::Library, RowState::AlreadyOnTheMachine);
        let panel = the_panel(&a_run(a_sitting(vec![read])), SERVER, FILE, None);
        assert!(the_summary_reads(&panel).starts_with("Nothing is missing."));

        // *, found so far* already says it while the check reads.
        let mut reading = a_sitting(vec![library]);
        reading.completion = None;
        let panel = the_panel(&a_run(reading), SERVER, FILE, None);
        assert!(the_summary_reads(&panel).ends_with(", found so far."));

        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*5 files to upload, 136 MB. Linked files not checked yet.*"));
        assert!(the_mockup().contains("<option value=\"chk-unchecked\">"));
    }

    /// **`§ When the file could not be read at all`, 2026-11-04, a stand-in at the
    /// desk: where the server took no reading and this server's setup stands
    /// stopped, the panel says so, with *Set up again***, and the diary is handed
    /// the same sentence. **The same ending on a setup that stands finished keeps
    /// the read's words.**
    #[test]
    fn a_stopped_setup_says_so_where_the_check_could_not_read() {
        let the_diary = crate::surface::render_settings::TheDiaryInHand { diary: None, run: None, the_servers_name: "" };
        let mut held = WhatTheRunHolds::default();
        let _ = an_ending_is_held(
            &mut held,
            SERVER,
            FILE,
            Ending::NotAReadingAndNoneOfTheThreeEndingsFits,
            None,
            true,
            &the_diary,
        );
        let panel = the_panel(&held, SERVER, FILE, None);
        let failure = panel.the_ending.expect("the ending");
        assert_eq!(failure.sentence, Prose::new("Setup stopped."));
        assert_eq!(failure.the_second_sentence, Some(Prose::new("Finish setup, then check again.")));
        assert_eq!(
            failure.controls.iter().map(|one| one.act.as_str().to_string()).collect::<Vec<_>>(),
            ["set-up-again", "check-again", "clear-the-ending"]
        );
        assert_eq!(failure.controls[0].label, Prose::new("Set up again"));
        assert!(panel.the_table.is_none() && panel.nothing_was_read.is_some());

        let mut held = WhatTheRunHolds::default();
        let _ = the_check_gave_nothing(
            &mut held,
            SERVER,
            FILE,
            Ending::NotAReadingAndNoneOfTheThreeEndingsFits,
            None,
            &the_diary,
        );
        let failure = the_panel(&held, SERVER, FILE, None).the_ending.expect("the ending");
        assert_eq!(failure.sentence, Prose::new(words::THE_READ_DID_NOT_FINISH));

        // The landing asks the Set up tab's own rule, the press starts on that
        // tab, and Design and the drawing say the same.
        let working = include_str!("the_dependency_check.rs");
        assert!(working.contains("crate::surface::set_up::a_stopped_setup_stands(&read)"));
        let page = include_str!("../../web/the-dependency-check.js");
        assert!(page.contains("act === \"set-up-again\""));
        assert!(page.contains("a_set_up_act_that_needs_a_connection"));
        assert!(page.contains(&format!("act: \"{}\"", crate::surface::set_up::THE_READY_ACTION)));
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Setup stopped.* and *Finish setup, then check again.*"));
        assert!(the_mockup().contains("<option value=\"chk-unsetup\">"));
    }

    /// **`§ When the file could not be read at all`, the demo's fault 4
    /// (2026-11-07): *This server has no Blender.* comes with *Install
    /// Blender…*, and its press folds the panel down and opens the Set up tab
    /// at its Blender section.** No other sentence carries it. The page runs
    /// under Node with what it imports standing in; **skipped, and says so,
    /// where no Node is installed.**
    ///
    /// **What it bites on**: the sentence alone with no way to a Blender, the
    /// control beside every answer, or a press that leaves the panel open, the
    /// tab where it was, or the Blender section out of view.
    #[test]
    fn no_blender_on_the_server_offers_install_blender_at_the_set_up_tab() {
        use crate::events::{Said, Subject};
        let no_blender = an_act_said(SERVER, FILE, Some(Prose::new(words::NO_BLENDER_ON_THIS_SERVER)));
        let expected = Event::about(Subject::TheRun, AN_ACT_ON_THIS_PANEL)
            .saying("server", Said::Value(Verbatim::new(SERVER)))
            .saying("file", Said::Value(Verbatim::new(FILE)))
            .saying("said", Said::Prose(Prose::new(words::NO_BLENDER_ON_THIS_SERVER)))
            .saying("install_blender", Said::Prose(Prose::new("Install Blender…")));
        assert_eq!(no_blender, expected);
        let other = an_act_said(SERVER, FILE, Some(Prose::new(words::NOTHING_TO_MATCH_ON)));
        assert_eq!(
            other,
            Event::about(Subject::TheRun, AN_ACT_ON_THIS_PANEL)
                .saying("server", Said::Value(Verbatim::new(SERVER)))
                .saying("file", Said::Value(Verbatim::new(FILE)))
                .saying("said", Said::Prose(Prose::new(words::NOTHING_TO_MATCH_ON))),
            "another sentence offers Install Blender…"
        );
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*This server has no Blender.* with *Install Blender…* beside it"));

        // **The page, pressed.**
        let nothing_held = the_panel(&WhatTheRunHolds::default(), SERVER, FILE, None);
        let answers = serde_json::json!({
            "panel": nothing_held,
            "server": SERVER,
            "file": FILE,
            "said": Prose::new(words::NO_BLENDER_ON_THIS_SERVER).as_str(),
            "install": Prose::new("Install Blender…").as_str(),
            "other": Prose::new(words::NOTHING_TO_MATCH_ON).as_str(),
        });
        let folder = std::env::temp_dir().join(format!("smoozy-check-no-blender-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("web/the-dependency-check.js"),
            folder.join("the-dependency-check.js"),
        )
        .expect("the page");
        for (name, text) in THE_NO_BLENDER_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        let ran = std::process::Command::new("node").arg(folder.join("harness.js")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the press on Install Blender… was not run");
            return;
        };
        assert!(ran.status.success(), "the page did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "otherOffers": false,
                "answer": answers["said"],
                "control": answers["install"],
                "went": [["fold", SERVER], ["tab", "setupview"]],
                "scrolled": ["blender"],
            })
        );
    }

    /// What the page imports, standing in, and a harness that answers the
    /// panel, tells it an act's answer, and presses *Install Blender…*.
    const THE_NO_BLENDER_STAND_INS: [(&str, &str); 12] = [
        // The real one way the focus moves, which the page imports (the
        // twenty-ninth notes, piece A1).
        ("the-focus-moves.js", include_str!("../../web/the-focus-moves.js")),
        ("package.json", r#"{ "type": "module" }"#),
        ("files.js", "export function theBrowserIsOpenedAt() {}"),
        ("event-route.js", "export function whenTold(kind, handler) { (globalThis.told ||= new Map()).set(kind, handler); }"),
        (
            "a-server.js",
            "export const THE_DEPENDENCY_CHECK = 'chk'; export const FILES = 'files'; export const SET_UP = 'setupview'; export const panels = []; \
             export function aPanelIsRegistered(panel) { panels.push(panel); } \
             export function thePanelIsPutAway() {} export function thePanelIsOpenedOver() {} export function theStripReads() {} \
             export function theCurrentTabIs(tab) { globalThis.went.push(['tab', tab]); } \
             export function thePanelCollapsesAsItsChevronDoes(server) { globalThis.went.push(['fold', server]); }",
        ),
        (
            "the-failure-shape.js",
            "export const EXPANDED = 'e'; export function theFailureShape() { return document.createElement('span'); }",
        ),
        (
            "the-underway-shape.js",
            "export function theMarkOnARow() { return document.createElement('span'); } export function theMarkOnALine() { return document.createElement('i'); }",
        ),
        ("the-machines-own-words.js", "export function theMachinesOwnWordsFor() {}"),
        ("transfers.js", "export function aTransferIsAskedFor() {}"),
        (
            "settings.js",
            "export const SEARCH_FOLDERS_SECTION = 's-fo'; export function theSettingsSectionIsOpened() {}",
        ),
        ("the-value-drawn.js", "export function theValueIsDrawnInto(node, value) { node.textContent = value; } \
             export function theValueDrawn(value) { const node = document.createElement('span'); node.textContent = value; return node; }"),
        (
            "harness.js",
            r#"import { readFileSync } from "node:fs";
function anElement(tag) {
  const names = new Set(); const listeners = new Map();
  const e = { tagName: tag.toUpperCase(), children: [], parentNode: null, dataset: {}, hidden: false, text: "", type: "", id: "", title: "", style: {},
    classList: { add: (...m) => m.forEach((o) => names.add(o)), remove: (...m) => m.forEach((o) => names.delete(o)), contains: (o) => names.has(o), toggle() {} },
    set className(v) { names.clear(); String(v).split(" ").filter(Boolean).forEach((o) => names.add(o)); }, get className() { return [...names].join(" "); },
    set textContent(v) { e.children = []; e.text = v == null ? "" : String(v); }, get textContent() { return e.text + e.children.map((o) => o.textContent || o.text || "").join(""); },
    appendChild(c) { c.parentNode = e; e.children.push(c); return c; }, removeChild(c) { e.children = e.children.filter((o) => o !== c); return c; },
    replaceChildren(...f) { e.children = []; f.forEach((o) => e.appendChild(o)); }, remove() {}, setAttribute() {}, removeAttribute() {},
    addEventListener(k, h) { (listeners.get(k) || listeners.set(k, []).get(k)).push(h); },
    click() { for (const h of listeners.get("click") || []) h({ target: e, preventDefault() {} }); }, focus() {},
    contains(o) { for (let at = o; at; at = at.parentNode) if (at === e) return true; return false; },
    get firstChild() { return e.children[0] || null; },
    get parentElement() { return e.parentNode; }, get childElementCount() { return e.children.filter((o) => o.tagName).length; },
    closest() { return null; }, querySelector() { return null; }, querySelectorAll() { return []; } };
  return e;
}
const every = (e, into = []) => { into.push(e); for (const c of e.children || []) every(c, into); return into; };
globalThis.went = []; const scrolled = [];
// **The Set up tab's host, its two sections drawn**: the card, then Blender.
const card = anElement("section"); card.appendChild(anElement("h2"));
const blender = anElement("section"); blender.appendChild(anElement("h2"));
card.scrollIntoView = () => scrolled.push("card"); blender.scrollIntoView = () => scrolled.push("blender");
const setUp = anElement("div"); setUp.querySelectorAll = (which) => (which.includes("sus") ? [card, blender] : []);
globalThis.document = { createElement: anElement, createElementNS: (_, tag) => anElement(tag), createTextNode: (text) => ({ text, children: [] }), addEventListener() {}, body: anElement("body"), activeElement: null,
  querySelector: (which) => (which.includes("setupview") ? setUp : null), querySelectorAll: () => [] };
globalThis.CSS = { escape: (s) => s };
globalThis.MutationObserver = class { observe() {} disconnect() {} };
const answers = JSON.parse(readFileSync("answers.json", "utf8"));
const bytes = [...answers.file].map((c) => c.charCodeAt(0));
globalThis.window = { __TAURI__: { core: { invoke(command) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answers.panel);
  return Promise.resolve(null);
} } } };
await import("./the-dependency-check.js");
const { panels } = await import("./a-server.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = anElement("div"); const head = sheet.appendChild(anElement("div")); const body = sheet.appendChild(anElement("div"));
const panel = panels[0];
if (panel.itIsShownOn) { await panel.itIsShownOn(answers.server, bytes); }
panel.itIsDrawn({ head, body }, answers.server);
await settle();
const told = globalThis.told.get("the-dependency-check:an-act");
const theControl = () => every(body).find((one) => one.dataset && one.dataset.box === "install-blender");
await told({ said: { server: answers.server, file: answers.file, said: answers.other } });
await settle();
const otherOffers = Boolean(theControl());
await told({ said: { server: answers.server, file: answers.file, said: answers.said, install_blender: answers.install } });
await settle();
const answer = every(body).find((one) => one.classList && one.classList.contains("ckanswer"));
const control = theControl();
if (control) control.click();
await settle();
console.log(JSON.stringify({
  otherOffers,
  answer: answer ? answer.text : null,
  control: control ? control.textContent : null,
  went: globalThis.went,
  scrolled,
}));
"#,
        ),
    ];

    /// **Several refused for one reason are said once, above their rows**, and
    /// each row keeps its own reason and its own *Try again*.
    #[test]
    fn several_refused_for_one_reason_are_said_once_and_each_row_keeps_its_retry() {
        let mut sitting = a_sitting(vec![
            a_row(b"//a/one.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//a/two.png", Kind::Image, RowState::CouldNotBeSent),
        ]);
        sitting.the_once = Some(SeveralForOneReason {
            folder: b"/ephemeral/textures/".to_vec(),
            rows: vec![0, 1],
            cleared: false,
        });
        let mut held = a_run(sitting);
        let panel = the_panel(&held, SERVER, FILE, None);
        let once = panel.the_once.expect("the once statement");
        assert_eq!(once.values[0].value.as_str(), "2");
        assert!(!once.sentence.as_str().contains('2'), "a figure travels inside the sentence");
        let rows = &panel.the_table.expect("a table").groups[0].rows;
        assert!(rows.iter().all(|row| row.action.is_some() && row.notes.iter().any(|note| note.failure.is_some())));
        the_act_is_taken(&mut held, SERVER, FILE, TheAct::ClearTheStatement, None);
        assert!(the_panel(&held, SERVER, FILE, None).the_once.is_none());
    }

    /// **A linked `.blend` found on this computer is sent, and the upload
    /// control counts it** — its fixing is wired since the 38's piece 7
    /// (`Dependency Upload & Remap` M13). Until then it owed a fixing nobody
    /// performed and was held back (step 10c's dependency wave piece 6).
    #[test]
    fn a_linked_blend_is_sent_and_the_upload_counts_it() {
        let sitting = a_sitting(vec![
            a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//lib/props.blend", Kind::Library, RowState::FoundOnYourComputer),
            a_row(b"//tex/gone.png", Kind::Image, RowState::NotFound),
        ]);
        assert_eq!(crate::the_found_files_sent::the_rows_the_upload_sends(&sitting), vec![0, 1]);
        let foot = the_panel(&a_run(sitting), SERVER, FILE, None).the_foot.expect("a foot");
        // **Since the twenty-eighth notes, note 11: a linked file to upload makes
        // the button name what is known and say it is not all** (`§ Along the
        // bottom`). It read *Upload 2 files (2.0 MB)* until then.
        assert_eq!(reads(&foot.upload), "Upload the 2 found so far (2.0 MB)");
    }

    /// **Choosing rows the way a file manager does** — `§ Acting on many
    /// rows`, decision 2: a click chooses that row alone, Cmd-click (Ctrl on
    /// Windows) adds a row or takes it away, and Shift-click chooses the range
    /// from the last row clicked, **in the order the rows are drawn**. An
    /// ignored row is not chosen. *(Until 2026-10-18 each row had a
    /// checkbox.)*
    #[test]
    fn rows_are_chosen_the_way_a_file_manager_chooses_them() {
        // In the sitting's order: found, missing, failed, ignored, missing.
        // Drawn: failed (2), missing (1, 4), to upload (0); ignored (3).
        let mut held = a_run(a_sitting(vec![
            a_row(b"//a/0.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//a/1.png", Kind::Image, RowState::NotFound),
            a_row(b"//a/2.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//a/3.png", Kind::Image, RowState::SetAside),
            a_row(b"//a/4.png", Kind::Image, RowState::NotFound),
        ]));
        let chosen = |held: &WhatTheRunHolds| -> Vec<usize> {
            held.selections.get(&keyed(SERVER, FILE)).map(|set| set.iter().copied().collect()).unwrap_or_default()
        };
        let act = |held: &mut WhatTheRunHolds, act: TheAct, row: usize| {
            assert!(the_act_is_taken(held, SERVER, FILE, act, Some(row)).is_none());
        };
        // **Shift-click with nothing chosen chooses that row alone.**
        act(&mut held, TheAct::ChooseARange, 1);
        assert_eq!(chosen(&held), vec![1]);
        act(&mut held, TheAct::ChooseARow, 4);
        assert_eq!(chosen(&held), vec![4]);
        act(&mut held, TheAct::AddOrTakeARow, 2);
        assert_eq!(chosen(&held), vec![2, 4]);
        act(&mut held, TheAct::AddOrTakeARow, 4);
        assert_eq!(chosen(&held), vec![2]);
        // **The range runs from the last row clicked**, even one just taken
        // away: from 4 down to the found row (0).
        act(&mut held, TheAct::ChooseARange, 0);
        assert_eq!(chosen(&held), vec![0, 4]);
        // **And in the drawn order** — from the failed row (2) down to the
        // found one (0) is 2, 1, 4, 0: every row, not 0 to 2.
        act(&mut held, TheAct::ChooseARow, 2);
        act(&mut held, TheAct::ChooseARange, 0);
        assert_eq!(chosen(&held), vec![0, 1, 2, 4]);
        // The anchor stays where the last plain or Cmd-click was.
        act(&mut held, TheAct::ChooseARange, 1);
        assert_eq!(chosen(&held), vec![1, 2]);
        // **A plain click chooses that row alone.**
        act(&mut held, TheAct::ChooseARow, 0);
        assert_eq!(chosen(&held), vec![0]);
        // **An ignored row is not in the list a selection is made from.**
        act(&mut held, TheAct::ChooseARow, 3);
        act(&mut held, TheAct::AddOrTakeARow, 3);
        assert_eq!(chosen(&held), vec![0]);
        // **The bar appears at two or more**, and a chosen row says so.
        assert!(the_panel(&held, SERVER, FILE, None).the_selection.is_none(), "a bar over one row");
        act(&mut held, TheAct::AddOrTakeARow, 1);
        let panel = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads(&panel.the_selection.as_ref().expect("the bar").how_many), "2 selected");
        let chosen_rows: Vec<&str> = every_row(panel.the_table.as_ref().expect("a table"))
            .into_iter()
            .filter(|row| row.chosen)
            .map(|row| row.name.as_str())
            .collect();
        assert_eq!(chosen_rows, vec!["1.png", "0.png"]);
        // **Which key adds a row is the application's to say.**
        let adds = panel.the_table.as_ref().expect("a table").adds_a_row_with.as_str().to_string();
        assert_eq!(adds, if cfg!(target_os = "macos") { "meta" } else { "ctrl" });
    }

    /// **The bar shows only the acts that apply to at least one chosen row**,
    /// and says how many are chosen apart from how many *Accept* takes —
    /// `§ Acting on many rows`.
    #[test]
    fn the_bar_shows_only_the_acts_that_apply_to_a_chosen_row() {
        let bar_over = |rows: Vec<ACheckedRow>| {
            let mut held = a_run(a_sitting(rows));
            held.selections.insert(keyed(SERVER, FILE), [0, 1].into_iter().collect());
            the_panel(&held, SERVER, FILE, None).the_selection.expect("the bar")
        };
        let plain = bar_over(vec![
            a_row(b"//a/0.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//a/1.png", Kind::Image, RowState::AlreadyOnTheMachine),
        ]);
        assert_eq!(reads(&plain.how_many), "2 selected");
        assert!(plain.accept.is_none() && plain.choose_a_folder.is_none() && plain.undo_the_guess.is_none());
        assert_eq!(plain.ignore.as_ref().map(Prose::as_str), Some(words::IGNORE));

        let mut near = a_row(b"//a/METAL.png", Kind::Image, RowState::NotFound);
        near.proposal = Some(StoredLocation::as_the_system_returned_it(b"/Users/alex/metal.png"));
        let every = bar_over(vec![near, found_by_a_shift(b"/work/x.png")]);
        assert_eq!(every.accept.as_ref().map(reads), Some("Accept 1".to_string()));
        assert!(every.choose_a_folder.is_some() && every.ignore.is_some() && every.undo_the_guess.is_some());

        let page = the_page();
        for drawn in ["if (chosen.accept)", "if (chosen.choose_a_folder)", "if (chosen.ignore)", "if (chosen.undo_the_guess)"] {
            assert!(page.contains(drawn), "the page draws an act the application did not send: {drawn}");
        }
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("it shows only the acts that apply to at least one chosen row"));
    }

    /// **A decision is saved and is never taken on the run's memory alone** —
    /// step 10c's dependency wave piece 5. *(Until then every decision answered
    /// that saving it was not built.)* The run-held acts stay whole, and the
    /// decisions go through `crate::checking_a_file::a_decision_is_taken`,
    /// whose own tests write and read them back.
    #[test]
    fn a_decision_goes_to_the_record_and_the_run_held_acts_stay_whole() {
        let mut held = a_run(a_sitting(vec![found_by_a_shift(b"/work/x.png"), a_row(b"//a/y.png", Kind::Image, RowState::NotFound)]));
        for act in [TheAct::SetAside, TheAct::Locate, TheAct::UndoTheGuess, TheAct::AddASearchFolder] {
            assert!(the_act_is_taken(&mut held, SERVER, FILE, act, Some(0)).is_none());
        }
        assert_eq!(held.sittings[&keyed(SERVER, FILE)].rows[0].state, RowState::FoundOnYourComputer);
        let working = the_working_half();
        assert!(!working.contains("SAVING_IS_NOT_BUILT"), "a decision still says saving is not built");
        assert!(working.contains("a_decision_is_taken("), "no decision reaches the record");
        // The selection is run-held and works whole.
        assert!(the_act_is_taken(&mut held, SERVER, FILE, TheAct::ChooseARow, Some(0)).is_none());
        assert!(the_act_is_taken(&mut held, SERVER, FILE, TheAct::AddOrTakeARow, Some(1)).is_none());
        assert!(the_panel(&held, SERVER, FILE, None).the_selection.is_some());
        // And a shift's rows are counted by the module's own qualifier.
        let mut sitting = a_sitting(vec![found_by_a_shift(b"/work/x.png")]);
        sitting.the_shift = Some(TheShiftInHand {
            old_root: b"/work/".to_vec(),
            new_root: b"/Users/alex/Archive/".to_vec(),
            key: ShiftKey(1),
        });
        let shift = the_panel(&a_run(sitting), SERVER, FILE, None).the_shift.expect("the shift");
        assert!(the_texts(&shift.said).contains("\"1\""));
    }

    /// **The strip is told what to say, and its title is words beside a
    /// value**; a panel opened without a file says so.
    #[test]
    fn the_strip_counts_and_a_panel_with_no_file_says_so() {
        let held = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        let panel = the_panel(&held, SERVER, FILE, None);
        assert_eq!(panel.the_strip_title.values[0].as_str(), "kitchen_v14.blend");
        // **Its reading says nothing at rest** — the Creator's ruling on
        // folding, 2026-11-28.
        assert_eq!(the_strip_reads(&panel), "");
        let none = the_panel(&held, SERVER, "", None);
        assert!(none.instead.is_some() && none.the_table.is_none());
    }

    /// **The page, under Node: a row drawn once — name, kind, one location
    /// with the file's text on hover, its notes — the summary sentence in its
    /// colours, a foot of one button, no checkbox and no column headings; and
    /// rows chosen like a file manager**: a click, Shift-click and the
    /// computer's own adding key each send their act, and **a press on a
    /// row's own button or ⋯ chooses nothing.** Skipped, and says so, where no
    /// Node is installed.
    #[test]
    fn the_page_draws_the_row_once_and_chooses_rows_like_a_file_manager() {
        let mut sitting = the_kitchen(Some(Completion::Completed));
        sitting.rows[3].proposal = Some(StoredLocation::as_the_system_returned_it(b"/Users/alex/Archive/textures/metallic.png"));
        let mut held = a_run(sitting);
        held.selections.insert(keyed(SERVER, FILE), [7, 8].into_iter().collect());
        let panel = the_panel(&held, SERVER, FILE, None);
        let answers = serde_json::json!({ "panel": panel });

        let folder = std::env::temp_dir().join(format!("smoozy-check-rows-page-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(folder.join("harness.mjs"), THE_ROWS_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        let adds = if cfg!(target_os = "macos") { "metaKey" } else { "ctrlKey" };
        assert_eq!(got["adds"], serde_json::json!(adds));
        // **The summary sentence is drawn nowhere since 2026-11-28** (`§ Tabs`,
        // the second pass after the Creator's review): its figures are on the
        // group headings and the button, its verdict the status word.
        assert_eq!(got["summary"], serde_json::json!(false));
        assert_eq!(
            got["firstRow"],
            serde_json::json!({
                "parts": ["nm mono lib", "kd", "loc", "note bad"],
                "name": "rig.blend",
                "kind": "Linked .blend",
                "hover": "//lib/rig.blend",
                "location": "The file says: //lib/"
            })
        );
        assert_eq!(got["chosenRows"], serde_json::json!(["7", "8"]));
        assert_eq!(got["foot"], serde_json::json!(["grow", "btn"]));
        assert_eq!(got["leftovers"], serde_json::json!([]), "a checkbox or a column heading is still drawn");
        assert_eq!(
            got["acts"],
            serde_json::json!([
                ["choose-a-row", 0],
                ["choose-a-range", 0],
                ["add-or-take-a-row", 0],
                ["choose-a-row", 0]
            ]),
            "a press on a row chose the wrong way, or a row's own control chose a row"
        );
        assert_eq!(got["groupsFolded"], serde_json::json!([["failed", "cside bad"], ["not-found", "cside bad"], ["uploaded-before", "cside busy"], ["found", "cside"], ["already-there", "cside ok"], ["ignored", "cside idle"]]));
    }

    /// **A folded group's rows are not chosen** — `§ Acting on many rows`,
    /// 2026-12-19 (the workflow review, item 26): a range over a folded group
    /// takes the rows either side, the whole run once it is open; folding a
    /// group lets go of the rows chosen in it, so *Ignore* reaches only the
    /// rows in view; and an anchor now folded away starts no range.
    #[test]
    fn a_folded_groups_rows_are_left_out_of_the_selection() {
        // Drawn: failed (0), missing (1, 2, 3), to upload (4, 5).
        let mut held = a_run(a_sitting(vec![
            a_row(b"//a/0.png", Kind::Image, RowState::CouldNotBeSent),
            a_row(b"//a/1.png", Kind::Image, RowState::NotFound),
            a_row(b"//a/2.png", Kind::Image, RowState::NotFound),
            a_row(b"//a/3.png", Kind::Image, RowState::NotFound),
            a_row(b"//a/4.png", Kind::Image, RowState::FoundOnYourComputer),
            a_row(b"//a/5.png", Kind::Image, RowState::FoundOnYourComputer),
        ]));
        let key = keyed(SERVER, FILE);
        let act = |held: &mut WhatTheRunHolds, act: TheAct, row: Option<usize>, folded: &[&str]| -> Vec<usize> {
            held.folded.insert(key.clone(), folded.iter().map(|one| one.to_string()).collect());
            assert!(the_act_is_taken(held, SERVER, FILE, act, row).is_none());
            held.selections[&key].iter().copied().collect()
        };
        act(&mut held, TheAct::ChooseARow, Some(0), &[]);
        assert_eq!(act(&mut held, TheAct::ChooseARange, Some(4), &["not-found"]), vec![0, 4]);
        assert_eq!(act(&mut held, TheAct::ChooseARange, Some(4), &[]), vec![0, 1, 2, 3, 4]);
        assert_eq!(act(&mut held, TheAct::LetGoOfFoldedRows, None, &["not-found", "already-there"]), vec![0, 4]);
        assert_eq!(
            reads(&the_panel(&held, SERVER, FILE, None).the_selection.expect("the bar").how_many),
            "2 selected"
        );
        assert_eq!(act(&mut held, TheAct::LetGoOfFoldedRows, None, &["failed"]), vec![4]);
        assert_eq!(act(&mut held, TheAct::ChooseARange, Some(5), &["failed"]), vec![5], "a range ran from a folded row");
    }

    /// **The page names the folded groups with a range, and lets a folded
    /// group's rows go** (the workflow review, item 26); **a message goes to
    /// the tab of its own file before any panel has answered, and one for a
    /// closed tab to nobody** (item 29). Under Node, over the desktop's own
    /// answers.
    #[test]
    fn the_page_names_its_folded_groups_and_a_message_finds_its_own_tab() {
        let mut held = a_run(the_kitchen(Some(Completion::Completed)));
        held.selections.insert(keyed(SERVER, FILE), [7, 8].into_iter().collect());
        let panel = the_panel(&held, SERVER, FILE, None);
        let group = panel
            .the_table
            .as_ref()
            .and_then(|table| table.groups.iter().find(|group| group.rows.iter().any(|row| row.chosen)))
            .map(|group| group.which.as_str().to_string())
            .expect("the chosen rows' group");
        let other = "/other/kitchen_v14.blend";
        let odd: &[u8] = b"/r/caf\xe9\xf0\x9f.blend";
        let the_odd_one = crate::surface::render_settings::the_path_as_it_is_keyed(odd);
        let answers = serde_json::json!({
            "panel": panel, "group": group, "file": FILE, "other": other, "odd": odd, "theOddOne": the_odd_one,
            "noBlender": words::NO_BLENDER_ON_THIS_SERVER,
        });
        let folder = std::env::temp_dir().join(format!("smoozy-check-folded-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        for page in ["the-dependency-check.js", "the-focus-moves.js"] {
            fs::copy(web.join(page), folder.join(page)).expect("the page");
        }
        for (name, text) in THE_CHECKS_STAND_INS {
            let text = if name == "the-failure-shape.js" {
                "export const EXPANDED = 'e'; export const A_COLLAPSED_ROW = 'c'; export function theFailureShape(said) { \
                 const one = document.createElement('div'); one.className = 'told'; one.textContent = said.sentence; return one; }"
            } else {
                text
            };
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(folder.join("harness.mjs"), THE_FOLDED_GROUPS_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "range": ["choose-a-range", 0, ["already-there", "ignored"]],
                "folding": [["let-go-of-folded-rows", null, true]],
                "openAgain": [],
                "onTheOther": false, "onItsOwn": true, "installOffered": true,
                "afterAGoodCheck": false,
                "theOddOne": true,
                "closedTab": 0,
            })
        );
    }

    /// **The scenario for [`the_page_names_its_folded_groups_and_a_message_finds_its_own_tab`]**.
    const THE_FOLDED_GROUPS_HARNESS: &str = r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
const text = (bytes) => new TextDecoder().decode(Uint8Array.from(bytes));
let acts = [], waiting = null;
const panelOf = (file) => ({ ...structuredClone(answers.panel), file });
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") {
    const answer = panelOf(text(args.file));
    return waiting ? new Promise((done) => waiting.push(() => done(answer))) : Promise.resolve(answer);
  }
  if (command === "an_act_on_the_check") acts.push(args);
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
const page = await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 12; at += 1) await new Promise((go) => setImmediate(go)); };
const draw = (server) => {
  const sheet = document.createElement("div");
  const head = sheet.appendChild(document.createElement("div"));
  const body = sheet.appendChild(document.createElement("div"));
  panels[0].itIsDrawn({ head, body }, server);
  return sheet;
};
const out = {};
let sheet = draw("one");
await page.theCheckIsShownOn("one", answers.file);
await settle();
const row = everyPiece(sheet).find((one) => one.names.has("row"));
for (const handler of row.listeners.click) handler({ preventDefault() {}, target: row, shiftKey: true });
out.range = acts.map((one) => [one.act, one.row, one.folded])[0];
acts = [];
const group = everyPiece(sheet).find((one) => one.dataset.group === answers.group);
const fold = async (open) => { group.open = open; for (const handler of group.listeners.toggle) handler({}); await settle(); };
await fold(false); await fold(false);
out.folding = acts.map((one) => [one.act, one.row, one.folded.includes(answers.group)]);
acts = [];
await fold(true);
out.openAgain = acts;

// Two checks open, neither panel answered; v14's message comes with v15 shown.
sheet = draw("two");
await settle();
waiting = [];
await page.theCheckIsOpenedOn("two", answers.file);
await page.theCheckIsOpenedOn("two", answers.other);
const tell = (file, said, install) => globalThis.told["the-dependency-check:an-act"]({ said: { server: "two", file, said, install_blender: install } });
const warned = () => everyPiece(sheet).some((one) => one.textContent.includes(answers.noBlender));
tell(answers.file, answers.noBlender, "Install Blender");
for (let at = 0; at < 4; at += 1) { waiting.splice(0).forEach((done) => done()); await settle(); }
waiting = null;
out.onTheOther = warned();
await page.theCheckIsShownOn("two", answers.other); await settle();
tell(answers.file, answers.noBlender, "Install Blender"); await settle();
out.onTheOther = out.onTheOther || warned();
panels[0].aFileIsOpenedBeside("two", answers.file); await settle();
out.onItsOwn = warned();
out.installOffered = everyPiece(sheet).some((one) => one.tagName === "BUTTON" && one.textContent === "Install Blender");
tell(answers.file, null, null); await settle();
out.afterAGoodCheck = warned();
// A name that is not text is found by what the application calls it.
await page.theCheckIsShownOn("two", answers.odd);
tell(answers.theOddOne, answers.noBlender, null); await settle();
out.theOddOne = warned();
// A file with no tab: nobody shows it.
tell("/closed/kitchen_v14.blend", answers.noBlender, null); await settle();
await page.theCheckIsShownOn("two", answers.other); await settle();
out.closedTab = everyPiece(sheet).filter((one) => one.textContent === answers.noBlender).length;
console.log(JSON.stringify(out));
"#;

    /// Draws the kitchen panel, reads its summary, its first row and its
    /// foot, then presses rows: plainly, with Shift, with the adding key, with
    /// the other key, and on the row's own ⋯ and action.
    const THE_ROWS_HARNESS: &str = r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
const acts = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answers.panel);
  if (command === "an_act_on_the_check") acts.push([args.act, args.row]);
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const out = {};
const adds = answers.panel.the_table.adds_a_row_with === "meta" ? "metaKey" : "ctrlKey";
const other = adds === "metaKey" ? "ctrlKey" : "metaKey";
out.adds = adds;
// **No summary sentence on the open panel** (`§ Tabs`, the second pass).
out.summary = everyPiece(body).some((one) => one.names.has("csum"));
const rows = everyPiece(body).filter((one) => one.names.has("row"));
const first = rows[0];
const what = first.children.find((one) => one.names.has("what"));
const loc = what.children.find((one) => one.names.has("loc"));
out.firstRow = {
  parts: what.children.map((one) => one.className),
  name: what.children[0].textContent,
  kind: what.children[1].textContent.replace(/\u00a0/g, " "),
  hover: loc.title,
  location: loc.textContent.replace(/\u00a0/g, " "),
};
out.chosenRows = rows.filter((one) => one.names.has("sel")).map((one) => one.dataset.row);
const foot = everyPiece(body).find((one) => one.names.has("cfoot"));
out.foot = foot.children.map((one) => one.className);
out.leftovers = everyPiece(sheet).filter((one) => ["cb", "rhead", "rec", "got", "fig", "cnote"].some((gone) => one.names.has(gone))).map((one) => one.className);
out.groupsFolded = everyPiece(body).filter((one) => one.tagName === "DETAILS").map((one) => [one.dataset.group, one.className]);
const press = (row, how) => { for (const handler of row.listeners.click || []) handler({ preventDefault() {}, target: how.target || row, shiftKey: false, metaKey: false, ctrlKey: false, ...how }); };
press(first, {});
press(first, { shiftKey: true });
press(first, { [adds]: true });
press(first, { [other]: true });
// A row's own controls: the press reaches the row with the control as its target.
const more = everyPiece(first).find((one) => one.tagName === "BUTTON" && one.names.has("more"));
const action = everyPiece(first).find((one) => one.tagName === "BUTTON" && one.names.has("a"));
press(first, { target: more });
press(first, { target: action });
out.acts = acts.filter((one) => one[0] !== "what-the-server-said");
console.log(JSON.stringify(out));
"#;

    /// **A failed row's reason is a plain red note, and its cross sits among
    /// the row's buttons after *Try again* and ⋯** — the *Failed* rows of
    /// `chk-sel` in the drawing. Pressing the cross clears the row's failure
    /// and chooses nothing. **A failure already cleared keeps its red note
    /// and has no cross.** *(Until 2026-10-18 the reason was the collapsed
    /// failure shape inside the notes, cross and all.)* Skipped, and says so,
    /// where no Node is installed.
    #[test]
    fn a_failed_rows_reason_is_a_red_note_and_its_cross_sits_after_try_again_and_the_dots() {
        let mut sitting = the_kitchen(Some(Completion::Completed));
        sitting.rows[0].why_it_did_not_go_up = Some(WhyItDidNotGoUp::SmoozyCouldNotRemapItsPaths);
        sitting.rows[1].its_failure_was_cleared = true;
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let answers = serde_json::json!({ "panel": panel });

        let folder = std::env::temp_dir().join(format!("smoozy-check-failed-row-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(folder.join("harness.mjs"), THE_FAILED_ROW_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got["standing"],
            serde_json::json!({
                "note": ["note bad", "Uploaded, but its file paths on the server could not be updated", 0],
                "acts": [
                    ["BUTTON", "a", "", "Retry"],
                    ["BUTTON", "more", "", "\u{22ef}"],
                    ["BUTTON", "fx", "Dismiss", "\u{d7}"]
                ]
            }),
            "a standing failure's reason is not a plain red note, or its cross is not last among the row's buttons"
        );
        assert_eq!(
            got["cleared"],
            serde_json::json!({
                "note": ["note bad", "Upload failed: permission denied", 0],
                "acts": [
                    ["BUTTON", "a", "", "Retry"],
                    ["BUTTON", "more", "", "\u{22ef}"],
                    // The cross's room, unseen and pressing nothing (UI
                    // consistency, finding 12).
                    ["SPAN", "fx held", "", "\u{d7}"]
                ]
            }),
            "a cleared failure still carries a cross"
        );
        assert_eq!(
            got["acts"],
            serde_json::json!([["clear-a-rows-failure", 0]]),
            "the cross did not clear the row's failure, or pressing it chose the row"
        );
    }

    /// Draws the kitchen with its second failure cleared, reads both failed
    /// rows' notes and buttons, then presses the first row's cross — once on
    /// the cross, once as the row sees it.
    const THE_FAILED_ROW_HARNESS: &str = r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
const acts = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answers.panel);
  if (command === "an_act_on_the_check") acts.push([args.act, args.row]);
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const rows = everyPiece(body).filter((one) => one.names.has("row"));
const read = (row) => {
  const what = row.children.find((one) => one.names.has("what"));
  const notes = what.children.filter((one) => one.names.has("note"));
  const buttons = row.children.find((one) => one.names.has("acts")).children;
  return {
    note: notes.length === 1
      ? [notes[0].className, notes[0].textContent.replace(/\u00a0/g, " "), everyPiece(notes[0]).filter((one) => one.tagName === "BUTTON" || one.tagName === "DIV").length]
      : notes.map((one) => one.className),
    acts: buttons.map((one) => [one.tagName, one.className, one.attributes["aria-label"] === one.title ? one.title.replace(/\u00a0/g, " ") : "the label and the hover differ", one.textContent.replace(/\u00a0/g, " ")]),
  };
};
const out = { standing: read(rows[0]), cleared: read(rows[1]) };
// The "Retry" and the dots carry no hover here; only the cross does.
for (const which of [out.standing, out.cleared]) for (const act of which.acts) if (act[1] !== "fx") act[2] = "";
const cross = everyPiece(rows[0]).find((one) => one.tagName === "BUTTON" && one.names.has("fx"));
if (cross) {
  cross.press();
  for (const handler of rows[0].listeners.click || []) handler({ preventDefault() {}, target: cross, shiftKey: false, metaKey: false, ctrlKey: false });
}
await settle();
out.acts = acts;
console.log(JSON.stringify(out));
"#;

    /// **The Creator's tenth notes, note 4: an upload that ends with files
    /// arrived runs the check again once, and one that was stopped or cut, or
    /// is still asking *Replace or stop*, runs none** —
    /// `Dependency Upload & Remap` G14 as widened 2026-10-17. Pictures alone
    /// are enough; a linked `.blend` still is. **And the send itself goes
    /// through this rule**, so the page's own path cannot keep the older one. It fails if the check runs
    /// again only for a linked `.blend`, or after a stopped upload.
    #[test]
    fn an_upload_with_files_arrived_checks_again_once_and_a_stopped_one_does_not() {
        use crate::the_found_files_sent::WhatTheSendCameTo;
        let checks_after = |came_to: WhatTheSendCameTo| {
            let mut checks = 0;
            the_check_runs_again_after(&came_to, || checks += 1);
            checks
        };
        let pictures_alone = WhatTheSendCameTo { published: 3, ..Default::default() };
        assert_eq!(checks_after(pictures_alone.clone()), 1, "pictures alone went up and nothing was read again");
        assert_eq!(
            checks_after(WhatTheSendCameTo { published: 2, libraries_published: 1, ..Default::default() }),
            1,
            "a linked .blend went up and nothing was read again"
        );
        assert_eq!(
            checks_after(WhatTheSendCameTo { published: 1, failed: 1, ..Default::default() }),
            1,
            "a refused file is not a stop, and one file arrived"
        );
        for (why, came_to) in [
            ("nothing arrived", WhatTheSendCameTo { already_there: 4, ..Default::default() }),
            ("nothing arrived but a refusal", WhatTheSendCameTo { failed: 2, ..Default::default() }),
            (
                "stopped or cut",
                WhatTheSendCameTo { published: 2, libraries_published: 1, did_not_finish: 1, ..Default::default() },
            ),
            ("still asking Replace or stop", WhatTheSendCameTo { asks_to_replace: Some(2), ..pictures_alone }),
            ("the lock closed it", WhatTheSendCameTo { the_lock_closed_it: true, ..Default::default() }),
        ] {
            assert_eq!(checks_after(came_to), 0, "{why}, and the check ran again");
        }

        let working = the_working_half();
        let the_send = working
            .split("fn a_send_is_asked_for<")
            .nth(1)
            .and_then(|rest| rest.split("\n}\n").next())
            .expect("the send");
        assert!(the_send.contains("the_check_runs_again_after(&came_to"), "the send does not ask the rule");
        assert!(!the_send.contains("libraries_published > 0"), "the send keeps the older rule beside it");
    }

    /// **Replace or stop, and the folder reading over a set row.**
    #[test]
    fn the_overwrite_box_is_replace_or_stop_and_widens_to_the_folder() {
        let mut held = a_run(a_sitting(vec![a_row(b"//a/x.png", Kind::Image, RowState::FoundOnYourComputer)]));
        held.overwrites.insert(
            keyed(SERVER, FILE),
            AnOverwrite {
                row: 0,
                location: b"/Users/alex/x/".to_vec(),
                jobs: Vec::new(),
                labels: Vec::new(),
                the_folder: Some(TheFolderDiffers { differ: 12, members: 340, only_on_the_server: 3 }),
            },
        );
        let asked = the_panel(&held, SERVER, FILE, None).the_overwrite.expect("the box");
        assert!(asked.live_jobs.is_none(), "no job, no live-job line");
        let folder = the_texts(&asked.the_folder.expect("the folder reading"));
        for figure in ["\"12\"", "\"340\"", "\"3\""] {
            assert!(folder.contains(figure), "{figure} is not a value of its own");
        }
        // **Replace is sent** (step 10c's dependency wave piece 6), never
        // answered on the run's memory.
        assert!(the_act_is_taken(&mut held, SERVER, FILE, TheAct::Replace, None).is_none());
        the_act_is_taken(&mut held, SERVER, FILE, TheAct::StopTheOverwrite, None);
        assert!(the_panel(&held, SERVER, FILE, None).the_overwrite.is_none());
    }

    // ── The Creator's note 5 on 0.1.8: the search folders on the check ──────

    fn a_search_over(folders: &[&[u8]]) -> TheSearchInHand {
        TheSearchInHand {
            folders: folders.iter().map(|folder| (folder.to_vec(), Some(FolderVerdict::SearchedWhole))).collect(),
            the_matches_came_from: Some(b"/Users/alex/Archive/".to_vec()),
            running: false,
            searched_at: None,
        }
    }

    /// **What the folders line said, read where it is said since 2026-11-28**
    /// (`§ Tabs`, the second pass): the folders searched and *Search folders
    /// changed since this search.* on the folders bar, and *Check again*
    /// beside the header's line. The folders line itself is gone.
    fn the_folders_line_of(panel: &TheCheck) -> AStatement {
        assert!(
            panel.the_statements.iter().all(|one| one.which.as_str() != "the-folders"),
            "a folders line is still among the statements"
        );
        let tools = panel.the_tools.as_ref().expect("the folders bar");
        let mut said = tools.searched.clone().unwrap_or_else(|| Words::plain(""));
        if tools.the_folders_changed.is_some() {
            said = said.then(words::YOUR_SEARCH_FOLDERS_CHANGED);
        }
        AStatement {
            which: Verbatim::new("the-folders"),
            said,
            its_first_sentence_is_bold: false,
            its_last_sentence_is_bold: tools.the_folders_changed.is_some(),
            the_full_paths: tools.the_full_paths.clone(),
            its_folders_open_with: tools.its_folders_open_with.clone(),
            control: panel.the_check_again.clone(),
        }
    }

    /// **The folders line names the folders searched by their last folder
    /// name, three and then how many more, each with its full path for hover**
    /// — `Design/Dependency Upload & Remap § The search folders on this panel`.
    /// Until the Creator's note 5 on 0.1.8 it said *5 folders searched.*
    #[test]
    fn the_folders_line_names_three_and_says_how_many_more_with_each_path_on_hover() {
        let five: [&[u8]; 5] = [
            b"/Users/alex/Work",
            b"/Users/alex/Libraries/Assets/",
            b"/Volumes/Archive/Textures",
            b"/Volumes/Archive/HDRI",
            b"/Volumes/Archive/2023",
        ];
        let mut sitting = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        sitting.the_search = Some(a_search_over(&five));
        sitting.the_list_it_searched = five.iter().map(|one| one.to_vec()).collect();
        let held = a_run(sitting);
        let panel = the_panel(&held, SERVER, FILE, None);
        let line = the_folders_line_of(&panel);
        assert_eq!(line.said.values(), vec!["Work", "Assets", "Textures", "2"]);
        assert_eq!(line.said.said().replace('\u{a0}', " "), "Searched , , and more.");
        let paths: Vec<&str> = line.the_full_paths.iter().map(Verbatim::as_str).collect();
        assert_eq!(paths, vec!["/Users/alex/Work", "/Users/alex/Libraries/Assets/", "/Volumes/Archive/Textures"]);
        assert!(!line.its_last_sentence_is_bold);
        assert!(!format!("{:?}", line.said).contains("folders searched"), "the line still gives a count");

        // Three or fewer are named whole, with no *more*.
        let mut sitting = a_sitting(Vec::new());
        sitting.the_search = Some(a_search_over(&five[..3]));
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let line = the_folders_line_of(&panel);
        assert_eq!(line.said.values(), vec!["Work", "Assets", "Textures"]);
        assert!(!line.said.said().replace('\u{a0}', " ").contains("more"));
    }

    /// **Each folder the line names is a link to its folder, with its full
    /// path, and *The matches came from …* is not composed** — the Creator's
    /// note 5 on the test copy (`Design/Dependency Upload & Remap § The search
    /// folders on this panel`, 2026-10-04). The search still hands in where
    /// the matches came from ([`a_search_over`] does); the line says nothing
    /// of it, and the words are gone from this file.
    #[test]
    fn each_searched_folder_is_a_link_with_its_path_and_the_matches_are_not_said() {
        let three: [&[u8]; 3] = [b"/Volumes/SAMSUNG T7/ClientWork25", b"/Users/alex/Blender", b"/Volumes/Archive/2023"];
        let mut sitting = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        sitting.the_search = Some(a_search_over(&three));
        sitting.the_list_it_searched = three.iter().map(|one| one.to_vec()).collect();
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let line = the_folders_line_of(&panel);
        assert_eq!(line.said.values(), vec!["ClientWork25", "Blender", "2023"]);
        let paths: Vec<&str> = line.the_full_paths.iter().map(Verbatim::as_str).collect();
        assert_eq!(paths, vec!["/Volumes/SAMSUNG T7/ClientWork25", "/Users/alex/Blender", "/Volumes/Archive/2023"]);
        // **The act each name hands back is a closed one**, and it is the
        // opening.
        let act = line.its_folders_open_with.as_ref().expect("the names are links");
        let parsed: TheAct = serde::Deserialize::deserialize(serde::de::value::StrDeserializer::<
            serde::de::value::Error,
        >::new(act.as_str()))
        .expect("a closed act");
        assert_eq!(parsed, TheAct::OpenASearchedFolder);
        assert!(!format!("{:?}", line.said).contains("matches"), "the line still says where the matches came from");
        assert!(!the_working_half().contains(&["THE_MATCHES", "CAME_FROM"].join("_")), "the words are still in the file");
        // *Added 2023.* names a folder with its path on hover, and is no link.
        let added = the_folder_added(&TheFolderAdded { folder: three[2].to_vec(), found: 1, still_not_found: 0 });
        assert!(added.its_folders_open_with.is_none());
    }

    /// **A folder's link opens that folder through the existing reveal's
    /// second act, and a refusal is said** — `Desktop app and delivery` K22,
    /// with the sentence `Download` H8 gives a job's files. Its place in the
    /// line is its place in the list the search used; a place with no folder
    /// opens nothing and says so. Opening one leaves *Added …* where it is.
    #[test]
    fn a_searched_folders_link_opens_that_folder_and_a_refusal_is_said() {
        let two: [&[u8]; 2] = [b"/Volumes/SAMSUNG T7/ClientWork25", b"/Users/alex/Blender"];
        let mut sitting = a_sitting(Vec::new());
        sitting.the_search = Some(a_search_over(&two));
        sitting.the_folder_added = Some(TheFolderAdded { folder: two[1].to_vec(), found: 1, still_not_found: 0 });
        let mut held = a_run(sitting);
        assert_eq!(the_searched_folder_at(&held, SERVER, FILE, Some(1)), Some(two[1].to_vec()));
        assert_eq!(the_searched_folder_at(&held, SERVER, FILE, Some(2)), None);
        assert_eq!(the_searched_folder_at(&held, SERVER, FILE, None), None);
        assert_eq!(the_searched_folder_at(&held, SERVER, "another.blend", Some(0)), None);

        let mut asked = Vec::new();
        let opened = a_searched_folder_is_opened(Some(two[0]), |path| {
            asked.push(path.to_path_buf());
            crate::reveal::Revealed::ItOpened
        });
        assert_eq!(opened, None, "an opened folder says nothing");
        assert_eq!(asked, vec![std::path::PathBuf::from("/Volumes/SAMSUNG T7/ClientWork25")]);
        let refused = a_searched_folder_is_opened(Some(two[0]), |_| crate::reveal::Revealed::ItCouldNotBeOpened);
        assert_eq!(refused, Some(Prose::new(words::COULD_NOT_OPEN_THE_FOLDER)));
        let nothing = a_searched_folder_is_opened(None, |_| panic!("nothing is asked for"));
        assert_eq!(nothing, Some(Prose::new(words::COULD_NOT_OPEN_THE_FOLDER)));

        // **The act is wired to the existing reveal**, not a second one.
        let answered = the_working_half()
            .split("async fn the_act_is_answered<")
            .nth(1)
            .and_then(|rest| rest.split("let decision = match act").nth(1))
            .expect("the act's answer");
        assert!(answered.contains("a_searched_folder_is_opened(folder.as_deref(), crate::reveal::a_folder)"));

        the_added_statement_is_let_go(&mut held, SERVER, FILE, TheAct::OpenASearchedFolder);
        assert!(held.sittings[&keyed(SERVER, FILE)].the_folder_added.is_some(), "opening a folder let *Added* go");
    }

    /// ***Check again* sits on the folders line at all times**, the existing
    /// act — on a complete check, and on one where nothing was searched.
    /// Until the Creator's note 5 on 0.1.8 it was offered only where the file
    /// could not be read.
    #[test]
    fn check_again_is_offered_on_a_complete_check() {
        let held = a_run(a_sitting(vec![a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine)]));
        let panel = the_panel(&held, SERVER, FILE, None);
        assert!(panel.the_ending.is_none());
        let line = the_folders_line_of(&panel);
        let control = line.control.as_ref().expect("Check again on the folders line");
        assert_eq!(control.label.as_str().replace('\u{a0}', " "), words::CHECK_AGAIN);
        assert!(!control.unavailable);
        // **The existing act**, and nothing new: the page hands back
        // `check-again`, which is `TheAct::CheckAgain`.
        let parsed: TheAct = serde::Deserialize::deserialize(serde::de::value::StrDeserializer::<
            serde::de::value::Error,
        >::new(control.act.as_str()))
        .expect("a closed act");
        assert_eq!(parsed, TheAct::CheckAgain);
        // With no search run, the line names nothing and still offers it.
        assert!(line.said.pieces.is_empty());
    }

    /// **A list changed in Settings since this search is said, beside *Check
    /// again*, and an unchanged one is not** — a comparison when the panel is
    /// drawn; nothing searches by itself.
    #[test]
    fn a_list_changed_in_settings_is_said_and_an_unchanged_one_is_not() {
        let mut sitting = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        sitting.the_search = Some(a_search_over(&[b"/Users/alex/Work"]));
        sitting.the_list_it_searched = vec![b"/Users/alex/Work".to_vec()];
        let held = a_run(sitting);
        let said = |list: Option<Vec<Vec<u8>>>| {
            let panel = the_panel_knowing(&held, SERVER, FILE, None, &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: list, uploading: None, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() });
            the_folders_line_of(&panel).clone()
        };
        let unchanged = said(Some(vec![b"/Users/alex/Work".to_vec()]));
        assert!(!unchanged.said.said().replace('\u{a0}', " ").contains(words::YOUR_SEARCH_FOLDERS_CHANGED));
        assert_eq!(unchanged.said.said().replace('\u{a0}', " "), "Searched .");
        let changed = said(Some(vec![b"/Users/alex/Work".to_vec(), b"/Volumes/Assets".to_vec()]));
        assert!(changed.said.said().replace('\u{a0}', " ").ends_with(words::YOUR_SEARCH_FOLDERS_CHANGED), "{}", changed.said.said().replace('\u{a0}', " "));
        assert!(changed.its_last_sentence_is_bold);
        assert!(changed.control.is_some());
        // A folder removed in Settings is a change too, and a list that would
        // not read says nothing about it.
        assert!(said(Some(Vec::new())).said.said().replace('\u{a0}', " ").contains(words::YOUR_SEARCH_FOLDERS_CHANGED));
        assert!(!said(None).said.said().replace('\u{a0}', " ").contains(words::YOUR_SEARCH_FOLDERS_CHANGED));
        // **The note's own case**: no folders when the check ran, one added in
        // Settings since — nothing was searched, and the line says the list
        // changed.
        let empty = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        let panel = the_panel_knowing(
            &empty,
            SERVER,
            FILE,
            None,
            &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: Some(vec![b"/Volumes/Assets".to_vec()]), uploading: None, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() },
        );
        assert_eq!(the_folders_line_of(&panel).said.said().replace('\u{a0}', " "), words::YOUR_SEARCH_FOLDERS_CHANGED);
        // The words are Design's own.
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(words::YOUR_SEARCH_FOLDERS_CHANGED));
    }

    #[test]
    fn a_list_reordered_in_settings_leaves_the_folders_line_unchanged() {
        let mut sitting = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        let work = b"/Users/alex/Work".to_vec();
        let assets = b"/Volumes/Assets".to_vec();
        sitting.the_search = Some(a_search_over(&[&work, &assets]));
        sitting.the_list_it_searched = vec![work.clone(), assets.clone()];

        // **On the folders bar since 2026-11-28** (`§ Tabs`, the second pass).
        let unchanged = the_tools(&sitting, Some(&[work.clone(), assets.clone()]), 1);
        let reordered = the_tools(&sitting, Some(&[assets, work.clone()]), 1);
        assert_eq!(reordered, unchanged);
        assert!(unchanged.the_folders_changed.is_none());

        let folder_replaced = the_tools(&sitting, Some(&[b"/Volumes/Other".to_vec(), work]), 1);
        assert_eq!(
            folder_replaced.the_folders_changed.as_ref().map(|said| said.as_str().replace('\u{a0}', " ")).as_deref(),
            Some(words::YOUR_SEARCH_FOLDERS_CHANGED)
        );
    }

    /// ***Add* closes the box and the panel says once what it found**: *Added
    /// Assets. 4 found, 3 still missing.*, or *Nothing more found.* — in
    /// front of the statements, the name with its full path on hover, and let
    /// go of at the user's next act. The box says what adding does in one
    /// sentence, Design's own.
    #[test]
    fn what_add_found_is_said_once_and_let_go_at_the_next_act() {
        let mut sitting = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        sitting.the_folder_added = Some(TheFolderAdded {
            folder: b"/Users/alex/Libraries/Assets".to_vec(),
            found: 4,
            still_not_found: 3,
        });
        let mut held = a_run(sitting);
        let panel = the_panel(&held, SERVER, FILE, None);
        let added = &panel.the_statements[0];
        assert_eq!(added.which.as_str(), "a-folder-added");
        assert_eq!(added.said.values(), vec!["Assets", "4", "3"]);
        assert_eq!(added.said.said().replace('\u{a0}', " "), "Added . found, still missing.");
        assert_eq!(added.the_full_paths[0].as_str(), "/Users/alex/Libraries/Assets");
        assert!(added.its_first_sentence_is_bold && added.control.is_none());

        // The other two readings.
        for ((found, still), reads) in [((0, 3), "Added . Nothing more found."), ((4, 0), "Added . found.")] {
            if let Some(one) = held.sittings.get_mut(&keyed(SERVER, FILE)).and_then(|s| s.the_folder_added.as_mut()) {
                one.found = found;
                one.still_not_found = still;
            }
            assert_eq!(the_panel(&held, SERVER, FILE, None).the_statements[0].said.said().replace('\u{a0}', " "), reads);
        }

        // **Said once**: the add itself keeps it, the next act lets it go.
        the_added_statement_is_let_go(&mut held, SERVER, FILE, TheAct::AddASearchFolder);
        assert!(the_panel(&held, SERVER, FILE, None).the_statements.iter().any(|one| one.which.as_str() == "a-folder-added"));
        the_added_statement_is_let_go(&mut held, SERVER, FILE, TheAct::ChooseARow);
        assert!(!the_panel(&held, SERVER, FILE, None).the_statements.iter().any(|one| one.which.as_str() == "a-folder-added"));

        // **The box's one sentence**, as Design writes it.
        let the_box = the_panel(&held, SERVER, FILE, None).the_folder_box;
        assert_eq!(the_box.what_adding_does, vec![Words::plain(words::IT_IS_ADDED_AND_SEARCHED)]);
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains(&format!("*{}*", words::IT_IS_ADDED_AND_SEARCHED)));
        // **Every act lets it go first**, before it is answered.
        let answered = the_working_half()
            .split("async fn the_act_is_answered<")
            .nth(1)
            .and_then(|rest| rest.split("let decision = match act").next())
            .expect("the act's answer");
        assert!(answered.contains("the_added_statement_is_let_go(&mut held, server, file, act)"));
    }

    /// **The page, under Node: *Add* closes the box, the panel says what the
    /// folder found, the folders carry their paths on hover, and *Check
    /// again* on the folders line asks for a check.** Before the Creator's
    /// note 5 on 0.1.8 the box was drawn again, empty, after *Add*, and the
    /// line said only a count (`Audits/Build/Step 10c/The Creator's notes on
    /// 0.1.8, piece 3 — what landed.md`). **Skipped, and says so, where no
    /// Node is installed.**
    #[test]
    fn add_closes_the_box_and_the_page_draws_what_it_found_and_check_again() {
        let folders: [&[u8]; 4] = [
            b"/Users/alex/Work",
            b"/Users/alex/Libraries/HDRI",
            b"/Users/alex/Libraries/Textures",
            b"/Users/alex/Old",
        ];
        let mut before = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        before.the_search = Some(a_search_over(&folders));
        before.the_list_it_searched = folders.iter().map(|one| one.to_vec()).collect();
        before.the_chosen_search_folder = Some(b"/Volumes/Archive/2023".to_vec());
        // **Settings' list as it stands**, which the box lists first.
        let before_panel = the_panel_knowing(
            &a_run(before),
            SERVER,
            FILE,
            None,
            &WhatElseIsKnown {
            the_upload_bar: None, upload_progress: Vec::new(), upload_size: None,
                the_list_in_settings: Some(folders.iter().map(|one| one.to_vec()).collect()),
                uploading: None,
                on_its_way: Vec::new(),
                a_send_is_being_counted: false,
                the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default()
            },
        );
        let mut nothing_chosen = before_panel.clone();
        nothing_chosen.the_folder_box.chosen = None;
        let mut after = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::FoundOnYourComputer)]);
        let mut five = folders.to_vec();
        five.push(b"/Volumes/Archive/2023");
        after.the_search = Some(a_search_over(&five));
        after.the_list_it_searched = five.iter().map(|one| one.to_vec()).collect();
        after.the_folder_added = Some(TheFolderAdded {
            folder: b"/Volumes/Archive/2023".to_vec(),
            found: 4,
            still_not_found: 3,
        });
        let after_panel = the_panel(&a_run(after), SERVER, FILE, None);
        let answers = serde_json::json!({ "before": before_panel, "after": after_panel, "nothing": nothing_chosen });

        let folder = std::env::temp_dir().join(format!("smoozy-check-folders-page-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(folder.join("harness.mjs"), THE_FOLDERS_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                "addWaitsForAFolder": true,
                "opened": { "box": true, "chosen": true },
                "theBox": {
                    "order": ["H3", "P", "the-search-folders", "change-them-in-settings", "choose-a-search-folder", "P", "DIV"],
                    "heading": Prose::new(words::YOUR_SEARCH_FOLDERS).as_str(),
                    "folders": [
                        "/Users/alex/Work",
                        "/Users/alex/Libraries/HDRI",
                        "/Users/alex/Libraries/Textures",
                        "/Users/alex/Old"
                    ],
                    "listLooks": "clist mono"
                },
                "changed": { "sections": ["s-fo"], "theBoxIsOpen": false },
                "afterAdd": {
                    "acts": ["add-a-search-folder"],
                    "theBoxIsDrawnAgain": false,
                    // **No bullets, and the folders on the folders bar** with
                    // *Check again* on the header's line (`§ Tabs`, the
                    // second pass, 2026-11-28).
                    "statements": [
                        "Added 2023. 4 found, 3 still missing.",
                        "Searched Work, HDRI, Textures and 2 more."
                    ],
                    "bold": ["Added"],
                    "hover": [
                        "/Volumes/Archive/2023",
                        "/Users/alex/Work",
                        "/Users/alex/Libraries/HDRI",
                        "/Users/alex/Libraries/Textures"
                    ]
                },
                "checkAgainLooks": "mini inl ckagain",
                "checkAgain": ["add-a-search-folder", "check-again"],
                // **Each folder the line names is a link drawn as the page's
                // other links, with its full path**, and *Added 2023.* is
                // not — the Creator's note 5 on the test copy.
                "links": [
                    ["ckfl", "#", "/Users/alex/Work", "Work"],
                    ["ckfl", "#", "/Users/alex/Libraries/HDRI", "HDRI"],
                    ["ckfl", "#", "/Users/alex/Libraries/Textures", "Textures"]
                ],
                "linksElsewhere": 0,
                "aFolderOpened": ["open-a-searched-folder", 1]
            })
        );
    }

    /// **The Creator's fourteenth notes, note 3, on the page: where nothing
    /// was searched, the folders line is *Check again* alone — no bullet, and
    /// the paragraph takes `alone`.** A complete check whose files were all
    /// where the `.blend` says composes the folders line with no words; the
    /// page draws it as the button and nothing before it. Where a search ran
    /// the line keeps its bullet and its words, and no `alone`. The drawing's
    /// `chk-nosearch` and `.cstate p.alone .mini`.
    ///
    /// **What it bites on**: the lone `• ` before the button (screenshot 1 of
    /// the fourteenth notes), or `alone` on a line with words. **Skipped, and
    /// says so, where no Node is installed.**
    #[test]
    fn fourteenth_notes_3_a_folders_line_with_no_words_draws_no_bullet() {
        let nothing_searched = the_panel(
            &a_run(a_sitting(vec![a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine)])),
            SERVER,
            FILE,
            None,
        );
        assert!(the_folders_line_of(&nothing_searched).said.pieces.is_empty(), "the folders line has words where nothing was searched");
        let mut searched = a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]);
        searched.the_search = Some(a_search_over(&[b"/Users/alex/Work"]));
        searched.the_list_it_searched = vec![b"/Users/alex/Work".to_vec()];
        let searched = the_panel(&a_run(searched), SERVER, FILE, None);
        let answers = serde_json::json!({ "nothing": nothing_searched, "searched": searched });

        let folder = std::env::temp_dir().join(format!("smoozy-check-lone-button-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(
            folder.join("harness.mjs"),
            r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
let stage = "nothing";
globalThis.window = { __TAURI__: { core: { invoke(command) {
  return Promise.resolve(command === "the_dependency_check_panel" ? answers[stage] : null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
const theLine = () => {
  const line = everyPiece(body).find((one) => one.dataset.statement === "the-folders");
  const again = everyPiece(head).find((one) => one.dataset.box === "check-again");
  return {
    folders: line ? line.textContent.replace(/ /g, " ") : null,
    bullets: (body.textContent.match(/•/g) || []).length,
    again: again ? { reads: again.textContent.replace(/ /g, " "), looks: again.className, onTheHeader: head.contains(again) } : null,
  };
};
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const out = { nothing: theLine() };
stage = "searched";
globalThis.told["the-dependency-check:an-act"]({ said: { server: "server", file: answers.searched.file } });
await settle();
out.searched = theLine();
console.log(JSON.stringify(out));
"#,
        )
        .expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        let check_again = Prose::new(words::CHECK_AGAIN).as_str().replace('\u{a0}', " ");
        // **Since 2026-11-28 (`§ Tabs`, the second pass) there is no folders
        // line**: the folders are named on the folders bar, *Check again*
        // sits beside the header's *Checked* line, and no single line carries
        // a bullet. Where nothing was searched, the bar names nothing.
        let again = serde_json::json!({ "reads": check_again, "looks": "mini inl ckagain", "onTheHeader": true });
        assert_eq!(
            got,
            serde_json::json!({
                "nothing": { "folders": null, "bullets": 0, "again": again },
                "searched": { "folders": "Searched Work.", "bullets": 0, "again": again },
            })
        );
        // **The drawing draws the same line, and its rule is the shipped sheet's.**
        assert!(the_mockup().contains("<option value=\"chk-nosearch\">"));
        let sheet = fs::read_to_string(web.join("the-drawing.css")).expect("the drawing's sheet");
        assert!(sheet.contains(".cstate p.alone .mini { margin-block: 0; }"));
    }

    /// **While the check's uploads run, the strip reads *Uploading 4 of 12* in
    /// place of its figures** — `Design/Dependency Upload & Remap § Where it
    /// sits`, the drawing's `dep-sending` — the two figures values, in two
    /// parts drawn side by side, which `web/a-server.js` takes. The Creator's
    /// note 6 on 0.1.8.
    #[test]
    fn the_strip_reads_uploading_while_the_checks_files_go() {
        let held = a_run(a_sitting(vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]));
        let reading = |uploading| {
            the_panel_knowing(&held, SERVER, FILE, None, &WhatElseIsKnown { the_upload_bar: None, upload_progress: Vec::new(), upload_size: None, the_list_in_settings: None, uploading, on_its_way: Vec::new(), a_send_is_being_counted: false, the_send: None, the_other_sends: Vec::new(), ..WhatElseIsKnown::default() })
                .the_strip_reading
        };
        let sending = reading(Some((4, 12)));
        let read: Vec<String> = sending
            .iter()
            .flat_map(|part| {
                std::iter::once(part.lead.as_str().to_string())
                    .chain(part.values.iter().map(|value| value.as_str().to_string()))
                    .chain(part.rest.iter().map(|rest| rest.as_str().to_string()))
            })
            .filter(|one| !one.is_empty())
            .collect();
        assert_eq!(read.join(" "), "Uploading 4 of 12");
        assert_eq!(sending[0].values[0].as_str(), "4");
        assert_eq!(sending[1].values[0].as_str(), "12");
        // **Otherwise nothing**: the summary sentence it read went with the
        // Creator's ruling on folding, 2026-11-28.
        let counting = reading(None);
        assert!(counting.is_empty());
        // **The drawing reads the same**, and the strip draws a reading in
        // parts side by side.
        assert!(the_mockup().contains("? 'Uploading 4 of 12'"));
        let server_page = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/a-server.js"))
            .expect("the panel mechanism's page");
        assert!(server_page.contains("if (Array.isArray(reading.reading)) {"), "the strip draws one part only");
        assert!(the_page().contains("reading: said.the_strip_reading.length ? said.the_strip_reading : null,"));
        // **The panel's command reads it through Transfers' own reading.**
        let command = the_working_half()
            .split("fn what_the_run_knows<")
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .expect("the command");
        assert!(command.contains("crate::surface::transfers::the_checks_uploads_and_bar_held(&moving, server, file)"));
    }

    /// The modules `web/the-dependency-check.js` imports, standing in, and a
    /// document with enough of the real one for the panel to draw into.
    /// **The Creator's seventh notes, note 2: the check opened from its strip
    /// while it was never opened over that server starts no check.** The
    /// page's registration hands `web/a-server.js` the file it is open on, and
    /// its way in from the strip is `theCheckIsShownOn` on Render Settings'
    /// file. **It fails if the strip's way in goes through
    /// `theCheckIsOpenedOn`**, which asks the server to start a check. Piece
    /// Z6. **Skipped, and says so, where no Node is installed.**
    #[test]
    fn opened_from_its_strip_the_check_starts_no_check() {
        let folder = std::env::temp_dir().join(format!("smoozy-check-from-a-strip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("harness.mjs"), THE_FROM_A_STRIP_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                // Nothing drawn yet, so not even the panel is asked for — and
                // above all no `the_check_is_started`.
                "asked": [],
                "after": [1, 2, 3]
            }),
            "the check opened from its strip asked for more than its panel"
        );
    }

    /// **The file's name in the panel's title is a link into Files** —
    /// `Design/Whole app § Panels over a server`, added 2026-10-12 (the
    /// Creator's ninth notes, note 5), drawn as the drawing's `.golink` inside
    /// the `h2` with the hover *Show in Files*.
    ///
    /// The page runs under Node over the panel this file composes. The name is
    /// a button in the title, the hover is the application's, and pressing it
    /// collapses the panel as its chevron does, hands Files **the folder and
    /// the name the application sent**, and shows Files. A panel opened with
    /// no file has no name to press. **It fails if the name is plain text
    /// again, if the press leaves the panel up, or if what Files is handed is
    /// anything but the application's two.** Skipped, and says so, where no
    /// Node is installed.
    #[test]
    fn the_files_name_in_the_title_shows_it_in_files() {
        let with_a_file = the_panel(&a_run(a_sitting(vec![])), SERVER, FILE, None);
        let there = with_a_file.show_in_files.clone().expect("the title's name has somewhere to go");
        assert_eq!(there.folder, b"/Users/alex/work/kitchen".to_vec());
        assert_eq!(there.name, b"kitchen_v14.blend".to_vec());
        let with_no_file = the_panel(&a_run(a_sitting(vec![])), SERVER, "", None);
        assert_eq!(with_no_file.show_in_files, None, "a panel with no file sends Files nowhere");
        let answers = serde_json::json!({ "file": with_a_file, "none": with_no_file });

        let folder = std::env::temp_dir().join(format!("smoozy-check-name-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        fs::write(folder.join("harness.mjs"), THE_NAME_LINK_HARNESS).expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        let bytes = |text: &str| serde_json::json!(text.as_bytes());
        assert_eq!(
            got,
            serde_json::json!({
                "withAFile": {
                    "reads": format!("{} kitchen_v14.blend", Prose::new(words::DEPENDENCIES).as_str()),
                    "link": {
                        "looks": "golink",
                        "type": "button",
                        "hover": Prose::new(crate::surface::render_settings::words::SHOW_IN_FILES).as_str(),
                        "says": "kitchen_v14.blend"
                    }
                },
                "pressed": [
                    ["collapsed", "server"],
                    ["opened-at", "server", bytes("/Users/alex/work/kitchen"), bytes("kitchen_v14.blend")],
                    ["tab", "files"]
                ],
                "withNoFile": { "link": false }
            }),
            "the file's name in the dependency check's title is not a link into Files"
        );
    }

    /// Draws the panel, reads its title and presses the name; then draws a
    /// panel opened with no file.
    const THE_NAME_LINK_HARNESS: &str = r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
let stage = "file";
globalThis.window = { __TAURI__: { core: { invoke(command) {
  return Promise.resolve(command === "the_dependency_check_panel" ? answers[stage] : null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const theTitleOn = async (server) => {
  const sheet = document.createElement("div");
  const head = sheet.appendChild(document.createElement("div"));
  sheet.appendChild(document.createElement("div"));
  panels[0].itIsDrawn({ head, body: sheet.children[1] }, server);
  await settle();
  const heading = everyPiece(head).find((one) => one.tagName === "H2");
  return { heading, link: heading ? everyPiece(heading).find((one) => one.tagName === "BUTTON") || null : null };
};
const out = {};
let { heading, link } = await theTitleOn("server");
out.withAFile = {
  reads: heading ? heading.textContent : null,
  link: link ? { looks: link.className, type: link.type, hover: link.title, says: link.textContent } : null,
};
globalThis.calls = [];
if (link) link.press();
await settle();
out.pressed = globalThis.calls;
stage = "none";
({ link } = await theTitleOn("another"));
out.withNoFile = { link: Boolean(link) };
console.log(JSON.stringify(out));
"#;

    const THE_FROM_A_STRIP_HARNESS: &str = r#"import "./document.mjs";
const asked = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  asked.push([command, (args && args.file) || null]);
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
await panels[0].itIsShownOn("S", [1, 2, 3]);
await settle();
console.log(JSON.stringify({ asked, after: panels[0].theFileItIsOn("S") }));
"#;

    const THE_CHECKS_STAND_INS: [(&str, &str); 10] = [
        (
            "a-server.js",
            "export const THE_DEPENDENCY_CHECK = 'chk'; export const FILES = 'files'; export const SET_UP = 'setupview'; export const panels = []; \
             export function aPanelIsRegistered(panel) { panels.push(panel); } \
             export function thePanelIsPutAway() {} export function thePanelIsOpenedOver() {} export function theStripReads() {} \
             export function theCurrentTabIs(tab) { (globalThis.calls ||= []).push(['tab', tab]); } \
             export function thePanelCollapsesAsItsChevronDoes(server) { (globalThis.calls ||= []).push(['collapsed', server]); }",
        ),
        (
            "files.js",
            "export function theBrowserIsOpenedAt(...args) { (globalThis.calls ||= []).push(['opened-at', ...args]); }",
        ),
        ("event-route.js", "export function whenTold(kind, handler) { (globalThis.told ||= {})[kind] = handler; }"),
        (
            "the-failure-shape.js",
            "export const EXPANDED = 'e'; export const A_COLLAPSED_ROW = 'c'; \
             export function theFailureShape() { return document.createElement('div'); }",
        ),
        ("the-machines-own-words.js", "export function theMachinesOwnWordsFor() {}"),
        ("the-underway-shape.js", "export function theMarkOnARow() { return document.createElement('span'); } export function theMarkOnALine() { return document.createElement('i'); }"),
        ("transfers.js", "export function aTransferIsAskedFor() {}"),
        (
            "settings.js",
            "export const SEARCH_FOLDERS_SECTION = 's-fo'; \
             export function theSettingsSectionIsOpened(section) { (globalThis.sections ||= []).push(section); }",
        ),
        (
            "the-value-drawn.js",
            "export function theValueIsDrawnInto(node, value) { node.textContent = value; } \
             export function theValueDrawn(value) { const node = document.createElement('span'); node.textContent = value; return node; }",
        ),
        (
            "document.mjs",
            r#"class TextPiece {
  constructor(text) { this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
}
class Piece {
  constructor(tag) {
    this.tagName = tag.toUpperCase(); this.children = []; this.own = ""; this.title = "";
    this.dataset = {}; this.hidden = false; this.type = ""; this.disabled = false;
    this.attributes = {}; this.parentNode = null; this.open = false; this.listeners = {};
    const names = new Set();
    this.names = names;
    this.classList = { add: (...more) => more.forEach((one) => names.add(one)), remove: (...more) => more.forEach((one) => names.delete(one)), contains: (one) => names.has(one) };
  }
  set className(value) { this.names.clear(); String(value).split(/\s+/).filter(Boolean).forEach((one) => this.names.add(one)); }
  get className() { return [...this.names].join(" "); }
  set textContent(value) { this.children.forEach((one) => { one.parentNode = null; }); this.children = []; this.own = String(value); }
  get textContent() { return this.own + this.children.map((one) => one.textContent).join(""); }
  appendChild(child) { if (child.parentNode) child.parentNode.removeChild(child); child.parentNode = this; this.children.push(child); return child; }
  removeChild(child) { const at = this.children.indexOf(child); if (at >= 0) this.children.splice(at, 1); child.parentNode = null; return child; }
  insertBefore(child, before) { if (child.parentNode) child.parentNode.removeChild(child); const at = this.children.indexOf(before); child.parentNode = this; this.children.splice(at < 0 ? this.children.length : at, 0, child); return child; }
  replaceChildren(...more) { this.textContent = ""; more.forEach((one) => this.appendChild(one)); }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  contains(node) { for (let at = node; at; at = at.parentNode) if (at === this) return true; return false; }
  get parentElement() { return this.parentNode; }
  get childElementCount() { return this.children.filter((one) => one instanceof Piece).length; }
  setAttribute(name, value) { this.attributes[name] = String(value); }
  addEventListener(kind, handler) { (this.listeners[kind] ||= []).push(handler); }
  press() { for (const handler of this.listeners.click || []) handler({ preventDefault() {}, target: this }); }
  focus() { document.activeElement = this; }
  closest(selector) { for (let at = this; at; at = at.parentNode) if (selector === "[hidden]" && at.hidden) return at; return null; }
  querySelectorAll(selector) { const name = selector.startsWith(".") ? selector.slice(1) : null; return name ? everyPiece(this).filter((one) => one !== this && one.names.has(name)) : []; }
  querySelector(selector) {
    const box = /^\[data-box="(.*)"\]$/.exec(selector);
    if (box) return everyPiece(this).find((one) => one !== this && one.dataset.box === box[1]) || null;
    if (selector.startsWith(".")) return this.querySelectorAll(selector)[0] || null;
    return everyPiece(this).find((one) => one !== this && one.tagName === selector.toUpperCase()) || null;
  }
}
export function everyPiece(root, found = []) {
  if (!(root instanceof Piece)) return found;
  found.push(root);
  root.children.forEach((one) => everyPiece(one, found));
  return found;
}
globalThis.document = { createElement: (tag) => new Piece(tag), createElementNS: (_, tag) => new Piece(tag), createTextNode: (text) => new TextPiece(text), activeElement: null };
"#,
        ),
    ];

    /// **Opens the box, presses *Add*, and reads what the panel draws after
    /// the application's answer** — the act's event delivered as the
    /// application posts it, the panel asked again.
    const THE_FOLDERS_HARNESS: &str = r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
let stage = "nothing";
const acts = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answers[stage]);
  if (command === "an_act_on_the_check") {
    acts.push(args.act);
    globalThis.lastAct = [args.act, args.row];
    if (args.act === "add-a-search-folder") stage = "after";
    setImmediate(() => globalThis.told["the-dependency-check:an-act"]({ said: { server: args.server, file: answers[stage].file } }));
  }
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const withBox = (box) => everyPiece(sheet).find((one) => one.dataset.box === box);
withBox("search-folders").press();
await settle();
const out = { addWaitsForAFolder: withBox("add-a-search-folder").disabled };
withBox("cancel-the-folder").press();
stage = "before";
globalThis.told["the-dependency-check:an-act"]({ said: { server: "server", file: answers.before.file } });
await settle();
withBox("search-folders").press();
await settle();
out.opened = { box: Boolean(withBox("search-folders-box")), chosen: withBox("search-folders-box").textContent.includes("/Volumes/Archive/2023") };
{
  // **Settings' folders first, above Choose a folder…** — the Creator's note 7.
  const box = withBox("search-folders-box");
  const inner = box.children[0];
  const list = withBox("the-search-folders");
  out.theBox = {
    order: inner.children.map((one) => one.dataset.box || (one.children[0] && one.children[0].dataset.box) || one.tagName),
    heading: inner.children[1].textContent,
    folders: list ? list.children.map((one) => one.textContent) : [],
    listLooks: list ? list.className : null,
  };
  withBox("change-them-in-settings").press();
  await settle();
  out.changed = { sections: globalThis.sections || [], theBoxIsOpen: Boolean(withBox("search-folders-box")) };
  withBox("search-folders").press();
  await settle();
}
withBox("add-a-search-folder").press();
await settle();
const lines = everyPiece(body).filter((one) => one.dataset.statement);
out.afterAdd = {
  acts: acts.slice(),
  theBoxIsDrawnAgain: Boolean(withBox("search-folders-box")),
  statements: lines.map((one) => one.textContent.replace(/ /g, " ")),
  bold: lines.flatMap((one) => everyPiece(one).filter((piece) => piece.tagName === "B" && !piece.names.has("mono")).map((piece) => piece.textContent)),
  hover: lines.flatMap((one) => everyPiece(one).filter((piece) => piece.title).map((piece) => piece.title)),
};
out.checkAgainLooks = withBox("check-again").className;
withBox("check-again").press();
await settle();
out.checkAgain = acts.slice();
{
  // **The folders line's names are links; pressing one asks for that folder
  // by its place in the line** — the Creator's note 5 on the test copy.
  const line = everyPiece(body).find((one) => one.dataset.statement === "the-folders");
  const links = everyPiece(line).filter((one) => one.tagName === "A");
  out.links = links.map((one) => [one.className, one.href, one.title, one.textContent]);
  out.linksElsewhere = everyPiece(body).filter((one) => one.tagName === "A" && !line.contains(one)).length;
  links[1].press();
  await settle();
  out.aFolderOpened = globalThis.lastAct;
}
console.log(JSON.stringify(out));
"#;

    #[test]
    fn no_shared_shape_is_rebuilt_here() {
        let page = the_page();
        for prefix in ["qfail", "svfail", "tffail", "rdfail", "cbad", "ckdot"] {
            assert!(!page.contains(&format!("\"{prefix}")), "the page writes {prefix}");
        }
        for exported in ["theFailureShape", "theMarkOnALine", "theMachinesOwnWordsFor", "theStripReads"] {
            assert!(page.contains(exported), "the page does not call {exported}");
        }
        // A box over the panel is a dialog, which is what piece 5's Escape
        // steps aside for.
        assert!(page.matches("setAttribute(\"role\", \"dialog\")").count() >= 3);
    }

    /// **The one place this panel reaches the diary is M32's second limb, it
    /// passes the composer's own sentence, and it raises no record.** The
    /// endings and the once statement are drawn in the one shape, a row's
    /// reason is a red note with its cross among the row's buttons, and none
    /// raises one. *(Until the Verdict's upstream must-do this asserted the panel never
    /// reached the capture at all.)*
    #[test]
    fn the_diary_is_reached_once_and_with_the_composers_own_sentence() {
        let working = the_working_half();
        assert_eq!(working.matches("WhoseSentenceItIs::TheComposersOwn(").count(), 1);
        assert!(!working.contains("AStandInThePlumbingComposed"));
        assert_eq!(working.matches("the_diary_is_handed_a_sentence_with_no_record(").count(), 1);
        assert!(!working.contains("failure_records::raise"));
    }

    #[test]
    fn the_page_never_measures_itself_against_the_window() {
        let page = the_page();
        for reached in ["axlocked", "titlebar", "getBoundingClientRect", "window.inner", "documentElement"] {
            assert!(!page.contains(reached), "the page reaches for {reached}");
        }
    }

    #[test]
    fn every_handler_reads_the_deliverys_said_and_never_the_delivery() {
        let page = the_page();
        for (at, _) in page.match_indices("whenTold(") {
            let line = page[at..].lines().next().unwrap_or_default();
            assert!(line.contains("(delivery)"), "{line}");
        }
    }

    #[test]
    fn nothing_here_repeats_on_a_timer() {
        let page = the_page();
        for started in ["setInterval", "setTimeout", "requestAnimationFrame"] {
            assert!(!page.contains(started), "the page starts {started}");
        }
    }

    /// **No markup and no inline style** (H33). **One thing is let through,
    /// since round 5 on the 0.4.0 test copy (note 5)**: the room of the rows
    /// not drawn is a value of the page's own style rule, `--cpad-h`, set
    /// through the stylesheet's own object as Files, the panes, Servers and
    /// Render Settings set theirs. H33's policy refuses a style written into
    /// the markup, and this writes none.
    ///
    /// **Two more from 2026-12-05, by the same route and for the same
    /// reason**: a row's menu stands beside its three dots, inside the panel
    /// (the Creator's note 12 of 2026-12-04, as the drawing draws it), so its
    /// place is two values of the page's own rule, `--ck-menu-x` and
    /// `--ck-menu-y`. Until then the menu was a sheet over the whole panel and
    /// had no place to set.
    ///
    /// **One more from 2026-12-17, the same way** (the UI review, UI_D2): the
    /// list behind *N more* is held to the room under the tabs,
    /// `--tablist-max-h`, so it scrolls inside the sheet.
    #[test]
    fn the_page_writes_no_markup_and_no_inline_style() {
        let page: String = the_page()
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
            .replace("pad.style.setProperty(\"--cpad-h\",", "")
            .replace("menu.style.setProperty(\"--ck-menu-x\",", "")
            .replace("menu.style.setProperty(\"--ck-menu-y\",", "")
            .replace("list.style.setProperty(\"--tablist-max-h\",", "");
        for forbidden in ["innerHTML", "outerHTML", "insertAdjacentHTML", ".style.", "setAttribute(\"style\""] {
            assert!(!page.contains(forbidden), "the page writes {forbidden}");
        }
    }

    /// **The record is reached only through its keepers.** A sitting's
    /// findings, a decision and a standing are written by
    /// `crate::checking_a_file` through `crate::record::dependency_records`;
    /// this file lends it a connection and reads the server rows and the
    /// request records through their own keepers, and **writes no statement of
    /// its own**. The selection, the search's per-folder outcome and an ending
    /// stay run-held. **The server's name is read through `File Browser`'s
    /// surface reader** (must-do 5).
    #[test]
    fn the_record_is_reached_only_through_its_keepers() {
        let source = the_working_half();
        for reached in ["schema::", "migrations::", "INSERT ", "UPDATE ", "DELETE ", "suppressed_warnings", "prepare("] {
            assert!(!source.contains(reached), "this piece reaches the record at {reached}");
        }
    }

    /// **The temporary seeding used to photograph the nine states is gone.**
    #[test]
    fn nothing_seeded_is_left() {
        let mark = ["WAT", "CH"].concat();
        let seed = ["watch", "_seed"].concat();
        assert!(!the_working_half().contains(&mark) && !the_working_half().contains(&seed));
        assert!(!the_page().contains(&mark) && !the_page().contains(&seed));
        assert!(!include_str!("mod.rs").contains(&seed));
    }

    // ── Step 10c's twelfth-pass fix piece 6 ─────────────────────────────────

    fn a_blender_list(versions: &[(u32, u32, u32)]) -> smoozy_render_settings::acting::versions::TheVersionListAsk {
        smoozy_render_settings::acting::versions::TheVersionListAsk::Answered(
            smoozy_render_settings::version::TheListThisPageAsksFor {
                entries: versions
                    .iter()
                    .map(|(major, minor, patch)| smoozy_server_setup::search::ACandidate {
                        path: format!("/home/ubuntu/blender-{major}.{minor}.{patch}/blender"),
                        answered: Some(Version { major: *major, minor: *minor, patch: *patch }),
                    })
                    .collect(),
                answer: smoozy_server_setup::search::WhatTheAnswerSays {
                    the_search_is_by_name: false,
                    folders_refused: 0,
                    did_not_answer: Vec::new(),
                },
                at: std::time::SystemTime::now(),
            },
        )
    }

    fn a_page_holding(
        list: Option<smoozy_render_settings::acting::versions::TheVersionListAsk>,
    ) -> Mutex<crate::surface::render_settings::WhatTheRunHolds> {
        let mut page = crate::surface::render_settings::WhatTheRunHolds::default();
        if let Some(list) = list {
            crate::surface::render_settings::the_version_list_came_back(&mut page, SERVER, list);
        }
        Mutex::new(page)
    }

    fn never_asked() -> smoozy_render_settings::acting::versions::TheVersionListAsk {
        panic!("the list was asked for while the page held one")
    }

    /// **`Dependency Upload & Remap` G2, with `Render Settings` B2a,
    /// `Render Settings` B5 and `Render Settings` B5a: a check with no Blender
    /// resolved says why, in the render settings
    /// panel's own words, and *This server has no Blender.* stays for a server
    /// that has none.** The twelfth pass on Hyperstack read *This server has no
    /// Blender.* with 5.2.2 and 4.5.14 on the machine.
    #[test]
    fn a_check_with_no_blender_resolved_says_why_in_the_render_settings_words() {
        let said = |list| {
            the_blender_the_check_reads_with(&a_page_holding(Some(list)), SERVER, FILE, never_asked, || None)
        };
        assert_eq!(
            said(a_blender_list(&[(4, 5, 14), (5, 2, 2)])),
            Err(NoBlenderToReadWith::Said(words::NOTHING_TO_MATCH_ON)),
            "a server with Blenders, and a file with nothing to match on"
        );
        assert_eq!(
            said(a_blender_list(&[(4, 2, 0)])),
            Err(NoBlenderToReadWith::Said(words::SMOOZY_DOES_NOT_CHOOSE_BELOW_THE_FLOOR))
        );
        assert_eq!(
            said(a_blender_list(&[])),
            Err(NoBlenderToReadWith::Said(words::NO_BLENDER_ON_THIS_SERVER))
        );
        // **Each is the render settings panel's own sentence**, not a fresh one.
        assert_eq!(words::NOTHING_TO_MATCH_ON, crate::surface::render_settings::words::NOTHING_TO_MATCH_ON);
    }

    /// **`Render Settings` B5 as added 2026-11-11: a check on a server whose
    /// disk reads full, with no build answering, says the disk is full** —
    /// the render settings panel's sentence — **and never *This server has no
    /// Blender.***, which would offer *Install Blender…* on a server that has
    /// one. The build runner's ruling 3 of that date.
    /// **Sol's second and third points on the full disk.** A check that asks
    /// for the list itself lands what its own search read of the disk with
    /// it; and a check started over a list the page already holds says the
    /// disk is full too — *as first built that second route said* This
    /// server has no Blender*, with* Install Blender… *beside it.*
    #[test]
    fn both_of_the_checks_routes_say_a_full_disk() {
        let page = a_page_holding(None);
        assert_eq!(
            the_blender_the_check_reads_with(&page, SERVER, FILE, || (a_blender_list(&[]), true), || None),
            Err(NoBlenderToReadWith::Said("The server’s disk is full.")),
            "the check's own search read the disk full"
        );
        let held = page.lock().unwrap();
        assert!(held.the_disk_reads_full_on.contains(SERVER));
        let resolution = crate::surface::render_settings::the_version_resolved(&held, SERVER, FILE);
        assert_eq!(
            the_blender_resolved_on(&held, SERVER, &resolution),
            Err(NoBlenderToReadWith::Said("The server’s disk is full.")),
            "the route over a list the page already holds"
        );
    }

    #[test]
    fn a_check_on_a_full_disk_says_the_disk_is_full() {
        let page = a_page_holding(Some(a_blender_list(&[])));
        page.lock().unwrap().the_disk_reads_full_on.insert(SERVER.to_string());
        assert_eq!(
            the_blender_the_check_reads_with(&page, SERVER, FILE, never_asked, || None),
            Err(NoBlenderToReadWith::Said("The server’s disk is full."))
        );
    }

    /// **`Render Settings` B2a: *a fresh … list* — the check asks for the
    /// server's Blenders where no page has**, rather than saying the server has
    /// none. A check started from Files, with the render settings never opened
    /// on that server, holds no list.
    #[test]
    fn a_check_with_no_list_in_hand_asks_the_server_for_one() {
        let page = a_page_holding(None);
        let mut asked = 0;
        let came_to = the_blender_the_check_reads_with(
            &page,
            SERVER,
            FILE,
            || {
                asked += 1;
                a_blender_list(&[(4, 5, 14), (5, 2, 2)])
            },
            || None,
        );
        assert_eq!(asked, 1, "the server was not asked for its Blenders");
        assert_eq!(came_to, Err(NoBlenderToReadWith::Said(words::NOTHING_TO_MATCH_ON)));
        assert!(
            page.lock().expect("the page").version_lists.contains_key(SERVER),
            "the list the check asked for is not held for the page"
        );
        // A server that could not be asked is the check's own first ending,
        // never *This server has no Blender.*
        let came_to = the_blender_the_check_reads_with(
            &a_page_holding(None),
            SERVER,
            FILE,
            || smoozy_render_settings::acting::versions::TheVersionListAsk::TheMachineCouldNotBeAsked,
            || None,
        );
        assert_eq!(came_to, Err(NoBlenderToReadWith::TheServerCouldNotBeAsked));
    }

    /// **`Dependency Upload & Remap` K5 with E1-3: a check on a file Smoozy
    /// has no record of the origin of says so at the top, once, and draws its
    /// rows as always.** The twelfth pass checked a file uploaded before its
    /// server was set up and read 58 rows of *Not found* with no reason given.
    #[test]
    fn a_check_of_a_file_with_no_known_origin_says_k5s_limit_at_the_top_once() {
        use crate::checking_a_file::TheSittingIsOf;
        use smoozy_dependencies::bytes::MachineLocation;
        use smoozy_dependencies::record::MachineKey;
        const THE_LINE: &str = "no-record-of-where-it-came-from";
        let installation = Identity::issue(IdentityKind::Installation).expect("an installation");
        let of = |holding| TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(b"/home/ubuntu/battle.blend".to_vec()),
            holding,
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), installation.clone()),
            layout: None,
        };
        let a_sitting_holding = |holding| {
            let mut sitting = a_sitting(vec![
                a_row(b"//textures/rock.png", Kind::Image, RowState::NotFound),
                a_row(b"//textures/moss.png", Kind::Image, RowState::NotFound),
            ]);
            sitting.the_search = Some(TheSearchInHand {
                folders: vec![(b"/Users/alex/Assets".to_vec(), None)],
                the_matches_came_from: None,
                running: false,
                searched_at: None,
            });
            sitting.of = Some(of(holding));
            sitting
        };
        let panel = the_panel(
            &a_run(a_sitting_holding(HoldingFile::OnTheMachineWithNoKnownLocalOrigin {
                machine: MachineKey::of(an_identity(SERVER), installation.clone()),
                location: MachineLocation::composed(b"/home/ubuntu/battle.blend".to_vec()),
            })),
            SERVER,
            FILE,
            None,
        );
        // **Said once, in *Notes* since round 5 on the 0.4.0 test copy** (the
        // Creator's ruling 6).
        let notes = panel.the_notes.as_ref().expect("notes");
        assert_eq!(
            notes.lines.iter().filter(|one| one.which.as_str() == THE_LINE).count(),
            1,
            "K5's limit is not said once"
        );
        assert_eq!(notes.lines[0].which.as_str(), THE_LINE, "K5's limit is not its first line");
        assert_eq!(notes.lines[0].said, Words::plain(words::NO_RECORD_OF_WHERE_IT_CAME_FROM));
        let rows: usize = panel.the_table.expect("the rows").groups.iter().map(|group| group.rows.len()).sum();
        assert_eq!(rows, 2, "the rows are not drawn as always");

        // A file whose origin on this computer is known carries no such line.
        let panel = the_panel(
            &a_run(a_sitting_holding(HoldingFile::OnTheUsersComputer(
                StoredLocation::as_the_system_returned_it(FILE.as_bytes()),
            ))),
            SERVER,
            FILE,
            None,
        );
        assert!(!panel.the_notes.iter().flat_map(|notes| notes.lines.iter()).any(|one| one.which.as_str() == THE_LINE));
    }

    // ── Step 10c's twelfth-pass fix piece 6b ────────────────────────────────

    /// **`Render Settings` B2's one source, read where no page handed it.** A
    /// check started from Files holds no saved-with version, and until piece
    /// 6b nothing read one, so a check with no Blender picked said *This file
    /// does not say which Blender saved it* of every file. **The reading lands
    /// where the page keeps its own**, so the check and the page resolve alike.
    #[test]
    fn a_check_with_no_saved_with_version_held_reads_it_and_matches_without_a_pick() {
        let page = a_page_holding(Some(a_blender_list(&[(4, 5, 14), (5, 2, 2)])));
        let mut read = 0;
        let came_to = the_blender_the_check_reads_with(&page, SERVER, FILE, never_asked, || {
            read += 1;
            Some("5.2".to_string())
        });
        assert_eq!(read, 1, "the file's saved-with version was not read");
        let with = came_to.expect("a Blender resolved with no pick");
        assert_eq!((with.version.major, with.version.minor, with.version.patch), (5, 2, 2));
        assert!(
            matches!(
                crate::surface::render_settings::the_version_resolved(&page.lock().expect("the page"), SERVER, FILE),
                smoozy_render_settings::version::Resolution::Automatic { .. }
            ),
            "the version the check read is not held for the page"
        );
        // **A blank reading is the file not saying**, in the page's own words.
        let came_to =
            the_blender_the_check_reads_with(&a_page_holding(Some(a_blender_list(&[(5, 2, 2)]))), SERVER, FILE, never_asked, || None);
        assert_eq!(came_to, Err(NoBlenderToReadWith::Said(words::NOTHING_TO_MATCH_ON)));
    }

    /// **E1-3's line and the code agree, and the Design document holds the
    /// same words** (`Dependency Upload & Remap` K5; `Dependency Upload & Remap` F3;
    /// `Dependency Upload & Remap` F27). The line said
    /// relative paths are looked for only on the server; the check does not
    /// search the server for one, and the search of the user's search folders finds it by name.
    #[test]
    fn k5s_line_says_where_relative_paths_are_looked_for_and_the_design_says_the_same() {
        assert!(
            words::NO_RECORD_OF_WHERE_IT_CAME_FROM.contains("your search folders were searched"),
            "{}",
            words::NO_RECORD_OF_WHERE_IT_CAME_FROM
        );
        assert!(!words::NO_RECORD_OF_WHERE_IT_CAME_FROM.contains("on the server,"));
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(
            design.contains(&format!("*{}*", words::NO_RECORD_OF_WHERE_IT_CAME_FROM)),
            "the Design document's line and the code's differ"
        );
    }

    // ── The twenty-eighth notes' piece 6: notes 8, 13, 14 and 15 ───────────

    /// **The kitchen the pictures are drawn from, as a sitting**, with what
    /// it is of where the scene note is asked about.
    fn the_picture_kitchen() -> ASitting {
        the_picture_scenes()
            .into_iter()
            .find(|(name, _)| *name == "kitchen")
            .map(|(_, sitting)| sitting)
            .expect("the kitchen scene")
    }

    #[test]
    fn rough_040_each_summary_group_has_its_file_count_and_known_size() {
        let text = the_summary_reads(&the_panel(&a_run(the_kitchen(Some(Completion::Completed))), SERVER, FILE, None));
        assert!(text.contains("1 file already on the server, 128 MB"), "{text}");
        assert!(text.contains("2 failed, "), "{text}");
    }

    fn a_group<'a>(panel: &'a TheCheck, which: &str) -> Option<&'a AGroup> {
        panel.the_table.as_ref().expect("a table").groups.iter().find(|group| group.which.as_str() == which)
    }

    /// **Note 8: *To upload* carries an up arrow in the heading's own ink, and
    /// no other group does** — `Design/Dependency Upload & Remap § The seven
    /// states`. Not green: the group keeps no colour. The drawing's two *To
    /// upload* headings carry the same arrow.
    #[test]
    fn twenty_eighth_8_to_upload_carries_an_up_arrow_in_its_own_ink() {
        let panel = the_panel(&a_run(the_kitchen(Some(Completion::Completed))), SERVER, FILE, None);
        let groups = &panel.the_table.as_ref().expect("a table").groups;
        assert!(groups.len() > 3);
        for group in groups {
            let to_upload = group.which.as_str() == "found";
            assert_eq!(group.marked_with_an_up_arrow, to_upload, "{}", group.which.as_str());
            if to_upload {
                assert_eq!(group.colour.as_str(), "", "To upload took a colour");
            }
        }
        let drawing = the_mockup();
        assert_eq!(
            drawing.matches("<div class=\"cgrp\"><svg class=\"cup\" aria-hidden=\"true\"><use href=\"#i-up\"></use></svg>To upload").count(),
            // Three from 2026-11-09: the twenty-eighth notes' piece 11 drew a
            // third, kitchen.blend's, in `chk-linked` and `chk-sending`.
            3,
            "the drawing's To upload headings do not carry the arrow"
        );
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("***To upload* carries an up arrow instead of a dot**"));
    }

    /// **Note 14: rows no scene uses are folded, left out of the upload and
    /// counted apart** — `Specs/Dependency Upload & Remap` *Checking a file*,
    /// `Dependency Upload & Remap` A9, `Design/Dependency Upload & Remap §
    /// How the rows are grouped and sorted`. A missing one is not counted
    /// red; the summary says how many were left out; the button and a press
    /// send only the rest; a row there is not chosen with a click; and each
    /// row's one action is *Include*, the heading's *Include all*.
    #[test]
    fn twenty_eighth_14_rows_no_scene_uses_are_folded_left_out_and_counted_apart() {
        let mut held = a_run(the_picture_kitchen());
        let panel = the_panel(&held, SERVER, FILE, None);
        let order: Vec<&str> =
            panel.the_table.as_ref().expect("a table").groups.iter().map(|group| group.which.as_str()).collect();
        assert_eq!(order, vec!["not-found", "found", "already-there", "not-used"]);
        let fold = a_group(&panel, "not-used").expect("the fold");
        assert_eq!(fold.heading.as_str().replace('\u{a0}', " "), "Not used by any scene");
        assert!(fold.folded, "the fold is open");
        assert_eq!(fold.colour.as_str(), "idle", "the fold is not Ignored's grey");
        assert_eq!(reads(&fold.how_many), "3 · 15 MB");
        assert_eq!(fold.include_all.as_ref().map(|said| said.as_str().replace('\u{a0}', " ")), Some("Include all".to_string()));
        let names: Vec<&str> = fold.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, vec!["backup_plate.exr", "old_reference.jpg", "test_grid.png"]);
        for row in &fold.rows {
            assert_eq!(row.action.as_ref().map(|action| action.act.as_str()), Some("include"), "{}", row.name.as_str());
            assert_eq!(row.action.as_ref().map(|action| action.label.as_str()), Some("Include"));
            assert!(!row.choosable, "a folded row is in the list a selection is made from");
            assert!(row.notes.iter().any(|note| reads(&note.said) == words::NO_SCENE_USES_IT));
        }
        // **A missing one there keeps *Locate…* behind ⋯.**
        assert!(fold.rows[0].more_items.iter().any(|item| item.act.as_str() == "locate"));
        assert_eq!(
            the_summary_reads(&panel),
            "1 missing · 2 files to upload, 106 MB · 1 file already on the server, 128 MB. 3 not used by any scene, at least 15 MB, not uploaded."
        );
        assert_eq!(the_strip_reads(&panel), "", "the strip says no summary since the Creator's ruling on folding");
        assert_eq!(reads(&panel.the_foot.as_ref().expect("a foot").upload), "Upload 2 files (106 MB)");
        let sitting = &held.sittings[&keyed(SERVER, FILE)];
        let sent: Vec<&str> = crate::the_found_files_sent::the_rows_the_upload_sends(sitting)
            .into_iter()
            .map(|at| std::str::from_utf8(sitting.rows[at].row.ordering_key().as_bytes()).unwrap())
            .collect();
        assert_eq!(sent, vec!["//textures/floor_tile.png", "//textures/wood_oak.png"]);
        // **Not chosen with a click.**
        let left_out: Vec<usize> = the_rows_left_out(sitting).into_iter().collect();
        assert_eq!(left_out.len(), 3);
        the_act_is_taken(&mut held, SERVER, FILE, TheAct::ChooseARow, Some(left_out[0]));
        assert!(held.selections.get(&keyed(SERVER, FILE)).is_none_or(BTreeSet::is_empty), "a folded row was chosen");

        // **With nothing else open, a missing file no scene uses does not stop
        // *Nothing is missing*.**
        let mut gone = a_row(b"//plates/gone.exr", Kind::Image, RowState::NotFound);
        gone.scenes = Attribution::Established(Vec::new());
        let panel = the_panel(&a_run(a_sitting(vec![a_row(b"//a/found.png", Kind::Image, RowState::FoundOnYourComputer), gone])), SERVER, FILE, None);
        assert_eq!(the_summary_reads(&panel), "Nothing is missing. 1 file to upload, 1.0 MB. 1 not used by any scene, not uploaded.");

        // **The plan's own words.**
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*Nothing is missing. 2 files to upload, 90 MB. 14 not used by any scene, not uploaded.*"));
        assert!(design.contains("*● Not used by any scene 14 · 340 MB*"));
        let spec = include_str!("../../../../Preparation/Specs/Dependency Upload & Remap.md");
        assert!(spec.contains("left out of the upload until the user includes them"));
        assert!(spec.contains("**The cost, accepted:**"));
        let drawing = the_mockup();
        assert!(drawing.contains("<span>Not used by any scene</span><span class=\"k\">1 &#183; 3&#160;MB</span><span class=\"grow\"></span><button type=\"button\" class=\"lnk\">Include all</button>"));
    }

    /// **Note 14: an included row goes back to its own group, says so, and
    /// uploads** — `Dependency Upload & Remap` K4's included mark.
    #[test]
    fn twenty_eighth_14_an_included_row_returns_to_its_group_and_says_so() {
        let mut sitting = the_picture_kitchen();
        let at = sitting
            .rows
            .iter()
            .position(|one| one.row.ordering_key().as_bytes() == b"//textures/test_grid.png")
            .expect("the grid");
        for answer in &mut sitting.rows[at].answers {
            answer.included = true;
        }
        let held = a_run(sitting);
        let panel = the_panel(&held, SERVER, FILE, None);
        let to_upload = a_group(&panel, "found").expect("To upload");
        let grid = to_upload.rows.iter().find(|row| row.name.as_str() == "test_grid.png").expect("the grid is under To upload");
        let notes: Vec<String> = grid.notes.iter().map(|note| reads(&note.said)).collect();
        assert_eq!(notes, vec!["Not used by any scene.".to_string(), "You included this.".to_string()]);
        assert!(grid.action.is_none(), "an included row shows an action");
        assert_eq!(reads(&a_group(&panel, "not-used").expect("the fold").how_many), "2 · 3.0 MB");
        assert_eq!(reads(&panel.the_foot.as_ref().expect("a foot").upload), "Upload 3 files (118 MB)");
        assert!(the_summary_reads(&panel).contains("2 not used by any scene,") && the_summary_reads(&panel).ends_with("not uploaded."));
    }

    /// **Note 14, the builder's ruling: only rows of the file being checked
    /// carry the note or are left out.** A row inside a linked `.blend` was
    /// read in that file, whose scenes are not the job's.
    #[test]
    fn twenty_eighth_14_a_row_inside_a_linked_file_is_never_left_out() {
        use crate::checking_a_file::TheSittingIsOf;
        use smoozy_dependencies::record::MachineKey;
        let mut inside = a_row_found_at(b"//tex/wall.png", Kind::Image, b"/Users/alex/lib/tex/wall.png", HowResolved::TheRecordedLocationItself);
        inside.holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(b"/Users/alex/lib/props.blend"));
        inside.scenes = Attribution::Established(Vec::new());
        let mut ours = a_row_found_at(b"//tex/old.png", Kind::Image, b"/Users/alex/work/kitchen/tex/old.png", HowResolved::TheRecordedLocationItself);
        ours.scenes = Attribution::Established(Vec::new());
        let mut sitting = a_sitting(vec![inside, ours]);
        sitting.of = Some(TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(b"/ephemeral/smoozy/jobs/kitchen_v14.blend".to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: None,
        });
        assert_eq!(the_rows_left_out(&sitting).into_iter().collect::<Vec<_>>(), vec![1]);
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let wall = every_row(panel.the_table.as_ref().expect("a table"))
            .into_iter()
            .find(|row| row.name.as_str() == "wall.png")
            .expect("the wall")
            .clone();
        assert!(wall.notes.iter().all(|note| reads(&note.said) != words::NO_SCENE_USES_IT), "a linked file's row says no scene uses it");
        assert_eq!(a_group(&panel, "found").expect("To upload").rows.len(), 1);
    }

    /// **Note 14: the standing counts a row left out as set aside**, so the
    /// Render band's figure is the panel's — `Dependency Upload & Remap` V11
    /// and V12 of 2026-11-09.
    #[test]
    fn twenty_eighth_14_the_render_bands_figure_leaves_out_what_the_panel_leaves_out() {
        let sitting = the_picture_kitchen();
        let counts = the_warning_counts(&sitting, Default::default());
        assert_eq!((counts.not_found, counts.found_but_not_sent), (1, 2));
        let left_out = the_rows_left_out(&sitting);
        for at in 0..sitting.rows.len() {
            let expected = if left_out.contains(&at) { RowState::SetAside } else { sitting.rows[at].state };
            assert_eq!(the_state_the_standing_counts(&sitting, at), expected);
        }
    }

    /// **Note 15: the shift is one sentence counting files, and offers no
    /// undo where it found none** — `Design/Dependency Upload & Remap §
    /// Above the rows`. *(It read* Files recorded under … were found under …
    /// . 0 rows resolved. *with* Undo this change.*)*
    #[test]
    fn twenty_eighth_15_the_shift_counts_files_and_has_no_undo_where_it_found_none() {
        let shift_of = |name: &str| {
            let sitting = the_picture_scenes().into_iter().find(|(one, _)| *one == name).expect("the scene").1;
            the_panel(&a_run(sitting), SERVER, FILE, None).the_shift.expect("the shift")
        };
        let some = shift_of("shift-some");
        assert_eq!(reads(&some.said), "3 more files under /work/kitchen/ were found under /Users/alex/Archive/kitchen/.");
        assert_eq!(some.undo.as_ref().map(|undo| undo.as_str().replace('\u{a0}', " ")), Some("Undo this change".to_string()));
        let none = shift_of("shift-none");
        assert_eq!(reads(&none.said), "No other missing files under /work/kitchen/ were found under /Users/alex/Archive/kitchen/.");
        assert!(none.undo.is_none(), "a shift that found nothing offers an undo");
        // **One file, and a set counted by its files, as the summary counts.**
        let mut one = the_picture_scenes().into_iter().find(|(name, _)| *name == "shift-none").expect("the scene").1;
        let mut smoke = a_shift_row(b"/work/kitchen/caches/smoke/", b"/Users/alex/Archive/kitchen/caches/smoke/");
        smoke.members = Some(340);
        one.rows.push(smoke.clone());
        let panel = the_panel(&a_run(one), SERVER, FILE, None);
        assert_eq!(reads(&panel.the_shift.expect("the shift").said), "340 more files under /work/kitchen/ were found under /Users/alex/Archive/kitchen/.");
        smoke.members = None;
        let mut single = the_picture_scenes().into_iter().find(|(name, _)| *name == "shift-none").expect("the scene").1;
        single.rows.push(smoke);
        let panel = the_panel(&a_run(single), SERVER, FILE, None);
        assert_eq!(reads(&panel.the_shift.expect("the shift").said), "1 more file under /work/kitchen/ was found under /Users/alex/Archive/kitchen/.");
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("*12 more files under /work were found under /Archive.*"));
        assert!(design.contains("*No other missing files under /work were found under /Archive.*"));
        assert!(the_mockup().contains("<span><b>343</b> more files under <b class=\"mono\">/work/kitchen/</b> were found under <b class=\"mono\">Archive/kitchen/</b>.</span>"));
    }

    /// **Note 13: *Locate…*'s window says *Locate* and the row's own name** —
    /// `Desktop app and delivery` X5's sentence of 2026-11-09. The name is a
    /// value on the verbatim route, as the row shows it; a set or folder row
    /// gives its own name.
    #[test]
    fn twenty_eighth_13_locates_window_says_locate_and_the_files_name() {
        let ask = |one: &ACheckedRow| {
            let (title, value) = what_locate_asks(one);
            crate::picker::Asking {
                what: crate::picker::WhatMayBeChosen::Files,
                how_many: crate::picker::HowMany::One,
                starting_at: None,
                title,
                the_value_after_the_title: value,
            }
            .the_title()
        };
        let hdri = a_row(b"//../Documents/Blender/HDRi/studio_white_soft_light_02.exr", Kind::Image, RowState::NotFound);
        assert_eq!(ask(&hdri), "Locate studio_white_soft_light_02.exr");
        let smoke = a_row(b"//caches/smoke/", Kind::FluidCacheFolder, RowState::NotFound);
        assert_eq!(ask(&smoke), "Locate smoke");
        assert_eq!(what_locate_asks(&hdri).1.map(|value| value.as_str().to_string()), Some(every_row(&the_panel(&a_run(a_sitting(vec![hdri.clone()])), SERVER, FILE, None).the_table.expect("a table"))[0].name.as_str().to_string()));
        let plan = include_str!("../../../../Preparation/Architecture/Desktop app and delivery.md");
        assert!(plan.contains("**A picker's title may be prose followed by one value on the verbatim route**"));
    }

    /// **The page draws notes 8, 14 and 15 as the drawing does** — under
    /// Node with the page's stand-ins: *To upload*'s heading carries the arrow
    /// (`svg.cup`) and no dot; the fold is a `details.cside` whose heading
    /// carries *Include all*, and pressing it asks for `include-all` without
    /// opening the fold; a row's *Include* asks for `include` with its place;
    /// and a shift that found nothing draws its one sentence and no undo.
    #[test]
    fn twenty_eighth_the_page_draws_the_arrow_the_fold_and_the_shift() {
        let mut kitchen = the_picture_kitchen();
        kitchen.the_shift = Some(TheShiftInHand {
            old_root: b"/work/kitchen/".to_vec(),
            new_root: b"/Users/alex/Archive/kitchen/".to_vec(),
            key: ShiftKey(1),
        });
        let panel = the_panel(&a_run(kitchen), SERVER, FILE, None);
        let fold_row = a_group(&panel, "not-used").expect("the fold").rows[0].at.as_str().to_string();
        let answers = serde_json::json!({ "panel": panel, "server": SERVER, "file": FILE });
        let folder = std::env::temp_dir().join(format!("smoozy-check-twenty-eighth-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("web/the-dependency-check.js"),
            folder.join("the-dependency-check.js"),
        )
        .expect("the page");
        for (name, text) in THE_NO_BLENDER_STAND_INS.iter().filter(|(name, _)| *name != "harness.js") {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("harness.js"), THE_TWENTY_EIGHTH_HARNESS).expect("the harness");
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        let ran = std::process::Command::new("node").arg(folder.join("harness.js")).current_dir(&folder).output();
        // **Where `SMOOZY_THE_TWENTY_EIGHTH_HARNESS` names a folder, the
        // harness and its answers are left there**, so the same run can be made
        // against an earlier page.
        if let Some(keep) = std::env::var_os("SMOOZY_THE_TWENTY_EIGHTH_HARNESS") {
            let keep = std::path::PathBuf::from(keep);
            let _ = fs::create_dir_all(&keep);
            for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                let _ = fs::copy(entry.path(), keep.join(entry.file_name()));
            }
        }
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the page was not run");
            return;
        };
        assert!(ran.status.success(), "the page did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(got["toUpload"], serde_json::json!({ "arrow": true, "dot": false }), "{got}");
        assert_eq!(got["missingHasArrow"], false, "{got}");
        assert_eq!(got["fold"]["tag"], "DETAILS", "{got}");
        assert_eq!(got["fold"]["includeAll"].as_str().map(|said| said.replace('\u{a0}', " ")), Some("Include all".to_string()), "{got}");
        assert_eq!(got["fold"]["openedByThePress"], false, "{got}");
        assert_eq!(
            got["pressed"],
            serde_json::json!([
                ["an_act_on_the_check", "include-all", null],
                ["an_act_on_the_check", "include", fold_row.parse::<u32>().expect("a place")]
            ]),
            "{got}"
        );
        assert_eq!(got["shift"]["undo"], false, "{got}");
        assert_eq!(
            got["shift"]["said"].as_str().map(|said| said.replace('\u{a0}', " ")),
            Some("No other missing files under /work/kitchen/ were found under /Users/alex/Archive/kitchen/.".to_string()),
            "{got}"
        );
    }

    /// The harness for [`twenty_eighth_the_page_draws_the_arrow_the_fold_and_the_shift`].
    const THE_TWENTY_EIGHTH_HARNESS: &str = r#"import { readFileSync } from "node:fs";
function anElement(tag) {
  const names = new Set(); const listeners = new Map();
  const e = { tagName: tag.toUpperCase(), children: [], parentNode: null, dataset: {}, hidden: false, text: "", type: "", id: "", title: "", style: {}, open: false,
    classList: { add: (...m) => m.forEach((o) => names.add(o)), remove: (...m) => m.forEach((o) => names.delete(o)), contains: (o) => names.has(o), toggle() {} },
    set className(v) { names.clear(); String(v).split(" ").filter(Boolean).forEach((o) => names.add(o)); }, get className() { return [...names].join(" "); },
    set textContent(v) { e.children = []; e.text = v == null ? "" : String(v); }, get textContent() { return e.text + e.children.map((o) => o.textContent || o.text || "").join(""); },
    appendChild(c) { c.parentNode = e; e.children.push(c); return c; }, removeChild(c) { e.children = e.children.filter((o) => o !== c); return c; },
    replaceChildren(...f) { e.children = []; f.forEach((o) => e.appendChild(o)); }, remove() {}, setAttribute() {}, removeAttribute() {},
    addEventListener(k, h) { (listeners.get(k) || listeners.set(k, []).get(k)).push(h); },
    click() {
      let stopped = false; let prevented = false;
      const event = { target: e, preventDefault() { prevented = true; }, stopPropagation() { stopped = true; } };
      for (let at = e; at && !stopped; at = at.parentNode) {
        for (const h of (at === e ? listeners.get("click") : at.listenersFor("click")) || []) h(event);
        if (!prevented && at.tagName === "SUMMARY" && at.parentNode) at.parentNode.open = !at.parentNode.open;
      }
    },
    listenersFor(k) { return listeners.get(k); },
    focus() {},
    contains(o) { for (let at = o; at; at = at.parentNode) if (at === e) return true; return false; },
    get firstChild() { return e.children[0] || null; },
    get parentElement() { return e.parentNode; }, get childElementCount() { return e.children.filter((o) => o.tagName).length; },
    closest() { return null; }, querySelector() { return null; }, querySelectorAll() { return []; } };
  return e;
}
const every = (e, into = []) => { into.push(e); for (const c of e.children || []) every(c, into); return into; };
globalThis.went = [];
globalThis.document = { createElement: anElement, createElementNS: (_, tag) => anElement(tag), createTextNode: (text) => ({ text, children: [] }), addEventListener() {}, body: anElement("body"), activeElement: null,
  querySelector: () => null, querySelectorAll: () => [] };
globalThis.CSS = { escape: (s) => s };
globalThis.MutationObserver = class { observe() {} disconnect() {} };
const answers = JSON.parse(readFileSync("answers.json", "utf8"));
const bytes = [...answers.file].map((c) => c.charCodeAt(0));
const pressed = [];
globalThis.window = { __TAURI__: { core: { invoke(command, args) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answers.panel);
  pressed.push([command, args.act, args.row]);
  return Promise.resolve(null);
} } } };
await import("./the-dependency-check.js");
const { panels } = await import("./a-server.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = anElement("div"); const head = sheet.appendChild(anElement("div")); const body = sheet.appendChild(anElement("div"));
const panel = panels[0];
if (panel.itIsShownOn) { await panel.itIsShownOn(answers.server, bytes); }
panel.itIsDrawn({ head, body }, answers.server);
await settle();
const heading = (which) => every(body).find((one) => one.dataset && one.dataset.group === which);
const toUpload = heading("found");
const has = (node, name) => every(node).some((one) => one !== node && one.classList && one.classList.contains(name));
const fold = heading("not-used");
const includeAll = fold ? every(fold).find((one) => one.dataset && one.dataset.box === "include-all") : null;
if (includeAll) includeAll.click();
await settle();
const openedByThePress = fold ? fold.open : null;
const include = fold ? every(fold).find((one) => one.dataset && typeof one.dataset.box === "string" && one.dataset.box.startsWith("include-") && one !== includeAll) : null;
if (include) include.click();
await settle();
const shift = every(body).find((one) => one.classList && one.classList.contains("shift"));
console.log(JSON.stringify({
  toUpload: toUpload ? { arrow: has(toUpload, "cup"), dot: has(toUpload, "cdot") } : null,
  missingHasArrow: heading("not-found") ? has(heading("not-found"), "cup") : null,
  fold: fold ? { tag: fold.tagName, includeAll: includeAll ? includeAll.textContent : null, openedByThePress } : null,
  pressed,
  shift: shift ? { undo: every(shift).some((one) => one.classList && one.classList.contains("undo")), said: shift.textContent } : null,
}));
"#;

    /// **Note 21: the rows alternate ground, afresh under each group's
    /// heading**, as the Queue's and Transfers' do — every second row of a
    /// group, open or folded, carries `.alt`, and no heading is touched. The
    /// page runs in Node over the kitchen's own panel; Design, the drawing and
    /// the app's copy of it carry the one rule in the neutral shade. The
    /// Creator's twenty-eighth notes, note 21.
    #[test]
    fn twenty_eighth_21_the_rows_alternate_ground_afresh_under_each_heading() {
        let design = include_str!("../../../../Preparation/Design/Dependency Upload & Remap.md");
        assert!(design.contains("**The rows alternate ground, as the Queue's and Transfers' do, in the same neutral shades, starting afresh under each group's heading**"));
        let rule = ".rows .row.alt { background: var(--sunk); box-shadow: -8px 0 0 var(--sunk), 8px 0 0 var(--sunk); }";
        let mockup = include_str!("../../../../Preparation/Design/Mockup/Smoozy.html");
        assert!(mockup.contains(rule), "the drawing carries the rule");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        let sheet = fs::read_to_string(web.join("the-drawing.css")).expect("the drawing's sheet");
        assert!(sheet.contains(rule), "the app's copy of the drawing carries it");

        let mut kitchen = the_picture_kitchen();
        kitchen.the_shift = None;
        let panel = the_panel(&a_run(kitchen), SERVER, FILE, None);
        let wanted: Vec<serde_json::Value> = panel
            .the_table
            .as_ref()
            .expect("a table")
            .groups
            .iter()
            .map(|group| {
                serde_json::json!({
                    "group": group.which.as_str(),
                    "alt": (0..group.rows.len()).map(|at| at % 2 == 1).collect::<Vec<_>>(),
                })
            })
            .collect();
        assert!(
            wanted.iter().any(|group| group["alt"].as_array().map_or(0, Vec::len) >= 3),
            "the kitchen has a group long enough to show the alternation"
        );
        let answers = serde_json::json!({ "panel": panel, "server": SERVER, "file": FILE });
        let folder = std::env::temp_dir().join(format!("smoozy-check-ground-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_NO_BLENDER_STAND_INS.iter().filter(|(name, _)| *name != "harness.js") {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        let the_document = &THE_TWENTY_EIGHTH_HARNESS
            [..THE_TWENTY_EIGHTH_HARNESS.find("const heading = (which)").expect("the shared document")];
        fs::write(folder.join("harness.js"), format!("{the_document}{THE_GROUND_SCENARIO}")).expect("the harness");
        fs::write(folder.join("answers.json"), answers.to_string()).expect("the answers");
        let ran = std::process::Command::new("node").arg(folder.join("harness.js")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the page was not run");
            return;
        };
        assert!(ran.status.success(), "the page did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(got, serde_json::Value::Array(wanted));
    }

    /// The scenario for [`twenty_eighth_21_the_rows_alternate_ground_afresh_under_each_heading`]:
    /// every row in the order drawn, under the heading it follows.
    const THE_GROUND_SCENARIO: &str = r#"const groups = [];
for (const one of every(body)) {
  if (!one.classList) continue;
  if (one.tagName === "DETAILS") {
    groups.push({ group: one.dataset.group, alt: [] });
    if (one.classList.contains("alt")) groups[groups.length - 1].headingAlt = true;
    continue;
  }
  if (one.classList.contains("row") && groups.length) groups[groups.length - 1].alt.push(one.classList.contains("alt"));
}
console.log(JSON.stringify(groups));
"#;

    // ── The twenty-eighth notes' piece 6: the scenes the pictures are drawn
    // from ─────────────────────────────────────────────────────────────────

    /// **One row found where the file says, with its size and the scenes its
    /// walk reached.**
    fn a_picture_row(reference: &[u8], found: Option<&[u8]>, size: Option<u64>, scenes: &[&str]) -> ACheckedRow {
        let mut one = match found {
            Some(found) => a_row_found_at(reference, Kind::Image, found, HowResolved::TheRecordedLocationItself),
            None => a_row(reference, Kind::Image, RowState::NotFound),
        };
        one.size = size;
        one.scenes = Attribution::Established(scenes.iter().map(|scene| scene.to_string()).collect());
        one
    }

    /// **A row a shift found**, at its own place, so each is its own real file.
    fn a_shift_row(reference: &[u8], found: &[u8]) -> ACheckedRow {
        let mut one = found_by_a_shift(reference);
        if let Some(resolution) = one.answers[0].resolution.as_mut() {
            resolution.to = ResolvedTo::AWholeLocation(StoredLocation::as_the_system_returned_it(found));
        }
        one
    }

    /// **The scenes the pictures for the Creator are drawn from**: the
    /// Creator's own pipe file; a kitchen with two files no scene uses and one
    /// such file missing; and a path change that found three more, and one
    /// that found none.
    fn the_picture_scenes() -> Vec<(&'static str, ASitting)> {
        let pipe = {
            let hdri = a_picture_row(
                b"//../Documents/Blender/HDRi/studio_white_soft_light_02.exr",
                Some(b"/Users/artist/Documents/Blender/HDRi/studio_white_soft_light_02.exr"),
                Some(89 * MB),
                &["Scene"],
            );
            let frame = a_picture_row(
                b"//../Downloads/pipe_assets/PNG/pipe_00001.png",
                Some(b"/Users/artist/Downloads/pipe_assets/PNG/pipe_00001.png"),
                Some(918 * 1024),
                &["Scene.001"],
            );
            let mut sitting = a_sitting(vec![hdri, frame]);
            sitting.linked_files_read = 0;
            sitting
        };
        let kitchen = || {
            let mut on = a_picture_row(b"//../hdri/studio_4k.exr", Some(b"/Users/alex/Libraries/HDRI/studio_4k.exr"), Some(128 * MB), &["Interior"]);
            on.state = RowState::AlreadyOnTheMachine;
            on.state_when_the_check_ran = RowState::AlreadyOnTheMachine;
            let mut sitting = a_sitting(vec![
                a_picture_row(b"//textures/METallic.png", None, None, &["Interior"]),
                a_picture_row(b"//textures/floor_tile.png", Some(b"/Users/alex/work/kitchen/textures/floor_tile.png"), Some(64 * MB), &["Interior"]),
                a_picture_row(b"//textures/wood_oak.png", Some(b"/Users/alex/work/kitchen/textures/wood_oak.png"), Some(42 * MB), &["Interior"]),
                a_picture_row(b"//ref/old_reference.jpg", Some(b"/Users/alex/work/kitchen/ref/old_reference.jpg"), Some(3 * MB), &[]),
                a_picture_row(b"//textures/test_grid.png", Some(b"/Users/alex/work/kitchen/textures/test_grid.png"), Some(12 * MB), &[]),
                a_picture_row(b"//plates/backup_plate.exr", None, None, &[]),
                on,
            ]);
            sitting.linked_files_read = 0;
            sitting
        };
        let a_shift = |rows: Vec<ACheckedRow>| {
            let mut sitting = a_sitting(rows);
            sitting.linked_files_read = 0;
            sitting.the_shift = Some(TheShiftInHand {
                old_root: b"/work/kitchen/".to_vec(),
                new_root: b"/Users/alex/Archive/kitchen/".to_vec(),
                key: ShiftKey(1),
            });
            sitting
        };
        let by_hand = || {
            let mut one = a_row_found_at(
                b"/work/kitchen/textures/bark_rough.png",
                Kind::Image,
                b"/Users/alex/Archive/kitchen/textures/bark_rough.png",
                HowResolved::TheUsersOwnHand,
            );
            one.size = Some(31 * MB);
            one
        };
        let some = a_shift(vec![
            by_hand(),
            a_shift_row(b"/work/kitchen/textures/dirt_mask.png", b"/Users/alex/Archive/kitchen/textures/dirt_mask.png"),
            a_shift_row(b"/work/kitchen/textures/leaf_alpha.png", b"/Users/alex/Archive/kitchen/textures/leaf_alpha.png"),
            a_shift_row(b"/work/kitchen/textures/metal_grid.png", b"/Users/alex/Archive/kitchen/textures/metal_grid.png"),
        ]);
        let none = a_shift(vec![by_hand(), a_picture_row(b"/work/kitchen/hdri/sky.exr", None, None, &["Interior"])]);
        // **The same kitchen with *Include* pressed on `test_grid.png`.**
        let mut included = kitchen();
        if let Some(grid) = included
            .rows
            .iter_mut()
            .find(|one| one.row.ordering_key().as_bytes() == b"//textures/test_grid.png")
        {
            for answer in &mut grid.answers {
                answer.included = true;
            }
        }
        vec![
            ("pipe", pipe),
            ("kitchen", kitchen()),
            ("kitchen-included", included),
            ("shift-some", some),
            ("shift-none", none),
        ]
    }

    /// **The pictures' deliveries, kept where `SMOOZY_THE_CHECK_PICTURES`
    /// names a file** — each scene's panel as the page is handed it. Nothing
    /// is asserted beyond each scene composing a table; the pictures are the
    /// look.
    #[test]
    fn the_picture_scenes_compose_and_are_kept_where_asked() {
        let mut out = serde_json::Map::new();
        for (name, sitting) in the_picture_scenes() {
            let mut held = WhatTheRunHolds::default();
            held.sittings.insert(keyed(SERVER, FILE), sitting);
            let panel = the_panel(&held, SERVER, FILE, None);
            assert!(panel.the_table.is_some(), "{name} drew no table");
            out.insert(name.to_string(), serde_json::to_value(&panel).expect("it serialises"));
        }
        if let Some(keep) = std::env::var_os("SMOOZY_THE_CHECK_PICTURES") {
            fs::write(keep, serde_json::Value::Object(out).to_string()).expect("the deliveries are kept");
        }
    }

    // ── The Creator's twenty-ninth notes, notes 3 and 4 ─────────────────────

    /// **What the rows test presses, in order, and which rows each leaves
    /// chosen.** A click on row 102 with row 100 at the list's top; ↓ three
    /// times; Shift+↓; Shift+↓ again with the row below out of view; ↑; and a
    /// click on row 120 while half of it is under the list's bottom edge.
    const THE_ROWS_PRESSES: [(TheAct, &str, usize, &[usize]); 8] = [
        (TheAct::ChooseARow, "choose-a-row", 102, &[102]),
        (TheAct::ChooseARow, "choose-a-row", 103, &[103]),
        (TheAct::ChooseARow, "choose-a-row", 104, &[104]),
        (TheAct::ChooseARow, "choose-a-row", 105, &[105]),
        (TheAct::ChooseARange, "choose-a-range", 106, &[105, 106]),
        (TheAct::ChooseARange, "choose-a-range", 107, &[105, 106, 107]),
        (TheAct::ChooseARow, "choose-a-row", 106, &[106]),
        (TheAct::ChooseARow, "choose-a-row", 120, &[120]),
    ];

    /// **The Creator's twenty-ninth notes, notes 3 and 4: a click on a row
    /// leaves the list where it was, and ↑ and ↓ choose rows** —
    /// `Preparation/Design/Whole app.md:21` (*a list drawn again with the same
    /// things in it keeps its place*) and `Dependency Upload & Remap §
    /// Keyboard shortcuts` (2026-11-10). The account is `Audits/Build/
    /// Twenty-ninth notes/Part A — what each one is.md`, notes 3 and 4.
    ///
    /// A check of 200 missing files is drawn in headless Chrome with the
    /// application's whole stylesheet list, and every answer the page is
    /// handed is the application's own, composed here after each act. Then:
    /// - a click on a row far down the list, and on one half under its bottom
    ///   edge, leaves the list where it stood to the pixel, and the clicked
    ///   row has the focus; the press itself is kept from the browser, so the
    ///   browser cannot scroll the row first; the list is the same element
    ///   after every redraw, so it never starts again at its top;
    /// - ↓ three times chooses the next row alone each time, Shift+↓ widens
    ///   the choice by one row, ↑ chooses the row above alone; the focus moves
    ///   with the choice; the browser's own use of the key is refused;
    /// - the list does not move while the row reached is in view, and moves
    ///   only as far as brings it into view when it is not;
    /// - a chosen row with the keyboard focus draws no ring, while a row not
    ///   chosen still does.
    ///
    /// **Chrome, not the Mac's own engine**: a page cannot make the engine's
    /// own click, so the press is the page's and the engine's focus on a press
    /// is made by hand where the page did not refuse it. Skipped, and says
    /// so, where Chrome is absent.
    #[test]
    fn twenty_ninth_3_and_4_a_click_keeps_the_lists_place_and_the_arrows_choose_rows_in_a_real_browser() {
        let rows = (0..200)
            .map(|at| a_row(format!("//textures/wall_{at:03}.png").as_bytes(), Kind::Image, RowState::NotFound))
            .collect();
        let mut held = a_run(a_sitting(rows));
        let mut answers = vec![serde_json::to_value(the_panel(&held, SERVER, FILE, None)).expect("it serialises")];
        for (act, _, row, _) in THE_ROWS_PRESSES {
            assert!(the_act_is_taken(&mut held, SERVER, FILE, act, Some(row)).is_none());
            answers.push(serde_json::to_value(the_panel(&held, SERVER, FILE, None)).expect("it serialises"));
        }
        let chosen: Vec<&[usize]> = THE_ROWS_PRESSES.iter().map(|(_, _, _, chosen)| *chosen).collect();
        let page = THE_ROWS_PAGE
            .replace("ANSWERS", &serde_json::Value::Array(answers).to_string())
            .replace("CHOSEN", &serde_json::to_string(&chosen).unwrap());
        let stand_ins: Vec<(&str, &str)> =
            THE_CHECKS_STAND_INS.iter().copied().filter(|(name, _)| *name != "document.mjs").collect();
        if let Some(pictures) = std::env::var_os("SMOOZY_THE_CHECKS_ROWS_PICTURES") {
            let pictures = std::path::PathBuf::from(pictures);
            fs::create_dir_all(&pictures).expect("the pictures' folder");
            let when = if std::env::var_os("SMOOZY_THE_FOCUS_RING_WEB").is_some() { "before" } else { "after" };
            for (which, name) in [
                ("click", "A click on a row far down the list"),
                ("arrow", "A click on a row, then the down arrow"),
            ] {
                let file = pictures.join(format!("{name}, {when}.png"));
                crate::surface::focus::a_page_with_stand_ins_in_a_real_browser(
                    "check-rows",
                    &page.replace("PICTURE", which),
                    &[],
                    &stand_ins,
                    Some(&file),
                );
            }
            if when == "before" {
                return;
            }
        }
        let Some(measured) = crate::surface::focus::a_page_with_stand_ins_in_a_real_browser(
            "check-rows",
            &page.replace("PICTURE", ""),
            &[],
            &stand_ins,
            None,
        ) else {
            return;
        };
        let expected: Vec<serde_json::Value> = THE_ROWS_PRESSES
            .iter()
            .map(|(_, act, row, _)| serde_json::json!([act, row]))
            .collect();
        let faults: Vec<String> = measured["faults"]
            .as_array()
            .expect("the faults are listed")
            .iter()
            .map(|one| one.as_str().unwrap_or_default().to_string())
            .collect();
        assert!(faults.is_empty(), "{} faults:\n{}\n{measured}", faults.len(), faults.join("\n"));
        assert_eq!(measured["acts"], serde_json::Value::Array(expected), "the presses sent other acts: {measured}");
    }

    /// The page for the rows test: the panel as piece 5 frames it, the check
    /// drawn into it with its stand-ins, and the presses. `PICTURE` stops it
    /// after the first click (`click`) or the first ↓ (`arrow`).
    const THE_ROWS_PAGE: &str = r#"<!doctype html>
<html lang="en" data-theme="light"><head><meta charset="utf-8"><link rel="stylesheet" href="smoozy.css">
<style>html,body{margin:0;height:100%;} #machineview{position:relative;height:100vh;} #out{display:none;}</style></head>
<body><div id="machineview">
<div class="sheetwrap" data-panel="chk"><div class="sheet"><div class="shead"><div class="htitle" id="head"></div><span class="grow"></span></div><div class="suscroll" id="body"></div></div></div>
</div>
<pre id="out"></pre>
<script>
// The application's answers, one after each act, and the acts the page sent.
const answers = ANSWERS;
const theTest = { stage: 0, acts: [] };
const now = () => answers[Math.min(theTest.stage, answers.length - 1)];
window.__TAURI__ = { core: { invoke: async (command, args) => {
  if (command === 'the_dependency_check_panel') return structuredClone(now());
  if (command === 'an_act_on_the_check') {
    theTest.acts.push([args.act, args.row]);
    theTest.stage += 1;
    setTimeout(() => globalThis.told['the-dependency-check:an-act']({ said: { server: args.server, file: now().file } }), 0);
  }
  return null;
} } };
</script>
<script type="module">
import { panels } from './a-server.js';
import './the-dependency-check.js';
const out = document.getElementById('out');
const chosenAfter = CHOSEN;
const picture = 'PICTURE';
const acts = theTest.acts;
const faults = [];
const check = (ok, why) => { if (!ok) faults.push(why); };
try {
  const settle = async () => { for (let at = 0; at < 16; at += 1) await new Promise((go) => setTimeout(go, 0)); };
  panels[0].itIsDrawn({ head: document.getElementById('head'), body: document.getElementById('body') }, 'server');
  await settle();
  const list = () => document.querySelector('#body .rows');
  const theRow = (at) => document.querySelector('#body .row[data-row="' + at + '"]');
  // Where a row stands inside the list's visible part, and how tall that is.
  const seen = (row) => {
    const l = list(); const lr = l.getBoundingClientRect(); const r = row.getBoundingClientRect();
    return { top: r.top - lr.top - l.clientTop, bottom: r.bottom - lr.top - l.clientTop, height: l.clientHeight };
  };
  const theList = list();
  check(theList && theList.scrollHeight > theList.clientHeight * 4, 'the list is not long enough to scroll');
  // A press as the window makes it: the engine focuses the row on the press
  // and scrolls it into view unless the page refused the press.
  const click = async (at) => {
    const row = theRow(at);
    const on = row.querySelector('.nm') || row;
    const down = new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 });
    on.dispatchEvent(down);
    if (!down.defaultPrevented) row.focus();
    check(down.defaultPrevented, 'a press on row ' + at + ' was left to the browser, which may scroll it first');
    on.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, cancelable: true, button: 0 }));
    on.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, button: 0 }));
    await settle();
  };
  const key = async (name, shift) => {
    const press = new KeyboardEvent('keydown', { key: name, code: name, shiftKey: shift, bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(press);
    check(press.defaultPrevented, (shift ? 'Shift+' : '') + name + ' was left to the browser, which scrolls the list');
    await settle();
  };
  const ring = (row) => ({ shown: row.matches(':focus-visible'), outline: getComputedStyle(row).outlineStyle });
  let press = 0;
  const afterThePress = (what, focus, place) => {
    const l = list();
    const want = chosenAfter[press];
    press += 1;
    check(l === theList, what + ': the list was drawn anew, so it started again at its top');
    if (place !== null) check(Math.abs(l.scrollTop - place) < 1, what + ': the list moved from ' + place + ' to ' + l.scrollTop);
    const on = document.activeElement;
    const box = on && on.dataset ? on.dataset.box : null;
    check(box === 'row-' + focus, what + ': the focus is on ' + (box || (on ? on.tagName : 'nothing')) + ', not on row ' + focus);
    const sel = [...document.querySelectorAll('#body .row.sel')].map((one) => Number(one.dataset.row));
    check(JSON.stringify(sel) === JSON.stringify(want), what + ': chosen ' + JSON.stringify(sel) + ', not ' + JSON.stringify(want));
  };
  // ── A click on a row far down, row 100 at the list's top ──
  theList.scrollTop += seen(theRow(100)).top;
  let place = theList.scrollTop;
  check(place > 0, 'the list did not scroll to row 100');
  await click(102);
  afterThePress('a click on row 102', 102, place);
  if (picture === 'click') throw 'picture';
  // ── ↓ three times, each row in view ──
  await key('ArrowDown', false);
  afterThePress('↓ from row 102', 103, place);
  if (picture === 'arrow') throw 'picture';
  await key('ArrowDown', false);
  afterThePress('↓ from row 103', 104, place);
  await key('ArrowDown', false);
  afterThePress('↓ from row 104', 105, place);
  {
    const shown = ring(theRow(105));
    check(shown.shown, 'the chosen row 105 was not focused as the keyboard focuses, so its ring could not be read');
    check(shown.outline === 'none', 'the chosen row 105 has the focus and draws a ring (' + shown.outline + ')');
  }
  // ── Shift+↓ widens the choice by one row ──
  await key('ArrowDown', true);
  afterThePress('Shift+↓ from row 105', 106, place);
  // ── Shift+↓ to a row under the list's bottom edge: the shortest scroll ──
  theList.scrollTop += seen(theRow(106)).bottom - seen(theRow(106)).height;
  place = theList.scrollTop;
  check(seen(theRow(107)).bottom > seen(theRow(107)).height + 1, 'row 107 was in view before the press');
  await key('ArrowDown', true);
  afterThePress('Shift+↓ from row 106', 107, null);
  {
    const at = seen(theRow(107));
    check(at.top >= -1 && Math.abs(at.bottom - at.height) <= 1, 'row 107 is not brought just into view: its top at ' + at.top + ', its foot at ' + at.bottom + ' of ' + at.height);
    place = theList.scrollTop;
  }
  // ── ↑ chooses the row above alone ──
  await key('ArrowUp', false);
  afterThePress('↑ from row 107', 106, place);
  // ── A click on a row half under the list's bottom edge ──
  {
    const at = seen(theRow(120));
    theList.scrollTop += at.top + (at.bottom - at.top) / 2 - at.height;
    place = theList.scrollTop;
    const half = seen(theRow(120));
    check(half.top < half.height && half.bottom > half.height + 2, 'row 120 is not half under the edge');
  }
  await click(120);
  afterThePress('a click on row 120, half under the edge', 120, place);
  // ── A row not chosen still draws its ring ──
  {
    const row = theRow(119);
    row.focus({ preventScroll: true });
    const shown = ring(row);
    check(shown.shown && shown.outline === 'solid', 'row 119, not chosen, with the focus, draws no ring (' + JSON.stringify(shown) + ')');
  }
  out.textContent = JSON.stringify({ faults, acts });
} catch (error) {
  out.textContent = error === 'picture' ? JSON.stringify({ faults, acts }) : JSON.stringify({ error: String(error && error.stack || error), faults, acts });
}
</script></body></html>
"#;

    // ════════════════════════════════════════════════════════════════════════
    // Round 4 on the 0.4.0 test copy, note 6: two files at once
    // ════════════════════════════════════════════════════════════════════════

    fn the_two_files_layout() -> smoozy_job_files::layout::TheLayout {
        use smoozy_job_files::layout::{MachineRoot, TheLayout, WhereThePackageAreaSits};
        TheLayout::of(MachineRoot::chosen("/ephemeral/smoozy").expect("a root"), WhereThePackageAreaSits::UnderTheRoot)
    }

    /// One check's sitting on `server`, of `file`, with the layout every row's
    /// landing place is worked out under.
    fn a_sitting_on(server: &str, file: &str, rows: Vec<ACheckedRow>) -> ASitting {
        use crate::checking_a_file::TheSittingIsOf;
        use smoozy_dependencies::record::MachineKey;
        let mut sitting = a_sitting(rows);
        sitting.of = Some(TheSittingIsOf {
            server: server.to_string(),
            file: file.to_string(),
            root: MachineLocation::composed(format!("/ephemeral/smoozy/jobs{file}").into_bytes()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(file.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(server), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: Some(the_two_files_layout()),
        });
        sitting
    }

    fn the_landing_of(local: &[u8]) -> MachineLocation {
        smoozy_dependencies::landing::mirror_of(&the_two_files_layout(), &StoredLocation::as_the_system_returned_it(local)).expect("it fits")
    }

    /// **Round 4, note 6, fix 1: *Render* on B waits while a file B needs is on
    /// its way in A's upload** (`Dependency Upload & Remap` A9h). Until then the
    /// hold read only B's own upload, so B made a job with no fixed copy for a
    /// library A was still carrying, behind a warning the user could press past.
    /// The hold's own words; it goes when the file lands.
    #[test]
    fn round_4_note_6_fix_1_render_waits_while_another_files_upload_carries_what_it_needs() {
        use crate::the_found_files_sent::{the_sends_this_run, AFileSent, ASend, HowItEnded};
        let server = "f1f1f1f1f1f1f1f1f1f1f1f1f1f10001";
        let chair = b"/Users/a/kitchen/lib/chair.blend";
        let b = "/Users/a/kitchen/b.blend";
        let held = Mutex::new(WhatTheRunHolds::default());
        held.lock().expect("the run").sittings.insert(
            keyed(server, b),
            a_sitting_on(server, b, vec![a_row_found_at(b"//lib/chair.blend", Kind::Library, chair, HowResolved::TheRecordedLocationItself)]),
        );
        assert_eq!(what_holds_render(&held, server, b), None);
        let request = Identity::issue(IdentityKind::Operation).expect("randomness");
        the_sends_this_run().lock().expect("the register").push(ASend {
            request: request.clone(),
            server: server.to_string(),
            file: "/Users/a/kitchen/a.blend".to_string(),
            files: vec![AFileSent { landing: the_landing_of(chair).as_bytes().to_vec(), size: 1, transfer: None, ended: None }],
            readings: Default::default(),
        });
        let while_it_goes = what_holds_render(&held, server, b);
        for send in the_sends_this_run().lock().expect("the register").iter_mut().filter(|one| one.request == request) {
            send.files[0].ended = Some(HowItEnded::Published);
        }
        let once_it_landed = what_holds_render(&held, server, b);
        the_sends_this_run().lock().expect("the register").retain(|one| one.request != request);
        assert_eq!(while_it_goes, Some(WhyRenderIsHeld::ItsFilesAreUploadingWithAnotherFile));
        assert_eq!(once_it_landed, None);
    }

    /// **Round 4, note 6, fix 3: A's file landing reaches B's check**
    /// (`Dependency Upload & Remap` A9h). B's one-file rows of it take *Already
    /// on the server*, a linked `.blend` among them counts as landed for B, so
    /// B's *Render* waits for B's round; a set row keeps its state until that
    /// round; A's own sitting is not touched here; a file that did not land
    /// changes no row, though B is still told.
    #[test]
    fn round_4_note_6_fix_3_a_landing_reaches_the_other_checks() {
        let server = "f3f3f3f3f3f3f3f3f3f3f3f3f3f30003";
        let (a, b) = ("/Users/a/kitchen/a.blend", "/Users/a/kitchen/b.blend");
        let wood = b"/Users/a/kitchen/tex/wood.png";
        let chair = b"/Users/a/kitchen/lib/chair.blend";
        let b_rows = vec![
            a_row_found_at(b"//tex/wood.png", Kind::Image, wood, HowResolved::TheRecordedLocationItself),
            a_row_found_at(b"//lib/chair.blend", Kind::Library, chair, HowResolved::TheRecordedLocationItself),
            a_row_found_at(b"//tex/bark.png", Kind::Image, b"/Users/a/kitchen/tex/bark.png", HowResolved::TheRecordedLocationItself),
        ];
        let held = Mutex::new(WhatTheRunHolds::default());
        {
            let mut run = held.lock().expect("the run");
            run.sittings.insert(keyed(server, a), a_sitting_on(server, a, vec![a_row_found_at(b"//tex/wood.png", Kind::Image, wood, HowResolved::TheRecordedLocationItself)]));
            run.sittings.insert(keyed(server, b), a_sitting_on(server, b, b_rows));
            run.sittings.insert(keyed("another server", b), a_sitting_on("another server", b, vec![a_row_found_at(b"//tex/wood.png", Kind::Image, wood, HowResolved::TheRecordedLocationItself)]));
        }
        let failed = a_landing_reaches_the_other_checks(&held, server, &keyed(server, a), the_landing_of(wood).as_bytes(), false);
        assert_eq!(failed, [b.to_string()], "B was not told");
        assert_eq!(held.lock().expect("the run").sittings[&keyed(server, b)].rows[0].state, RowState::FoundOnYourComputer, "a file that did not land changed B's row");

        let reached = a_landing_reaches_the_other_checks(&held, server, &keyed(server, a), the_landing_of(wood).as_bytes(), true);
        assert_eq!(reached, [b.to_string()]);
        let _ = a_landing_reaches_the_other_checks(&held, server, &keyed(server, a), the_landing_of(chair).as_bytes(), true);
        let run = held.lock().expect("the run");
        let states: Vec<RowState> = run.sittings[&keyed(server, b)].rows.iter().map(|one| one.state).collect();
        assert_eq!(states, [RowState::AlreadyOnTheMachine, RowState::AlreadyOnTheMachine, RowState::FoundOnYourComputer]);
        assert_eq!(run.sittings[&keyed(server, a)].rows[0].state, RowState::FoundOnYourComputer, "the sender's own row is its own send's");
        assert_eq!(run.sittings[&keyed("another server", b)].rows[0].state, RowState::FoundOnYourComputer, "another server's check took it");
        assert_eq!(run.the_libraries_landed.get(&keyed(server, b)).map(|one| one.landed), Some(1), "B's Render does not wait for its round");
        assert!(!run.the_libraries_landed.contains_key(&keyed(server, a)));
        drop(run);
        assert_eq!(what_holds_render(&held, server, b), Some(WhyRenderIsHeld::CheckFirst));
    }

    /// **Round 4, note 6, fix 3: every other check a published file reached gets
    /// its round after the send, as the sending check does** — but not one whose
    /// own send is in flight, which its own round covers (`Dependency Upload &
    /// Remap` A9h). It is begun as the check after a send is, never as a press.
    #[test]
    fn round_4_note_6_fix_3_the_other_checks_go_round_after_the_send() {
        let server = "f3f3f3f3f3f3f3f3f3f3f3f3f3f30004";
        let (b, c, d) = ("/Users/a/b.blend", "/Users/a/c.blend", "/Users/a/d.blend");
        let mut held = WhatTheRunHolds::default();
        for file in [b, c, d] {
            held.sittings.insert(keyed(server, file), a_sitting_on(server, file, Vec::new()));
        }
        held.the_sends_in_hand.insert(keyed(server, d), 1);
        let files = vec![b.to_string(), c.to_string(), d.to_string(), "/Users/a/never-checked.blend".to_string()];
        let working = the_working_half();
        let asks = "/Users/a/asks.blend";
        held.sittings.insert(keyed(server, asks), a_sitting_on(server, asks, Vec::new()));
        held.overwrites.insert(keyed(server, asks), AnOverwrite { row: 0, location: Vec::new(), jobs: Vec::new(), labels: Vec::new(), the_folder: None });
        let files = [files, vec![asks.to_string()]].concat();
        let rounds = the_other_checks_that_go_round(&mut held, server, &files, |file| file == c);
        assert_eq!(rounds, [(b.to_string(), format!("/ephemeral/smoozy/jobs{b}").into_bytes())]);
        // **A check whose own press or send is in flight is owed the round**;
        // one whose question waits gets none (the fresh look, points 1 and 2).
        assert_eq!(
            held.the_rounds_owed_after_a_send.iter().cloned().collect::<Vec<_>>(),
            [keyed(server, c), keyed(server, d)]
        );
        let task = working.split("fn a_send_is_asked_for<").nth(1).expect("the press").split("\n}\n").next().unwrap();
        let owed = task.find("held.the_rounds_owed_after_a_send.remove(&key) && !held.overwrites.contains_key(&key)").expect("the owed round is taken");
        assert!(task.find("drop(in_hand);").expect("the press let go") < owed, "taken while the press still holds Render");
        assert!(task.contains("if owed && !it_ran {"));
        let after = working.split("the_check_runs_again_after(&came_to, ||").nth(1).expect("the check after an upload").split("\n            });").next().unwrap();
        assert!(after.contains("the_other_checks_that_go_round(&mut held, server, &came_to.the_other_checks"), "the other checks go round");
        assert!(after.contains("crate::checking_a_file::a_send_ended(the_run_holds(), &keyed(server, &file));"), "a running check of theirs owes no round");
        assert!(!after.contains("a_check_is_pressed("));
    }

    /// **The Creator's note 1 on the Mac test copy: each file's check has its
    /// own tab, and its mark follows its own header** (`§ Tabs`, 2026-11-28).
    /// Turning while it checks, uploads or stops; amber while its question
    /// waits, whatever else it does; red on *Needs attention*; nothing once it
    /// rests. **No line names the other files** — the tabs carry it, so the
    /// way back's line (round 4, note 6, fix 4) and its words are gone.
    #[test]
    fn mac_note_1_each_tab_carries_its_own_mark_and_no_line_names_the_other_files() {
        use crate::the_found_files_sent::AnotherFilesSend;
        let server = "f4f4f4f4f4f4f4f4f4f4f4f4f4f40005";
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(server, "/Users/a/kitchen/asks.blend"), a_sitting_on(server, "/Users/a/kitchen/asks.blend", Vec::new()));
        held.overwrites.insert(keyed(server, "/Users/a/kitchen/asks.blend"), AnOverwrite { row: 0, location: Vec::new(), jobs: Vec::new(), labels: Vec::new(), the_folder: None });
        held.the_sends_in_hand.insert(keyed(server, "/Users/a/kitchen/asks.blend"), 1);
        held.checks_running.insert(keyed(server, "/Users/a/kitchen/checks.blend"), false);
        held.checks_running.insert(keyed(server, "/Users/a/kitchen/stops.blend"), true);
        held.sittings.insert(
            keyed(server, "/Users/a/kitchen/misses.blend"),
            a_sitting_on(server, "/Users/a/kitchen/misses.blend", vec![a_row(b"//a/missing.png", Kind::Image, RowState::NotFound)]),
        );
        held.sittings.insert(
            keyed(server, "/Users/a/kitchen/rests.blend"),
            a_sitting_on(server, "/Users/a/kitchen/rests.blend", vec![a_row(b"//a/on.png", Kind::Image, RowState::AlreadyOnTheMachine)]),
        );
        let mark = |file: &str, known: &WhatElseIsKnown| the_panel_knowing(&held, server, file, None, known).the_tabs_mark.as_str().to_string();
        let nothing = WhatElseIsKnown::default();
        assert_eq!(mark("/Users/a/kitchen/asks.blend", &nothing), "ask", "a question waits, though its upload runs");
        assert_eq!(mark("/Users/a/kitchen/checks.blend", &nothing), "run");
        assert_eq!(mark("/Users/a/kitchen/stops.blend", &nothing), "run", "Stopping… turns too");
        assert_eq!(mark("/Users/a/kitchen/misses.blend", &nothing), "bad");
        assert_eq!(mark("/Users/a/kitchen/rests.blend", &nothing), "");
        assert_eq!(mark("/Users/a/kitchen/never.blend", &nothing), "", "Not checked");
        // **Its own upload turns its mark**, and another file's says nothing on it.
        let uploading = WhatElseIsKnown { uploading: Some((1, 3)), ..WhatElseIsKnown::default() };
        assert_eq!(mark("/Users/a/kitchen/rests.blend", &uploading), "run");
        let another = WhatElseIsKnown {
            the_other_sends: vec![AnotherFilesSend { file: "/Users/a/kitchen/sends.blend".to_string(), files: Vec::new() }],
            ..WhatElseIsKnown::default()
        };
        assert_eq!(mark("/Users/a/kitchen/rests.blend", &another), "");
        // **Reconnecting… turns, Not connected rests**, as their headers say.
        let reconnecting = WhatElseIsKnown { uploading: Some((1, 3)), the_connection: TheConnectionNow::Reconnecting, ..WhatElseIsKnown::default() };
        assert_eq!(mark("/Users/a/kitchen/rests.blend", &reconnecting), "run");
        let gone = WhatElseIsKnown { the_connection: TheConnectionNow::NotConnected, ..WhatElseIsKnown::default() };
        assert_eq!(mark("/Users/a/kitchen/rests.blend", &gone), "");
        // **No line names another file**, in the answer or on the page.
        let answer = serde_json::to_string(&the_panel_knowing(&held, server, "/Users/a/kitchen/rests.blend", None, &another)).expect("the panel serializes");
        assert!(!answer.contains("the_other_files") && !answer.contains("sends.blend"), "{answer}");
        let page = the_page();
        assert!(!page.contains("theOtherFiles") && !page.contains("the_other_files"));
        assert!(!the_working_half().contains(&["ITS_DEPENDENCIES", "ARE_UPLOADING"].join("_")));
    }

    // ════════════════════════════════════════════════════════════════════════
    // The Creator's note 1 on the Mac test copy: dependency checks in tabs
    // ════════════════════════════════════════════════════════════════════════

    /// **The tab row names its files** — `Design/Dependency Upload & Remap §
    /// Tabs`, 2026-11-28. A long name is cut in the middle so the version and
    /// *.blend* stay, a short one never; two open tabs of one name add the
    /// nearest folder where their paths differ, and only while both are open;
    /// two names that differ only in capitals are two names; the whole path
    /// on hover; the close key is the computer's own.
    #[test]
    fn mac_note_1_the_tabs_are_named_by_their_file_cut_in_the_middle_and_told_apart_by_folder() {
        let named = |files: &[&str]| the_tabs_named(&files.iter().map(|one| one.as_bytes().to_vec()).collect::<Vec<_>>());
        let three = named(&[
            "/workspace/kitchen/kitchen_v14.blend",
            "/workspace/film/seq020/lighting/shot.blend",
            "/workspace/film/seq010/lighting/shot.blend",
        ]);
        let folders: Vec<Option<&str>> = three.tabs.iter().map(|tab| tab.folder.as_ref().map(Verbatim::as_str)).collect();
        assert_eq!(folders, vec![None, Some("seq020"), Some("seq010")], "both parents are lighting");
        assert_eq!(three.tabs[1].hover.as_str(), "/workspace/film/seq020/lighting/shot.blend");
        assert_eq!(three.tabs[0].name.as_str(), "kitchen_v14.blend");
        // **Past fourteen letters a name is in two parts**, and the page cuts
        // only where the tab has no room for both (the browser test below).
        assert_eq!(format!("{}{}", three.tabs[0].the_names_start.as_str(), three.tabs[0].the_names_end.as_str()), "kitchen_v14.blend");
        assert_eq!(three.tabs[0].the_names_end.as_str(), "v14.blend");
        assert!(three.tabs[1].the_names_end.as_str().is_empty(), "shot.blend was cut");
        // **Only while both are open.**
        let one_left = named(&["/workspace/kitchen/kitchen_v14.blend", "/workspace/film/seq010/lighting/shot.blend"]);
        assert!(one_left.tabs.iter().all(|tab| tab.folder.is_none()));
        // **Capitals are another name.**
        let capitals = named(&["/workspace/a/Shot.blend", "/workspace/b/shot.blend"]);
        assert!(capitals.tabs.iter().all(|tab| tab.folder.is_none()));
        // **Three of one name**: each the folder that differs from all others.
        let tray = named(&["/w/seq010/lighting/shot.blend", "/w/seq020/lighting/shot.blend", "/w/seq030/lighting/shot.blend"]);
        assert_eq!(tray.tabs.iter().map(|tab| tab.folder.as_ref().map(|one| one.as_str().to_string())).collect::<Vec<_>>(), vec![Some("seq010".to_string()), Some("seq020".to_string()), Some("seq030".to_string())]);
        // **Cut in the middle**: *hallwa…d_v3.blend* in the design's picture.
        let long = named(&["/workspace/hallway/hallway_lighting_final_approved_v3.blend"]);
        assert_eq!(long.tabs[0].the_names_start.as_str(), "hallway_lighting_final_approve");
        assert_eq!(long.tabs[0].the_names_end.as_str(), "d_v3.blend");
        // The end never opens with a separator.
        let separated = named(&["/x/lobby_interior_daylight_v22.blend"]);
        assert_eq!(separated.tabs[0].the_names_end.as_str(), "v22.blend");
        assert!(!separated.tabs[0].the_names_end.as_str().starts_with(['_', '-', '.', ' ']));
        assert!(named(&["/x/fourteen_ch.bl"]).tabs[0].the_names_end.as_str().is_empty(), "fourteen letters were cut");
        // **The folder is cut around the part that differs** (the UI review of
        // 2026-12-17, UI_O3), and only where it is drawn.
        let cut = |tab: &ATab| tab.the_folders_cut.as_ref().map(|cut| [cut.before.as_str().to_string(), cut.the_part_that_differs.as_str().to_string(), cut.after.as_str().to_string()]);
        assert_eq!(cut(&three.tabs[0]), None);
        assert_eq!(cut(&three.tabs[1]), Some(["".into(), "seq020".into(), "".into()]));
        let sequences = named(&["/w/lighting_sequence_001/shot.blend", "/w/lighting_sequence_002/shot.blend"]);
        assert_eq!(cut(&sequences.tabs[0]), Some(["lighting_sequence_".into(), "001".into(), "".into()]));
        assert_eq!(cut(&sequences.tabs[1]), Some(["lighting_sequence_".into(), "002".into(), "".into()]));
        let leading = named(&["/w/sh010_lighting_final/shot.blend", "/w/sh020_lighting_final/shot.blend"]);
        assert_eq!(cut(&leading.tabs[0]), Some(["".into(), "sh010".into(), "_lighting_final".into()]));
        let middle = named(&["/w/kitchen_take_A_final/shot.blend", "/w/kitchen_take_B_final/shot.blend"]);
        assert_eq!(cut(&middle.tabs[0]), Some(["kitchen_take_".into(), "A".into(), "_final".into()]));
        let unlike = named(&["/w/renders/shot.blend", "/w/backup/shot.blend"]);
        assert_eq!(cut(&unlike.tabs[0]), Some(["".into(), "renders".into(), "".into()]));
        for tab in sequences.tabs.iter().chain(&leading.tabs).chain(&middle.tabs).chain(&unlike.tabs) {
            let [before, part, after] = cut(tab).unwrap();
            assert_eq!(format!("{before}{part}{after}"), tab.folder.as_ref().unwrap().as_str(), "the three parts are not the folder");
        }
        // **The words.**
        assert_eq!(three.close.as_str(), "Close");
        assert_eq!(three.more.as_str(), "more");
        assert_eq!(three.closes_with.as_str(), if cfg!(target_os = "macos") { "meta" } else { "ctrl" });
        // **Registered, and the page names it.**
        assert!(include_str!("mod.rs").contains("the_dependency_check::the_dependency_check_tabs,"));
        assert!(the_page().contains("shell.core.invoke(\"the_dependency_check_tabs\", { files })"));
    }

    /// **The four files the tabs test opens on one server.**
    const THE_TABS_FILES: [&str; 4] = [
        "/workspace/kitchen/kitchen_v14.blend",
        "/workspace/film/seq020/lighting/shot.blend",
        "/workspace/film/seq010/lighting/shot.blend",
        "/workspace/hallway/hallway_lighting_final_approved_v3.blend",
    ];

    /// **The Creator's note 1 on the Mac test copy, over the real page in a
    /// real browser, light and dark** (`Design/Dependency Upload & Remap §
    /// Tabs`). The application's answers are this file's own: the kitchen
    /// ready to upload with a row chosen, `seq020` with its replace-or-stop
    /// question waiting, `seq010` checking (and later needing attention), and
    /// the hallway uploading. It walks: a tab per file in the order opened;
    /// the grey folder while names clash; each tab's mark; a tab keeping its
    /// folds, list and place across switches, and a tab not shown drawing
    /// nothing; a reply that lands in a hidden tab changing only its mark;
    /// the same file opened again showing its tab; Render settings' links
    /// showing or starting; Render settings opened on a file showing its tab;
    /// the arrows, Home and End; rows that left view while hidden dropping out
    /// of the selection; closing a background tab mid-upload, a tab with a
    /// waiting question (answered *Stop*), the shown tab by Cmd+W (Ctrl+W),
    /// and the last; and at the narrowest window, *N more* carrying its
    /// strongest mark, the long name cut in the middle, the list, and a tab
    /// shown from it taking the last slot.
    #[test]
    fn mac_note_1_each_file_has_its_tab_and_each_tab_keeps_its_own_state_in_a_real_browser() {
        let [kitchen, seq020, seq010, hallway] = THE_TABS_FILES;
        let ready = |file: &str, chosen: bool| {
            let mut rows: Vec<ACheckedRow> = (0..40)
                .map(|at| a_row(format!("//textures/wall_{at:03}.png").as_bytes(), Kind::Image, RowState::FoundOnYourComputer))
                .collect();
            rows.extend((0..3).map(|at| a_row(format!("//textures/floor_{at:03}.png").as_bytes(), Kind::Image, RowState::AlreadyOnTheMachine)));
            rows.push(a_row(b"//textures/old_reference.jpg", Kind::Image, RowState::SetAside));
            let mut held = WhatTheRunHolds::default();
            held.sittings.insert(keyed(SERVER, file), a_sitting_on(SERVER, file, rows));
            if chosen {
                held.selections.insert(keyed(SERVER, file), BTreeSet::from([0]));
            }
            held
        };
        let panel_of = |held: &WhatTheRunHolds, file: &str, known: &WhatElseIsKnown| {
            serde_json::to_value(the_panel_knowing(held, SERVER, file, None, known)).expect("it serialises")
        };
        let nothing = WhatElseIsKnown::default();
        // The kitchen, ready to upload, its first row chosen in *To upload*.
        let the_kitchen = panel_of(&ready(kitchen, true), kitchen, &nothing);
        // **Later**: that row uploaded and moved into the folded *Already on
        // the server*, still chosen.
        let mut moved = ready(kitchen, true);
        moved.sittings.get_mut(&keyed(SERVER, kitchen)).expect("the sitting").rows[0].state = RowState::AlreadyOnTheMachine;
        let the_kitchen_later = panel_of(&moved, kitchen, &nothing);
        let mut asks = ready(seq020, false);
        asks.overwrites.insert(keyed(SERVER, seq020), AnOverwrite { row: 0, location: b"/ephemeral/smoozy/jobs/x.png".to_vec(), jobs: Vec::new(), labels: Vec::new(), the_folder: None });
        let asking = panel_of(&asks, seq020, &nothing);
        let mut checks = WhatTheRunHolds::default();
        checks.checks_running.insert(keyed(SERVER, seq010), false);
        let checking = panel_of(&checks, seq010, &nothing);
        let mut misses = WhatTheRunHolds::default();
        misses.sittings.insert(keyed(SERVER, seq010), a_sitting_on(SERVER, seq010, vec![a_row(b"//tex/rain.png", Kind::Image, RowState::NotFound)]));
        let missing = panel_of(&misses, seq010, &nothing);
        let uploading = panel_of(&ready(hallway, false), hallway, &WhatElseIsKnown { uploading: Some((1, 3)), ..WhatElseIsKnown::default() });
        for (panel, mark) in [(&the_kitchen, ""), (&asking, "ask"), (&checking, "run"), (&missing, "bad"), (&uploading, "run")] {
            assert_eq!(panel["the_tabs_mark"], serde_json::json!(mark), "{}", panel["header_status"]);
        }
        let no_file = panel_of(&WhatTheRunHolds::default(), "", &nothing);
        // **The names, for every list of open files the walk hands over.**
        let mut names = serde_json::Map::new();
        let key = |files: &[&str]| files.iter().map(|one| one.bytes().map(|byte| byte.to_string()).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("|");
        for files in [
            &[][..], &[""][..], &[kitchen][..], &["", kitchen][..], &[kitchen, seq020][..], &[kitchen, seq020, seq010][..],
            &[kitchen, seq020, seq010, hallway][..], &[kitchen, seq020, seq010][..], &[kitchen, seq010][..], &[seq010][..],
            &[kitchen, seq010, seq020][..], &[kitchen, seq010, seq020, hallway][..],
        ] {
            let bytes: Vec<Vec<u8>> = files.iter().map(|one| one.as_bytes().to_vec()).collect();
            names.insert(key(files), serde_json::to_value(the_tabs_named(&bytes)).expect("it serialises"));
        }
        let byte_key = |file: &str| file.bytes().map(|byte| byte.to_string()).collect::<Vec<_>>().join(",");
        let answers = serde_json::json!({
            "files": THE_TABS_FILES,
            "panels": {
                byte_key(""): no_file, byte_key(kitchen): the_kitchen, byte_key(seq020): asking,
                byte_key(seq010): checking, byte_key(hallway): uploading,
            },
            "later": { "kitchen": the_kitchen_later, "seq010": missing },
            "names": names,
        });
        let mut stand_ins: Vec<(&str, &str)> = THE_CHECKS_STAND_INS
            .iter()
            .copied()
            .filter(|(name, _)| !matches!(*name, "document.mjs" | "the-underway-shape.js"))
            .collect();
        stand_ins.push(("the-value-drawn.js", "export function theValueIsDrawnInto(node, value) { node.textContent = value; } export function theValueDrawn(value) { const node = document.createElement('span'); node.textContent = value; return node; }"));
        let mut faults = Vec::new();
        for theme in ["light", "dark"] {
            let page = THE_TABS_PAGE.replace("THEME", theme).replace("ANSWERS", &answers.to_string());
            let Some(measured) = crate::surface::focus::a_page_with_stand_ins_in_a_real_browser("check-tabs", &page, &[], &stand_ins, None) else {
                return;
            };
            for fault in measured["faults"].as_array().expect("the faults are listed") {
                faults.push(format!("{theme}: {}", fault.as_str().unwrap_or_default()));
            }
        }
        assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    }

    /// The tabs test's page: the panel as piece 5 frames it with its tab row,
    /// the check's real page and stylesheet, and the walk.
    const THE_TABS_PAGE: &str = r#"<!doctype html>
<html lang="en" data-theme="THEME"><head><meta charset="utf-8"><link rel="stylesheet" href="smoozy.css">
<style>html,body{margin:0;height:100%;} #machineview{position:relative;height:100vh;} #out{display:none;}</style></head>
<body><div id="machineview">
<div class="sheetwrap" data-panel="chk"><div class="sheet" id="sheet" style="width:940px"><div class="cktabs" role="tablist" id="tabs"><button type="button" class="collapse" aria-label="Collapse">v</button></div><div class="shead"><div class="htitle" id="head"></div><span class="grow"></span></div><div class="suscroll" id="body"></div></div></div>
</div>
<pre id="out"></pre>
<script>
// **A page that cannot load says why**, rather than nothing.
window.addEventListener('error', (event) => { document.getElementById('out').textContent = JSON.stringify({ faults: ['the page did not load: ' + event.message + ' at ' + event.filename + ':' + event.lineno] }); });
const answers = ANSWERS;
const theTest = { acts: [], starts: [], hold: null, held: [] };
const keyOf = (bytes) => Array.from(bytes || []).join(',');
window.__TAURI__ = { core: { invoke: async (command, args) => {
  if (command === 'the_dependency_check_tabs') return structuredClone(answers.names[args.files.map(keyOf).join('|')]);
  if (command === 'the_dependency_check_panel') {
    const answer = structuredClone(answers.panels[keyOf(args.file)]);
    if (theTest.hold === keyOf(args.file)) return new Promise((go) => theTest.held.push(() => go(answer)));
    return answer;
  }
  if (command === 'the_check_is_started') theTest.starts.push([keyOf(args.file), args.fresh]);
  if (command === 'an_act_on_the_check') theTest.acts.push([args.act, keyOf(args.file), args.row]);
  return null;
} } };
</script>
<script type="module">
import { panels } from './a-server.js';
import { theCheckIsOpenedOn, theCheckIsShownOn } from './the-dependency-check.js';
const out = document.getElementById('out');
const faults = [];
const check = (ok, why) => { if (!ok) faults.push(why); };
try {
  // **A turn of the page's own work, with no timer**, so the walk spends no
  // virtual time: a timer nested this deep waits four milliseconds a time.
  const aTurn = () => new Promise((go) => { const line = new MessageChannel(); line.port1.onmessage = () => go(); line.port2.postMessage(0); });
  const settle = async () => { for (let at = 0; at < 24; at += 1) await aTurn(); };
  const enc = (text) => Array.from(new TextEncoder().encode(text));
  const [A, B, C, D] = answers.files.map(enc);
  const keyOf = (bytes) => bytes.join(',');
  const registered = panels[0];
  const sheet = document.getElementById('sheet');
  const theTabs = () => Array.from(document.querySelectorAll('#tabs .tabfit .cktab'));
  const read = (tab) => ({ name: tab.querySelector('.nmw').textContent, folder: tab.querySelector('.ktf') ? tab.querySelector('.ktf').textContent : null, on: tab.classList.contains('on'), mark: tab.querySelector('.ktm > i') ? tab.querySelector('.ktm > i').className : '' });
  const tabsRead = () => theTabs().map(read);
  const said = (tab) => tab.name + (tab.folder ? ' ' + tab.folder : '');
  const shown = () => { const one = tabsRead().find((tab) => tab.on); return one ? said(one) : null; };
  const tabOf = (name) => theTabs().find((tab) => said(read(tab)) === name);
  const press = async (element) => { element.click(); await settle(); };
  const rowNames = () => Array.from(document.querySelectorAll('#body .row .nm')).map((one) => one.textContent);
  const root = getComputedStyle(document.documentElement);
  const paint = (name) => { const p = document.createElement('span'); p.style.color = root.getPropertyValue(name).trim(); document.body.append(p); const v = getComputedStyle(p).color; p.remove(); return v; };
  const asBackground = (name) => { const p = document.createElement('span'); p.style.backgroundColor = root.getPropertyValue(name).trim(); document.body.append(p); const v = getComputedStyle(p).backgroundColor; p.remove(); return v; };

  registered.itIsDrawn({ head: document.getElementById('head'), body: document.getElementById('body'), tabs: document.getElementById('tabs') }, 's');
  await settle();

  // ── One tab per file, in the order opened ──
  await theCheckIsOpenedOn('s', A); await settle();
  check(JSON.stringify(theTest.starts) === JSON.stringify([[keyOf(A), false]]), 'Files did not start the kitchen once: ' + JSON.stringify(theTest.starts));
  check(JSON.stringify(tabsRead()) === JSON.stringify([{ name: 'kitchen_v14.blend', folder: null, on: true, mark: '' }]), 'one tab for the kitchen: ' + JSON.stringify(tabsRead()));
  const first = theTabs()[0];
  check(first.querySelector('.ktb').getAttribute('role') === 'tab' && first.querySelector('.ktb').getAttribute('aria-selected') === 'true', 'the tab is not a selected tab');
  check(first.querySelector('.ktx') && first.querySelector('.ktx').getAttribute('aria-label') === 'Close', 'the one tab has no ×');
  check(getComputedStyle(first.querySelector('.ktx')).visibility === 'visible', 'the shown tab\'s × is hidden');
  check(first.querySelector('.ktb').title === answers.files[0], 'the whole path is not on hover');
  check(rowNames().includes('wall_000.png'), 'the kitchen\'s rows are not drawn');
  await theCheckIsOpenedOn('s', B); await settle();
  await theCheckIsOpenedOn('s', C); await settle();
  check(JSON.stringify(tabsRead().map(said)) === JSON.stringify(['kitchen_v14.blend', 'shot.blend seq020', 'shot.blend seq010']), 'three tabs in the order opened, told apart: ' + JSON.stringify(tabsRead()));
  check(shown() === 'shot.blend seq010', 'the last opened is not shown');
  check((document.querySelector('#head h2 .hfold') || {}).textContent === 'seq010', 'the header does not name the folder');
  check(JSON.stringify(tabsRead().map((tab) => tab.mark)) === JSON.stringify(['', 'ask', 'spin']), 'the marks do not follow their headers: ' + JSON.stringify(tabsRead()));
  for (const tab of theTabs()) {
    const width = tab.getBoundingClientRect().width;
    // As wide as its name and folder, up to 320 (the UI audit, 2026-12-16;
    // 200 until then).
    check(width >= 159.5 && width <= 320.5, 'a tab is ' + width + ' wide');
    check(tab.querySelector('.ktm').getBoundingClientRect().width === 10, 'a mark\'s room is not kept');
  }
  check(getComputedStyle(tabOf('shot.blend seq010')).borderBottomColor === paint('--accent'), 'the shown tab is not underlined in the accent');
  check(getComputedStyle(tabOf('shot.blend seq020').querySelector('.ktm > i')).backgroundColor === asBackground('--busy-fill'), 'the question is not amber');
  check(getComputedStyle(tabOf('shot.blend seq020').querySelector('.ktf')).color === paint('--ink3'), 'the folder is not grey');
  check(getComputedStyle(tabOf('shot.blend seq020').querySelector('.ktx')).visibility === 'hidden', 'a hidden tab shows its ×');

  // ── Each tab keeps its folds, its list and its place; a tab not shown draws nothing ──
  await press(tabOf('kitchen_v14.blend').querySelector('.ktb'));
  check(shown() === 'kitchen_v14.blend' && rowNames().includes('wall_000.png'), 'the kitchen did not come back');
  const ignored = document.querySelector('#body details.cside[data-group="ignored"]');
  ignored.querySelector('summary').click(); await settle();
  check(ignored.open, 'the ignored group did not open');
  const theList = document.querySelector('#body .rows');
  theList.scrollTop = 300; theList.dispatchEvent(new Event('scroll')); await settle();
  const place = theList.scrollTop;
  check(place > 100, 'the list did not scroll: ' + place);
  await press(tabOf('shot.blend seq010').querySelector('.ktb'));
  check(!rowNames().some((name) => name.startsWith('wall_')), 'a hidden tab\'s rows are drawn');
  check(document.querySelectorAll('#sheet .rows').length <= 1 && !theList.isConnected, 'a hidden tab\'s list is in the page');
  await press(tabOf('kitchen_v14.blend').querySelector('.ktb'));
  check(document.querySelector('#body .rows') === theList, 'the kitchen\'s list was made again');
  check(Math.abs(theList.scrollTop - place) <= 2, 'the kitchen\'s place was lost: ' + theList.scrollTop + ' for ' + place);
  check(document.querySelector('#body details.cside[data-group="ignored"]').open, 'the kitchen\'s fold was lost');
  check(theTest.starts.length === 3, 'showing a tab started a check');

  // ── A reply landing in a hidden tab changes its mark and nothing shown ──
  answers.panels[keyOf(C)] = answers.later.seq010;
  theTest.hold = keyOf(C);
  await press(tabOf('shot.blend seq010').querySelector('.ktb'));
  await press(tabOf('kitchen_v14.blend').querySelector('.ktb'));
  theTest.hold = null;
  for (const go of theTest.held.splice(0)) go();
  await settle();
  check(shown() === 'kitchen_v14.blend' && rowNames().includes('wall_000.png') && !rowNames().includes('rain.png'), 'a late reply was drawn over the tab shown');
  check(read(tabOf('shot.blend seq010')).mark === 'bad', 'the late reply did not reach its tab\'s mark: ' + JSON.stringify(tabsRead()));

  // ── The same file opened again shows its tab; Render settings' links ──
  await theCheckIsShownOn('s', C); await settle();
  check(theTabs().length === 3 && shown() === 'shot.blend seq010', 'the way back added a tab or showed another');
  check(theTest.starts.length === 3, 'showing a check started one');
  await theCheckIsOpenedOn('s', A, { fresh: true }); await settle();
  check(theTabs().length === 3 && shown() === 'kitchen_v14.blend', 'opening an open file added a tab');
  check(JSON.stringify(theTest.starts[3]) === JSON.stringify([keyOf(A), true]), 'the stale link did not start a fresh check');
  registered.aFileIsOpenedBeside('s', B); await settle();
  check(shown() === 'shot.blend seq020', 'Render settings on an open file did not show its tab');
  registered.aFileIsOpenedBeside('s', D); await settle();
  check(theTabs().length === 3 && shown() === 'shot.blend seq020', 'Render settings on a file with no tab moved the tabs');

  // ── One Tab stop: the arrows, Home and End ──
  const key = async (name) => { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true })); await settle(); };
  tabOf('shot.blend seq020').querySelector('.ktb').focus();
  await key('ArrowLeft');
  check(shown() === 'kitchen_v14.blend' && document.activeElement === tabOf('kitchen_v14.blend').querySelector('.ktb'), '← did not show and focus the tab to the left');
  await key('End');
  check(shown() === 'shot.blend seq010' && document.activeElement === tabOf('shot.blend seq010').querySelector('.ktb'), 'End did not go to the last tab');
  await key('Home');
  check(shown() === 'kitchen_v14.blend', 'Home did not go to the first tab');
  const stops = Array.from(document.querySelectorAll('#tabs button')).filter((one) => one.tabIndex === 0 && !one.hidden).map((one) => one.className);
  check(JSON.stringify(stops) === JSON.stringify(['ktb', 'ktx', 'collapse']), 'the row is not one Tab stop, then its ×: ' + JSON.stringify(stops));
  await key('ArrowRight');
  check(shown() === 'shot.blend seq020', '→ did not show the tab to the right');

  // ── Rows that left view while their tab was hidden leave the selection ──
  answers.panels[keyOf(A)] = answers.later.kitchen;
  await press(tabOf('kitchen_v14.blend').querySelector('.ktb'));
  check(theTest.acts.some((act) => act[0] === 'let-go-of-folded-rows' && act[1] === keyOf(A)), 'a chosen row folded away while hidden stayed chosen: ' + JSON.stringify(theTest.acts));

  // ── Closing ──
  await theCheckIsOpenedOn('s', D); await settle();
  check(read(tabOf('hallway_lighting_final_approved_v3.blend')).mark === 'spin', 'the upload does not turn its mark');
  await press(tabOf('kitchen_v14.blend').querySelector('.ktb'));
  const acted = theTest.acts.length;
  await press(tabOf('hallway_lighting_final_approved_v3.blend').querySelector('.ktx'));
  check(!tabOf('hallway_lighting_final_approved_v3.blend') && theTabs().length === 3 && shown() === 'kitchen_v14.blend', 'closing a background tab mid-upload moved the tab shown');
  check(theTest.acts.length === acted, 'closing a tab mid-upload sent an act: ' + JSON.stringify(theTest.acts.slice(acted)));
  await press(tabOf('shot.blend seq020').querySelector('.ktx'));
  check(JSON.stringify(theTest.acts.slice(acted)) === JSON.stringify([['stop-the-overwrite', keyOf(B), null]]), 'closing a tab with a question did not answer Stop: ' + JSON.stringify(theTest.acts.slice(acted)));
  check(JSON.stringify(tabsRead().map(said)) === JSON.stringify(['kitchen_v14.blend', 'shot.blend']), 'the other shot.blend kept its folder: ' + JSON.stringify(tabsRead()));
  tabOf('kitchen_v14.blend').querySelector('.ktb').focus();
  document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true, cancelable: true })); await settle();
  check(theTabs().length === 2, 'Delete closed a tab');
  const meta = navigator.platform.startsWith('Mac');
  document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'w', metaKey: meta, ctrlKey: !meta, bubbles: true, cancelable: true })); await settle();
  check(JSON.stringify(tabsRead().map(said)) === JSON.stringify(['shot.blend']) && shown() === 'shot.blend', 'Cmd+W did not close the shown tab and show the next: ' + JSON.stringify(tabsRead()));
  check(document.activeElement === tabOf('shot.blend').querySelector('.ktb'), 'the focus left the row when the shown tab closed');
  await press(tabOf('shot.blend').querySelector('.ktx'));
  check(document.getElementById('head').childElementCount === 0 && document.getElementById('body').childElementCount === 0, 'the last tab closed left the panel drawn');

  // ── The narrowest window: N more, the strongest mark, the cut name ──
  answers.panels[keyOf(C)] = answers.later.seq010;
  sheet.style.width = '560px';
  // **A panel made afresh**, as `web/a-server.js` makes one after the last tab.
  document.querySelectorAll('#tabs .tabfit, #tabs .tmore').forEach((one) => one.remove());
  registered.itIsDrawn({ head: document.getElementById('head'), body: document.getElementById('body'), tabs: document.getElementById('tabs') }, 's');
  await settle();
  for (const file of [A, C, B, D]) { await theCheckIsOpenedOn('s', file); await settle(); }
  const more = document.querySelector('#tabs .tmore');
  const collapse = document.querySelector('#tabs .collapse');
  check(JSON.stringify(tabsRead().map(said)) === JSON.stringify(['kitchen_v14.blend', 'hallway_lighting_final_approved_v3.blend']), 'at 560 pixels the row is not the first tab and the shown one: ' + JSON.stringify(tabsRead()));
  check(more && !more.hidden && more.textContent.replace(/\s+/g, ' ').trim() === '2 more', 'N more does not read 2 more: ' + (more && more.textContent));
  check(more && more.querySelector('.ktm > i') && more.querySelector('.ktm > i').className === 'ask', 'N more does not carry the waiting question\'s amber over the red');
  const row = document.getElementById('tabs').getBoundingClientRect();
  for (const tab of theTabs()) {
    const box = tab.getBoundingClientRect();
    check(box.width >= 159.5 && box.width <= 320.5, 'at 560 a tab is ' + box.width + ' wide');
    check(box.right <= more.getBoundingClientRect().left + 0.5, 'a tab runs under N more');
  }
  check(more.getBoundingClientRect().right <= collapse.getBoundingClientRect().left + 0.5 && collapse.getBoundingClientRect().right <= row.right + 0.5, 'N more or the collapse control runs off the row');
  const hall = tabOf('hallway_lighting_final_approved_v3.blend');
  const start = hall.querySelector('.kth'), end = hall.querySelector('.ktt');
  check(start && end && start.scrollWidth > start.clientWidth, 'the long name is not cut');
  check(end && end.textContent === 'd_v3.blend' && end.scrollWidth <= end.clientWidth + 0.5 && end.getBoundingClientRect().right <= hall.querySelector('.ktx').getBoundingClientRect().left + 0.5, 'the end of the long name is not whole');
  const short = tabOf('kitchen_v14.blend').querySelector('.kth');
  // Seventeen letters may be cut, but only where the tabs fill the row: in a
  // wide face the two names do not both fit at 560.
  const spare = more.getBoundingClientRect().left - Math.max(...theTabs().map((tab) => tab.getBoundingClientRect().right));
  check(short.scrollWidth <= short.clientWidth + 0.5 || spare < 12, 'a short name was cut with ' + spare + ' pixels to spare');
  await press(more);
  const list = document.querySelector('#tabs .tablist-menu');
  const listed = list ? Array.from(list.querySelectorAll('button')).map((one) => one.textContent) : [];
  // **The tab whose slot the shown one took heads the list**, the rest in
  // the order they were opened.
  check(JSON.stringify(listed) === JSON.stringify(['shot.blendseq010', 'shot.blendseq020']), 'the list is not the hidden tabs: ' + JSON.stringify(listed));
  check(list && list.getBoundingClientRect().right <= sheet.getBoundingClientRect().right + 0.5 && list.getBoundingClientRect().top >= row.bottom - 6, 'the list is not under the row, inside the panel');
  check(list && list.querySelectorAll('.ktm > i').length === 2, 'the list does not carry each tab\'s mark');
  await press(list.querySelector('button'));
  check(!document.querySelector('#tabs .tablist-menu'), 'the list stayed open');
  check(JSON.stringify(tabsRead().map(said)) === JSON.stringify(['kitchen_v14.blend', 'shot.blend seq010']) && shown() === 'shot.blend seq010', 'a tab shown from the list did not take the last slot: ' + JSON.stringify(tabsRead()));
  await press(more);
  const again = Array.from(document.querySelectorAll('#tabs .tablist-menu button')).map((one) => one.textContent);
  check(JSON.stringify(again) === JSON.stringify(['shot.blendseq020', 'hallway_lighting_final_approved_v3.blend']), 'the list after it is not the others in order: ' + JSON.stringify(again));
} catch (error) {
  faults.push(String(error && error.stack || error));
}
out.textContent = JSON.stringify({ faults });
</script></body></html>"#;

    /// **Round 4, note 6, the fresh look's point 3: a folder row whose files
    /// another file's upload carried reads *Uploading* until that upload ends**,
    /// its landed files with the rest, rather than going back to *To upload*
    /// with *Upload* offering it while that upload still runs (`Dependency
    /// Upload & Remap` A9h). The check after the upload settles it.
    #[test]
    fn round_4_note_6_a_folder_row_another_upload_carried_reads_uploading_until_it_ends() {
        use crate::the_found_files_sent::AnotherFilesSend;
        let server = "f5f5f5f5f5f5f5f5f5f5f5f5f5f50007";
        let b = "/Users/a/kitchen/b.blend";
        let cache = a_row_found_at(b"//cache", Kind::FluidCacheFolder, b"/Users/a/kitchen/cache", HowResolved::TheRecordedLocationItself);
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(server, b), a_sitting_on(server, b, vec![cache]));
        let landed = |published: bool| WhatElseIsKnown {
            the_other_sends: vec![AnotherFilesSend {
                file: "/Users/a/kitchen/a.blend".to_string(),
                files: vec![
                    (the_landing_of(b"/Users/a/kitchen/cache/a.bphys"), MB, published),
                    (the_landing_of(b"/Users/a/kitchen/cache/b.bphys"), MB, published),
                ],
            }],
            ..WhatElseIsKnown::default()
        };
        let panel = the_panel_knowing(&held, server, b, None, &landed(true));
        assert!(panel.the_foot.is_none(), "Upload offers a folder that upload carried");
        // **Its own bar, which says it is uploading** (`§ Tabs`, the second pass).
        assert!(every_row(panel.the_table.as_ref().expect("a table")).iter().any(|row| row.upload_progress.is_some()));
        // **Once that upload has ended, the row is the press's to decide again.**
        let ended = the_panel_knowing(&held, server, b, None, &WhatElseIsKnown::default());
        assert!(ended.the_foot.is_some());
    }

    /// **Round 4, note 6, fix 5: B's files riding A's upload count as uploading
    /// in B's summary and strip**, published of carried, never as files to
    /// upload (`Dependency Upload & Remap` A9h). Until then B's strip read *2
    /// files to upload* while B's control offered none.
    #[test]
    fn round_4_note_6_fix_5_files_riding_another_upload_count_as_uploading() {
        use crate::the_found_files_sent::AnotherFilesSend;
        let server = "f5f5f5f5f5f5f5f5f5f5f5f5f5f50006";
        let b = "/Users/a/kitchen/b.blend";
        let (wood, bark, tile) = (&b"/Users/a/kitchen/tex/wood.png"[..], &b"/Users/a/kitchen/tex/bark.png"[..], &b"/Users/a/kitchen/tex/tile.png"[..]);
        let mut landed = a_row_found_at(b"//tex/bark.png", Kind::Image, bark, HowResolved::TheRecordedLocationItself);
        landed.state = RowState::AlreadyOnTheMachine;
        let rows = vec![
            a_row_found_at(b"//tex/wood.png", Kind::Image, wood, HowResolved::TheRecordedLocationItself),
            landed,
            a_row_found_at(b"//tex/tile.png", Kind::Image, tile, HowResolved::TheRecordedLocationItself),
        ];
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(server, b), a_sitting_on(server, b, rows));
        let known = WhatElseIsKnown {
            on_its_way: vec![the_landing_of(wood)],
            the_other_sends: vec![AnotherFilesSend {
                file: "/Users/a/kitchen/a.blend".to_string(),
                files: vec![
                    (the_landing_of(wood), MB, false),
                    (the_landing_of(bark), MB, true),
                    (the_landing_of(b"/Users/a/kitchen/tex/elsewhere.png"), MB, false),
                ],
            }],
            ..WhatElseIsKnown::default()
        };
        let panel = the_panel_knowing(&held, server, b, None, &known);
        assert_eq!(the_strip_reads(&panel), "Uploading 1 of 2");
        assert_eq!(the_summary_reads(&panel), "Nothing is missing. Uploading 1 of 2 files, 2.0 MB · 1 file to upload, 1.0 MB · 1 file already on the server, 1.0 MB.");
        assert_eq!(reads(&panel.the_foot.as_ref().expect("a foot").upload), "Upload 1 file (1.0 MB)");
    }

    // ════════════════════════════════════════════════════════════════════════
    // Round 5 on the 0.4.0 test copy, note 5: the slow app
    // ════════════════════════════════════════════════════════════════════════

    /// **How many rows the Creator's production files held** (note 5).
    const A_PRODUCTION_FILES_ROWS: usize = 16_600;

    /// **A production-size check in the middle of its upload** — the trace's
    /// own shape (`Audits/Build/Step 11/Round 5, the slow app — the trace.md`):
    /// one image row per file, paths about 90 bytes long, every file on one
    /// upload and half of them landed. A tenth of the rows sit inside one of
    /// many linked `.blend` files, and another file's send carries a part of
    /// the same files, as two files at once do.
    fn a_production_check_mid_upload(server: &str, file: &str) -> (WhatTheRunHolds, WhatElseIsKnown, Vec<MachineLocation>) {
        use crate::the_found_files_sent::AnotherFilesSend;
        let mut rows = Vec::with_capacity(A_PRODUCTION_FILES_ROWS);
        let mut landings = Vec::with_capacity(A_PRODUCTION_FILES_ROWS);
        let mut progress = Vec::with_capacity(A_PRODUCTION_FILES_ROWS);
        for at in 0..A_PRODUCTION_FILES_ROWS {
            let local = format!("/Users/artist/Projects/Feature/assets/set_{:03}/surface_{at:05}_basecolor_4k.png", at % 400);
            let mut one = a_row_found_at(format!("//textures/surface_{at:05}_basecolor_4k.png").as_bytes(), Kind::Image, local.as_bytes(), HowResolved::TheRecordedLocationItself);
            if at % 10 == 0 {
                one.holding = HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(format!("/Users/artist/Projects/Feature/libs/lib_{:04}.blend", at / 10).as_bytes()));
            }
            let landed = at % 2 == 0;
            if landed {
                one.state = RowState::AlreadyOnTheMachine;
            }
            let landing = the_landing_of(local.as_bytes());
            progress.push((landing.clone(), if landed { MB } else { MB / 3 }, MB, !landed));
            landings.push(landing);
            rows.push(one);
        }
        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(keyed(server, file), a_sitting_on(server, file, rows));
        let on_its_way: Vec<MachineLocation> = landings.iter().skip(1).step_by(2).cloned().collect();
        let known = WhatElseIsKnown {
            uploading: Some((A_PRODUCTION_FILES_ROWS / 2, A_PRODUCTION_FILES_ROWS)),
            upload_size: Some(A_PRODUCTION_FILES_ROWS as u64 * MB),
            the_upload_bar: None, upload_progress: progress,
            on_its_way,
            the_other_sends: vec![AnotherFilesSend {
                file: "/Users/artist/Projects/Feature/shot_020.blend".to_string(),
                files: landings.iter().take(4_000).enumerate().map(|(at, one)| (one.clone(), MB, at % 2 == 0)).collect(),
            }],
            ..WhatElseIsKnown::default()
        };
        (held, known, landings)
    }

    /// **The progress ask, the whole panel and *Render*'s hold at 16,600 rows,
    /// mid-upload, each well inside a generous ceiling** — `Dependency Upload &
    /// Remap` G14e. Before: every row was matched against every file of the
    /// upload, under the check's lock, about 250 s for each ask at this size
    /// in this unoptimised build (the trace), and longer for the panel and the
    /// hold. The ceiling is far above what the lookup takes, so only the square
    /// coming back fails it.
    #[test]
    fn round_5_note_5_the_progress_ask_and_the_whole_panel_at_production_size() {
        let server = "5a5a5a5a5a5a5a5a5a5a5a5a5a5a0001";
        let file = "/Users/artist/Projects/Feature/shot_010.blend";
        let (held, known, _) = a_production_check_mid_upload(server, file);
        let started = std::time::Instant::now();
        let bars = the_bars_knowing(&held, server, file, &known);
        let the_progress_ask = started.elapsed();
        assert_eq!(bars.rows.len(), A_PRODUCTION_FILES_ROWS / 2, "every row still uploading has its bar");
        let started = std::time::Instant::now();
        let panel = the_panel_knowing(&held, server, file, None, &known);
        let the_whole_panel = started.elapsed();
        let with_a_bar = every_row(panel.the_table.as_ref().expect("a table"))
            .iter()
            .filter(|row| row.upload_progress.is_some())
            .count();
        assert_eq!(with_a_bar, A_PRODUCTION_FILES_ROWS / 2, "the panel's bars are the progress ask's");
        assert_eq!(panel.the_sends_stand, bars.the_sends_stand);
        eprintln!("16,600 rows mid-upload: the progress ask {the_progress_ask:?}, the whole panel {the_whole_panel:?}");
        assert!(the_progress_ask < std::time::Duration::from_secs(5), "the progress ask took {the_progress_ask:?}");
        assert!(the_whole_panel < std::time::Duration::from_secs(20), "the whole panel took {the_whole_panel:?}");
    }

    /// **`Dependency Upload & Remap` G14e: a send's file endings are told at most twice a second, and the
    /// last of a burst is always told.** Before, every ending told the panel,
    /// Render Settings and Transfers at once, dozens of times a second while
    /// small files landed.
    #[test]
    fn round_5_note_5_a_sends_endings_are_told_at_most_twice_a_second() {
        let start = std::time::Instant::now();
        let at = |millis: u64| start + std::time::Duration::from_millis(millis);
        let mut told = TheEndingsTold::default();
        assert_eq!(told.a_file_ended(at(0)), AnEndingIsTold::Now);
        assert_eq!(told.a_file_ended(at(100)), AnEndingIsTold::After(std::time::Duration::from_millis(400)));
        // **Every ending until then is in the one owed tell.**
        for millis in [150, 300, 499] {
            assert_eq!(told.a_file_ended(at(millis)), AnEndingIsTold::AlreadyOwed);
        }
        told.the_owed_tell_is_made(at(500));
        assert_eq!(told.a_file_ended(at(700)), AnEndingIsTold::After(std::time::Duration::from_millis(300)));
        told.the_owed_tell_is_made(at(1_000));
        // **An ending after a quiet half second is told at once.**
        assert_eq!(told.a_file_ended(at(1_600)), AnEndingIsTold::Now);
        // **The door tells through it**, and the walk's count is told no more
        // often.
        let working = the_working_half();
        let moved = working.split("fn a_transfer_moved(&self) {").nth(1).expect("the door").split("\n    }\n").next().unwrap();
        assert!(moved.contains(".a_file_ended(") && moved.contains("AnEndingIsTold::After(wait)"));
        assert_eq!(A_SENDS_ENDINGS_ARE_TOLD_AT_MOST_EVERY, std::time::Duration::from_millis(500));
        assert!(include_str!("../checking_a_file.rs").contains("const HOW_OFTEN_THE_WALK_TELLS_THE_PANEL: std::time::Duration = std::time::Duration::from_millis(500);"));
    }

    /// **The page draws only the rows on screen, at 16,600 rows, in a real
    /// browser** (`Dependency Upload & Remap` G14e). The whole panel of a
    /// production-size check mid-upload is drawn as the application answers it;
    /// then a byte report, a scroll to the middle, a redraw there, a scroll to
    /// the end, the folded group opened and shut, and a click and ↓.
    ///
    /// - every group's heading and count is drawn, and fewer than a thousand
    ///   rows, where every one of the 16,600 was (332,000 elements, and one
    ///   and a half seconds frozen laying them out — the trace);
    /// - the list is as long as all its rows, and wherever it is scrolled the
    ///   rows in view are drawn, with the bar the last byte report gave them;
    /// - a byte report moves the drawn rows' bars;
    /// - a redraw keeps the row in view where it was, in the same list;
    /// - the folded group opened draws its rows, and shut lets them go;
    /// - ↓ chooses the next row from the answer.
    ///
    /// **It counts what is built rather than timing it**: headless Chrome runs
    /// the page on its own clock, which does not move while a script runs.
    /// Skipped, and says so, where Chrome is absent.
    #[test]
    fn round_5_note_5_the_page_draws_only_the_rows_on_screen_at_production_size() {
        let server = "5a5a5a5a5a5a5a5a5a5a5a5a5a5a0004";
        let file = "/Users/artist/Projects/Feature/shot_010.blend";
        let (held, known, _) = a_production_check_mid_upload(server, file);
        let panel = the_panel_knowing(&held, server, file, None, &known);
        let bars = the_bars_knowing(&held, server, file, &known);
        let mut later = serde_json::to_value(&bars).expect("it serialises");
        for one in later["rows"].as_array_mut().expect("the bars") {
            let max = one["bar"]["max"].as_u64().expect("a size");
            one["bar"]["value"] = serde_json::json!(max * 2 / 3);
        }
        let page = THE_WINDOW_PAGE
            .replace("ANSWER", &serde_json::to_string(&panel).expect("it serialises"))
            .replace("BARS", &later.to_string());
        let stand_ins: Vec<(&str, &str)> =
            THE_CHECKS_STAND_INS.iter().copied().filter(|(name, _)| *name != "document.mjs").collect();
        let Some(measured) = crate::surface::focus::a_page_with_stand_ins_in_a_real_browser("check-window", &page, &[], &stand_ins, None) else {
            return;
        };
        let faults: Vec<String> = measured["faults"]
            .as_array()
            .expect("the faults are listed")
            .iter()
            .map(|one| one.as_str().unwrap_or_default().to_string())
            .collect();
        eprintln!("the page at 16,600 rows: {}", measured["seen"]);
        assert!(faults.is_empty(), "{} faults:\n{}\n{}", faults.len(), faults.join("\n"), measured["seen"]);
    }

    /// The page for the window test. `ANSWER` is the whole panel and `BARS` a
    /// byte report with every bar at two thirds.
    const THE_WINDOW_PAGE: &str = r#"<!doctype html>
<html lang="en" data-theme="light"><head><meta charset="utf-8"><link rel="stylesheet" href="smoozy.css">
<style>html,body{margin:0;height:100%;} #machineview{position:relative;height:100vh;} #out{display:none;}</style></head>
<body><div id="machineview">
<div class="sheetwrap" data-panel="chk"><div class="sheet"><div class="shead"><div class="htitle" id="head"></div><span class="grow"></span></div><div class="suscroll" id="body"></div></div></div>
</div>
<pre id="out"></pre>
<script>
const answer = ANSWER;
const bars = BARS;
const theTest = { acts: [] };
window.__TAURI__ = { core: { invoke: async (command, args) => {
  if (command === 'the_dependency_check_panel') return structuredClone(answer);
  if (command === 'the_dependency_check_progress') return structuredClone(bars);
  if (command === 'an_act_on_the_check') {
    theTest.acts.push([args.act, args.row]);
    setTimeout(() => globalThis.told['the-dependency-check:an-act']({ said: { server: args.server, file: answer.file } }), 0);
  }
  return null;
} } };
</script>
<script type="module">
import { panels } from './a-server.js';
import './the-dependency-check.js';
const out = document.getElementById('out');
const faults = [];
const seen = {};
const check = (ok, why) => { if (!ok) faults.push(why); };
window.addEventListener('error', (error) => faults.push('the page failed: ' + error.message));
try {
  // **Long enough on the page's own clock for a frame**, which is when a
  // scroll is told.
  const settle = async () => { for (let at = 0; at < 12; at += 1) await new Promise((go) => setTimeout(go, 20)); };
  panels[0].itIsDrawn({ head: document.getElementById('head'), body: document.getElementById('body') }, 'server');
  await settle();
  const list = document.querySelector('#body .rows');
  const drawn = () => document.querySelectorAll('#body .row').length;
  const groups = answer.the_table.groups;
  const all = groups.reduce((sum, group) => sum + group.rows.length, 0);
  const found = groups.find((group) => group.which === 'found');
  seen.rows = all;
  seen.drawnAtFirst = drawn();
  check(all === 16600, 'the answer holds ' + all + ' rows');
  check(drawn() > 20 && drawn() < 1000, drawn() + ' rows drawn of ' + all);
  // ── Every heading and its count ──
  for (const group of groups) {
    const folded = document.querySelector('#body details[data-group="' + group.which + '"]');
    check(folded, 'no heading for ' + group.which);
    const figure = group.how_many.pieces.find((piece) => piece.value !== null && piece.value !== undefined);
    if (folded && figure) check(folded.querySelector('summary .k').textContent.includes(figure.value), group.which + ' does not count ' + figure.value);
  }
  check(list.scrollHeight > found.rows.length * 30, 'the list is ' + list.scrollHeight + ' tall for ' + found.rows.length + ' open rows');
  seen.tall = list.scrollHeight;
  // ── A byte report moves the drawn bars, two thirds of each ──
  globalThis.told['transfers:moved']({});
  await settle();
  // **A scroll as the window tells it**: headless Chrome draws no frame on its
  // own clock, and a frame is when a scroll is told.
  const scrollTo = async (top) => { list.scrollTop = top; list.dispatchEvent(new Event('scroll')); await settle(); };
  const theBarsRead = () => [...document.querySelectorAll('#body .row progress')].map((one) => Math.floor(100 * one.value / one.max));
  seen.barsDrawn = theBarsRead().length;
  check(theBarsRead().length > 0 && theBarsRead().every((one) => one === 66), 'a byte report left bars at ' + JSON.stringify([...new Set(theBarsRead())]));
  // ── The middle: the rows in view are drawn, with the last report's bar ──
  const theRowAt = (y) => {
    const box = list.getBoundingClientRect();
    const hit = document.elementFromPoint(box.left + 40, box.top + y);
    return hit ? hit.closest('.row') : null;
  };
  await scrollTo(Math.round(list.scrollHeight / 2));
  const middle = theRowAt(list.clientHeight / 2);
  check(middle, 'nothing is drawn in the middle of the list');
  check(drawn() < 1000, drawn() + ' rows drawn in the middle');
  check(theBarsRead().every((one) => one === 66), 'a row drawn later lost the last report: ' + JSON.stringify([...new Set(theBarsRead())]));
  seen.drawnInTheMiddle = drawn();
  // ── A redraw keeps the row in view where it stands, in the same list ──
  const first = theRowAt(8);
  const before = first ? { key: first.dataset.key, top: first.getBoundingClientRect().top } : null;
  globalThis.told['the-dependency-check:an-act']({ said: { server: 'server', file: answer.file } });
  await settle();
  check(document.querySelector('#body .rows') === list, 'the redraw made a new list');
  const after = before ? [...document.querySelectorAll('#body .row')].find((one) => one.dataset.key === before.key) : null;
  check(after && Math.abs(after.getBoundingClientRect().top - before.top) < 1, 'the row in view moved on a redraw: ' + JSON.stringify(before) + ' to ' + (after ? after.getBoundingClientRect().top : 'gone'));
  // ── The end of the list: its last row is drawn and in view ──
  await scrollTo(list.scrollHeight);
  const last = found.rows[found.rows.length - 1];
  const theLast = document.querySelector('#body .row[data-row="' + last.at + '"]');
  check(theLast, 'the last row is not drawn at the end of the list');
  if (theLast) {
    const box = list.getBoundingClientRect(); const row = theLast.getBoundingClientRect();
    check(row.bottom <= box.bottom + 1 && row.top >= box.top - 1, 'the last row is not in view at the end');
  }
  // ── The folded group opened draws its rows; shut, lets them go ──
  const already = document.querySelector('#body details[data-group="already-there"]');
  check(already && !already.open, 'Already on the server did not start folded');
  check(already.querySelectorAll('.row').length === 0, 'the folded group drew its rows');
  already.querySelector('summary').click();
  await settle();
  seen.drawnOpened = already.querySelectorAll('.row').length;
  check(already.open && already.querySelectorAll('.row').length > 0, 'the group opened drew no rows');
  check(drawn() < 1000, drawn() + ' rows drawn with the group open');
  already.querySelector('summary').click();
  await settle();
  check(!already.open && already.querySelectorAll('.row').length === 0, 'the group shut kept its rows');
  // ── A click on a row in view, then ↓ chooses the next row of the answer ──
  await scrollTo(Math.round(list.scrollHeight / 3));
  const pressed = theRowAt(list.clientHeight / 3);
  check(pressed && pressed.dataset.box, 'no row to press');
  if (pressed) {
    const on = pressed.querySelector('.nm');
    on.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true, button: 0 }));
    on.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, button: 0 }));
    await settle();
    const at = found.rows.findIndex((row) => row.at === pressed.dataset.row);
    (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }));
    // **The redraw after the act moves the focus**; it is waited for, since
    // carrying a 16,600-row answer takes the page a while on its own clock.
    const theNext = 'row-' + found.rows[at + 1].at;
    for (let tries = 0; tries < 20 && !(document.activeElement && document.activeElement.dataset && document.activeElement.dataset.box === theNext); tries += 1) await settle();
    check(JSON.stringify(theTest.acts) === JSON.stringify([['choose-a-row', Number(pressed.dataset.row)], ['choose-a-row', Number(found.rows[at + 1].at)]]), 'the presses sent ' + JSON.stringify(theTest.acts));
    const focused = document.activeElement;
    check(focused && focused.dataset && focused.dataset.box === 'row-' + found.rows[at + 1].at, 'the focus is not on the next row but on ' + (focused ? focused.tagName + ' ' + (focused.dataset ? focused.dataset.box : '') : 'nothing') + ', pressed ' + pressed.dataset.box);
  }
  out.textContent = JSON.stringify({ faults, seen });
} catch (error) {
  out.textContent = JSON.stringify({ error: String(error && error.stack || error), faults: faults.concat([String(error && error.stack || error)]), seen });
}
</script></body></html>
"#;

    /// ***Render*'s hold, read from the register, at 16,600 rows** (`Dependency
    /// Upload & Remap` A9h and `Dependency Upload & Remap` G14e): another file's send carries 16,600 files, and
    /// only the last of this check's rows sends one of them, so every row is
    /// asked whether it is on its way. Before: every row against every file,
    /// under the check's lock, on the drawing thread whenever Render Settings
    /// asked.
    #[test]
    fn round_5_note_5_renders_hold_at_production_size() {
        use crate::the_found_files_sent::{the_sends_this_run, AFileSent, ASend};
        let server = "5a5a5a5a5a5a5a5a5a5a5a5a5a5a0002";
        let file = "/Users/artist/Projects/Feature/shot_010.blend";
        let (held, _, landings) = a_production_check_mid_upload(server, file);
        let mut held = held;
        for one in &mut held.sittings.get_mut(&keyed(server, file)).expect("the sitting").rows {
            one.state = RowState::FoundOnYourComputer;
        }
        let request = Identity::issue(IdentityKind::Operation).expect("randomness");
        the_sends_this_run().lock().expect("the register").push(ASend {
            request: request.clone(),
            server: server.to_string(),
            file: "/Users/artist/Projects/Feature/shot_020.blend".to_string(),
            files: (1..A_PRODUCTION_FILES_ROWS)
                .map(|at| the_landing_of(format!("/Users/artist/Projects/Other/assets/set_{:03}/surface_{at:05}_basecolor_4k.png", at % 400).as_bytes()))
                .chain(landings.last().cloned())
                .map(|one| AFileSent { landing: one.as_bytes().to_vec(), size: MB, transfer: None, ended: None })
                .collect(),
            readings: Default::default(),
        });
        let held = Mutex::new(held);
        let started = std::time::Instant::now();
        let hold = what_holds_render(&held, server, file);
        let took = started.elapsed();
        the_sends_this_run().lock().expect("the register").retain(|send| send.request != request);
        assert_eq!(hold, Some(WhyRenderIsHeld::ItsFilesAreUploadingWithAnotherFile));
        eprintln!("16,600 rows: Render's hold {took:?}");
        // **Before: about 2 s here**, each row's landing compared with all
        // 16,600 files; about 0.1 s through the lookup.
        assert!(took < std::time::Duration::from_millis(1_500), "Render's hold took {took:?}");
    }

    /// **The standing at an upload's end, at 16,600 rows** (`Dependency Upload &
    /// Remap` V11, `Dependency Upload & Remap` V12 and `Dependency Upload & Remap` G14e): the rows left out are worked out once, not once
    /// for every row. Before: about 8.5 minutes under the check's lock at this
    /// size (the trace), at the end of every upload and again at the end of
    /// the check after it.
    #[test]
    fn round_5_note_5_the_standing_at_an_uploads_end_at_production_size() {
        /// A record that is not there, counting how often it is asked for.
        struct NoRecord(std::sync::atomic::AtomicUsize);
        impl crate::uploading::TheRecordAnUploadWrites for NoRecord {
            fn with_the_record(&self, _act: &mut dyn FnMut(&rusqlite::Connection)) -> bool {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                false
            }
        }
        let server = "5a5a5a5a5a5a5a5a5a5a5a5a5a5a0003";
        let file = "/Users/artist/Projects/Feature/shot_010.blend";
        let (held, _, _) = a_production_check_mid_upload(server, file);
        let of = held.sittings.get(&keyed(server, file)).and_then(|sitting| sitting.of.clone()).expect("the sitting's file");
        let held = Mutex::new(held);
        let started = std::time::Instant::now();
        let record = NoRecord(Default::default());
        crate::the_found_files_sent::the_standing_is_brought_up_to_date(&record, &held, &of);
        let took = started.elapsed();
        eprintln!("16,600 rows: the standing at an upload's end {took:?}");
        assert!(took < std::time::Duration::from_secs(10), "the standing took {took:?}");
        // **The record is read once for the 1,660 linked files, not once for
        // each** (the fresh look's point on the same work): read, then written.
        let asked = record.0.load(std::sync::atomic::Ordering::Relaxed);
        assert!(asked <= 2, "the record was asked for {asked} times");
        // **The states it counts are the panel's**: a row left out counts as
        // set aside, every other row as it stands.
        let held = held.lock().expect("the run");
        let sitting = held.sittings.get(&keyed(server, file)).expect("the sitting");
        let once = the_states_the_standing_counts(sitting);
        let left_out = the_rows_left_out(sitting);
        assert_eq!(once.len(), sitting.rows.len());
        for (at, state) in once.iter().enumerate() {
            let expected = if left_out.contains(&at) { RowState::SetAside } else { sitting.rows[at].state };
            assert_eq!(*state, expected, "row {at}");
        }
    }
    // ── Round 5 on the 0.4.0 test copy: the dependency check ──────────────────

    fn a_round_5_sitting() -> ASitting {
        use smoozy_dependencies::record::MachineKey;
        let mut sitting = a_sitting(vec![
            a_row(b"//lib/props.blend", Kind::Library, RowState::FoundOnYourComputer),
            a_row(b"//tex/wood.png", Kind::Image, RowState::FoundOnYourComputer),
        ]);
        sitting.of = Some(crate::checking_a_file::TheSittingIsOf {
            server: SERVER.to_string(),
            file: FILE.to_string(),
            root: MachineLocation::composed(FILE.as_bytes().to_vec()),
            holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(FILE.as_bytes())),
            with: a_blender(),
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            layout: None,
        });
        sitting
    }

    /// **`Dependency Upload & Remap` G14f: a linked `.blend` the check did not
    /// read says *Will be checked after upload.***, and the header names the
    /// file read on the server — the Creator's note 3 on the 0.4.0 test copy
    /// (round 5), with the status clarified in note 8 on 0.4.1.
    #[test]
    fn round_5_note_3_a_linked_file_not_read_says_so_and_the_header_names_what_is_read() {
        let mut sitting = a_round_5_sitting();
        sitting.rows[0].read_after_upload = true;
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let rows: Vec<&ARow> = panel.the_table.as_ref().expect("a table").groups.iter().flat_map(|group| &group.rows).collect();
        let notes = |name: &str| -> Vec<String> {
            rows.iter().find(|row| row.name.as_str() == name).expect("its row").notes.iter().map(|note| reads(&note.said)).collect()
        };
        assert!(notes("props.blend").contains(&"Will be checked after upload.".to_string()), "{:?}", notes("props.blend"));
        assert!(!notes("wood.png").contains(&words::READ_AFTER_UPLOAD.to_string()));
        // **A linked file read, or one on the server, says nothing of it.**
        let mut sitting = a_round_5_sitting();
        sitting.rows[0].read_after_upload = false;
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        let said: Vec<String> = panel.the_table.expect("a table").groups.iter().flat_map(|group| &group.rows).flat_map(|row| row.notes.iter().map(|note| reads(&note.said))).collect();
        assert!(!said.contains(&words::READ_AFTER_UPLOAD.to_string()));

        // **The header's line names the file being read on the server.**
        let mut sitting = a_round_5_sitting();
        sitting.completion = None;
        sitting.still_reading_below = Some(RecordedLocation::as_the_reading_carried_it(b"/home/ubuntu/lib/set.blend"));
        let mut held = a_run(sitting);
        held.checks_running.insert(keyed(SERVER, FILE), false);
        let panel = the_panel(&held, SERVER, FILE, None);
        assert_eq!(reads(panel.still_reading.as_ref().expect("a line")), "Reading set.blend on the server");
    }

    /// **`Dependency Upload & Remap` A9i: *Upload* is shown and cannot be
    /// pressed while a check runs, with why on hover, and can be at every
    /// ending** — the Creator's ruling 3 on the 0.4.0 test copy, round 5:
    /// *"Upload is greyed until the check ends"*. A cut check keeps the control
    /// it had: sending needs the machine.
    #[test]
    fn round_5_note_3_upload_waits_for_a_running_check_and_comes_back_at_its_end() {
        let key = keyed(SERVER, FILE);
        // While it runs, and while the file itself is read.
        for reading_the_file in [false, true] {
            let mut sitting = a_round_5_sitting();
            sitting.completion = None;
            let mut held = a_run(sitting);
            if reading_the_file {
                held.files_being_read.insert(key.clone());
            } else {
                held.checks_running.insert(key.clone(), false);
            }
            let panel = the_panel(&held, SERVER, FILE, None);
            if let Some(foot) = panel.the_foot {
                assert!(foot.upload_is_unavailable, "Upload could be pressed during the check");
                assert_eq!(foot.why_it_waits, Some(Prose::new(words::A_CHECK_IS_RUNNING)));
            } else {
                assert!(reading_the_file, "no foot while the check runs below the file");
            }
        }
        // Finished and stopped: it can be pressed, and nothing is said on hover.
        for ended in [Completion::Completed, Completion::StoppedByTheUser] {
            let mut sitting = a_round_5_sitting();
            sitting.completion = Some(ended);
            let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
            let foot = panel.the_foot.expect("the foot");
            assert!(!foot.upload_is_unavailable, "{ended:?}: Upload stayed greyed after the check ended");
            assert!(foot.why_it_waits.is_none());
        }
        // Cut: sending needs the machine, as before; the check is not why.
        let mut sitting = a_round_5_sitting();
        sitting.completion = Some(Completion::TheConnectionDropped);
        let foot = the_panel(&a_run(sitting), SERVER, FILE, None).the_foot.expect("the foot");
        assert!(foot.upload_is_unavailable && foot.why_it_waits.is_none());
        // **And a press that reaches the desktop anyway sends nothing.**
        let working = the_working_half();
        assert!(working.contains("if act == TheAct::Upload && (held.checks_running.contains_key(&key) || held.files_being_read.contains(&key)) {"));
    }

    /// **`Dependency Upload & Remap` G17c: a press on a completed sitting opens
    /// it** — the Creator's note 4 on the 0.4.0 test copy (round 5): *"In 10
    /// minutes the check is finished. I then find the blend in the file browser,
    /// click check dependencies and... it checks them again"*. Not where it
    /// runs, was stopped or cut, has an ending over it, read with another
    /// Blender, or is not held (after a restart).
    #[test]
    fn round_5_note_4_a_press_on_a_finished_check_opens_it() {
        let key = keyed(SERVER, FILE);
        let ended_at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_795_000_000);
        let finished = || {
            let mut sitting = a_round_5_sitting();
            sitting.since_it_ended.at = Some(ended_at);
            sitting
        };
        let held = a_run(finished());
        assert_eq!(a_finished_check_opens(&held, SERVER, FILE, None).map(|(_, at)| at), Some(ended_at));
        assert!(a_finished_check_opens(&held, SERVER, FILE, Some(&a_blender())).is_some(), "the same Blender");
        let mut other = a_blender();
        other.version.minor += 1;
        assert!(a_finished_check_opens(&held, SERVER, FILE, Some(&other)).is_none(), "another Blender reads it again");
        assert!(a_finished_check_opens(&WhatTheRunHolds::default(), SERVER, FILE, None).is_none(), "nothing held: a restart");
        for ended in [Completion::StoppedByTheUser, Completion::TheConnectionDropped] {
            let mut sitting = finished();
            sitting.completion = Some(ended);
            assert!(a_finished_check_opens(&a_run(sitting), SERVER, FILE, None).is_none(), "{ended:?}");
        }
        let mut running = a_run(finished());
        running.checks_running.insert(key.clone(), false);
        assert!(a_finished_check_opens(&running, SERVER, FILE, None).is_none());
        let mut reading = a_run(finished());
        reading.files_being_read.insert(key.clone());
        assert!(a_finished_check_opens(&reading, SERVER, FILE, None).is_none());
        let mut ended = a_run(finished());
        ended.endings.insert(key.clone(), AnEnding { ending: Ending::TheMachineCouldNotBeReached, read_with: None, the_setup_stands_stopped: false });
        assert!(a_finished_check_opens(&ended, SERVER, FILE, None).is_none());

        // **Files' press is not fresh; Render Settings' and a send's are**, and
        // the panel's *Check again* always checks.
        let page = the_page();
        assert!(page.contains("await shell.core.invoke(\"the_check_is_started\", { server, file: held.file, fresh });"));
        let settings = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/render-settings.js")).expect("readable");
        assert!(settings.contains("theCheckIsOpenedOn(server, said.file_bytes, { fresh: true })"));
        let files = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("web/files.js")).expect("readable");
        assert!(files.contains("theCheckIsOpenedOn(server, row.path.bytes).catch"));
        assert!(the_working_half().contains("TheAct::CheckAgain | TheAct::CheckDependencies => return a_check_is_pressed(app, server, file, bytes, true),"));
    }

    /// **`Dependency Upload & Remap` G17c: what changed since, and the line that
    /// says when it ended** — since 2026-11-28 the header's one *Checked* line
    /// (`§ Tabs`, the second pass): *Checked at* and the moment, *with Blender*
    /// and the version, then, where a press found the server changed, *Changed
    /// on the server since this check.* in bold, with *Check again* beside it.
    /// Not over a running check. The folders bar says only the folders.
    #[test]
    fn round_5_note_4_the_folders_line_says_when_it_ended_and_what_changed() {
        use smoozy_dependencies::record::MachineKey;
        let ended_at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_795_000_000);
        let mut sitting = a_round_5_sitting();
        sitting.since_it_ended.at = Some(ended_at);
        sitting.the_search = Some(a_search_over(&[b"/Users/alex/Work"]));
        sitting.the_list_it_searched = vec![b"/Users/alex/Work".to_vec()];
        let held = Mutex::new(a_run(sitting));
        let panel = |held: &WhatTheRunHolds| the_panel(held, SERVER, FILE, None);
        let first = panel(&held.lock().expect("the run"));
        let line = &first.the_reading_line[0];
        assert_eq!(line.pieces[0].said.as_ref().map(|said| said.as_str()), Some(Prose::new(words::CHECKED_AT).as_str()));
        assert!(line.pieces[1].moment && line.pieces[1].value.as_ref().map(|at| at.as_str()) == Some("1795000000"));
        assert_eq!(reads(line).replace('\u{a0}', " "), format!("Checked at 1795000000 with Blender {}", line.values()[1]));
        assert!(first.changed_on_the_server.is_none());
        assert_eq!(first.the_check_again.as_ref().map(|control| control.act.as_str()), Some("check-again"));
        assert_eq!(reads(&the_folders_line_of(&first).said), "Searched Work.", "the folders bar says the folders alone");

        // **Only the sitting that ended then is marked.**
        assert!(!the_server_changed_since(&held, &keyed(SERVER, FILE), ended_at + std::time::Duration::from_secs(1)));
        assert!(the_server_changed_since(&held, &keyed(SERVER, FILE), ended_at));
        let changed = panel(&held.lock().expect("the run"));
        assert_eq!(changed.changed_on_the_server.as_ref().map(Prose::as_str), Some(Prose::new(words::CHANGED_ON_THE_SERVER_SINCE).as_str()));
        assert!(the_page().contains("if (said.changed_on_the_server) {"), "the page draws it");

        // **Not over a running check**: no moment, no change said, and *Stop*
        // in *Check again*'s place where the check can be stopped.
        held.lock().expect("the run").checks_running.insert(keyed(SERVER, FILE), false);
        let running = panel(&held.lock().expect("the run"));
        assert!(!running.the_reading_line[0].pieces.iter().any(|piece| piece.moment));
        assert!(running.changed_on_the_server.is_none());
        assert!(running.the_walks_stop.is_some() && running.the_check_again.is_none());

        // **What says changed**: either mark, or the root's four values now.
        let reading = |size| SourceReading { size, inode: "7".to_string(), modification_time: 1, change_time: 1 };
        let standing = CheckStanding::at_the_sittings_end(
            MachineLocation::composed(FILE.as_bytes().to_vec()),
            MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            a_blender(),
            ended_at,
            Completion::Completed,
            &[],
            reading(1),
        );
        assert!(!it_changed_since(&standing, None), "a read that does not answer claims nothing");
        assert!(!it_changed_since(&standing, Some(&reading(1))));
        assert!(it_changed_since(&standing, Some(&reading(2))));
        assert!(it_changed_since(&standing.clone().replaced_since_check(), None));
        assert!(it_changed_since(&standing.disturbed(), None));
    }

    /// **`§ Round 5 on the 0.4.0 test copy`: at most a few lines above the
    /// rows, the rest in a folded *Notes* group, one line per kind** — the
    /// Creator's note 6 (round 5): *"This torrent of information contains
    /// genuinely useful things, but it is just impossible to read at a
    /// glance"*, and ruling 6. Every fact the block said before is still on a
    /// line or one press into *Notes*.
    #[test]
    fn round_5_note_6_the_top_lines_and_the_folded_notes() {
        use smoozy_dependencies::check::{AColourNameNotFound, TheBakeFolderNotWorkedOut};
        use smoozy_dependencies::record::MachineKey;
        let mut sitting = a_round_5_sitting();
        sitting.rows.push(a_row(b"//tex/rock.png", Kind::Image, RowState::NotFound));
        sitting.rows.push(a_row(b"//tex/moss.png", Kind::Image, RowState::NotFound));
        sitting.the_search = Some(TheSearchInHand {
            folders: vec![
                (b"/Users/alex/Work".to_vec(), Some(FolderVerdict::SearchedWhole)),
                (b"/Volumes/Archive".to_vec(), Some(FolderVerdict::CouldNotBeRead)),
                (b"/Volumes/Old".to_vec(), Some(FolderVerdict::CouldNotBeRead)),
            ],
            the_matches_came_from: None,
            running: false,
            searched_at: None,
        });
        let bake = |text: &[u8]| TheBakeFolderNotWorkedOut {
            recorded: RecordedLocation::as_the_reading_carried_it(text),
            the_expression: Vec::new(),
        };
        let bakes = vec![bake(b"//bakes/{scene_name}/"), bake(b"//sim/{scene_name}/")];
        let colours = vec![AColourNameNotFound { which: WhichColourName::ColourSpace, name: "Smoozy Orphan".to_string() }];
        sitting.the_bake_folders_not_worked_out = bakes.clone();
        sitting.the_colour_names_not_found = colours.clone();
        sitting.where_the_notes_came_from.a_reading_named(b"/home/ubuntu/shot.blend", &bakes[..1], &colours);
        sitting.where_the_notes_came_from.a_reading_named(b"/home/ubuntu/lib/set.blend", &bakes, &[]);
        sitting.linked_items = vec![LinkedItemStatement { library: RecordedLocation::as_the_reading_carried_it(b"//lib/props.blend") }];
        sitting.of.as_mut().expect("of").holding = HoldingFile::OnTheMachineWithNoKnownLocalOrigin {
            machine: MachineKey::of(an_identity(SERVER), Identity::issue(IdentityKind::Installation).expect("an installation")),
            location: MachineLocation::composed(FILE.as_bytes().to_vec()),
        };
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);

        // **Files missing: the folders not read, in red on the folders bar**,
        // their paths on hover (`§ Tabs`, the second pass, 2026-11-28). *2
        // missing. Locate them…* is gone: *Missing 2* heads the rows.
        let tools = panel.the_tools.as_ref().expect("the folders bar");
        assert_eq!(reads(tools.not_read.as_ref().expect("the red sentence")), "2 search folders could not be read; is a drive disconnected?");
        assert_eq!(
            tools.the_folders_not_read.iter().map(|one| one.as_str()).collect::<Vec<_>>(),
            vec!["/Volumes/Archive", "/Volumes/Old"]
        );
        // **Above the rows, no statement here**: the folders are the bar's.
        assert!(panel.the_statements.is_empty(), "{:?}", panel.the_statements);
        // **Notes: one line per kind, each opening to its items.**
        let notes = panel.the_notes.as_ref().expect("notes");
        assert_eq!(notes.heading.as_str(), words::NOTES);
        let lines: Vec<(&str, String, Vec<String>)> = notes
            .lines
            .iter()
            .map(|one| (one.which.as_str(), reads(&one.said).replace('’', "'"), one.items.iter().map(reads).collect()))
            .collect();
        assert_eq!(
            lines,
            vec![
                ("linked-files-go-first", words::LINKED_FILES_GO_FIRST.to_string(), vec![]),
                ("no-record-of-where-it-came-from", words::NO_RECORD_OF_WHERE_IT_CAME_FROM.to_string(), vec![]),
                (
                    "a-bake-folder-not-worked-out",
                    "2 bake folders can't be resolved. They may be packed in the .blend.".to_string(),
                    vec![
                        "//bakes/{scene_name}/ in shot.blend, set.blend".to_string(),
                        "//sim/{scene_name}/ in set.blend".to_string(),
                    ],
                ),
                (
                    "a-colour-name-not-on-the-server",
                    "This server's Blender lacks 1 colour name. It will use its default.".to_string(),
                    vec!["Colour space Smoozy Orphan in shot.blend".to_string()],
                ),
                (
                    "a-linked-item",
                    "1 linked file is here, but data linked from it is missing. Blender does not say which.".to_string(),
                    vec!["props.blend".to_string()],
                ),
            ]
        );
        assert_eq!(notes.how_many.as_str(), "5");

        // **Nothing missing: no red line, and a folder not read is a line of
        // Notes**, its full paths the items.
        let mut sitting = a_round_5_sitting();
        sitting.rows.truncate(1);
        sitting.rows[0].state = RowState::AlreadyOnTheMachine;
        sitting.rows[0].state_when_the_check_ran = RowState::AlreadyOnTheMachine;
        sitting.the_search = Some(TheSearchInHand {
            folders: vec![(b"/Volumes/Archive".to_vec(), Some(FolderVerdict::CouldNotBeRead))],
            the_matches_came_from: None,
            running: false,
            searched_at: None,
        });
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        assert!(panel.the_tools.as_ref().is_some_and(|tools| tools.not_read.is_none() && tools.the_folders_not_read.is_empty()));
        let notes = panel.the_notes.expect("notes");
        assert_eq!(notes.lines.len(), 1);
        assert_eq!(reads(&notes.lines[0].said), "1 search folder could not be read.");
        assert_eq!(notes.lines[0].items.iter().map(reads).collect::<Vec<_>>(), vec!["/Volumes/Archive".to_string()]);

        // **Missing, every folder read: nothing more is said** — every missing
        // row carries *Locate…*, and *Search folders…* is on the bar.
        let mut sitting = a_round_5_sitting();
        sitting.rows[1].state = RowState::NotFound;
        sitting.rows[1].state_when_the_check_ran = RowState::NotFound;
        let panel = the_panel(&a_run(sitting), SERVER, FILE, None);
        assert!(panel.the_tools.as_ref().is_some_and(|tools| tools.not_read.is_none()));
        assert!(panel.the_statements.is_empty());
        assert!(panel.the_notes.as_ref().is_none_or(|notes| notes.lines.iter().all(|one| one.which.as_str() != "search-folders-not-read")));

        // **The page draws them in that order**: the answers, the cut band and
        // the once statement, then Notes, folded, its open state kept; the
        // folders not read on the bar.
        let page = the_page();
        for drawn in [
            "if (tools.not_read) {",
            "if (said.the_notes) statements.appendChild(theNotes(said.the_notes, held));",
            "folded.open = Boolean(held.foldedOpen.notes);",
            "if (foot.why_it_waits) upload.title = foot.why_it_waits;",
            "node.textContent = theMomentOnTheClock(piece.value);",
        ] {
            assert!(page.contains(drawn), "the page does not draw: {drawn}");
        }
        assert!(!page.contains("tools.unreadable"));
    }


    /// **The page, under Node: the lines above the rows in their order, and
    /// *Notes* folded, one line per kind, a line with items opening to them** —
    /// `§ Round 5 on the 0.4.0 test copy` (the Creator's ruling 6, round 5).
    /// **Skipped, and says so, where no Node is installed.**
    #[test]
    fn round_5_note_6_the_page_draws_the_top_lines_in_order_and_notes_folded() {
        use smoozy_dependencies::check::TheBakeFolderNotWorkedOut;
        let mut sitting = a_round_5_sitting();
        sitting.rows.push(a_row(b"//tex/rock.png", Kind::Image, RowState::NotFound));
        let folders = vec![b"/Users/alex/Work".to_vec(), b"/Volumes/Archive".to_vec()];
        sitting.the_search = Some(TheSearchInHand {
            folders: vec![
                (folders[0].clone(), Some(FolderVerdict::SearchedWhole)),
                (folders[1].clone(), Some(FolderVerdict::CouldNotBeRead)),
            ],
            the_matches_came_from: None,
            running: false,
            searched_at: None,
        });
        sitting.the_list_it_searched = folders;
        let bakes = vec![TheBakeFolderNotWorkedOut {
            recorded: RecordedLocation::as_the_reading_carried_it(b"//bakes/{scene_name}/"),
            the_expression: Vec::new(),
        }];
        sitting.where_the_notes_came_from.a_reading_named(FILE.as_bytes(), &bakes, &[]);
        sitting.the_bake_folders_not_worked_out = bakes;
        sitting.completion = Some(Completion::TheConnectionDropped);
        let mut held = a_run(sitting);
        held.checks_running.insert(keyed(SERVER, "/Users/alex/work/other.blend"), false);
        held.checks_running.insert(keyed(SERVER, "/Users/alex/work/third.blend"), false);
        let panel = the_panel(&held, SERVER, FILE, None);

        let folder = std::env::temp_dir().join(format!("smoozy-check-notes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a scratch folder");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("the page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("the one way the focus moves");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("a stand-in");
        }
        fs::write(folder.join("answer.json"), serde_json::to_string(&panel).expect("it writes")).expect("the answer");
        fs::write(
            folder.join("harness.mjs"),
            r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answer = JSON.parse(readFileSync("./answer.json", "utf8"));
globalThis.window = { __TAURI__: { core: { invoke(command) {
  if (command === "the_dependency_check_panel") return Promise.resolve(answer);
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsDrawn({ head, body }, "server");
await settle();
const notes = everyPiece(body).find((one) => one.dataset.notes);
const top = everyPiece(body).filter((one) => one.dataset.statement && !notes.contains(one));
const unread = top.find((one) => one.dataset.statement === "folders-not-read");
const kinds = everyPiece(notes).filter((one) => one.dataset.statement && one.tagName !== "SPAN");
const bake = kinds.find((one) => one.dataset.statement === "a-bake-folder-not-worked-out");
console.log(JSON.stringify({
  order: top.map((one) => one.dataset.statement),
  unread: unread.textContent.replace(/ /g, " "),
  unreadHover: unread.title,
  unreadLooks: unread.className,
  bullets: (body.textContent.match(/•/g) || []).length,
  notes: { open: notes.open, heading: notes.children[0].textContent, kinds: kinds.map((one) => [one.tagName, one.dataset.statement]) },
  bake: { open: bake.open, items: bake.children[1].children.map((one) => one.textContent) },
}));
"#,
        )
        .expect("the harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer, so the check's page code was not run");
            return;
        };
        assert!(ran.status.success(), "the page code did not run: {}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("the harness prints one answer");
        assert_eq!(
            got,
            serde_json::json!({
                // **Since 2026-11-28** (`§ Tabs`, the second pass): the cut
                // band above the rows; on the folders bar the folders
                // searched and, in red, the folder not read; no line naming
                // the other files at work and no bullets.
                "order": ["the-connection-dropped", "the-folders", "folders-not-read"],
                "unread": "1 search folder could not be read; is a drive disconnected?",
                "unreadHover": "/Volumes/Archive",
                "unreadLooks": "ckunread",
                "bullets": 0,
                "notes": {
                    "open": false,
                    "heading": "Notes2",
                    "kinds": [["P", "linked-files-go-first"], ["DETAILS", "a-bake-folder-not-worked-out"]],
                },
                "bake": { "open": false, "items": ["//bakes/{scene_name}/ in kitchen_v14.blend"] },
            })
        );
    }

    #[test]
    fn wants_7_and_8_standalone_and_joined_space_warnings_and_full_disk_row_words() {
        let plain = |words: &Words| -> String {
            let mut out = String::new();
            for piece in &words.pieces {
                if !out.is_empty() && !piece.joins {
                    out.push(' ');
                }
                out.push_str(
                    piece
                        .said
                        .as_ref()
                        .map(Prose::as_str)
                        .or_else(|| piece.value.as_ref().map(Verbatim::as_str))
                        .unwrap_or_default(),
                );
            }
            out.replace('\u{a0}', " ")
        };

        let (server, file) = ("srv-w5", "/projects/kitchen_v14.blend");
        let key = keyed(server, file);
        let gb: u64 = 1024 * 1024 * 1024;

        let mut sitting = ASitting {
            read_with: BlenderIdentity {
                path: "/smoozy/blender/5.2.3/blender".to_string(),
                version: smoozy_server_setup::blender::Version { major: 5, minor: 2, patch: 3 },
            },
            linked_files_read: 0,
            still_reading_below: None,
            the_walk: None,
            completion: Some(Completion::Completed),
            linked_items: Vec::new(),
            the_bake_folders_not_worked_out: Vec::new(),
            the_colour_names_not_found: Vec::new(),
            the_search: None,
            the_shift: None,
            the_once: None,
            rows: Vec::new(),
            the_chosen_search_folder: None,
            the_list_it_searched: Vec::new(),
            the_folder_added: None,
            of: Some(crate::checking_a_file::TheSittingIsOf {
                server: server.to_string(),
                file: file.to_string(),
                root: smoozy_dependencies::bytes::MachineLocation::composed(file.as_bytes().to_vec()),
                holding: HoldingFile::OnTheUsersComputer(StoredLocation::as_the_system_returned_it(file.as_bytes())),
                with: BlenderIdentity {
                    path: "/smoozy/blender/5.2.3/blender".to_string(),
                    version: smoozy_server_setup::blender::Version { major: 5, minor: 2, patch: 3 },
                },
                machine: smoozy_dependencies::record::MachineKey::of(
                    Identity::issue(IdentityKind::LocalServer).expect("server"),
                    Identity::issue(IdentityKind::Installation).expect("installation"),
                ),
                layout: None,
            }),
            since_it_ended: Default::default(),
            where_the_notes_came_from: Default::default(),
        };
        let mut row = a_row(b"//tex/oak.exr", Kind::Image, RowState::CouldNotBeSent);
        row.state_when_the_check_ran = RowState::FoundOnYourComputer;
        row.size = Some(2 * gb);
        row.why_it_did_not_go_up = Some(WhyItDidNotGoUp::TheServerDiskIsFull);
        sitting.rows.push(row.clone());

        let mut held = WhatTheRunHolds::default();
        held.sittings.insert(key.clone(), sitting);

        // 1. Full-disk failure sentence on the row, with *Retry* still offered.
        let panel_full = the_panel(&held, server, file, None);
        let row_drawn = &panel_full.the_table.as_ref().expect("table").groups[0].rows[0];
        assert_eq!(
            row_drawn.notes[0].failure.as_ref().expect("failure").sentence,
            Prose::new("Server disk is full. Free space on the server, then retry.")
        );
        assert_eq!(row_drawn.action.as_ref().expect("retry").act.as_str(), "try-again");

        // Make row clean Ready to upload so we isolate the space box's effect on header & tab mark.
        row.state = RowState::FoundOnYourComputer;
        row.why_it_did_not_go_up = None;
        held.sittings.get_mut(&key).unwrap().rows[0] = row;

        // 2. Standalone `#ckspace`: `the_may_not_fit` populated, amber `"ask"` tab mark, `"Needs attention"` header.
        held.may_not_fit.insert(
            key.clone(),
            AMayNotFit {
                rows: vec![0],
                replacing: false,
                bytes_to_write: 12 * gb,
                available_bytes: 5 * gb,
            },
        );
        let standalone = the_panel(&held, server, file, None);
        assert!(standalone.the_overwrite.is_none());
        let space = standalone.the_may_not_fit.as_ref().expect("standalone space warning");
        assert_eq!(space.headline, Prose::new("This upload may not fit"));
        assert_eq!(plain(&space.sizes), "12 GB to upload · 5.0 GB free.");
        assert_eq!(standalone.header_status, Some(Prose::new(words::HEADER_NEEDS_ATTENTION)));
        assert_eq!(standalone.the_tabs_mark.as_str(), "ask");

        // 3. Joined with `#ckover`: `the_overwrite.may_not_fit` populated, `the_may_not_fit` None.
        held.overwrites.insert(
            key.clone(),
            AnOverwrite {
                row: 0,
                location: b"/smoozy/assets/files/Users/alex/tex/oak.exr".to_vec(),
                jobs: Vec::new(),
                labels: Vec::new(),
                the_folder: None,
            },
        );
        let joined = the_panel(&held, server, file, None);
        assert!(joined.the_may_not_fit.is_none(), "never two modal boxes at once");
        let joined_space = joined
            .the_overwrite
            .as_ref()
            .and_then(|over| over.may_not_fit.as_ref())
            .expect("joined into #ckover");
        assert_eq!(joined_space.sentence, Prose::new("This upload may not fit."));
        assert_eq!(plain(&joined_space.sizes), "12 GB to upload · 5.0 GB free.");

        // 4. `StopTheOverwrite` clears both; `CancelMayNotFit` clears standalone `may_not_fit`.
        the_act_is_taken(&mut held, server, file, TheAct::StopTheOverwrite, None);
        assert!(!held.overwrites.contains_key(&key) && !held.may_not_fit.contains_key(&key));
        held.may_not_fit.insert(
            key.clone(),
            AMayNotFit { rows: vec![0], replacing: false, bytes_to_write: 12 * gb, available_bytes: 5 * gb },
        );
        the_act_is_taken(&mut held, server, file, TheAct::CancelMayNotFit, None);
        assert!(!held.may_not_fit.contains_key(&key));

        // 5. Real `web/the-dependency-check.js` under Node: standalone box, joined `#ckover` `.mwarn`, and tab-close cancel.
        let folder = std::env::temp_dir().join(format!("smoozy-check-space-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("scratch");
        let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
        fs::copy(web.join("the-dependency-check.js"), folder.join("the-dependency-check.js")).expect("page");
        fs::copy(web.join("the-focus-moves.js"), folder.join("the-focus-moves.js")).expect("focus");
        for (name, text) in THE_CHECKS_STAND_INS {
            fs::write(folder.join(name), text).expect("stand-in");
        }
        let tabs = the_tabs_named(&[file.as_bytes().to_vec()]);
        fs::write(
            folder.join("answers.json"),
            serde_json::json!({ "standalone": standalone, "joined": joined, "tabs": tabs }).to_string(),
        )
        .expect("answers");
        fs::write(
            folder.join("harness.mjs"),
            r#"import { everyPiece } from "./document.mjs";
import { readFileSync } from "node:fs";
const answers = JSON.parse(readFileSync("./answers.json", "utf8"));
let current = answers.standalone;
const acts = [];
globalThis.window = { __TAURI__: { core: { invoke(command, asked) {
  if (command === "the_dependency_check_panel") return Promise.resolve(current);
  if (command === "the_dependency_check_tabs") return Promise.resolve(answers.tabs);
  if (command === "an_act_on_the_check") { acts.push(asked.act); return Promise.resolve(null); }
  return Promise.resolve(null);
} } } };
const { panels } = await import("./a-server.js");
await import("./the-dependency-check.js");
const settle = async () => { for (let at = 0; at < 8; at += 1) await new Promise((go) => setImmediate(go)); };
const sheet = document.createElement("div");
const tabsRow = sheet.appendChild(document.createElement("div"));
const head = sheet.appendChild(document.createElement("div"));
const body = sheet.appendChild(document.createElement("div"));
panels[0].itIsShownOn("srv-w5", Array.from(new TextEncoder().encode("/projects/kitchen_v14.blend")));
panels[0].itIsDrawn({ tabs: tabsRow, head, body }, "srv-w5");
await settle();

const spaceBox = everyPiece(sheet).find((one) => one.dataset.box === "may-not-fit");
const standaloneDrawn = {
  title: spaceBox.children[0].children[0].textContent.replace(/\u00a0/g, " "),
  sizes: spaceBox.children[0].children[1].textContent.replace(/\u00a0/g, " "),
  buttons: everyPiece(spaceBox).filter((one) => one.tagName === "BUTTON").map((b) => [b.textContent.replace(/\u00a0/g, " "), b.dataset.box]),
};
everyPiece(spaceBox).find((one) => one.dataset.box === "upload-anyway").press();
await settle();

current = answers.joined;
panels[0].itIsDrawn({ tabs: tabsRow, head, body }, "srv-w5");
await settle();
const overBox = everyPiece(sheet).find((one) => one.dataset.box === "overwrite");
const joinedWarn = everyPiece(overBox).find((one) => one.className === "mwarn").textContent.replace(/\u00a0/g, " ");

current = answers.standalone;
panels[0].itIsShownOn("srv-w5", Array.from(new TextEncoder().encode("/projects/kitchen_v14.blend")));
panels[0].itIsDrawn({ tabs: tabsRow, head, body }, "srv-w5");
await settle();
const closeBtn = everyPiece(tabsRow).find((one) => one.className === "ktx");
closeBtn.press();
await settle();

console.log(JSON.stringify({ standaloneDrawn, joinedWarn, acts }));
"#,
        )
        .expect("harness");
        let ran = std::process::Command::new("node").arg(folder.join("harness.mjs")).current_dir(&folder).output();
        let _ = fs::remove_dir_all(&folder);
        let Ok(ran) = ran else {
            eprintln!("SKIPPED: no Node on this computer");
            return;
        };
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
        let got: serde_json::Value = serde_json::from_slice(&ran.stdout).expect("json");
        assert_eq!(got["standaloneDrawn"]["title"], "This upload may not fit");
        assert_eq!(got["standaloneDrawn"]["sizes"], "12 GB to upload · 5.0 GB free.");
        assert_eq!(
            got["standaloneDrawn"]["buttons"],
            serde_json::json!([["Cancel", "cancel-may-not-fit"], ["Upload anyway", "upload-anyway"]])
        );
        assert_eq!(got["joinedWarn"], "This upload may not fit. 12 GB to upload · 5.0 GB free.");
        assert_eq!(got["acts"], serde_json::json!(["upload-anyway", "cancel-may-not-fit"]));
    }
}

/// **The four questions, batch 3: words a user can't act on** (2026-11-11).
/// Each line is in the user's words, by `Preparation/Groundwork/Rules.md`
/// Rule 1 and Rule 9. Written before the words changed, and failed first.
#[cfg(test)]
mod the_four_questions_batch_3 {
    use super::*;

    /// Scouts 3.14, 3.15 and 3.16, as Sol narrowed them.
    #[test]
    fn the_check_says_what_happened_on_the_server_in_plain_words() {
        assert_eq!(
            words::COULD_NOT_UPDATE_ITS_FILE_PATHS,
            "Uploaded, but its file paths on the server could not be updated"
        );
        assert_eq!(
            words::COULD_NOT_OPEN_IT_TO_REMAP,
            "Uploaded, but Blender could not open it to update its file paths"
        );
        assert_eq!(
            words::THE_REMAP_WAITS_FOR_ITS_LINKED_FILES,
            "Uploaded; its file paths update once its linked files are uploaded."
        );
        assert_eq!(
            words::LINKED_BY_FULL_PATH,
            "Linked by full path, so scripts may not find it on the server. Make it relative in Blender and save."
        );
        assert_eq!(
            words::NO_RECORD_OF_WHERE_IT_CAME_FROM,
            "Original folder unknown, so your search folders were searched. Matches apply to this server only."
        );
    }
}
