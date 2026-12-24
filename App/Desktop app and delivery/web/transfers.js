// **Transfers, on the page** — the one window holding every upload and
// download, and the three boxes that ask what a job's outputs download as.
// The application half is `src/surface/transfers.rs`, whose head carries the
// whole account.
//
// **Read the heads of `smoozy.js` and `the-rail.js` first.** This module keeps
// every part of both: it registers under the shell's `transfersview`, makes its
// own elements, adds nothing to `index.html`, and draws only what the
// application composed. **No prose is written in this file** (A6, X1), **no
// name, figure or path is joined into a sentence** (X7), **values are content
// and never markup** (H32), **no inline style** (H33), and **nothing polls**
// (P9, P10) — the one ticking thing on this screen is the shared countdown,
// which is P10b's exemption and lives in `the-underway-shape.js`.
//
// ## What this file uses rather than rebuilds
//
// - **A file's bar and figure is `theMarkOnARow`**, and a waiting request's
//   next attempt is `theCountdown` — both from `the-underway-shape.js`.
// - **A failed file is `theFailureShape`**, collapsed onto the row.
// - **The dependency check's way back is `theCheckIsShownOn`**, which shows
//   the rows already there and starts nothing (the Creator's note 8 on the
//   test copy; it was `theCheckIsOpenedOn`, which starts a check), and **the
//   caps' link is `theSettingsSectionIsOpened`**, piece 11's.
//
// ## The three boxes that are opened from elsewhere
//
// **`theFormatBoxIsOpenedFor(job)` is exported** for the two places Design puts
// the choice: the auto-download switch on the render settings panel and the
// narrowing control on a queue entry. **The queue entry calls it.** The render
// settings panel calls `theFormatBoxIsOpenedForAFile(server, file, whenDone)`,
// which draws the same box from `the_download_panel` and hands its Done to the
// panel: a job not yet submitted has no arrangement for Transfers to keep, so
// the two choices go back to the page that is choosing them.
//
// ## The way in from the three screens that start a transfer
//
// **`aTransferIsAskedFor(act, whose, picked)` is exported and it is the one way
// in.**
// `Design/File Browser`: *"Transfers it starts are watched in Transfers."*
// `Design/Dependency Upload & Remap`: *"its uploads run in Transfers."*
// `Design/Queue & History`: *"Downloads appear in Transfers."* The drawing
// sends *Download all*, *Download all to…*, the file browser's *Download* and
// *Download to…*, and the check's upload control to this screen. **So the call
// goes to this screen first and then asks the application to start the
// transfer, and whatever the application answers is said here**, on the line an
// act answers on — the place the user is now looking. `whose` is the job's
// identity for a whole-job download and the server's for the other acts, and
// `picked` is what the file browser chose, which only its own two acts carry.
//
// **A *…to* act goes nowhere until its folder is chosen** — the Creator's
// fifth note 7, piece Q: *"Download all to... jumps right into transfers, even
// if I cancel out of the folder picker."* A panel closed without a folder
// leaves the user on Queue, History or Files with nothing said. **It goes to
// Transfers when the application says the folder was chosen**
// (`A_DOWNLOAD_FOLDER_WAS_CHOSEN`), not when the request answers, because the
// count that follows can take minutes and its *Counting files…* row and *Stop*
// are drawn here. **Any other answer to a *…to* act still waiting goes here
// first and is then said**, so a refusal before the panel opened is said on
// Transfers as it always was.

import { whenTold } from "./event-route.js";
import {
  aScreenIsRegistered,
  theCurrentPlaceIs,
  theRowsFigureIs,
  A_SERVER,
  THE_QUEUE,
  TRANSFERS,
} from "./the-rail.js";
import { theFailureShape, A_COLLAPSED_ROW, EXPANDED } from "./the-failure-shape.js";
import { theMarkOnARow, theCountdown } from "./the-underway-shape.js";
import { theCheckIsShownOn } from "./the-dependency-check.js";
import { theSettingsSectionIsOpened, TRANSFERS_SECTION } from "./settings.js";
import { theHistoryEntryIsOpened } from "./the-history.js";
import { theValueIsDrawnInto } from "./the-value-drawn.js";
import { theServerWillOpenOn, thePanelOverItIsCollapsed, FILES } from "./a-server.js";
import { theBrowserIsOpenedAt } from "./files.js";
import { thePointerMenuPlace, theMenuKeyIsPressed } from "./the-focus-moves.js";
import { theFocusMovesTo } from "./the-focus-moves.js";

const shell = window.__TAURI__;

// Declared beside the service that posts it — `AN_ACT_ON_TRANSFERS` in
// `src/surface/transfers.rs`. Copy carefully.
const AN_ACT_ON_TRANSFERS = "transfers:an-act";
// `TRANSFERS_MOVED` in `src/surface/transfers.rs`, beside it. Copy carefully.
const TRANSFERS_MOVED = "transfers:moved";
// `A_DOWNLOAD_FOLDER_WAS_CHOSEN` in `src/surface/transfers.rs`, beside it.
// Copy carefully.
const A_DOWNLOAD_FOLDER_WAS_CHOSEN = "transfers:a-download-folder-was-chosen";
const THE_FORMAT_BOX = "format-box";

let screen = null;
let showing = "";
// **Whether Transfers is the page showing**, so a transfer that moved is asked
// about only where somebody can see the row.
let itIsShowing = false;
// **An asking already on its way, and whether another is owed after it**, so
// five hundred files landing ask five hundred times at most one at a time.
let asking = null;
let askAgain = false;
let theOpenMenu = null;
const theFileListChoices = new Map();
// **Whether the user has opened the *Finished* group** — folded until they
// open it, and kept as they leave it across every redraw and while Transfers
// is away (the Creator's note 6 on the Mac test copy of 2026-11-27).
let theFinishedGroupIsOpen = false;
const theLinkNotices = new Map();
let thePendingLink = null;
let theOpenFormatBox = null;
let theJobFormatBox = null;
// **A *…to* act whose folder panel has not answered yet** — piece Q. One panel
// is up at a time, so one mark is enough.
let aFolderIsAwaited = false;

aScreenIsRegistered({
  place: TRANSFERS,
  itIsDrawn(host) {
    screen = theScreenIsBuilt(host);
  },
  itIsCurrentNow() {
    itIsShowing = true;
    // **Asked again every time** — events are volatile and nothing is
    // replayed (P8).
    theScreenIsAskedFor();
  },
  itIsPutAway() {
    itIsShowing = false;
    theMenuGoes();
    thePendingLink = null;
    theLinkNotices.clear();
    // **An act's answer is about the moment it was asked**, so it does not
    // wait for the user to come back.
    if (screen) screen.answer.hidden = true;
  },
});

// The two acts a queue or history entry sends here that now start a real
// request — `Design/Queue & History`: *"Downloads appear in Transfers."* The
// same strings `web/the-queue.js` sends.
const DOWNLOAD_ALL = "download-all";
const DOWNLOAD_ALL_TO = "download-all-to";

// The two acts a server's file browser sends here, which start the same
// request over what the user picked there — `Design/File Browser`: *"Transfers
// it starts are watched in Transfers."* The same strings `web/files.js` sends.
const DOWNLOAD = "download";
const DOWNLOAD_TO = "download-to";

/// **Go to Transfers and ask the application to start a transfer.** The going
/// comes first, so the answer is drawn where the user now is — **except for a
/// *…to* act, which goes when its folder is chosen** (piece Q, the head).
///
/// **The four downloads run for real** — a whole job since step 10c piece 10,
/// and what the browser picked since *Files' own Download* — and each takes its
/// own way in, because each has a pre-flight to put in front of the user: the
/// enumeration is made on the machine, and where something already exists, or a
/// file cannot be vouched for, or a branch refused, the question is asked once
/// before a byte moves (`Download` M6).
///
/// **`picked` is what the file browser chose, as paths on the machine**, and it
/// is sent exactly as the listing gave it (`File Browser` L1a). The other ways
/// in send nothing there.
/// **Go to Transfers and nothing else** — a server's Files bar carries its
/// transfer count as a link here (`Design/File Browser § The list`, the
/// Creator's notes piece 6).
export function theTransfersAreShown() {
  theCurrentPlaceIs(TRANSFERS);
}

export function aTransferIsAskedFor(act, whose, picked) {
  const to = act === DOWNLOAD_ALL_TO || act === DOWNLOAD_TO;
  // **A plain Download from Files leaves the user in Files** —
  // `Design/File Browser`, 2026-11-11, the four questions, scout 1.9: the
  // bottom bar's count says it runs. Only one that could not start goes to
  // Transfers, where its reason is said (below).
  const theUserStays = act === DOWNLOAD;
  if (to) aFolderIsAwaited = true;
  else if (!theUserStays) theCurrentPlaceIs(TRANSFERS);
  if (act === DOWNLOAD_ALL || act === DOWNLOAD_ALL_TO) {
    return aDownloadIsAskedFor("a_whole_job_download_is_asked_for", {
      job: whose || "",
      to,
    });
  }
  if (act === DOWNLOAD || act === DOWNLOAD_TO) {
    return aDownloadIsAskedFor("a_file_download_is_asked_for", {
      server: whose || "",
      picked: picked || [],
      to,
    });
  }
  return theActIsTaken(act, whose || "");
}

