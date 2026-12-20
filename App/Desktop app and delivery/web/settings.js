// **Settings, on the page** — one screen, a list of sections down its own side,
// one section showing at a time. The application half is
// `src/surface/settings.rs`, whose head carries the whole account.
//
// ═══════════════════════════════════════════════════════════════════════════
// HOW A SECTION IS OPENED FROM ELSEWHERE — one call, and nothing else
// ═══════════════════════════════════════════════════════════════════════════
//
//     import { theSettingsSectionIsOpened, TRANSFERS_SECTION } from "./settings.js";
//
//     theSettingsSectionIsOpened(TRANSFERS_SECTION);
//
// It goes to Settings through the shell's own `theCurrentPlaceIs(SETTINGS)` and
// shows that section. **It is the only way in from another screen**: the
// Transfers screen's link to the caps is this call with `TRANSFERS_SECTION`,
// The five section names are exported
// below; **import them, never type them** — they are the drawing's own section
// identifiers. A call made before Settings has ever been drawn is remembered and
// honoured when it is.
//
// ═══════════════════════════════════════════════════════════════════════════
//
// **Read the heads of `smoozy.js` and `the-rail.js` first.** This module keeps
// every part of both: it makes its own elements, adds nothing to `index.html`,
// registers under the shell's `stgview`, and draws only what an event handed
// it. **No prose is written in this file** (A6, X1), **no name or path is
// joined into a sentence** (X7), **values are content and never markup**
// (H32), **no inline style** (H33), and **nothing polls** (P9, P10).
//
// **The Telegram section is `web/telegram.js`'s**: this file makes its place in
// the list and hands it the element.

import { whenTold } from "./event-route.js";
import { theTelegramSectionIsBuilt, theNotificationSwitchesAre } from "./telegram.js";
import { aScreenIsRegistered, theCurrentPlaceIs, SETTINGS } from "./the-rail.js";
import { theWarningsSwitchedOff } from "./said-once.js";
import { theFailureShape, EXPANDED } from "./the-failure-shape.js";
import { theMarkOnAControl, theMarkComesOffAControl } from "./the-underway-shape.js";
import { aFieldIsBeingTypedIn, theTypingIsTakenFrom, theTypingIsPutBackInto } from "./the-typed-text.js";
import { theValueDrawn, theValueIsDrawnInto } from "./the-value-drawn.js";
import { theMomentReads } from "./servers.js";
import { theFocusMovesTo } from "./the-focus-moves.js";

const shell = window.__TAURI__;

// Declared beside the services that post them — `src/surface/settings.rs`,
// `src/surface/said_once.rs`. Copy carefully.
const THE_SCREEN = "settings:the-screen";
const THE_SEARCH_FOLDERS = "settings:the-search-folders";
const THE_SPEEDS = "settings:the-speeds";
// `TRANSFERS_MOVED` in `src/surface/transfers.rs`. Copy carefully.
const TRANSFERS_MOVED = "transfers:moved";
const THE_WARNINGS_SWITCHED_OFF = "settings:the-warnings-switched-off";

// **The drawing's own section identifiers**, which are also the elements'.
export const TRANSFERS_SECTION = "s-tr";
export const SEARCH_FOLDERS_SECTION = "s-fo";
export const WARNINGS_SECTION = "s-no";
export const TELEGRAM_SECTION = "s-tg";
export const APPEARANCE_SECTION = "s-ap";
const THE_SECTIONS = [TRANSFERS_SECTION, SEARCH_FOLDERS_SECTION, WARNINGS_SECTION, TELEGRAM_SECTION, APPEARANCE_SECTION];

// **Where an answer to a change is drawn**, as `src/surface/settings.rs` names
// the three holders.
const THE_FOLDERS_ANSWER = "download-folder";
const THE_CAPS_ANSWER = "caps";
const THE_KEEP_AWAKE_ANSWER = "keep-awake";
const THE_SWITCHES_ANSWER = "notifications";
const THE_APPEARANCE_ANSWER = "appearance";
// **The three appearances, as the command takes them and the record stores
// them** (`src/record/settings.rs`, `TheAppearance`); the second is each
// one's words' field. *System* sets no attribute, so the system's own setting
// decides (`Desktop app and delivery` H22).
const SYSTEM = "system";
const THE_THREE_APPEARANCES = [
  [SYSTEM, "system"],
  ["light", "light"],
  ["dark", "dark"],
];
// **The two directions and the four kinds, as the commands take them.** A
// kind's first name is the one the record stores it under
// (`src/record/settings.rs`); its second is its words' field, and the field
// saying whether it is on is that name with `IsOn` after it.
const UPLOAD = "upload";
const DOWNLOAD = "download";
const THE_FOUR_KINDS = [
  ["a-job-finishes", "aJobFinishes"],
  ["a-job-fails", "aJobFails"],
  ["a-connection-could-not-be-restored", "aConnectionCouldNotBeRestored"],
  ["a-server-has-had-nothing-to-do", "aServerHasHadNothingToDo"],
];