function aDownloadIsAskedFor(command, asked) {
  return shell.core
    .invoke(command, asked)
    .then((answer) => {
      // **A *…to* act still waiting on its folder** goes to Transfers now,
      // before the answer is drawn — unless the panel was closed without one,
      // which leaves the user where they pressed (piece Q).
      if (asked.to && aFolderIsAwaited) {
        aFolderIsAwaited = false;
        if (!answer || answer.what === "TheUserChoseNoFolder") return;
        theCurrentPlaceIs(TRANSFERS);
      }
      // **A download that stayed in Files and could not start** is said in
      // Transfers, so the user goes there for it (scout 1.9).
      if (!asked.to && command === "a_file_download_is_asked_for" && answer && answer.what === "DidNotStart") {
        theCurrentPlaceIs(TRANSFERS);
      }
      theDownloadAnswered(answer);
      // **Asked again**, so a request that started is on the screen the user is
      // now looking at.
      theScreenIsAskedFor();
    })
    .catch(() => {
      if (asked.to) aFolderIsAwaited = false;
    });
}

// **The folder is chosen, so the user goes to Transfers** — piece Q. Told only
// where a *…to* act is waiting, so nothing else moves the user.
whenTold(A_DOWNLOAD_FOLDER_WAS_CHOSEN, () => {
  if (!aFolderIsAwaited) return;
  aFolderIsAwaited = false;
  theCurrentPlaceIs(TRANSFERS);
});

// **`Download` M6's question, asked once for the whole request and before a
// byte moves, with the count.** The four answers are the spec's own.
//
// **Read as the application sends it** (`TheDownloadAnswer` in
// `src/surface/transfers.rs`): a sentence and a value each go over as the plain
// string they hold, never as an object carrying one. The case this was first
// written for was that shape guessed from the drawing; the case it now also
// meets is the application's own reply. Until step 10c's twelfth-pass fix piece
// 2 the page read `label.said`, `act.value`, `request.value` and `said.said`,
// so the question's four buttons were blank, a press sent no answer, and
// *Download did not start* said nothing. `the_download_question_is_drawn_and_
// answered_from_what_the_application_sends` feeds this page that reply.
function theDownloadAnswered(answer) {
  if (!answer) return;
  // **The user closed the folder panel**, which is an ordinary answer: they
  // asked for nothing to happen and nothing did, so nothing is said and an
  // older answer is taken away rather than left reading as this one's.
  // **Or pressed *Stop* while the files were being counted** — step 10c's
  // twelfth-pass fix piece 3: nothing was fetched, and there is nothing to say.
  if (answer.what === "TheUserChoseNoFolder" || answer.what === "TheUserStoppedIt") {
    if (screen) screen.answer.hidden = true;
    return;
  }
  if (answer.what === "DidNotStart") {
    if (!screen) return;
    screen.answer.textContent = answer.said || "";
    screen.answer.hidden = !screen.answer.textContent;
    return;
  }
  // **An upload sent again did not start** — `Files`' own sentence, words and
  // values side by side (X7). The 38's piece 9, item 17.
  if (answer.what === "TheUploadDidNotStart") {
    if (!screen) return;
    screen.answer.replaceChildren();
    saidInto(screen.answer, answer.said, "span", "mono");
    screen.answer.hidden = false;
    return;
  }
  // **A file sent again started**: whatever an earlier act said is not about
  // it, and the row it starts is on the screen asked for next.
  if (answer.what === "ItStarted") {
    if (screen) screen.answer.hidden = true;
    return;
  }
  if (answer.what === "TheUploadMayNotFit") {
    theUploadSpaceQuestionIsPut(answer.request, answer.question);
    return;
  }
  if (answer.what !== "ItAsks") return;
  theDownloadQuestionIsPut(answer);
}

// The act the application gives M6's *Stop* — `the_question` in
// `src/surface/transfers.rs`. Copy carefully.
const STOP_THE_DOWNLOAD = "stop";
const DOWNLOAD_ANYWAY = "download-anyway";

function theUploadSpaceQuestionIsPut(request, question) {
  if (!question) return;
  const box = aBox(true);
  const heading = el("h3");
  heading.textContent = question.headline;
  box.body.appendChild(heading);

  const sizes = el("p", "msub");
  saidInto(sizes, question.sizes, "span", "mono");
  box.body.appendChild(sizes);

  const choose = (choice) => {
    box.close();
    if (!request) return;
    shell.core
      .invoke("the_upload_space_question_was_answered", { request, answer: choice })
      .then((goes) => {
        if (goes && goes.is === "did-not-start" && screen) {
          screen.answer.replaceChildren();
          saidInto(screen.answer, goes.said, "span", "mono");
          screen.answer.hidden = false;
        } else if (goes && goes.is === "underway" && screen) {
          screen.answer.hidden = true;
        }
        theScreenIsAskedFor();
      })
      .catch(() => {});
  };
  box.onEscape = () => choose("cancel");
  box.body.appendChild(
    aRowOfAnswers([
      { label: question.cancel, quiet: true, act: () => choose("cancel") },
      { label: question.upload_anyway, act: () => choose("upload-anyway") },
    ]),
  );
  box.raise();
}

function theDownloadQuestionIsPut(asks) {
  const box = aBox(true);
  // **Every word here is composed on the application side** — A6 and X1: the
  // interface accepts prose from nowhere else.
  // **Where nothing is already there, no count is sent and none is drawn** —
  // `Design/Transfers § A download meeting files already there`, the paragraph
  // of 2026-10-01; the answers are then *Download* and *Stop*. Step 10c's
  // Vast-pass fix piece 1.
  // **The box's heading and its warnings are every other box's** — the
  // drawing's `.mbox h3` and `.mwarn`, as Files asks the same question; an
  // `h2` took the browser's own margins and the amber lines no colour (the UI
  // at every size, C-24).
  if (asks.headline) {
    const heading = el("h3");
    saidInto(heading, asks.headline, "b", "mono");
    box.body.appendChild(heading);
  }
  // **The comparison and the names, as the upload's box draws them**
  // (`web/files.js`, `theAlreadyExistsBox`).
  if (asks.compared_by) {
    const compared = el("p", "msub");
    compared.textContent = asks.compared_by;
    box.body.appendChild(compared);
  }
  if (asks.names && asks.names.length) {
    const names = el("div", "clist", "mono");
    for (const one of asks.names) {
      const line = el("div");
      theValueIsDrawnInto(line, one);
      names.appendChild(line);
    }
    if (asks.and_more) {
      const more = el("div", "more");
      saidInto(more, asks.and_more, "span");
      names.appendChild(more);
    }
    box.body.appendChild(names);
  }
  if (asks.sizes) {
    const sizes = el("p", "msub");
    saidInto(sizes, asks.sizes, "span", "mono");
    box.body.appendChild(sizes);
  }
  for (const beside of [asks.cannot_vouch_for, asks.refusals]) {
    if (!beside) continue;
    const line = el("p", "mwarn");
    saidInto(line, beside, "b", "mono");
    box.body.appendChild(line);
  }
  // **The upload's box, with one sentence changed** — `Design/Transfers § A
  // download meeting files already there`: nothing is put forward, so the four
  // sit level, and *Stop* is set apart as the upload's box sets it apart
  // (`web/files.js`, the collision box; the drawing's `.mrow`). *Stop* is
  // `Download` M6's request not proceeding at all, and M12's files never
  // arranged. Where `asks.sizes` stands (`dl-space`), *Cancel* sits quiet on
  // the left of *Download anyway*.
  const row = el("div", "mrow");
  if (asks.sizes) row.appendChild(el("span", "grow"));
  for (const answer of asks.answers || []) {
    if (!asks.sizes && answer.act === STOP_THE_DOWNLOAD) row.appendChild(el("span", "grow"));
    const control =
      asks.sizes && answer.act === DOWNLOAD_ANYWAY
        ? el("button", "btn")
        : el("button", "btn", "quiet");
    control.type = "button";
    control.textContent = answer.label;
    const pressed = () => {
      box.close();
      shell.core
        .invoke("the_download_question_was_answered", {
          request: asks.request,
          answer: answer.act,
        })
        // **The reply is said, as the ask's own is** — an answer that could
        // not be taken (*Download not found.*, the
        // server not connected) is a `DidNotStart` and Rule 8 wants it said.
        // Until step 10c's twelfth-pass fix piece 2 the reply was dropped.
        .then((reply) => {
          theDownloadAnswered(reply);
          theScreenIsAskedFor();
        })
        .catch(() => {});
    };
    control.addEventListener("click", pressed);
    // **Escape is *Stop***: a download is never left waiting on a question
    // nobody can see (scout 1.12).
    if (answer.act === STOP_THE_DOWNLOAD) box.onEscape = pressed;
    row.appendChild(control);
  }
  box.body.appendChild(row);
  box.raise();
}

function el(tag, ...classes) {
  const made = document.createElement(tag);
  if (classes.length) made.classList.add(...classes);
  return made;
}

// **What stands between a figure and the words after it, where the application
// marks them bound** — U+00A0, so *24 GB* or *2 jobs* never parts across two
// lines. `Design/Whole app § Typography`; the character's one home is
// `src/typography.rs` (`BETWEEN_A_FIGURE_AND_ITS_UNIT`), and this page writes
// it only where the mark says, never by reading which word is a unit.
const BETWEEN_A_FIGURE_AND_ITS_UNIT = "\u00A0";

/// **Words and values side by side, never joined** (X7).
function saidInto(holder, words, valueTag, valueClass, selectPaths) {
  if (!words || !words.pieces) return holder;
  let first = true;
  for (const piece of words.pieces) {
    if (!first && !piece.joins) {
      holder.appendChild(document.createTextNode(piece.binds ? BETWEEN_A_FIGURE_AND_ITS_UNIT : " "));
    }
    first = false;
    const isAValue = piece.value !== null && piece.value !== undefined;
    const node = el(isAValue ? valueTag || "span" : "span");
    if (isAValue && valueClass) node.classList.add(valueClass);
    if (isAValue && selectPaths && piece.is_path) node.classList.add("selectable");
    // **A value reads in the order its bytes run** — the folder an upload
    // goes into, a job's name, where downloads go — `Desktop app and delivery`
    // X9, drawn by `web/the-value-drawn.js` (step 10c's dependency wave piece
    // 10b).
    if (isAValue) theValueIsDrawnInto(node, piece.value);
    else node.textContent = piece.said || "";
    holder.appendChild(node);
  }
  return holder;
}

// ── The screen ─────────────────────────────────────────────────────────────

function theScreenIsBuilt(host) {
  const head = el("div", "qhead");
  const heading = el("h1");
  head.appendChild(heading);
  head.appendChild(el("span", "grow"));
  const speeds = el("span", "qsub", "mono", "transfer-speeds");
  const uploadSpeed = el("span", "transfer-speed");
  const speedDot = el("span");
  speedDot.textContent = "·";
  speedDot.setAttribute("aria-hidden", "true");
  const downloadSpeed = el("span", "transfer-speed");
  speeds.appendChild(uploadSpeed);
  speeds.appendChild(speedDot);
  speeds.appendChild(downloadSpeed);
  head.appendChild(speeds);
  const caps = el("span", "qsub");
  head.appendChild(caps);
  // **The server filter is Smoozy's own dropdown**, the closed control every
  // other picker in the app is (`.pick`, `.pkb`, the `.ctx` list as `.ddl`),
  // at one width whatever the servers are called (UI review of 2026-12-17, C7
  // and M3): a long name gives way with … and reads whole on hover.
  const grouper = el("span", "grouper");
  const label = el("label");
  label.htmlFor = "tfilter";
  const pick = el("span", "pick", "w-tfilter");
  const filter = el("button", "pkb");
  filter.type = "button";
  filter.id = "tfilter";
  filter.setAttribute("aria-haspopup", "listbox");
  filter.setAttribute("aria-expanded", "false");
  const choices = el("span", "ctx", "ddl", "left");
  choices.setAttribute("role", "listbox");
  choices.hidden = true;
  pick.appendChild(filter);
  pick.appendChild(choices);
  grouper.appendChild(label);
  grouper.appendChild(pick);
  head.appendChild(grouper);
  host.appendChild(head);

  const answer = el("p", "rqs", "amber2", "transfers-answer");
  answer.hidden = true;
  host.appendChild(answer);

  const list = el("div", "qscroll");
  list.id = "tscroll";
  host.appendChild(list);

  const foot = el("div", "qfoot");
  host.appendChild(foot);

  host.addEventListener("keydown", (press) => {
    if (press.key === "Escape") theMenuGoes();
  });
  const built = { host, heading, uploadSpeed, speedDot, downloadSpeed, caps, label, pick, filter, choices, choicesRead: "", answer, list, foot };
  theFilterListens(built);
  return built;
}

// ── The server filter ──────────────────────────────────────────────────────
//
// **Render Settings' dropdown is the pattern** (`aDropdown` in
// `web/render-settings.js`): a press opens the list under the control, the
// shown server in the menu's bold; Up and Down move, Return picks, Escape and
// Tab close it, and a press anywhere else closes it. The list is drawn again
// only when the servers change, so the redraws four times a second neither
// close it nor take the keyboard from it.

function theFilterListens(at) {
  const { pick, filter, choices } = at;
  filter.addEventListener("click", (press) => {
    if (choices.hidden) theFilterOpens(at, press.detail === 0);
    else theFilterShuts(at);
  });
  pick.addEventListener("keydown", (press) => {
    const open = !choices.hidden;
    const options = Array.from(choices.children);
    if (press.key === "Escape" && open) {
      press.preventDefault();
      press.stopPropagation();
      theFilterShuts(at);
      theFocusMovesTo(filter);
    } else if (press.key === "ArrowDown" || press.key === "ArrowUp") {
      press.preventDefault();
      if (!open) return theFilterOpens(at, true);
      const now = options.indexOf(document.activeElement);
      const first = Math.max(0, options.findIndex((one) => one.classList.contains("hd")));
      const next = now < 0 ? first : now + (press.key === "ArrowDown" ? 1 : -1);
      if (options[next]) theFocusMovesTo(options[next]);
    } else if (press.key === "Tab" && open) {
      theFilterShuts(at);
    }
  });
  if (typeof document.addEventListener === "function") {
    document.addEventListener("pointerdown", (press) => {
      if (!choices.hidden && !pick.contains(press.target)) theFilterShuts(at);
    }, true);
  }
  if (typeof window.addEventListener === "function") {
    window.addEventListener("resize", () => {
      if (!choices.hidden) theFilterShuts(at);
    });
  }
}

function theFilterOpens(at, byKey) {
  const { filter, choices } = at;
  if (!choices.children.length) return;
  choices.hidden = false;
  filter.setAttribute("aria-expanded", "true");
  // **Held inside the window**: the list ends at the control's right edge,
  // and a long name wraps rather than running off.
  if (typeof filter.getBoundingClientRect === "function" && choices.style) {
    const control = filter.getBoundingClientRect();
    choices.style.setProperty("--ddl-max-w", `${Math.max(control.right - 8, control.width)}px`);
    const below = (window.innerHeight || 0) - control.bottom - 12;
    choices.style.setProperty("--ddl-max-h", `${Math.max(below, 60)}px`);
  }
  const picked = Array.from(choices.children).find((one) => one.classList.contains("hd"));
  if (byKey && (picked || choices.children[0])) theFocusMovesTo(picked || choices.children[0]);
  else theFocusMovesTo(filter, { preventScroll: true });
}

function theFilterShuts(at) {
  at.choices.hidden = true;
  at.filter.setAttribute("aria-expanded", "false");
}

function aServerIsChosen(at, value, byKey) {
  theFilterShuts(at);
  if (byKey) theFocusMovesTo(at.filter);
  if (value === showing) return;
  showing = value;
  theFilterReads(at, at.lastSaid, value);
  theScreenIsAskedFor();
}

/// **The closed control reads the server shown, and the list its choices**:
/// *Every server* first, then each server. Drawn again only when what it would
/// say changes.
function theFilterIsDrawn(at, said) {
  at.lastSaid = said;
  const rows = [{ value: "", name: said.every_server }].concat(
    said.servers.map((server) => ({ value: server.row, name: server.name })),
  );
  const read = JSON.stringify(rows);
  if (read !== at.choicesRead) {
    at.choicesRead = read;
    const focusedValue = at.choices.contains(document.activeElement) ? document.activeElement.dataset.value : null;
    at.choices.replaceChildren();
    for (const row of rows) {
      const one = el("button");
      one.type = "button";
      one.setAttribute("role", "option");
      one.dataset.value = row.value;
      one.textContent = row.name;
      one.addEventListener("click", (press) => aServerIsChosen(at, row.value, press.detail === 0));
      at.choices.appendChild(one);
    }
    const again = Array.from(at.choices.children).find((one) => one.dataset.value === focusedValue);
    if (again) theFocusMovesTo(again, { preventScroll: true });
  }
  theFilterReads(at, said, said.showing || "");
}

function theFilterReads(at, said, value) {
  if (!said) return;
  const shown = said.servers.find((server) => server.row === value);
  at.filter.textContent = shown ? shown.name : said.every_server;
  at.filter.title = at.filter.textContent;
  at.filter.dataset.value = shown ? value : "";
  for (const one of Array.from(at.choices.children)) {
    const picked = one.dataset.value === at.filter.dataset.value;
    one.classList.toggle("hd", picked);
    one.setAttribute("aria-selected", picked ? "true" : "false");
  }
}

async function theScreenIsAskedFor() {
  if (!screen) return;
  const said = await shell.core.invoke("the_transfers_screen", { showing: showing || null });
  theScreenIsDrawn(said);
}