let screen = null;
let wanted = TRANSFERS_SECTION;
// **Whether Settings is the page showing**, so a transfer that moved asks for
// the readings beside the caps only where somebody can see them.
let itIsShowing = false;
// **An asking already on its way, and whether another is owed after it** — the
// same one-at-a-time Transfers keeps, so a burst of moves is one ask in flight.
let askingForTheSpeeds = null;
let askForTheSpeedsAgain = false;

/// **Open one section of Settings from anywhere.** See the head of this file.
export function theSettingsSectionIsOpened(section) {
  if (THE_SECTIONS.includes(section)) wanted = section;
  theCurrentPlaceIs(SETTINGS);
  if (screen) theSectionShows(wanted);
}

aScreenIsRegistered({
  place: SETTINGS,
  itIsDrawn(host) {
    screen = theScreenIsBuilt(host);
    theSectionShows(wanted);
  },
  itIsCurrentNow() {
    itIsShowing = true;
    // **Asked again every time** — events are volatile and nothing is
    // replayed (P8).
    shell.core.invoke("the_settings_screen");
    shell.core.invoke("the_warnings_switched_off");
  },
  itIsPutAway() {
    itIsShowing = false;
    theDragIsDropped();
  },
});

// **The saved theme, applied to the whole page** — `Desktop app and delivery`
// H22 as changed 2026-11-29 (want 12 of the product review). *Light* and
// *Dark* enter the two `:root[data-theme]` blocks; *System* removes the
// attribute. An answer that names none of the three changes nothing.
function theAppearanceIsApplied(choice) {
  if (!THE_THREE_APPEARANCES.some(([one]) => one === choice)) return;
  if (choice === SYSTEM) delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = choice;
}

// **Asked once as the page loads**, before Settings is ever opened: the
// window opens in the saved theme. A record that did not answer answers
// nothing, and the page stays under *System* (L8a).
if (shell && shell.core) {
  Promise.resolve(shell.core.invoke("the_appearance")).then(theAppearanceIsApplied).catch(() => {});
}

// ── Small makers ─────────────────────────────────────────────────────────────

function made(tag, shape) {
  const element = document.createElement(tag);
  if (shape && shape.className) element.className = shape.className;
  return element;
}

function aControl(shape) {
  const control = made("button", shape);
  control.type = "button";
  return control;
}

// **A reading as the application sent it** — the figure and its unit word, or,
// under a minute, the words alone (must-do 13). Nothing here picks a word.
//
// **The figure and its unit are one piece, joined by U+00A0**, so *6 days*
// never parts across two lines — `Design/Whole app § Typography`. The
// application sends them as a figure and its *Unit*, which is its own statement
// that the second is the first's unit; the character's one home is
// `src/typography.rs` (`BETWEEN_A_FIGURE_AND_ITS_UNIT`).
const BETWEEN_A_FIGURE_AND_ITS_UNIT = "\u00A0";
function aReadingFrom(said, name) {
  if (said[name + "Words"]) return [said[name + "Words"]];
  if (said[name] === undefined) return [];
  if (said[name + "Unit"] === undefined) return [said[name]];
  return [said[name] + BETWEEN_A_FIGURE_AND_ITS_UNIT + said[name + "Unit"]];
}

// Two strings drawn as one paragraph, which is what X10 hands over as two.
function theSentences(paragraph, ...said) {
  paragraph.replaceChildren();
  let first = true;
  for (const one of said) {
    if (!one) continue;
    if (!first) paragraph.appendChild(document.createTextNode(" "));
    paragraph.appendChild(document.createTextNode(one));
    first = false;
  }
}

// **An answer to the press the user just made, in the one failure shape.**
function theAnswerIs(holder, sentence) {
  holder.replaceChildren();
  if (!sentence) return;
  holder.appendChild(
    theFailureShape({ sentence, kind: "ending", controls: [], room: EXPANDED }),
  );
}

function aDate(seconds, withTheTime) {
  const at = new Date(Number(seconds) * 1000);
  const shape = { day: "numeric", month: "short" };
  if (withTheTime) {
    shape.hour = "2-digit";
    shape.minute = "2-digit";
    shape.hourCycle = "h23";
  }
  return at.toLocaleString(undefined, shape);
}

// ── The screen ───────────────────────────────────────────────────────────────