function theScreenIsDrawn(said) {
  screen.heading.textContent = said.heading;

  // Design/Transfers § Transfer layout: each direction and the separator
  // keep their space through live readings.
  screen.uploadSpeed.textContent = screen.uploadSpeed.title = said.upload_speed || "";
  screen.downloadSpeed.textContent = screen.downloadSpeed.title = said.download_speed || "";
  screen.speedDot.dataset.away = "";
  if (said.upload_speed && said.download_speed) delete screen.speedDot.dataset.away;

  // **The caps' link is piece 11's call** — `Design/Transfers § What this
  // document left open`: the two speed caps sit in Settings, and this screen
  // carries the live reading and a link there.
  // **The caps Settings saved, as the application composed them** — the
  // figures and their words side by side (must-do 4).
  screen.caps.replaceChildren();
  saidInto(screen.caps, said.caps);
  screen.caps.appendChild(document.createTextNode(" · "));
  const link = el("button", "lnk");
  link.type = "button";
  link.textContent = said.settings;
  link.addEventListener("click", () => theSettingsSectionIsOpened(TRANSFERS_SECTION));
  screen.caps.appendChild(link);

  screen.label.textContent = said.show;
  screen.filter.setAttribute("aria-label", said.show);
  screen.choices.setAttribute("aria-label", said.show);
  theFilterIsDrawn(screen, said);
  // **Servers that would not read are said, in place of the filter and the
  // list** (must-do 14) — never an empty filter or *nothing is moving*.
  screen.pick.hidden = Boolean(said.could_not_read);
  screen.label.hidden = Boolean(said.could_not_read);
  if (said.could_not_read) theFilterShuts(screen);

  // **The list is drawn again up to four times a second while bytes move, and
  // nothing the user opened or is on goes with it** (UI consistency, finding
  // 6): the control with the keyboard's focus keeps it, an open *which ones*
  // list stays open, and a file's open menu stays on its file.
  const focused = whereTheFocusIs();
  screen.list.replaceChildren();
  // **Finished requests sit in one *Finished* group, folded until the user
  // opens it** (the Creator's note 6 on the Mac test copy of 2026-11-27). The
  // application marks which; they come last.
  let theGroup = null;
  for (const request of said.requests) {
    if (request.in_the_finished_group && said.finished_group) {
      if (!theGroup) {
        theGroup = theFinishedGroup(said.finished_group);
        screen.list.appendChild(theGroup);
      }
      theGroup.appendChild(aRequest(request));
      continue;
    }
    if (request.group_heading) {
      const heading = el("h2", "reqgroup");
      heading.textContent = request.group_heading;
      screen.list.appendChild(heading);
    }
    screen.list.appendChild(aRequest(request));
  }
  theOpenNamesAreShownAgain();
  theOpenMenuIsPutBack();
  theFocusIsPutBack(focused);
  if (said.could_not_read) {
    const failure = theFailureShape({ sentence: said.could_not_read, kind: "ending", controls: [], room: EXPANDED });
    // Inside the list's gutter, as a request is (the UI at every size, C-25).
    failure.classList.add("transfers-failure");
    screen.list.appendChild(failure);
  }
  if (said.nothing_here) {
    const none = el("p", "tnone");
    none.id = "tnone";
    saidInto(none, said.nothing_here);
    screen.list.appendChild(none);
  }

  screen.foot.replaceChildren();
  saidInto(screen.foot, said.foot);

  theRowsFigureIs(TRANSFERS, said.the_rails_figure || "");
}

/// **The *Finished* group: a heading the user opens and folds**, with how many
/// requests it holds — the dependency check's folded groups, in this screen's
/// group-heading face. Its words are the application's.
function theFinishedGroup(group) {
  const fold = el("details", "reqfold");
  fold.open = theFinishedGroupIsOpen;
  const summary = el("summary", "reqgroup");
  const words = el("span");
  words.textContent = group.heading;
  summary.appendChild(words);
  const count = el("span", "k");
  count.textContent = group.how_many;
  summary.appendChild(count);
  // **The choice is taken at the press**, before the group opens, so a redraw
  // landing before the open's own event still draws it as the user left it.
  summary.addEventListener("click", (press) => {
    if (!press.defaultPrevented) theFinishedGroupIsOpen = !fold.open;
  });
  fold.addEventListener("toggle", () => {
    if (fold.isConnected) theFinishedGroupIsOpen = fold.open;
  });
  fold.appendChild(summary);
  return fold;
}

// ── A request ──────────────────────────────────────────────────────────────

// Calendar fields are formatted data. All labels arrive from Rust.
function theStartTimeReads(at) {
  return at.toLocaleString(undefined, {
    day: "numeric", month: "short",
    hour: "2-digit", minute: "2-digit", hourCycle: "h23",
  });
}

function aRequest(request) {
  const isUpload = request.tag_class === "up" || request.tag_class === "dep";
  const box = el("div", "req", isUpload ? "transfer-upload" : "transfer-download");
  if (request.terminal) box.classList.add("done");
  box.dataset.request = request.id;

  const header = el("div", "rqh");
  const tag = el("span", "rqtag", request.tag_class);
  const arrow = el("i", "dir");
  arrow.textContent = request.arrow;
  tag.appendChild(arrow);
  tag.appendChild(document.createTextNode(request.tag));
  header.appendChild(tag);

  const name = el("span", "rqn");
  saidInto(name, request.name, "span", "mono");
  // **A dependency upload's *For* leads its file's name, in the secondary ink
  // at the ordinary weight** — the drawing's `span.rqlead`, then a space and
  // the name (`Design/Transfers`, the Creator's fourteenth notes, note 4).
  // The word is the application's; until then the two read as one.
  if (request.name_leads && name.children[0]) {
    name.children[0].classList.add("rqlead");
    // **The name shortens inside its link, and *For* stays** — the drawing's
    // `.rqn.rqled` (`Design/Transfers`, the Creator's notes on the test copy
    // of 2026-11-12, note 12): the link was cut away whole, *For …*.
    name.classList.add("rqled");
  }
  let openLink;
  if (request.job) openLink = theLinkToTheJob(request);
  else if (request.show_in_files) openLink = theLinkToFiles(request, request.show_in_files);
  if (openLink) {
    const piece = request.name.pieces.find((one) => one.value !== null && one.value !== undefined);
    const value = name.querySelector(".mono");
    if (piece && value) {
      theValueIsDrawnInto(openLink, piece.value);
      value.replaceChildren(openLink);
      // A clipped link reveals the name as well as the action on hover.
      const act = openLink.title;
      openLink.addEventListener("mouseenter", () => {
        openLink.title = openLink.scrollWidth > openLink.clientWidth ? piece.value : act;
      });
    }
  }
  // **How it ended keeps its width** while the name before it is cut short
  // (the UI at every size, C-20): the name's last piece, in a piece of its own.
  let ending = null;
  if (request.name_ends && name.lastElementChild) {
    ending = el("span", "rqend");
    ending.appendChild(name.lastElementChild);
    while (name.lastChild && name.lastChild.nodeType === 3 && !name.lastChild.textContent.trim()) name.lastChild.remove();
  }
  header.appendChild(name);
  if (ending) header.appendChild(ending);
  // **On a one-line finished request, the line saying where it went takes the
  // room the spacer would**, so the name keeps its whole length until that
  // line has given all of its own (the Creator's screenshot of 2026-11-27,
  // note 4: *tiles · end…* beside a line with room to spare).
  if (!request.collapsed) header.appendChild(el("span", "grow"));
  const count = el("span", "rqm", "mono");
  // **The ending word in History's colours** (the Creator's seventh notes,
  // note 9): the class the application sends, or none where it stays grey.
  if (request.ending_class) count.classList.add(request.ending_class);
  saidInto(count, request.count);
  count.title = count.textContent;

  const where = el(request.collapsed ? "span" : "p", "rqs");
  if (request.badge) where.appendChild(el("span", "badge", "sm", request.badge));
  saidInto(where, request.where_it_goes, "span", "mono", true);

  // **Cut short on a narrow line, so each reads whole on hover** (the UI at
  // every size, C-18).
  name.title = name.textContent;
  where.title = where.textContent;
  if (request.collapsed) header.appendChild(where);
  // **The header's controls sit in the order they are seen**, so Tab reaches
  // them left to right (UI review of 2026-12-17, F6): *Hide files*, then the
  // request's own controls, then the count, with no `order` moving one.
  const fileList = request.files_toggle ? theFileListWithAToggle(request, header) : box;
  if (request.control) header.appendChild(theHeadersControl(request, request.control));
  // **An upload left over: *Continue*, then *Remove*** (`Design/Transfers §
  // What a past sitting left behind`, 2026-11-11).
  if (request.also) header.appendChild(theHeadersControl(request, request.also));
  header.appendChild(count);
  box.appendChild(header);
  const started = el("time", "rqstarted");
  started.appendChild(document.createTextNode(request.started_label));
  if (request.started_at_millis !== null && request.started_at_millis !== undefined) {
    const at = new Date(Number(request.started_at_millis));
    started.dateTime = at.toISOString();
    const local = theStartTimeReads(at);
    started.appendChild(document.createTextNode(" " + local));
  }
  box.appendChild(started);

  if (request.live_status) {
    const status = el("p", "rqs", "rqlive");
    status.textContent = request.live_status;
    box.appendChild(status);
  }

  if (request.bar) {
    const bar = el("progress", "underway-bar", "transfers-bar");
    bar.max = request.bar.max;
    bar.value = request.bar.value;
    box.appendChild(bar);
  }
  for (const line of request.lines.filter((one) => one.tone !== "amber")) {
    box.appendChild(aLine(request, line));
  }
  if (!request.collapsed) box.appendChild(where);
  if (request.job_blend_in_files) {
    const blend = el("p", "rqs");
    const link = theLinkToFiles(request, request.job_blend_in_files.in_files);
    theValueIsDrawnInto(link, request.job_blend_in_files.label);
    blend.appendChild(link);
    box.appendChild(blend);
  }
  const notice = el("p", "rqs", "amber2", "transfer-link-notice");
  notice.setAttribute("role", "status");
  notice.textContent = theLinkNotices.get(request.id) || "";
  box.appendChild(notice);
  for (const file of request.files) {
    for (const part of aFile(request, file)) fileList.appendChild(part);
  }
  if (fileList !== box) box.appendChild(fileList);
  for (const line of request.lines.filter((one) => one.tone === "amber")) {
    box.appendChild(aLine(request, line));
  }
  return box;
}