function theScreenIsBuilt(host) {
  const head = made("div", { className: "qhead" });
  const title = made("h1");
  head.appendChild(title);

  const wrap = made("div", { className: "stgwrap" });
  const nav = made("nav", { className: "stgnav" });
  const body = made("div", { className: "stgbody" });
  const buttons = new Map();
  const sections = new Map();
  for (const id of THE_SECTIONS) {
    const control = aControl();
    control.dataset.stg = id;
    control.addEventListener("click", () => {
      wanted = id;
      theSectionShows(id);
    });
    nav.appendChild(control);
    buttons.set(id, control);
    const section = made("section", { className: "stgs" });
    section.id = id;
    section.hidden = true;
    body.appendChild(section);
    sections.set(id, section);
  }
  wrap.appendChild(nav);
  wrap.appendChild(body);
  host.appendChild(head);
  host.appendChild(wrap);

  theTelegramSectionIsBuilt(sections.get(TELEGRAM_SECTION), host);

  return {
    title,
    nav,
    buttons,
    transfers: theTransfersSection(sections.get(TRANSFERS_SECTION)),
    folders: theFoldersSection(sections.get(SEARCH_FOLDERS_SECTION)),
    warnings: theWarningsSection(sections.get(WARNINGS_SECTION)),
    appearance: theAppearanceSection(sections.get(APPEARANCE_SECTION)),
    sections,
  };
}

function theSectionShows(id) {
  if (!screen) return;
  for (const [each, section] of screen.sections) section.hidden = each !== id;
  for (const [each, control] of screen.buttons) {
    if (each === id) control.setAttribute("aria-current", "true");
    else control.removeAttribute("aria-current");
  }
}

whenTold(THE_SCREEN, (delivery) => {
  const said = delivery.said || {};
  // **The choice the record read back is applied whether or not Settings has
  // been drawn**, so a pick takes effect at once (P7).
  theAppearanceIsApplied(said.appearanceIs);
  if (!screen) return;
  screen.title.textContent = said.title || "";
  screen.nav.setAttribute("aria-label", said.theSections || "");
  const names = {
    [TRANSFERS_SECTION]: said.transfersSection,
    [SEARCH_FOLDERS_SECTION]: said.searchFoldersSection,
    [WARNINGS_SECTION]: said.warningsSection,
    [TELEGRAM_SECTION]: said.telegramSection,
    [APPEARANCE_SECTION]: said.appearanceSection,
  };
  // **The list is as wide as its longest name in the chosen section's bold**
  // (UI review of 2026-12-17, UI_O6): the drawing's `.stgnav button::after`
  // holds each name in that bold, so no name is cut and choosing one moves
  // nothing.
  for (const [id, control] of screen.buttons) {
    control.textContent = control.dataset.label = names[id] || "";
  }
  theTransfersSay(said);
  theNotificationsSay(said);
  theAppearanceSays(said);
  // **The idle message's switch is drawn a second time in the Telegram
  // section**, from this same event — one switch, one record (`Telegram` V2).
  theNotificationSwitchesAre(said);

  // **The answer to the change just made, where it did not land**, beside the
  // control it is about. Every other holder is cleared: an answer is gone at the
  // next reading (P7 — the screen is always drawn from what the record holds).
  const holders = {
    [THE_FOLDERS_ANSWER]: screen.transfers.folderAnswer,
    [THE_CAPS_ANSWER]: screen.transfers.capsAnswer,
    [THE_KEEP_AWAKE_ANSWER]: screen.transfers.sleepAnswer,
    [THE_APPEARANCE_ANSWER]: screen.appearance.answer,
  };
  for (const [name, holder] of Object.entries(holders)) {
    theAnswerIs(holder, name === said.theAnswerFor ? said.theAnswer || "" : "");
  }
  // **A switch's answer is drawn beside the switch that was pressed and no
  // other** — must-do 16 of step 10a round 1 of the queue, history, settings
  // and downloads. The answer names its switch; one pressed in the Telegram
  // section is that section's to draw.
  for (const [which, row] of screen.warnings.rows) {
    const mine = said.theAnswerFor === THE_SWITCHES_ANSWER && said.theAnswerAbout === which;
    theAnswerIs(row.answer, mine ? said.theAnswer || "" : "");
  }
  // **L8a: a record that did not answer is said once, at the top of the
  // transfers section and of the switches**, and neither draws a value.
  const unread = said.theSettingsWouldNotRead || "";
  theAnswerIs(screen.warnings.answer, "");
  if (unread && !said.theAnswerFor) {
    theAnswerIs(screen.transfers.folderAnswer, unread);
    theAnswerIs(screen.warnings.answer, unread);
    theAnswerIs(screen.appearance.answer, unread);
  }
});

// ── Transfers — `Design/Settings § Transfers` ────────────────────────────────