function theFileListWithAToggle(request, header) {
  const toggle = request.files_toggle;
  const files = el("div", "transfer-file-list");
  files.id = `transfer-files-${request.id}`;
  const button = el("button", "mini", "transfer-files-toggle");
  button.type = "button";
  button.setAttribute("aria-controls", files.id);
  const show = el("span", "transfer-show-files");
  show.textContent = `▸ ${toggle.show}`;
  show.setAttribute("aria-hidden", "true");
  button.appendChild(show);
  const hide = el("span", "transfer-hide-files");
  hide.textContent = `▾ ${toggle.hide}`;
  hide.setAttribute("aria-hidden", "true");
  button.appendChild(hide);
  const draw = (open) => {
    files.hidden = !open;
    button.setAttribute("aria-label", open ? toggle.hide : toggle.show);
    button.setAttribute("aria-expanded", String(open));
  };
  draw(theFileListChoices.get(request.id) ?? toggle.initially_open);
  button.addEventListener("click", () => {
    const open = files.hidden;
    theFileListChoices.set(request.id, open);
    draw(open);
  });
  header.appendChild(button);
  return files;
}

function theLinkToFiles(request, where) {
  const link = el("button", "golink");
  link.type = "button";
  link.title = where.hover;
  link.addEventListener("click", () => {
    theLinkIsOpened(request, "the_dependency_reveal_is_checked", {
      server: request.server, folder: where.folder, name: where.name,
    }, () => {
      theBrowserIsOpenedAt(request.server, where.folder, where.name);
      thePanelOverItIsCollapsed(request.server);
      theServerWillOpenOn(request.server, FILES);
      theCurrentPlaceIs(A_SERVER, request.server);
    });
  });
  return link;
}

function theLinkToTheJob(request) {
  const link = el("button", "golink");
  link.type = "button";
  link.title = request.job_link_label;
  link.addEventListener("click", () => theJobIsOpened(request));
  return link;
}

function theJobIsOpened(request) {
  return theLinkIsOpened(request, "the_transfers_job_target", { job: request.job }, (target) => {
    if (target.screen === "queue") theCurrentPlaceIs(THE_QUEUE, target.job);
    if (target.screen === "history") theHistoryEntryIsOpened(target.job);
  });
}

async function theLinkIsOpened(request, command, args, open) {
  const mark = {};
  thePendingLink = mark;
  theLinkNoticeIsDrawn(request.id, "");
  try {
    const answer = await shell.core.invoke(command, args);
    if (thePendingLink === mark) open(answer);
  } catch (failure) {
    if (thePendingLink === mark && typeof failure === "string") theLinkNoticeIsDrawn(request.id, failure);
  } finally {
    if (thePendingLink === mark) thePendingLink = null;
  }
}

function theLinkNoticeIsDrawn(request, words) {
  if (words) theLinkNotices.set(request, words);
  else theLinkNotices.delete(request);
  if (!screen) return;
  for (const box of screen.list.querySelectorAll(".req")) {
    if (box.dataset.request !== request) continue;
    const notice = box.querySelector(".transfer-link-notice");
    if (notice) notice.textContent = words;
    break;
  }
}

function theHeadersControl(request, which) {
  const control = el("button", "mini");
  if (which.act === "stop") control.classList.add("rqstop");
  control.type = "button";
  control.textContent = which.label;
  control.addEventListener("click", () => {
    const act = which.act;
    if (act === "stop") return theStopBoxIsOpened(request.id);
    // **An upload left over, sent again with *Skip existing*** — the four
    // questions, batch 2, fix 2. Its answer is said as a file sent again is.
    // **And a download from Files left over, asked for again the same way**
    // (the live pass of 2026-11-12, new fault 4).
    if (act === "continue" || act === "continue-download") {
      const command = act === "continue" ? "an_upload_left_over_is_continued" : "a_download_left_over_is_continued";
      return shell.core
        .invoke(command, { request: request.id })
        .then((answer) => {
          theDownloadAnswered(answer);
          theScreenIsAskedFor();
        })
        .catch(() => {});
    }
    if (act === "download-remaining") {
      if (control.disabled) return;
      control.disabled = true;
      return aDownloadIsAskedFor("a_whole_job_download_is_asked_for", {
        job: request.job || "", to: false, remaining: true,
      }).finally(() => { control.disabled = false; theScreenIsAskedFor(); });
    }
    if (act === "open-the-job") return theJobIsOpened(request);
    // **`Design/Transfers` as added 2026-11-11: on a finished upload, *Show in
    // Files*** opens Files on that server at the folder it went to, the way the
    // name of the `.blend` does. The four questions, scout 2.8.
    if (act === "show-in-files" && request.the_folder_in_files) {
      const where = request.the_folder_in_files;
      theBrowserIsOpenedAt(request.server, where.folder, where.name);
      thePanelOverItIsCollapsed(request.server);
      theServerWillOpenOn(request.server, FILES);
      return theCurrentPlaceIs(A_SERVER, request.server);
    }
    if (act === "open-the-check") {
      // **`Design/Transfers § The dependency check's own transfers`: the way
      // back is to that panel, and it starts nothing** — the rows as they
      // stand, or *nothing was read* with *Check again* where none is held
      // (`Dependency Upload & Remap` G17). Until the Creator's note 8 on the
      // test copy it started a whole new check, which drew an empty table
      // while the file was read again.
      theCurrentPlaceIs(A_SERVER, request.server);
      return theCheckIsShownOn(request.server, request.the_blend || "");
    }
    return theActIsTaken(act, request.id);
  });
  return control;
}

function aLine(request, line) {
  const p = el("p", "rqs");
  const text = line.due_at && line.link ? el("span") : p;
  if (text !== p) {
    p.classList.add("rqretry");
    p.appendChild(text);
  }
  // **`underway`: the mark where a bar cannot be drawn, then plain words** — a
  // dependency upload that can still grow (`Design/Transfers`, 2026-11-09).
  const underway = line.tone === "underway";
  if (line.tone !== "plain" && !underway) p.classList.add(line.tone);
  if (line.tone === "bad2") text.appendChild(el("span", "fdot"));
  // The drawing's `.ckdot`, the check's own underway mark (`t-growing`).
  if (underway) text.appendChild(el("span", "ckdot"));
  const words = el(line.tone === "plain" || underway ? "span" : "b");
  saidInto(words, line.words, "span", "mono");
  text.appendChild(words);
  if (line.due_at) {
    text.appendChild(document.createTextNode(" "));
    text.appendChild(
      theCountdown(line.due_at, { in: line.trying_again_in, now: line.trying_again_now, unit: line.seconds }),
    );
  }
  if (line.link) {
    if (text === p) p.appendChild(document.createTextNode(" "));
    const link = el("button", "lnk");
    link.type = "button";
    link.textContent = line.link.label;
    link.dataset.act = line.link.act;
    link.addEventListener("click", () =>
      line.link.act.startsWith(WHICH_ONES)
        ? theNamesAreShownUnder(p, request.id, line.link.act)
        : theActIsTaken(line.link.act, request.id),
    );
    p.appendChild(link);
  }
  if (line.cross) {
    const cross = el("button", "fx");
    cross.type = "button";
    cross.textContent = "×";
    cross.setAttribute("aria-label", line.cross);
    cross.addEventListener("click", () => p.remove());
    p.appendChild(cross);
  }
  return p;
}

// **An amber line's *Which ones*: the names one click away** —
// `Design/Transfers § When a download meets trouble`, *"the count on the row,
// the names one click away"*. The application names them from the request's own
// records (`the_files_a_line_names`), each a value drawn as its bytes run; a
// second press puts them away. The 38's piece 9, item 32.
const WHICH_ONES = "which-ones";

// **The lists of names that are open, by request and line**, with the names
// they hold, so drawing the list again keeps them open (UI consistency,
// finding 6).
const theOpenNames = new Map();

async function theNamesAreShownUnder(line, request, which) {
  const key = request + "\n" + which;
  const shown = line.nextElementSibling;
  if (shown && shown.classList.contains("transfers-names")) {
    shown.remove();
    theOpenNames.delete(key);
    return;
  }
  const names = await shell.core.invoke("the_files_a_line_names", { request, which });
  theOpenNames.set(key, names || []);
  // The list may have been drawn again while the names were asked for.
  theOpenNamesAreShownAgain();
}

function theNamesList(names) {
  const list = el("div", "clist", "mono", "transfers-names");
  for (const name of names) {
    const one = el("div");
    theValueIsDrawnInto(one, name);
    list.appendChild(one);
  }
  return list;
}

function theOpenNamesAreShownAgain() {
  if (!screen) return;
  const seen = new Set();
  for (const box of screen.list.querySelectorAll(".req")) {
    for (const link of box.querySelectorAll("button.lnk[data-act]")) {
      const key = box.dataset.request + "\n" + link.dataset.act;
      if (!theOpenNames.has(key)) continue;
      seen.add(key);
      const line = link.closest("p");
      const next = line && line.nextElementSibling;
      if (line && !(next && next.classList.contains("transfers-names"))) line.after(theNamesList(theOpenNames.get(key)));
    }
  }
  for (const key of Array.from(theOpenNames.keys())) if (!seen.has(key)) theOpenNames.delete(key);
}

// ── A file ─────────────────────────────────────────────────────────────────