function theTransfersSection(section) {
  const heading = made("h2");
  const row = made("div", { className: "stgrow" });
  const path = made("span", { className: "path mono selectable" });
  const choose = aControl({ className: "mini" });
  choose.addEventListener("click", () => {
    // The system's own picker; the folder comes back as the screen's event.
    shell.core.invoke("the_download_folder_is_chosen");
  });
  row.appendChild(path);
  row.appendChild(choose);
  const noFolder = made("p", { className: "hintl" });
  const elsewhere = made("p", { className: "hintl" });
  const folderAnswer = made("div", { className: "stg-answer" });

  const limits = made("h2", { className: "gap" });
  const caps = made("div", { className: "cmp" });
  const up = theCapRow(UPLOAD);
  const down = theCapRow(DOWNLOAD);
  caps.appendChild(up.row);
  caps.appendChild(down.row);
  const totals = made("p", { className: "hintl" });
  const capsAnswer = made("div", { className: "stg-answer" });

  // **Sleep — `Design/Settings § Transfers`**, added 2026-11-30 (want 5 of the
  // product review). Same switch row and `.cmp` box as the notification switches.
  const sleepHeading = made("h2", { className: "gap" });
  const sleepBox = made("div", { className: "cmp" });
  const sleepRowBox = made("div", { className: "trowbox" });
  const sleepRow = made("div", { className: "trow" });
  const sleepToggle = aControl({ className: "sws" });
  sleepToggle.setAttribute("aria-pressed", "false");
  sleepToggle.appendChild(made("i"));
  sleepToggle.addEventListener("click", () => {
    const on = sleepToggle.getAttribute("aria-pressed") === "true";
    shell.core.invoke("keep_awake_is_switched", { on: !on });
  });
  const sleepLabel = made("span", { className: "tt" });
  sleepRow.appendChild(sleepToggle);
  sleepRow.appendChild(sleepLabel);
  const sleepAnswer = made("div", { className: "stg-answer" });
  sleepRowBox.appendChild(sleepRow);
  sleepRowBox.appendChild(sleepAnswer);
  sleepBox.appendChild(sleepRowBox);
  const sleepHint = made("p", { className: "hintl" });

  for (const one of [
    heading, row, noFolder, elsewhere, folderAnswer,
    limits, caps, totals, capsAnswer,
    sleepHeading, sleepBox, sleepHint,
  ]) {
    section.appendChild(one);
  }
  return {
    heading, path, choose, noFolder, elsewhere, folderAnswer,
    limits, caps, up, down, totals, capsAnswer,
    sleepHeading, sleepBox, sleepRow, sleepToggle, sleepLabel, sleepAnswer, sleepHint,
  };
}

function theCapRow(direction) {
  const row = made("div", { className: "trow" });
  const name = made("span", { className: "tt" });
  const grow = made("span", { className: "grow" });
  // **What is actually running beside the cap** — `Design/Settings §
  // Transfers`. Drawn only from `THE_SPEEDS`, and empty where nothing moves.
  const speed = made("span", { className: "hintl mono" });
  speed.hidden = true;
  const field = made("input", { className: "num mono" });
  field.value = "";
  // **What was typed goes to the application as typed**, which converts it once
  // (R2), writes it, reads it back and draws the field from the record — so a
  // cap that was refused puts the saved one back rather than keeping the typing.
  field.addEventListener("change", () => {
    shell.core.invoke("a_speed_cap_is_set", { direction, typed: field.value });
  });
  const unit = made("span", { className: "hintl" });
  row.appendChild(name);
  row.appendChild(grow);
  row.appendChild(speed);
  row.appendChild(field);
  row.appendChild(unit);
  return { row, name, speed, field, unit };
}

// **The reading beside each cap, as the application published it** — the word
// and then the figure with its unit, which is a value and is drawn as one
// (X7). A direction with no reading draws nothing.
whenTold(THE_SPEEDS, (delivery) => {
  if (!screen) return;
  const said = delivery.said || {};
  for (const [cap, reading] of [
    [screen.transfers.up, said.uploadSpeed],
    [screen.transfers.down, said.downloadSpeed],
  ]) {
    cap.speed.replaceChildren();
    cap.speed.hidden = !reading;
    if (!reading) continue;
    cap.speed.appendChild(document.createTextNode(said.runningAt || ""));
    cap.speed.appendChild(document.createTextNode(" "));
    cap.speed.appendChild(theValueDrawn(reading));
  }
});

// **A transfer moved**, so the readings beside the caps are asked for again
// while Settings is showing. **The event carries nothing and the page asks**
// (P8); nothing here polls (P9, P10).
whenTold(TRANSFERS_MOVED, () => {
  if (!screen || !itIsShowing) return;
  if (askingForTheSpeeds) {
    askForTheSpeedsAgain = true;
    return;
  }
  askingForTheSpeeds = Promise.resolve(shell.core.invoke("the_speeds_in_settings"))
    .catch(() => {})
    .finally(() => {
      askingForTheSpeeds = null;
      if (askForTheSpeedsAgain && itIsShowing) {
        askForTheSpeedsAgain = false;
        Promise.resolve(shell.core.invoke("the_speeds_in_settings")).catch(() => {});
      }
    });
});