function aFile(request, file) {
  const parts = [];
  const row = el("div", "tf");
  if (file.state) row.classList.add(file.state);
  // Which file the row is, so a menu opened on it finds it again after the
  // list is drawn again (UI consistency, finding 6).
  row.dataset.file = file.path || "";
  const name = el("span", "tn", "mono");
  // The file's path, in the order its bytes run (X9, `web/the-value-drawn.js`).
  const path = el("span", "tn-text");
  theValueIsDrawnInto(path, file.path);
  name.appendChild(path);
  // **Cut at its start, the whole path on hover** (the UI at every size,
  // C-19): the end is what tells frames apart.
  name.title = file.path || "";
  row.appendChild(name);

  const bar = el("span", "tb");
  if (file.staged && file.expected) {
    bar.appendChild(
      theMarkOnARow(
        { staged: file.staged, expected: file.expected, stagedSaid: file.staged_size, expectedSaid: file.expected_size },
        { of: file.of },
      ),
    );
  }
  row.appendChild(bar);
  const tail = el("span", "tm");
  // **The figure sits in the last column, so every file's bar is the bar
  // column's whole width and the bars line up** — the drawing's one bar
  // column with the figure after it (the UI at every size, C-17). **A
  // part-sent file's figure too, with *uploaded* after it** — the drawing's
  // *118 / 312 MB uploaded* — so its figure never jumps into the bar column
  // and its bar never shrinks to a stub (UI consistency, finding 41).
  const figure = bar.querySelector(".rqs");
  if (figure) tail.appendChild(figure);
  if (file.tail && figure) {
    const word = el("span");
    word.textContent = file.tail;
    figure.appendChild(word);
  } else if (file.tail) tail.textContent = file.tail;
  row.appendChild(tail);
  parts.push(row);

  // **`Design/Transfers § Stopping one file`: the control is in the row's own
  // right-click menu, never on the row**, and a file with nothing left to stop
  // opens no menu at all.
  if (file.stop) {
    row.dataset.stops = "";
    row.addEventListener("contextmenu", (press) => {
      press.preventDefault();
      theMenuIsShown(row, file.stop, request.id, file.path, press);
    });
  }

  if (file.note) {
    const note = el("p", "tfchg");
    const words = el("b");
    saidInto(words, file.note.words, "span", "mono");
    note.appendChild(words);
    if (file.note.link) {
      note.appendChild(document.createTextNode(" "));
      const link = el("button", "lnk");
      link.type = "button";
      link.textContent = file.note.link.label;
      link.addEventListener("click", () =>
        theActOnAFileIsTaken(file.note.link.act, request.id, file.path),
      );
      note.appendChild(link);
    }
    parts.push(note);
  }

  if (file.failure) {
    const holder = el("div", "tffail");
    const cross = file.failure.controls.find((one) => one.is === "cross");
    holder.appendChild(
      theFailureShape({
        sentence: file.failure.sentence,
        kind: "condition",
        identityOrMark: `${request.id}-${file.path}`,
        controls: file.failure.controls.map((one) => ({ is: one.is, label: one.label, act: one.act })),
        room: A_COLLAPSED_ROW,
        // **The file goes with the act**, so a failed download's *Details*
        // answers for this file and no other (`Design/Transfers § A file that
        // failed`, E2-1; step 10c's thirteenth-pass fix piece 3).
        onAct: (act) => theActOnAFileIsTaken(act, request.id, file.path),
        onClear: () => {
          if (cross) holder.remove();
        },
      }),
    );
    parts.push(holder);
  }
  return parts;
}

// **The one file's Stop names the file** — its landing path, as the row
// shows it — so the application stops that file and no other
// (`Design/Transfers § Stopping one file`; step 10c's transfer wave piece 7).
function theMenuIsShown(row, label, request, path, press) {
  theMenuGoes();
  const menu = el("div", "ctx", "transfers-ctx");
  menu.setAttribute("role", "menu");
  menu.dataset.request = request;
  menu.dataset.file = path || "";
  const stop = el("button");
  stop.type = "button";
  stop.textContent = label;
  stop.setAttribute("role", "menuitem");
  stop.tabIndex = -1;
  stop.addEventListener("click", () => {
    theMenuGoes();
    theActIsTaken("stop-one-file", request, path);
  });
  menu.appendChild(stop);
  // Keep the menu with its file on redraw, and place it against the window.
  row.appendChild(menu);
  const anchor = row.getBoundingClientRect();
  const atPointer = press.clientX || press.clientY;
  const x = atPointer ? press.clientX : anchor.left;
  const y = atPointer ? press.clientY : anchor.bottom;
  const { left, top } = thePointerMenuPlace(x, y, menu.getBoundingClientRect(), atPointer ? y : anchor.top);
  menu.style.setProperty("--transfer-menu-x", `${left}px`);
  menu.style.setProperty("--transfer-menu-y", `${top}px`);
  theOpenMenu = menu;
  menu.addEventListener("keydown", (key) => theMenuKeyIsPressed(menu, key, () => theMenuGoes(true)));
  menu.addEventListener("focusout", (event) => {
    if (event.relatedTarget && !menu.contains(event.relatedTarget)) theMenuGoes();
  });
  theFocusMovesTo(stop, { preventScroll: true });
}

// **The open menu goes back on its file's row** once the list is drawn
// again, and goes where that file is no longer listed.
function theOpenMenuIsPutBack() {
  if (!theOpenMenu) return;
  // Only on a row that still has something to stop (Sol's point 3).
  const row = theRowOf(theOpenMenu.dataset.request, theOpenMenu.dataset.file);
  if (row && row.dataset.stops !== undefined) row.appendChild(theOpenMenu);
  else theMenuGoes();
}

function theRowOf(request, file) {
  for (const box of screen.list.querySelectorAll(".req")) {
    if (box.dataset.request !== request) continue;
    for (const row of box.querySelectorAll(".tf")) if (row.dataset.file === file) return row;
  }
  return null;
}

// **Where the keyboard's focus is, said so it can be found again**: in the
// open menu, or a control on a request, known by its request and its words.
function whereTheFocusIs() {
  const now = document.activeElement;
  if (!now || !screen || !screen.list.contains(now)) return null;
  if (theOpenMenu && theOpenMenu.contains(now)) return { inTheMenu: true };
  if (now.tagName === "SUMMARY" && now.parentNode.classList.contains("reqfold")) return { onTheFinishedGroup: true };
  const box = now.closest(".req");
  if (!box) return null;
  return { request: box.dataset.request, kind: now.tagName, classes: now.className, words: now.textContent };
}

function theFocusIsPutBack(was) {
  if (!was) return;
  let found = null;
  let itsBox = null;
  if (was.inTheMenu) found = theOpenMenu && theOpenMenu.querySelector("button");
  else if (was.onTheFinishedGroup) {
    const group = screen.list.querySelector(".reqfold");
    found = group && group.querySelector("summary");
  }
  else {
    for (const box of screen.list.querySelectorAll(".req")) {
      if (box.dataset.request !== was.request) continue;
      itsBox = box;
      found = Array.from(box.querySelectorAll(was.kind)).find(
        (one) => one.className === was.classes && one.textContent === was.words,
      );
      break;
    }
  }
  // **A request that finished under the keyboard has moved into the folded
  // group**, so the keyboard goes to the group's heading rather than to
  // nowhere (the Creator's note 6 on the Mac test copy of 2026-11-27).
  const folded = itsBox && itsBox.closest(".reqfold:not([open])");
  if (folded) found = folded.querySelector("summary");
  if (found && found.isConnected) theFocusMovesTo(found, { preventScroll: true });
}

function theMenuGoes(restore = false) {
  if (!theOpenMenu) return;
  const row = theOpenMenu.parentElement;
  theOpenMenu.remove();
  theOpenMenu = null;
  if (restore && row?.isConnected) {
    row.tabIndex = -1;
    theFocusMovesTo(row, { preventScroll: true });
  }
}

if (typeof window !== "undefined" && typeof window.addEventListener === "function") {
  window.addEventListener("resize", () => theMenuGoes(true));
}

document.addEventListener("click", (press) => {
  if (theOpenMenu && !theOpenMenu.contains(press.target)) theMenuGoes();
});

// ── Acts and their answers ─────────────────────────────────────────────────

function theActIsTaken(act, request, file) {
  return shell.core.invoke("an_act_on_transfers", { act, request, file: file || null });
}

// **The two acts that send one file again** — a failed file's *Try again* and
// a changed file's *Upload it again* (`Design/Transfers § A file that failed`
// and `§ A file that changed while it was going up`). Each is a new request for
// that one file, answered the way a download asked for here is answered, so a
// download's own question is put here too. The 38's piece 9, item 17.
const THE_ACTS_THAT_SEND_A_FILE_AGAIN = ["try-again", "upload-it-again"];

function theActOnAFileIsTaken(act, request, file) {
  if (!THE_ACTS_THAT_SEND_A_FILE_AGAIN.includes(act)) return theActIsTaken(act, request, file);
  return shell.core
    .invoke("a_file_is_sent_again", { request, file: file || "" })
    .then((answer) => {
      theDownloadAnswered(answer);
      theScreenIsAskedFor();
    })
    .catch(() => {});
}

// **A transfer moved and it is written down** — a unit ended, or an
// auto-download's whole grew — so the rows are asked for again while the files
// land (`Download` M16; `Design/Whole app § Anything that isn't instant`: a
// transfer is *on the row* and says how far along it is). **The event carries
// nothing and the page asks** (P8). Until 2026-09-27 nothing told this page,
// and a row stood at *0 / 3* with every file on disk until the page was left and
// opened again.
//
// **Since 2026-09-29 it is also posted while bytes move inside a file**, no
// more than four times a second over every transfer together, and when a
// request's run ends — step 10c's transfer wave piece 5. **Nothing here
// changed for it**: the one ask at a time below is what keeps a burst of them
// to one ask in flight and at most one owed.
whenTold(TRANSFERS_MOVED, () => {
  if (!screen || !itIsShowing) return;
  if (asking) {
    askAgain = true;
    return;
  }
  asking = theScreenIsAskedFor()
    .catch(() => {})
    .finally(() => {
      asking = null;
      if (askAgain && itIsShowing) {
        askAgain = false;
        theScreenIsAskedFor().catch(() => {});
      }
    });
});