function theTransfersSay(said) {
  const t = screen.transfers;
  t.heading.textContent = said.downloadFolder || "";
  t.choose.textContent = said.choose || "";
  const unread = Boolean(said.theSettingsWouldNotRead);
  const folder = said.theDownloadFolder;
  // A path reads in the order its bytes run (X9, `web/the-value-drawn.js`).
  theValueIsDrawnInto(t.path, folder || "");
  t.path.hidden = !folder;
  t.choose.hidden = unread;
  t.noFolder.hidden = Boolean(folder) || unread;
  theSentences(t.noFolder, said.noFolderIsSet, said.smoozyAsksBeforeADownload);
  t.elsewhere.textContent = said.oneDownloadElsewhere || "";
  t.limits.textContent = said.speedLimits || "";
  for (const [cap, name, label, saved] of [
    [t.up, said.uploading, said.uploadCap, said.uploadCapIs],
    [t.down, said.downloading, said.downloadCap, said.downloadCapIs],
  ]) {
    cap.name.textContent = name || "";
    cap.field.setAttribute("placeholder", said.noCap || "");
    cap.field.setAttribute("aria-label", label || "");
    cap.unit.textContent = said.perSecond || "";
    // **The saved cap, and an empty field where none is set** (R8) — **except
    // in a field still being typed in**, whose text is the user's until its
    // answer goes (`Design/Whole app § The window`: text being typed is not
    // lost to a redraw; `web/the-typed-text.js`). Every answer about any
    // setting draws this section again, so a cap half-typed while another
    // setting's answer came back was emptied under the caret.
    if (!aFieldIsBeingTypedIn(cap.field)) cap.field.value = saved || "";
    cap.row.hidden = unread;
  }
  // **A frame with nothing in it is not drawn** (the UI at every size, E-06).
  t.caps.hidden = unread;
  t.totals.textContent = said.eachCapIsATotal || "";

  t.sleepHeading.textContent = said.sleep || "";
  t.sleepLabel.textContent = said.keepComputerAwake || "";
  t.sleepToggle.setAttribute("aria-label", said.keepComputerAwake || "");
  const keepAwake = said.keepAwakeIsOn === "yes";
  t.sleepToggle.classList.toggle("on", keepAwake);
  t.sleepToggle.setAttribute("aria-pressed", keepAwake ? "true" : "false");
  t.sleepToggle.hidden = unread;
  t.sleepRow.hidden = unread;
  t.sleepBox.hidden = unread && said.theAnswerFor !== THE_KEEP_AWAKE_ANSWER;
  t.sleepHint.textContent = said.preventsIdleSleep || "";
}

// ── Search folders — `Design/Settings § Search folders` ──────────────────────

function theFoldersSection(section) {
  const heading = made("h2");
  const covers = made("p", { className: "hintl" });
  const list = made("div", { className: "folders" });
  // **An empty list says so, and draws no frame** (the UI at every size,
  // E-06).
  const none = made("p", { className: "hintl" });
  none.hidden = true;
  const unread = made("div", { className: "stg-answer" });
  const addRow = made("div", { className: "stgrow" });
  const add = aControl({ className: "mini" });
  add.addEventListener("click", () => {
    shell.core.invoke("a_search_folder_is_added");
  });
  addRow.appendChild(add);
  const how = made("p", { className: "hintl" });
  const answer = made("div", { className: "stg-answer" });
  for (const one of [heading, covers, list, none, unread, addRow, how, answer]) section.appendChild(one);
  return { heading, covers, list, none, unread, add, how, answer, rows: [] };
}

whenTold(THE_SEARCH_FOLDERS, (delivery) => {
  if (!screen) return;
  const said = delivery.said || {};
  const f = screen.folders;
  f.heading.textContent = said.heading || "";
  theSentences(f.covers, said.aFolderCoversEverything, said.chooseTheFolderHoldingAll);
  f.add.textContent = said.addAFolder || "";

  // `§ Search folders`' order line: three sentences, each its own string.
  f.how.replaceChildren();
  for (const one of [
    document.createTextNode(said.dragToReorder || ""),
    document.createTextNode(" "),
    document.createTextNode(said.theFirstFolderHoldingAMatch || ""),
    document.createTextNode(" "),
    document.createTextNode(said.whereOneFolderHoldsTwo || ""),
  ]) {
    f.how.appendChild(one);
  }

  // **A redraw mid-drag ends the drag and saves nothing**, and the list is
  // the record's again. A grip the arrow keys moved keeps the focus at its
  // row's new place.
  theDragIsDropped();
  const refocus = theGripToFocus;
  theGripToFocus = null;
  f.list.classList.remove("sfdragging");
  f.list.replaceChildren();
  f.rows = [];
  const unreadList = said.theListWouldNotRead || "";
  f.list.hidden = Boolean(unreadList);
  theAnswerIs(f.unread, unreadList);
  const many = Number(said.folderCount || 0);
  const empty = !unreadList && many === 0;
  if (empty) f.list.hidden = true;
  f.none.hidden = !empty;
  f.none.textContent = said.noSearchFoldersYet || "";
  for (let at = 0; at < many; at += 1) {
    const row = theFolderRow(said, at, many);
    f.list.appendChild(row);
    f.rows.push(row);
  }
  theAnswerIs(f.answer, said.theChangeDidNotSave || "");
  if (refocus !== null) {
    const row = f.rows[Math.min(refocus, f.rows.length - 1)];
    if (row) theFocusMovesTo(row.querySelector(".grip"));
  }

  // **A folder already on the list flashes the row it is on**, which answers
  // the question without a box — `§ What this document left open`.
  if (said.alreadyOnIt !== undefined) {
    const row = f.rows[Number(said.alreadyOnIt)];
    if (row) {
      row.classList.remove("sfhit");
      void row.offsetWidth;
      row.classList.add("sfhit");
    }
  }
});

function theFolderRow(said, at, many) {
  const row = made("div", { className: "sfrow" });
  row.classList.toggle("missing", said[`folder${at}Unreadable`] === "yes");
  const order = made("span", { className: "ord mono" });
  order.textContent = String(at + 1);
  // **The grip is the one way to reorder** — dragged with the pointer, or the
  // arrow keys while it has the focus, so the list needs no move buttons
  // (the Creator's Mac test-copy note 8, 2026-11-28; `Design/Settings § What
  // this document left open`).
  const grip = made("span", { className: "grip" });
  grip.textContent = "⠿";
  grip.tabIndex = 0;
  grip.setAttribute("role", "button");
  grip.setAttribute("aria-label", said.reorder || "");
  grip.setAttribute("aria-keyshortcuts", said.reorderKeys || "");
  grip.addEventListener("pointerdown", (press) => theDragBegins(press, row, at));
  grip.addEventListener("keydown", (press) => theGripIsPressed(press, at, many));
  const path = made("span", { className: "path mono selectable" });
  const theFolder = said[`folder${at}`] || "";
  theValueIsDrawnInto(path, theFolder);
  row.appendChild(order);
  row.appendChild(grip);
  // **The path and its mark share one piece that may wrap**: the mark stays on
  // one line, beside the path where there is room and under it where there is
  // not, and the row's buttons keep their place (the UI at every size, E-01
  // and E-02).
  const what = made("span", { className: "sfwhat" });
  what.appendChild(path);
  row.appendChild(what);
  if (said[`folder${at}Unreadable`] === "yes") {
    // **The mark is the last search's**, and the words are Design's one word.
    const mark = made("span", { className: "fmsg" });
    mark.appendChild(made("span", { className: "fdot" }));
    mark.appendChild(document.createTextNode(said.couldNotBeRead || ""));
    // **And when that search ran** (`Dependency Upload & Remap` F1a) — the
    // drawing's *could not be read at 09:20*, in the user's own clock.
    const searchedAt = said[`folder${at}SearchedAt`];
    if (searchedAt !== undefined) {
      const when = made("span", { className: "fwhen" });
      when.textContent = " " + (said.at || "") + " " + theMomentReads(searchedAt);
      mark.appendChild(when);
    }
    what.appendChild(mark);
  }
  row.appendChild(made("span", { className: "grow" }));
  const remove = aControl({ className: "mini" });
  remove.textContent = said.remove || "";
  remove.addEventListener("click", () => {
    shell.core.invoke("a_search_folder_is_removed", { position: at });
  });
  row.appendChild(remove);
  return row;
}

// **The arrow keys on a grip move its row one place**, one save a press; at
// either end of the list the key does nothing. The list comes back redrawn and
// the focus goes to the same grip at its new place.
let theGripToFocus = null;

function theGripIsPressed(press, at, many) {
  if (dragging || press.altKey || press.ctrlKey || press.metaKey || press.shiftKey) return;
  const step = press.key === "ArrowUp" ? -1 : press.key === "ArrowDown" ? 1 : 0;
  if (!step) return;
  press.preventDefault();
  const to = at + step;
  if (to < 0 || to >= many) return;
  theGripToFocus = to;
  shell.core.invoke("a_search_folder_is_moved", { from: at, to });
}

// **Dragging a row** — the Creator's Mac test-copy note 8, 2026-11-28,
// replacing the lifted row and its insertion line: the row follows the pointer
// as a ghost and the rows it passes slide out of its way, so the gap is where
// it will land. Under reduced motion they move without sliding. The ghost stays
// inside the list. Places are measured against the list at the start, so a
// scroll during the drag does not move the gap.
//
// **One save for a drop that changes the order, and none otherwise**: a drop
// back in place, Esc, a lost pointer and a redraw all end the drag with
// nothing saved. After a saving drop the rows stay where they landed until the
// list comes back redrawn.
let dragging = null;