whenTold(AN_ACT_ON_TRANSFERS, (delivery) => {
  const said = delivery.said || {};
  if (said.request === THE_FORMAT_BOX && theOpenFormatBox) {
    theOpenFormatBox.answer.textContent = said.said || "";
    theOpenFormatBox.answer.hidden = !said.said;
    return;
  }
  if (!screen) return;
  screen.answer.textContent = said.said || "";
  screen.answer.hidden = !said.said;
});

// ── A box ──────────────────────────────────────────────────────────────────

function aBox(onTop, whenClosed) {
  const wrap = el("div", "modal");
  if (onTop) wrap.classList.add("top");
  wrap.setAttribute("role", "dialog");
  wrap.setAttribute("aria-modal", "true");
  const body = el("div", "mbox");
  wrap.appendChild(body);
  const close = () => {
    if (!wrap.parentNode) return;
    wrap.remove();
    if (theOpenFormatBox?.box === box) theOpenFormatBox = null;
    whenClosed?.();
  };
  // **Escape closes the thing on top, one layer at a time** — and a box
  // something waits on takes its answer that does nothing instead
  // (`onEscape`: the already-there box's *Stop*; `Design/Whole app §
  // Keyboard shortcuts`, 2026-11-11, the four questions, batch 2, fix 3).
  const box = {
    wrap,
    body,
    close,
    onEscape: null,
    raise(focus) {
      // **The drawing's `.modal` fills the positioned box it sits in**, so the
      // stop box sits inside this screen's own host, as the servers screen's
      // dialogs sit inside theirs. The format boxes are the drawing's `top`
      // layer and are opened from other screens, so they sit over the page.
      if (!wrap.parentNode) (onTop || !screen ? document.body : screen.host).appendChild(wrap);
      const first = focus || body.querySelector('button,[tabindex="0"]');
      if (first) theFocusMovesTo(first);
    },
  };
  wrap.addEventListener("keydown", (press) => {
    if (press.key !== "Escape") return;
    press.preventDefault();
    if (box.onEscape) box.onEscape();
    else close();
  });
  return box;
}

/// **Space or Return presses a tick or a choice that is not a native control**,
/// the key a click would be.
function theKeysPress(line, press) {
  line.addEventListener("keydown", (event) => {
    if (event.key !== " " && event.key !== "Enter") return;
    event.preventDefault();
    press();
  });
}

function aRowOfAnswers(answers) {
  const row = el("div", "mrow");
  row.appendChild(el("span", "grow"));
  for (const answer of answers) {
    const control = el("button", "btn");
    if (answer.quiet) control.classList.add("quiet");
    if (answer.danger) control.classList.add("danger");
    control.type = "button";
    control.textContent = answer.label;
    control.addEventListener("click", answer.act);
    row.appendChild(control);
  }
  return row;
}

// ── The stop box — `Design/Transfers § What Stop says before it does it` ──

async function theStopBoxIsOpened(request) {
  const said = await shell.core.invoke("the_stop_box", { request });
  if (said.is !== "the-box") return;
  const box = aBox(false);
  const heading = el("h3");
  heading.textContent = said.heading;
  box.body.appendChild(heading);
  const list = el("ul", "bulive");
  for (const bullet of said.bullets) {
    const item = el("li");
    const bold = el("b");
    if (bullet.a_name) bold.classList.add("mono");
    saidInto(bold, bullet.bold, "span");
    item.appendChild(bold);
    item.appendChild(document.createTextNode(" "));
    const rest = el("span", "stm");
    rest.textContent = bullet.rest;
    item.appendChild(rest);
    list.appendChild(item);
  }
  box.body.appendChild(list);
  if (said.nothing_is_thrown_away) {
    const none = el("p", "msub");
    none.textContent = said.nothing_is_thrown_away;
    box.body.appendChild(none);
  }
  box.body.appendChild(
    aRowOfAnswers([
      { label: said.keep, quiet: true, act: () => box.close() },
      {
        label: said.stop_it,
        // Red, as the Queue's *Stop* is: Return never presses it.
        danger: true,
        act: () => {
          box.close();
          theActIsTaken("stop-the-request", request);
        },
      },
    ]),
  );
  box.raise();
}

// ── The three format boxes ─────────────────────────────────────────────────

/// **Open the box that asks what a job's outputs download as.** Exported for
/// the render settings panel's auto-download switch and a queue entry's
/// narrowing control.
///
/// **Its *Done* writes the choice** (`Download` R1, `Download` R11, `Download`
/// N3 on the queue entry):
/// the box stays up until the application answers, and closes where the choice
/// was taken, or says why it was not. The 38's piece 9: until then the box said
/// it was not finished.
export async function theFormatBoxIsOpenedFor(job, { heading, cancel, restoreFocus } = {}) {
  if (!job || theJobFormatBox?.wrap.parentNode) return;
  const box = aBox(true, () => {
    theJobFormatBox = null;
    restoreFocus?.();
  });
  theJobFormatBox = box;
  // Open on the press. The available formats can require a server read, so
  // show the shared loading mark and let the user cancel while it is running.
  const loading = el("h3", "underway-reading");
  loading.textContent = heading || "";
  loading.setAttribute("aria-busy", "true");
  const turning = el("i", "spin");
  turning.setAttribute("aria-hidden", "true");
  loading.appendChild(turning);
  box.body.appendChild(loading);
  box.body.appendChild(aRowOfAnswers([{ label: cancel || "", quiet: true, act: box.close }]));
  if (heading) box.wrap.setAttribute("aria-label", heading);
  box.wrap.tabIndex = -1;
  box.raise(box.wrap);

  try {
    const said = await shell.core.invoke("the_format_box", { job });
    if (theJobFormatBox !== box || !box.wrap.parentNode) return;
    box.body.replaceChildren();
    theFormatBoxIsDrawn(box, said, async (chosen, close, feedback) => {
      try {
        const answer = await shell.core.invoke("the_formats_are_chosen_for_a_job", {
          job,
          formats: chosen.formats,
          folder: chosen.folder,
        });
        if (theJobFormatBox !== box) return;
        if (!answer) close();
        else {
          feedback.textContent = answer;
          feedback.hidden = false;
        }
      } catch (_) {}
    });
  } catch (_) {
    if (theJobFormatBox === box) box.close();
  }
}

/// **The same box, for a file whose job is not submitted yet** —
/// `Design/Render Settings § How the three sit together`. `whenDone` is handed
/// the format names left ticked and the folder left chosen, and closing the box
/// is this module's.
///
/// `whenReadItNow` is the panel's own read, so *Read it now* reads the file the
/// panel is over rather than asking Transfers for an arrangement. **Where the
/// application says the read is not offered, *Read it now* reads unavailable**
/// — `Render Settings` B5a, and `Design/Render Settings`: *"Not offered means
/// the control stays where it was and reads unavailable — Render and the read
/// alike."* Step 10c's eleventh pass, fault 8: with no Blender picked it was
/// live, and a press closed the box and came to nothing.
///
/// `whenSomewhereElse` is the panel's own asking: **choosing *Somewhere else…*
/// puts the system's folder panel up at once** (`Design/Render Settings`,
/// added 2026-09-30 from the Creator's press on the eleventh pass). It answers
/// the box composed again with the chosen folder offered first, or nothing
/// where the panel was closed — and then the box is left as it was.
export async function theFormatBoxIsOpenedForAFile(server, file, whenDone, whenReadItNow, whenSomewhereElse) {
  const said = await shell.core.invoke("the_download_panel", { server, file });
  theFormatBoxIsDrawn(aBox(true), said, whenDone, true, whenReadItNow, whenSomewhereElse);
}