function theDragBegins(press, row, from) {
  if (!screen || dragging || press.button !== 0) return;
  press.preventDefault();
  const list = screen.folders.list;
  const rows = screen.folders.rows;
  const top = list.getBoundingClientRect().top;
  // Each row's place in the list before anything moves.
  const places = rows.map((one) => {
    const box = one.getBoundingClientRect();
    return { top: box.top - top, height: box.height };
  });
  dragging = {
    row, rows, list, from, to: from, places,
    height: places[from].height,
    grabbedAt: press.clientY - top,
    room: list.getBoundingClientRect().height,
    pointer: press.pointerId, grip: press.currentTarget,
  };
  list.classList.add("sfdragging");
  row.classList.add("sfghost");
  dragging.grip.setPointerCapture(press.pointerId);
  dragging.grip.addEventListener("pointermove", theDragMoves);
  dragging.grip.addEventListener("pointerup", theDragEnds);
  dragging.grip.addEventListener("pointercancel", theDragIsCancelled);
  dragging.grip.addEventListener("lostpointercapture", theDragIsCancelled);
  document.addEventListener("keydown", theDragHearsEscape, true);
}

function aRowIsShifted(row, by) {
  row.style.setProperty("--sf-shift", `${by}px`);
}

function theDragMoves(move) {
  if (!dragging || move.pointerId !== dragging.pointer) return;
  const { rows, places, from, height, list } = dragging;
  const top = list.getBoundingClientRect().top;
  const lowest = -places[from].top;
  const highest = dragging.room - places[from].top - height;
  const by = Math.min(highest, Math.max(lowest, move.clientY - top - dragging.grabbedAt));
  aRowIsShifted(dragging.row, by);
  // **Where it lands**: past every row whose middle its leading edge has
  // crossed, so a tall row still passes a short one at the end of the list.
  const ghostTop = places[from].top + by;
  const ghostBottom = ghostTop + height;
  let to = from;
  for (let at = from + 1; at < rows.length; at += 1) {
    if (ghostBottom > places[at].top + places[at].height / 2) to = at;
  }
  for (let at = from - 1; at >= 0; at -= 1) {
    if (ghostTop < places[at].top + places[at].height / 2) to = at;
  }
  dragging.to = to;
  rows.forEach((one, at) => {
    if (at === from) return;
    const shift = at > from && at <= to ? -height : at < from && at >= to ? height : 0;
    aRowIsShifted(one, shift);
  });
}

function theDragEnds(release) {
  if (!dragging || release.pointerId !== dragging.pointer) return;
  theDragMoves(release);
  const { from, to, row, places } = dragging;
  if (from === to) {
    theDragIsDropped();
    return;
  }
  // **The ghost settles into the gap** and the rows stay put until the redraw.
  let landing = 0;
  for (let at = Math.min(from, to); at <= Math.max(from, to); at += 1) {
    if (at !== from) landing += places[at].height;
  }
  theDragIsLetGo();
  row.classList.remove("sfghost");
  aRowIsShifted(row, to > from ? landing : -landing);
  shell.core.invoke("a_search_folder_is_moved", { from, to });
}

function theDragHearsEscape(press) {
  if (!dragging || press.key !== "Escape") return;
  press.preventDefault();
  press.stopPropagation();
  theDragIsDropped();
}

function theDragIsCancelled(event) {
  if (dragging && event.pointerId === dragging.pointer) theDragIsDropped();
}

// **The pointer and the keys are let go**; what the rows show is left as it is.
function theDragIsLetGo() {
  const { grip, pointer } = dragging;
  dragging = null;
  document.removeEventListener("keydown", theDragHearsEscape, true);
  grip.removeEventListener("pointermove", theDragMoves);
  grip.removeEventListener("pointerup", theDragEnds);
  grip.removeEventListener("pointercancel", theDragIsCancelled);
  grip.removeEventListener("lostpointercapture", theDragIsCancelled);
  if (grip.hasPointerCapture(pointer)) grip.releasePointerCapture(pointer);
}

// **A drag ended without a save**: every row is back in its own place.
function theDragIsDropped() {
  if (!dragging) return;
  const { rows, list, row } = dragging;
  theDragIsLetGo();
  row.classList.remove("sfghost");
  for (const one of rows) one.style.removeProperty("--sf-shift");
  list.classList.remove("sfdragging");
}

// ── Warnings and notifications — `Design/Settings § Warnings and notifications`