function theFormatBoxIsDrawn(box, said, whenDone, closesOnDone, whenReadItNow, whenSomewhereElse) {
  const answer = el("p", "msub", "transfers-answer");
  answer.hidden = true;
  theOpenFormatBox = { box, answer };

  if (said.is !== "the-box") {
    const line = el("p", "mwarn");
    line.textContent = said.said;
    box.body.appendChild(line);
    box.body.appendChild(aRowOfAnswers([{ label: said.close, act: () => box.close() }]));
    box.raise();
    return;
  }

  const heading = el("h3");
  heading.textContent = said.heading;
  box.body.appendChild(heading);

  // **`Download` R11's telling, before a switch-on moves the folder** — what
  // is already downloaded stays where it is (the 38's piece 9).
  if (said.before_it_moves) {
    const before = el("p", "mwarn");
    saidInto(before, said.before_it_moves, "span", "mono");
    box.body.appendChild(before);
  }

  const reading = said.reading;
  if (reading.reads === "several-formats") {
    const intro = el("p", "msub");
    intro.textContent = reading.intro;
    box.body.appendChild(intro);
    const formats = el("div", "fmts", "transfers-formats");
    for (const format of reading.formats) {
      const one = el("label", "fmt");
      // **The identifier goes back; Smoozy's word is what is read** (Rule 9,
      // the Creator's note 16 on their second notes).
      one.dataset.format = format.name;
      const tick = el("span", "cb");
      // **A Tab stop, ticked by Space, its ring on the tick** (`Design/Whole
      // app`, *Tab lands on the control itself*; the Creator's twenty-seventh
      // notes, note 1). Until then a format could be ticked only by a click.
      one.setAttribute("role", "checkbox");
      one.tabIndex = 0;
      const setIt = (on) => {
        one.classList.toggle("on", on);
        one.setAttribute("aria-checked", String(on));
        tick.classList.toggle("on", on);
        tick.textContent = on ? "✓" : "";
      };
      setIt(format.chosen);
      one.addEventListener("click", () => setIt(!one.classList.contains("on")));
      theKeysPress(one, () => setIt(!one.classList.contains("on")));
      one.appendChild(tick);
      const fmtName = el("span", "fmn");
      fmtName.textContent = format.said;
      one.appendChild(fmtName);
      // Where in the job the format is written: *top of the job's folder* in
      // words, and each folder under it as a value, in the order its bytes run
      // (X9, `web/the-value-drawn.js`).
      let fmtWhere;
      if (format.the_tops && format.the_tops.length) {
        // **More than three folders: where they sit** — a top holding one
        // written folder whole, a top holding several once with how many
        // (`Design/Render Settings § What it will write`; the drawing's
        // `fmt-many`). Two lines at most, and nothing to press.
        fmtWhere = el("span", "fmw");
        if (format.the_top) {
          fmtWhere.appendChild(document.createTextNode(format.the_top));
          fmtWhere.appendChild(document.createTextNode(" · "));
        }
        format.the_tops.forEach((top, at) => {
          if (at) fmtWhere.appendChild(document.createTextNode(" · "));
          const folder = el("span", "mono");
          theValueIsDrawnInto(folder, top.folder);
          fmtWhere.appendChild(folder);
          if (top.folders) saidInto(fmtWhere.appendChild(el("span")), top.folders).before(" ");
        });
        if (format.more_folders) saidInto(fmtWhere.appendChild(el("span")), format.more_folders).before(" ");
      } else if (format.the_top) {
        fmtWhere = el("span", "fmw");
        fmtWhere.appendChild(document.createTextNode(format.the_top));
        if (format.where_in_the_job) {
          fmtWhere.appendChild(document.createTextNode(" · "));
          const folders = el("span", "mono");
          theValueIsDrawnInto(folders, format.where_in_the_job);
          fmtWhere.appendChild(folders);
        }
      } else {
        fmtWhere = el("span", "fmw", "mono");
        theValueIsDrawnInto(fmtWhere, format.where_in_the_job);
      }
      one.appendChild(fmtWhere);
      const fmtCount = el("span", "fmc", "mono");
      saidInto(fmtCount, format.files);
      one.appendChild(fmtCount);
      formats.appendChild(one);
    }
    box.body.appendChild(formats);
    const total = el("p", "fmtot");
    const bold = el("b");
    saidInto(bold, reading.total);
    total.appendChild(bold);
    total.appendChild(document.createTextNode(" "));
    const rest = el("span");
    rest.textContent = reading.the_rest;
    total.appendChild(rest);
    box.body.appendChild(total);
  } else if (reading.reads === "one-format") {
    const line = el("p", "msub");
    saidInto(line, reading.said, "b");
    box.body.appendChild(line);
  } else if (reading.reads === "read-for-another-scene") {
    // **Read, but not for the scene ticked** (the drawing's `otherscene`), or
    // a typed frame outside the read: no *Read it now*, because a read would
    // cover the same scene again. **What downloads is words and values** —
    // the narrowing that stands, each format a value, where one does (the box ruling of 2026-10-17).
    const warn = el("p", "mwarn");
    const bold = el("b");
    bold.textContent = reading.warning;
    warn.appendChild(bold);
    warn.appendChild(document.createTextNode(" "));
    warn.appendChild(saidInto(el("span"), reading.what_downloads));
    box.body.appendChild(warn);
  } else {
    const warn = el("p", "mwarn");
    const bold = el("b");
    bold.textContent = reading.warning;
    warn.appendChild(bold);
    warn.appendChild(document.createTextNode(" "));
    warn.appendChild(saidInto(el("span"), reading.what_downloads));
    warn.appendChild(document.createTextNode(" "));
    const readItNow = el("button", "lnk");
    readItNow.type = "button";
    readItNow.textContent = reading.read_it_now;
    // **`Render Settings` B5a**: the application says whether a file's read is
    // offered; the queue's box carries no such answer and is left as it was.
    if (said.the_read_is_offered === false) readItNow.disabled = true;
    readItNow.addEventListener("click", () => {
      if (!whenReadItNow) {
        theActIsTaken("choose-the-formats", THE_FORMAT_BOX);
        return;
      }
      box.close();
      whenReadItNow();
    });
    warn.appendChild(readItNow);
    warn.appendChild(document.createTextNode(" "));
    const toChoose = el("span");
    toChoose.textContent = reading.to_choose;
    warn.appendChild(toChoose);
    box.body.appendChild(warn);
  }

  // **Where the folder is fixed, it is one plain line, *To ~/Renders/kitchen*,
  // and no choice** (the drawing's `fmt-q`; the Creator's note 16 on their
  // second notes: the one fixed folder was drawn as a radio button).
  if (said.the_fixed_folder) {
    const line = el("p", "msub", "transfers-fixed-folder");
    saidInto(line, said.the_fixed_folder, "span", "mono");
    box.body.appendChild(line);
  }

  // **Where they go**: the standing folder, §8's proposal named as the user's
  // download folder, and somewhere else. Each is a choice row so a folder's
  // path and the words about it stay two nodes (X7).
  const to = el("div", "frm", "transfers-destination");
  const toLabel = el("label");
  toLabel.textContent = said.to;
  to.appendChild(toLabel);
  const folders = el("div", "fmts", "transfers-folders");
  folders.setAttribute("role", "radiogroup");
  folders.setAttribute("aria-label", said.where_downloads_go);
  const choices = [];
  const choose = (picked) => {
    for (const one of choices) {
      const on = one === picked;
      one.classList.toggle("on", on);
      one.firstChild.classList.toggle("on", on);
      one.setAttribute("aria-checked", String(on));
    }
  };
  // **`at` is which row it is, and it is the whole of what the application
  // gets back** — must-do 18 of this round: a folder's text is for showing and
  // the folder itself never leaves the application side, so a name that is not
  // valid text cannot come back as something else. ~~The row used to carry the
  // folder's displayed text and hand that back.~~
  const aFolderChoice = (fill, at, whenChosen) => {
    const one = el("label", "fmt", "choice3");
    if (at !== undefined) one.dataset.at = String(at);
    one.setAttribute("role", "radio");
    // A Tab stop, picked by Space as by a click (the same note).
    one.tabIndex = 0;
    one.appendChild(el("span", "rb"));
    fill(one);
    one.addEventListener("click", () => (whenChosen ? whenChosen(one) : choose(one)));
    theKeysPress(one, () => (whenChosen ? whenChosen(one) : choose(one)));
    choices.push(one);
    folders.appendChild(one);
    return one;
  };
  // **The folders the box offers, drawn again where the system's panel gave
  // one**: the application composes the box again with that folder first, and
  // the first row is the choice — as it is when the box opens.
  const theFoldersAreDrawn = (offered) => {
    for (const one of choices.splice(0)) one.remove();
    offered.forEach((folder, at) => {
      aFolderChoice((one) => {
        const words = el("span", "fmn");
        saidInto(words, folder.said, "span", "mono");
        one.appendChild(words);
      }, at);
    });
    // **The panel goes up the moment the row is chosen**, and nothing is kept
    // until *Done*. **Closed with nothing chosen, the box is as it was**: the
    // row chosen before is chosen again.
    const theSystemIsAsked = whenSomewhereElse
      ? (elsewhere) => {
          const before = choices.find((one) => one.classList.contains("on"));
          choose(elsewhere);
          Promise.resolve(whenSomewhereElse())
            .then((again) => {
              if (again && again.is === "the-box") theFoldersAreDrawn(again.folders);
              else if (before) choose(before);
            })
            .catch(() => {
              if (before) choose(before);
            });
        }
      : undefined;
    // **A folder fixed when the arrangement was switched on is the one row**,
    // with no other offered (`Download` R1; the 38's piece 9).
    if (!said.the_folder_is_fixed) {
      aFolderChoice(
        (one) => {
          const words = el("span", "fmn");
          words.textContent = said.somewhere_else;
          one.appendChild(words);
        },
        undefined,
        theSystemIsAsked,
      );
    }
    choose(choices[0]);
  };
  theFoldersAreDrawn(said.folders);
  to.appendChild(folders);
  if (!said.the_fixed_folder) box.body.appendChild(to);

  if (said.fixed) {
    const fixed = el("p", "msub");
    saidInto(fixed, said.fixed);
    box.body.appendChild(fixed);
  }
  box.body.appendChild(answer);
  box.body.appendChild(
    aRowOfAnswers([
      { label: said.cancel, quiet: true, act: () => box.close() },
      {
        label: said.done,
        act: () => {
          // **What is left ticked and chosen, read off the rows themselves** —
          // the format's own name, which the application handed over and
          // checks again, and **which row the folder was**, never its text.
          const ticked = [...box.body.querySelectorAll(".fmt")]
            .filter((one) => one.classList.contains("on") && one.dataset.format !== undefined)
            .map((one) => one.dataset.format);
          const picked = choices.find((one) => one.classList.contains("on"));
          const folder =
            picked && picked.dataset.at !== undefined
              ? { is: "this-one", at: Number(picked.dataset.at) }
              : { is: "somewhere-else" };
          if (closesOnDone) box.close();
          whenDone({ formats: ticked, folder }, box.close, answer);
        },
      },
    ]),
  );
  box.raise();
}