function theWarningsSection(section) {
  const heading = made("h2");
  const kinds = made("div", { className: "cmp" });
  const rows = new Map();
  for (const [which] of THE_FOUR_KINDS) {
    const row = made("div", { className: "trow" });
    // **Drawn from what the record holds and from nothing else**: the switch
    // is turned only when the screen's event says it is, after the write has
    // landed and been read back (P7, L8a).
    const toggle = aControl({ className: "sws" });
    toggle.setAttribute("aria-pressed", "false");
    toggle.appendChild(made("i"));
    toggle.addEventListener("click", () => {
      const on = toggle.getAttribute("aria-pressed") === "true";
      shell.core.invoke("a_notification_switch_is_turned", { kind: which, on: !on, pressedIn: "settings" });
    });
    const name = made("span", { className: "tt" });
    row.appendChild(toggle);
    row.appendChild(name);
    const qualifier = made("span", { className: "hintl" });
    if (which === "a-job-finishes") {
      row.appendChild(made("span", { className: "grow" }));
      row.appendChild(qualifier);
    }
    // **This switch's own answer, under its row** (must-do 16), **in one
    // piece with the row**, so the box's last line is the last row's and a
    // failed save lines up with the rows (UI consistency, findings 19 and 61).
    const answer = made("div", { className: "stg-answer" });
    const together = made("div", { className: "trowbox" });
    together.appendChild(row);
    together.appendChild(answer);
    kinds.appendChild(together);
    rows.set(which, { toggle, name, qualifier, answer });
  }
  const answer = made("div", { className: "stg-answer" });
  // **The restore control is `said-once.js`'s builder**, drawn into this holder.
  const restore = made("div");
  for (const one of [heading, kinds, answer, restore]) section.appendChild(one);
  return { heading, rows, answer, restore };
}

function theNotificationsSay(said) {
  const w = screen.warnings;
  w.heading.textContent = said.notifications || "";
  const unread = Boolean(said.theSettingsWouldNotRead);
  for (const [which, key] of THE_FOUR_KINDS) {
    const row = w.rows.get(which);
    row.name.textContent = said[key] || "";
    row.toggle.setAttribute("aria-label", said[key] || "");
    const on = said[`${key}IsOn`] === "yes";
    row.toggle.classList.toggle("on", on);
    row.toggle.setAttribute("aria-pressed", on ? "true" : "false");
    // **L8a: a switch nobody could read is not drawn at all**, rather than
    // drawn off.
    row.toggle.hidden = unread;
  }
  w.rows.get("a-job-finishes").qualifier.textContent = said.withTheFrame || "";
}

// ── Appearance — `Design/Settings § Appearance` ──────────────────────────────

// **Three choice rows, the Telegram section's own**: a radio and a name, and
// a press or Space or Return picks it. **A row is marked only from what the
// record read back** (P7), so a pick that did not land leaves the saved one
// marked.
function theAppearanceSection(section) {
  const heading = made("h2");
  const choices = made("div", { className: "fmts" });
  choices.setAttribute("role", "radiogroup");
  const rows = new Map();
  for (const [which] of THE_THREE_APPEARANCES) {
    const row = made("label", { className: "fmt choice3" });
    row.setAttribute("role", "radio");
    row.setAttribute("aria-checked", "false");
    row.tabIndex = 0;
    const mark = made("span", { className: "rb" });
    const name = made("span", { className: "fmn" });
    row.append(mark, name);
    const choose = () => shell.core.invoke("the_appearance_is_chosen", { choice: which });
    row.addEventListener("click", choose);
    row.addEventListener("keydown", (press) => {
      if (press.key === " " || press.key === "Enter") {
        press.preventDefault();
        choose();
      }
    });
    choices.appendChild(row);
    rows.set(which, { row, mark, name });
  }
  const answer = made("div", { className: "stg-answer" });
  section.append(heading, choices, answer);
  return { heading, choices, rows, answer };
}

function theAppearanceSays(said) {
  const a = screen.appearance;
  a.heading.textContent = said.theme || "";
  a.choices.setAttribute("aria-label", said.theme || "");
  for (const [which, key] of THE_THREE_APPEARANCES) {
    const one = a.rows.get(which);
    one.name.textContent = said[key] || "";
    const chosen = which === said.appearanceIs;
    one.row.classList.toggle("on", chosen);
    one.mark.classList.toggle("on", chosen);
    one.row.setAttribute("aria-checked", chosen ? "true" : "false");
  }
}

whenTold(THE_WARNINGS_SWITCHED_OFF, (delivery) => {
  if (!screen) return;
  const said = delivery.said || {};
  screen.warnings.restore.replaceChildren(
    theWarningsSwitchedOff({
      ...said,
      onRestore: () => {
        // The new count comes back as this same event. **P6: no other route.**
        shell.core.invoke("every_switched_off_warning_is_restored");
      },
    }),
  );
});
