// **The dependency check — the twin of the render settings panel.**
//
// **This piece draws inside piece 5's panel mechanism and builds no panel of
// its own.** Read the head of `web/a-server.js` first: this module registers
// `THE_DEPENDENCY_CHECK` with tabs, is handed `{ head, body, tabs }` once per
// server, and is told again when the panel comes back from its strip. The
// pinned collapse control, the strip, the stacking and Escape on the panel are
// all that piece's; the tabs in the row are this file's.
//
// **The application composes and this file draws.** Every string arrives on
// `the_dependency_check_panel`'s answer, already through the typography point
// or the verbatim route (A6, X9), and nothing here writes a word of prose.
// **Every judgement is `App/Dependency Upload & Remap/`'s** — a row's state and
// the action that fits it, its qualifiers, the order of a group — and the four
// endings are `App/Render Settings/`'s. This file puts them where the drawing
// puts them.
//
// ## The four things that bind whatever a piece writes
//
// They are at the head of `web/smoozy.js` and this file keeps all four:
// results arrive as events (P6); values are content and never markup (H32); no
// inline script and no inline style (H33); nothing repeats on a timer (P9,
// P10).
//
// ## What this file must never do
//
// - **Never join a name, a figure or a path into a sentence.** X7. A sentence
//   arrives as pieces — words, or a value, never both — and `saidInto` sets them
//   side by side.
// - **Never rebuild a shape the shared half exports.** The one failure shape is
//   `theFailureShape`; the underway mark is the drawing's `.spin` on a `.ckline`; the machine's own
//   words are `theMachinesOwnWordsFor`. **The mockup draws this panel's own
//   copies of the failure shape and of the underway mark, and this application
//   refuses both.** A failed row is not one of them: the drawing writes its
//   reason as a plain red note and puts its cross among the row's buttons, and
//   this file draws it that way (`theCrossOn`).
//
// ## The way in
//
// **`theCheckIsOpenedOn(server, file)` is the way in**, and a check is of a
// file. `web/render-settings.js`'s band hands it the file those settings are
// of, and `web/files.js`'s *Check dependencies…* item and toolbar control hand
// it the chosen row's path. **`file` is the exact bytes** (`File Browser` L1a),
// never a display name. **A panel opened with no file still says it does not
// know which file to check** rather than guessing.
//
// **`theCheckIsShownOn(server, file)` is the second way in**: it opens the
// panel on the rows already there and starts nothing — the band's *Open the
// check* (must-do 11 of the step 10a round 1 audit of these pieces), and
// Transfers' since the Creator's note 8 on the test copy.
//
// ## Tabs
//
// **Each file's check has its own tab on its server's panel** —
// `Design/Dependency Upload & Remap § Tabs`, the Creator's note 1 on the Mac
// test copy (2026-11-28). Either way in shows the file's tab, or adds one at
// the row's right end; a tab is one exact file, by its bytes. **A tab stays
// until the user closes it**, and closing it only closes the view: nothing
// stops, except that a waiting replace-or-stop question is answered *Stop*.
// **Which tabs are open is this page's alone and lasts the run**, so none comes
// back after a restart. **Showing a tab starts nothing.** Each tab keeps its
// own folds, list and place; **a tab not shown is not drawn**, and asks for its
// panel only to know its mark.

import {
  aPanelIsRegistered,
  thePanelIsOpenedOver,
  thePanelIsPutAway,
  theStripReads,
  theCurrentTabIs,
  thePanelCollapsesAsItsChevronDoes,
  THE_DEPENDENCY_CHECK,
  FILES,
  SET_UP,
} from "./a-server.js";
import { theBrowserIsOpenedAt } from "./files.js";
import { whenTold } from "./event-route.js";
import { theFailureShape, EXPANDED } from "./the-failure-shape.js";
import { theMachinesOwnWordsFor } from "./the-machines-own-words.js";
import { theMarkOnALine } from "./the-underway-shape.js";
import { theSettingsSectionIsOpened, SEARCH_FOLDERS_SECTION } from "./settings.js";
import { theValueDrawn, theValueIsDrawnInto } from "./the-value-drawn.js";
import { theMenuKeyIsPressed, theRowMenuPlace } from "./the-focus-moves.js";
import { theFocusMovesTo } from "./the-focus-moves.js";

const shell = window.__TAURI__;

// Declared beside the service that posts it — `AN_ACT_ON_THIS_PANEL` in
// `src/surface/the_dependency_check.rs`. Copy carefully.
const AN_ACT_ON_THIS_PANEL = "the-dependency-check:an-act";

// server → { head, body, tabs, views, shown, names } — `views` is one per open
// tab in the order they were opened; `names` is the application's answer
// naming them (`the_dependency_check_tabs`).
//
// A view is { server, file, said, answer, boxes, folderBoxOpen, foldedOpen,
// rows, focusTo, … } — `file` is the file's bytes; `foldedOpen` is which
// folded groups the user opened, by the group's key; `rows` is the list kept
// across redraws and across switches; `focusTo` is the row an arrow moved to,
// until the redraw lands. **Its `head` and `body` are the panel's only while
// it is the tab shown**, so nothing draws a tab that is not.
const panels = new Map();

// ════════════════════════════════════════════════════════════════════════════
// The way in, and the panel's registration
// ════════════════════════════════════════════════════════════════════════════

/// **Open the check on a file, over a server.** Opening it is the user asking
/// for the check, so the check starts — **unless the file's check finished
/// since Smoozy was opened**, which then opens as it stands (`Dependency Upload
/// & Remap` G17c, the Creator's ruling 4 on the 0.4.0 test copy, round 5).
/// `fresh` asks for a new check whatever is held: Render Settings' links, which
/// it offers only where the check is stale, and a send through the check.
/// **Files' *Check dependencies…* moves Render settings to this file**, as it
/// always has (`Design/Whole app § Panels over a server`, as changed
/// 2026-11-28); Render Settings' own link is on its own file, so moves nothing.
export async function theCheckIsOpenedOn(server, file, options) {
  const held = theTabIsShown(server, theBytesOf(file));
  held.answer = null;
  held.installBlender = null;
  if (held.file.length) {
    const fresh = Boolean(options && options.fresh);
    await shell.core.invoke("the_check_is_started", { server, file: held.file, fresh });
  }
  thePanelIsOpenedOver(server, THE_DEPENDENCY_CHECK, { theOtherFollows: true });
  theCheckIsAskedFor(held);
}

/// **Open the check on a file without starting one** — the rows already there,
/// and nothing asked of the server. The band's *Open the check*, and
/// Transfers' way back. **It moves nothing else**: Render settings stays where
/// it is, so a range loaded from History is kept (`§ Tabs`).
export async function theCheckIsShownOn(server, file) {
  const held = theTabIsShown(server, theBytesOf(file));
  held.answer = null;
  held.installBlender = null;
  thePanelIsOpenedOver(server, THE_DEPENDENCY_CHECK);
  theCheckIsAskedFor(held);
}

const theRegistration = {
  panel: THE_DEPENDENCY_CHECK,
  // **A tab row along the panel's top**, which `web/a-server.js` makes and
  // ends with the pinned collapse control (`§ Tabs`).
  withTabs: true,
  itIsDrawn(parts, server) {
    const panel = thePanelFor(server);
    panel.head = parts.head;
    panel.body = parts.body;
    panel.tabs = parts.tabs || null;
    panel.fit = null;
    // **A panel opened with no file says so** — a tab of no file, which goes
    // once a file is opened.
    if (!panel.shown) theViewIsShown(panel, panel.views[0] || theViewOf(panel, []));
    theTabsAreNamed(panel);
    for (const view of panel.views) theCheckIsAskedFor(view);
  },
  // **Events are volatile and nothing is replayed** (P8), so a panel coming
  // back from its strip asks again — every tab, for its mark.
  itIsShowingAgain(server) {
    const panel = panels.get(server);
    if (panel) for (const view of panel.views) theCheckIsAskedFor(view);
  },
  // **Its strip pressed while it was never opened over this server**: it opens
  // on Render Settings' file and starts no check — the Creator's seventh
  // notes, note 2. **The file it is on is the tab shown.**
  theFileItIsOn(server) {
    const panel = panels.get(server);
    return panel && panel.shown ? panel.shown.file : null;
  },
  itIsShownOn(server, file) {
    return theCheckIsShownOn(server, file);
  },
  // **Render settings opened on a file whose tab is open shows that tab**;
  // where it has none, the tabs stay as they are (`§ Tabs`).
  aFileIsOpenedBeside(server, file) {
    const panel = panels.get(server);
    const view = panel && theViewHolding(panel, theBytesOf(file));
    if (view && view !== panel.shown) theTabIsSwitchedTo(panel, view);
  },
};
aPanelIsRegistered(theRegistration);

/// **The tab of a file, shown** — found by the file's exact bytes, or added
/// at the row's right end.
function theTabIsShown(server, file) {
  const panel = thePanelFor(server);
  const view = theViewHolding(panel, file) || theViewOf(panel, file);
  theViewIsShown(panel, view);
  for (const empty of panel.views.filter((one) => !one.file.length && one !== view)) {
    panel.views.splice(panel.views.indexOf(empty), 1);
    empty.open = false;
    theTabsAreNamed(panel);
  }
  return view;
}

/// **The user shows another tab** — by a click, the keyboard, *N more*, or
/// Render settings opened on its file — and it asks again (P8).
function theTabIsSwitchedTo(panel, view) {
  theViewIsShown(panel, view);
  theCheckIsAskedFor(view);
}

function theViewHolding(panel, file) {
  return panel.views.find((view) => theSameBytes(view.file, file)) || null;
}

function theSameBytes(one, other) {
  return one.length === other.length && Array.from(one).every((byte, at) => byte === other[at]);
}

/// **A tab, added at the row's right end.**
function theViewOf(panel, file) {
  const view = {
    panel,
    server: panel.server,
    file,
    open: true,
    said: null,
    answer: null,
    installBlender: null,
    boxes: [],
    folderBoxOpen: false,
    foldedOpen: {},
    rows: null,
    theListIsPlaced: false,
    focusTo: null,
    pinned: new Set(),
    anchorKey: null,
    heights: null,
    scrolled: null,
    letGoOf: null,
    get head() { return panel.shown === view ? panel.head : null; },
    get body() { return panel.shown === view ? panel.body : null; },
  };
  panel.views.push(view);
  theTabsAreNamed(panel);
  return view;
}

/// **The file's bytes, as every caller should hand them.** Transfers' way back
/// still hands over the path as the application wrote it, so a string is
/// turned back into the bytes it was written from — exact for any path that
/// was text to begin with — rather than being refused by the command.
function theBytesOf(file) {
  if (typeof file === "string") return Array.from(new TextEncoder().encode(file));
  return Array.from(file || []);
}

/// **A file's bytes as the application keys them** — `the_path_as_it_is_keyed`
/// in `src/surface/render_settings.rs`: the text they are, a byte no encoding
/// carries replaced. Only to match the name an event carries.
function theFileAsItIsKeyed(file) {
  return new TextDecoder("utf-8", { ignoreBOM: true }).decode(Uint8Array.from(file));
}

function thePanelFor(server) {
  let panel = panels.get(server);
  if (panel) return panel;
  panel = { server, head: null, body: null, tabs: null, fit: null, more: null, list: null, views: [], shown: null, names: null };
  panels.set(server, panel);
  return panel;
}

/// **The tab shown on a server's panel**, which every act is of.
function theViewShownOn(server) {
  const panel = panels.get(server);
  return panel ? panel.shown : null;
}

/// **Another tab is shown.** The one leaving keeps its folds, its list and
/// where it stood, and draws nothing until shown again; the one coming is
/// drawn at once from what it last said, where it stood. Whoever shows it
/// asks again (P8). **Showing it starts nothing.**
function theViewIsShown(panel, view) {
  const leaving = panel.shown;
  if (leaving === view) {
    theTabRowIsDrawn(panel);
    return;
  }
  if (leaving) theViewIsPutAside(panel, leaving);
  panel.shown = view;
  if (panel.body && view.rows) {
    panel.body.appendChild(view.rows);
    if (view.scrolled) view.rows.scrollTop = view.scrolled.rows;
  }
  if (view.said) theCheckIsDrawn(view, view.said);
  if (panel.body && view.scrolled) panel.body.scrollTop = view.scrolled.body;
  view.scrolled = null;
  theTabRowIsDrawn(panel);
}

/// **A tab put aside**: where its list and the panel stood, kept; its boxes
/// taken down (the folder box comes back with it); the panel emptied for the
/// next.
function theViewIsPutAside(panel, view) {
  view.scrolled = { rows: view.rows ? view.rows.scrollTop : 0, body: panel.body ? panel.body.scrollTop : 0 };
  theRowsMenuIsShut(view);
  for (const box of view.boxes) box.remove();
  view.boxes = [];
  theTabListIsShut(panel);
  if (panel.head) panel.head.replaceChildren();
  if (panel.body) for (const piece of Array.from(panel.body.children)) panel.body.removeChild(piece);
}

function theGroupIsOpen(view, group) {
  return Object.prototype.hasOwnProperty.call(view.foldedOpen, group.which) ? Boolean(view.foldedOpen[group.which]) : !group.folded;
}

/// **Chosen rows in a folded group are let go** (`§ Acting on many rows`,
/// 2026-12-19): as a group is folded, and as a chosen row moves into a folded
/// one — after an upload, into *Already on the server* — so the bar over the
/// chosen rows never acts on rows the user cannot see. Asked once for the same
/// rows, so an answer that still carries them is not asked of for ever.
async function theRowsOutOfViewAreLetGo(view) {
  const table = view.said && view.said.the_table;
  if (!table || !view.body) return;
  const gone = [];
  for (const group of table.groups) {
    if (theGroupIsOpen(view, group)) continue;
    for (const row of group.rows) if (row.chosen) gone.push(row.at);
  }
  const these = gone.length ? gone.join() : null;
  if (these === view.letGoOf) return;
  view.letGoOf = these;
  if (these) await theActIsTaken(view.server, "let-go-of-folded-rows", null, view);
}

/// **The groups folded now**, by the application's names for them: a range
/// leaves their rows out.
function theGroupsFolded(view) {
  const table = view && view.said && view.said.the_table;
  return table ? table.groups.filter((group) => !theGroupIsOpen(view, group)).map((group) => group.which) : [];
}

/// **A tab closed** — `§ Tabs`: only the view goes. A check or an upload of
/// its file runs on (the upload in Transfers, whose way back opens the tab
/// again); **a replace-or-stop question waiting in it is answered *Stop***,
/// as Escape on its box answers it, so no question waits where nobody can see
/// it. The tab to its right shows, or the one to its left where it was last;
/// **the last tab closed takes the panel and its strip with it.**
function theTabIsClosed(panel, view) {
  if (!view.open) return;
  if (view.said && view.said.the_overwrite) theActIsTaken(view.server, "stop-the-overwrite", null, view).catch(() => {});
  else if (view.said && view.said.the_may_not_fit) theActIsTaken(view.server, "cancel-may-not-fit", null, view).catch(() => {});
  const at = panel.views.indexOf(view);
  panel.views.splice(at, 1);
  view.open = false;
  const theRowHadTheFocus = Boolean(panel.tabs && panel.tabs.contains(document.activeElement));
  if (panel.shown === view) {
    theViewIsPutAside(panel, view);
    panel.shown = null;
    const next = panel.views[at] || panel.views[at - 1];
    if (next) theTabIsSwitchedTo(panel, next);
  }
  if (!panel.views.length) {
    panel.names = null;
    panel.fit = null;
    panel.head = null;
    panel.body = null;
    panel.tabs = null;
    thePanelIsPutAway(panel.server, THE_DEPENDENCY_CHECK);
    return;
  }
  theTabsAreNamed(panel);
  theTabRowIsDrawn(panel);
  if (theRowHadTheFocus) theShownTabTakesTheFocus(panel);
}

// ── The tab row ─────────────────────────────────────────────────────────────

/// **The names of the open tabs, asked of the application** whenever a tab
/// opens or closes, since a name's grey folder shows only while another open
/// tab has the same name. One ask at a time, and one more after it where the
/// tabs moved meanwhile.
async function theTabsAreNamed(panel) {
  if (!panel.tabs) return;
  if (panel.naming) {
    panel.nameAgain = true;
    return;
  }
  panel.naming = true;
  try {
    const files = panel.views.map((view) => view.file);
    const names = await shell.core.invoke("the_dependency_check_tabs", { files });
    if (!names || !names.tabs) return;
    panel.names = new Map(files.map((file, at) => [file.join(","), names.tabs[at]]));
    panel.words = names;
    theTabRowIsDrawn(panel);
    theHeadsFolderIsDrawn(panel);
  } catch {
    // Nothing drawn: the names are the application's to give.
  } finally {
    panel.naming = false;
    if (panel.nameAgain) {
      panel.nameAgain = false;
      theTabsAreNamed(panel);
    }
  }
}

function theNameOf(panel, view) {
  return panel.names ? panel.names.get(view.file.join(",")) || null : null;
}

/// **The row, drawn** — `§ Tabs`: in the order the tabs were opened, each its
/// mark, its name cut in the middle where long, its grey folder where another
/// open tab has its name, and its ×; the tabs that do not fit behind *N
/// more*, which carries their strongest mark; the collapse control last.
/// **One Tab stop**: the shown tab, then its ×, then *N more*.
function theTabRowIsDrawn(panel) {
  const row = panel.tabs;
  if (!row || !panel.words) return;
  if (!panel.fit || panel.fit.parentNode !== row) theTabRowIsMade(panel);
  // **A redraw keeps the keyboard where it was** — on a tab or its ×.
  const focused = document.activeElement;
  const theKeyboardWas = focused && panel.fit.contains(focused) && focused.parentNode
    ? { view: focused.parentNode.view, close: focused.classList.contains("ktx") }
    : null;
  const views = panel.views.filter((view) => theNameOf(panel, view));
  const shown = panel.shown;
  panel.fit.replaceChildren(...views.map((view) => aTab(panel, view)));
  // *N more* is measured holding its widest count.
  theMoreReads(panel, views, views.length);
  // **Where they no longer fit, the rest wait behind *N more***: the tabs
  // share the row equally, none narrower than its own least width.
  const behind = theTabsThatDoNotFit(panel, views, shown);
  for (const view of behind) {
    const drawn = Array.from(panel.fit.children).find((one) => one.view === view);
    if (drawn) panel.fit.removeChild(drawn);
  }
  panel.behind = behind;
  panel.more.hidden = behind.length === 0;
  theMoreReads(panel, behind, behind.length);
  if (!behind.length) theTabListIsShut(panel);
  if (theKeyboardWas) {
    const tab = Array.from(panel.fit.children).find((one) => one.view === theKeyboardWas.view);
    const again = tab && tab.querySelector(theKeyboardWas.close ? ".ktx" : ".ktb");
    if (again) theFocusMovesTo(again, { preventScroll: true });
  }
}

/// ***N more***: the strongest mark among the tabs behind it, the count as a
/// value, then the application's word.
function theMoreReads(panel, behind, count) {
  panel.more.replaceChildren();
  panel.more.appendChild(aMark(theStrongestMarkOf(behind)));
  const figure = document.createElement("span");
  figure.textContent = String(count);
  panel.more.appendChild(figure);
  panel.more.appendChild(document.createTextNode(BETWEEN_A_FIGURE_AND_ITS_UNIT));
  const word = document.createElement("span");
  word.textContent = panel.words.more;
  panel.more.appendChild(word);
}

/// **The row's own pieces, made once for each panel**: the tabs' place, and
/// *N more*, before the collapse control `web/a-server.js` put at its end.
function theTabRowIsMade(panel) {
  const row = panel.tabs;
  const fit = document.createElement("div");
  fit.className = "tabfit";
  fit.addEventListener("keydown", (press) => theTabKeyIsPressed(panel, press));
  const more = document.createElement("button");
  more.type = "button";
  more.className = "tmore";
  more.hidden = true;
  more.setAttribute("aria-haspopup", "menu");
  more.addEventListener("click", () => (panel.list ? theTabListIsShut(panel) : theTabListIsOpened(panel)));
  const collapse = row.querySelector ? row.querySelector(".collapse") : null;
  if (collapse) {
    row.insertBefore(fit, collapse);
    row.insertBefore(more, collapse);
  } else {
    row.appendChild(fit);
    row.appendChild(more);
  }
  panel.fit = fit;
  panel.more = more;
  // **The row's own width changing lays the tabs out again** — an answer to
  // the page's layout, never a timer (P9, P10).
  if (typeof ResizeObserver === "function") {
    new ResizeObserver(() => {
      if (panel.fit === fit && fit.isConnected) theTabRowIsDrawn(panel);
    }).observe(row);
  }
}

/// **The tabs that wait behind *N more*** — none where every tab has its
/// least width. **A shown tab that would wait is drawn in the last slot**, and
/// the tab that was there heads the list (`§ Tabs`).
function theTabsThatDoNotFit(panel, views, shown) {
  const row = panel.tabs;
  const first = panel.fit.children[0];
  if (!first || !(row.clientWidth > 0) || typeof getComputedStyle !== "function") return [];
  const rowStyle = getComputedStyle(row);
  const room = row.clientWidth - parseFloat(rowStyle.paddingLeft || "0") - parseFloat(rowStyle.paddingRight || "0");
  const least = parseFloat(getComputedStyle(first).minWidth || "0") || first.offsetWidth;
  const gap = parseFloat(getComputedStyle(panel.fit).columnGap || "0") || 0;
  if (views.length * least + (views.length - 1) * gap <= room) return [];
  panel.more.hidden = false;
  const moreStyle = getComputedStyle(panel.more);
  const moreRoom = panel.more.offsetWidth + parseFloat(moreStyle.marginLeft || "0");
  const fits = Math.max(1, Math.floor((room - moreRoom + gap) / (least + gap)));
  const at = views.indexOf(shown);
  if (at < fits) return views.slice(fits);
  return views.slice(fits - 1).filter((view) => view !== shown);
}

/// **The strongest mark among tabs** — amber, then red, then turning, so a
/// question waiting in a hidden tab is never covered by an older red.
function theStrongestMarkOf(views) {
  const marks = views.map(theMarkOf);
  for (const strongest of ["ask", "bad", "run"]) if (marks.includes(strongest)) return strongest;
  return "";
}

function theMarkOf(view) {
  return (view.said && view.said.the_tabs_mark) || "";
}

/// **A tab's mark** — the turning mark Smoozy uses for work under way, an
/// amber dot for a question, a red one for *Needs attention*. **Its room is
/// kept where there is none**, so a mark coming or going moves nothing.
function aMark(mark) {
  const room = document.createElement("span");
  room.className = "ktm";
  if (mark === "run") room.appendChild(theMarkOnALine());
  else if (mark === "ask" || mark === "bad") {
    const dot = document.createElement("i");
    dot.className = mark;
    room.appendChild(dot);
  }
  return room;
}

/// **One tab**: the name as a button the keyboard reaches, and its ×.
function aTab(panel, view) {
  const named = theNameOf(panel, view);
  const shown = view === panel.shown;
  const tab = document.createElement("div");
  tab.className = shown ? "cktab on" : "cktab";
  tab.view = view;
  const button = document.createElement("button");
  button.type = "button";
  button.className = "ktb";
  button.setAttribute("role", "tab");
  button.setAttribute("aria-selected", String(shown));
  button.tabIndex = shown ? 0 : -1;
  button.title = named.hover;
  button.appendChild(aMark(theMarkOf(view)));
  // **The name and its grey folder on one baseline.**
  const line = document.createElement("span");
  line.className = "kline";
  line.appendChild(aName(named));
  if (named.folder) line.appendChild(aFolder(named));
  button.appendChild(line);
  button.addEventListener("click", () => {
    theTabIsSwitchedTo(panel, view);
    theShownTabTakesTheFocus(panel);
  });
  tab.appendChild(button);
  const close = document.createElement("button");
  close.type = "button";
  close.className = "ktx";
  close.tabIndex = shown ? 0 : -1;
  close.title = panel.words.close;
  close.setAttribute("aria-label", panel.words.close);
  close.appendChild(aCross());
  close.addEventListener("click", () => theTabIsClosed(panel, view));
  tab.appendChild(close);
  // **A middle-click closes a tab**, as in every program with tabs.
  tab.addEventListener("auxclick", (press) => {
    if (press.button !== 1) return;
    press.preventDefault();
    theTabIsClosed(panel, view);
  });
  return tab;
}

/// **A name, cut in the middle where the application says**, so the version
/// and *.blend* at its end stay; a short one is never cut.
function aName(named) {
  const name = document.createElement("span");
  name.className = "nmw";
  if (!named.the_names_end) {
    const whole = document.createElement("span");
    whole.className = "kth whole";
    theValueIsDrawnInto(whole, named.name);
    name.appendChild(whole);
    return name;
  }
  const start = document.createElement("span");
  start.className = "kth";
  theValueIsDrawnInto(start, named.the_names_start);
  const end = document.createElement("span");
  end.className = "ktt";
  theValueIsDrawnInto(end, named.the_names_end);
  name.appendChild(start);
  name.appendChild(end);
  return name;
}

/// **The grey folder that tells two tabs of one name apart**, in the three
/// parts the application cut it into: what is before the part that differs
/// and what is after it give way first, so *…_001* and *…_002* stay told
/// apart in the strip and in the list behind *N more* (the UI review of
/// 2026-12-17, UI_O3). The whole folder is on the tab's hover with its path.
function aFolder(named) {
  const folder = document.createElement("span");
  folder.className = "ktf";
  // All three are drawn, an empty one too, so each keeps its column. A folder
  // sent whole is all part that differs.
  const cut = named.the_folders_cut || { before: "", the_part_that_differs: named.folder, after: "" };
  for (const [part, className] of [[cut.before, "ktf-start"], [cut.the_part_that_differs, "ktf-differs"], [cut.after, "ktf-end"]]) {
    const piece = document.createElement("span");
    piece.className = className;
    theValueIsDrawnInto(piece, part);
    folder.appendChild(piece);
  }
  return folder;
}

/// **The × on a tab** — the drawing's own cross, from the same path data.
function aCross() {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(SVG_NS, "path");
  path.setAttribute("d", "M5.5 5.5l5 5M10.5 5.5l-5 5");
  path.setAttribute("stroke", "currentColor");
  path.setAttribute("stroke-width", "1.4");
  path.setAttribute("stroke-linecap", "round");
  svg.appendChild(path);
  return svg;
}

function theShownTabTakesTheFocus(panel) {
  const tab = panel.fit && Array.from(panel.fit.children).find((one) => one.view === panel.shown);
  const button = tab && tab.querySelector(".ktb");
  if (button) theFocusMovesTo(button);
}

/// **← and → move between all the open tabs and show them; Home and End go
/// to the first and the last** — `§ Tabs`, *Keyboard*. A tab waiting behind
/// *N more* is drawn in the last slot when shown.
function theTabKeyIsPressed(panel, press) {
  if (press.metaKey || press.ctrlKey || press.altKey) return;
  if (!press.target || !press.target.classList || !press.target.classList.contains("ktb")) return;
  const at = panel.views.indexOf(panel.shown);
  const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: panel.views.length - 1 }[press.key];
  if (to === undefined) return;
  press.preventDefault();
  const view = panel.views[to];
  if (!view || view === panel.shown) return;
  theTabIsSwitchedTo(panel, view);
  theShownTabTakesTheFocus(panel);
}

/// **The tabs behind *N more***, listed in Smoozy's own menu with their marks;
/// choosing one shows it.
function theTabListIsOpened(panel) {
  if (!panel.tabs || !panel.behind || !panel.behind.length) return;
  const list = document.createElement("div");
  list.className = "ctx tablist-menu";
  list.setAttribute("role", "menu");
  for (const view of panel.behind) {
    const named = theNameOf(panel, view);
    const item = document.createElement("button");
    item.type = "button";
    item.setAttribute("role", "menuitem");
    item.title = named.hover;
    const name = document.createElement("span");
    name.className = "ktn";
    theValueIsDrawnInto(name, named.name);
    item.appendChild(name);
    if (named.folder) item.appendChild(aFolder(named));
    item.appendChild(aMark(theMarkOf(view)));
    item.addEventListener("click", () => {
      theTabListIsShut(panel);
      theTabIsSwitchedTo(panel, view);
      theShownTabTakesTheFocus(panel);
    });
    list.appendChild(item);
  }
  list.addEventListener("keydown", (press) => {
    const items = Array.from(list.children);
    const at = items.indexOf(document.activeElement);
    if (press.key === "Escape") {
      press.preventDefault();
      theTabListIsShut(panel);
      theFocusMovesTo(panel.more);
    } else if (press.key === "ArrowDown" || press.key === "ArrowUp") {
      press.preventDefault();
      const next = items[at + (press.key === "ArrowDown" ? 1 : -1)];
      if (next) theFocusMovesTo(next);
    }
  });
  panel.tabs.insertBefore(list, panel.more.nextSibling);
  theTabListKeepsToItsRoom(panel.tabs, list);
  panel.list = list;
  panel.more.classList.add("on");
  panel.more.setAttribute("aria-expanded", "true");
  if (list.children[0]) theFocusMovesTo(list.children[0]);
}

/// **The list is held to the room under the tabs, down to the sheet's foot,
/// and scrolls inside it** (the UI review of 2026-12-17, UI_D2): with many tabs
/// it ran past the sheet, and arrowing down it scrolled the whole panel away,
/// the tabs with it. Measured against the sheet by the page's own offsets,
/// never against the window, as the row menu is.
function theTabListKeepsToItsRoom(tabs, list) {
  const sheet = tabs.closest ? tabs.closest(".sheet") : null;
  if (!sheet || typeof list.offsetTop !== "number" || !list.style) return;
  const room = theTopOf(sheet) + sheet.clientHeight - theTopOf(list) - 8;
  list.style.setProperty("--tablist-max-h", `${Math.max(Math.floor(room), 60)}px`);
}

function theTabListIsShut(panel) {
  if (!panel.list) return;
  panel.list.remove();
  panel.list = null;
  if (panel.more) {
    panel.more.classList.remove("on");
    panel.more.setAttribute("aria-expanded", "false");
  }
}

// **A press anywhere but the list shuts it**, as Smoozy's other menus shut.
function aPressShutsTheList(press) {
  for (const panel of panels.values()) {
    if (!panel.list) continue;
    if (panel.list.contains(press.target) || (panel.more && panel.more.contains(press.target))) continue;
    theTabListIsShut(panel);
  }
}

// **Cmd+W (Ctrl+W on Windows and Linux) closes the tab shown**, while the focus
// is in the check panel and no box is open over it (`§ Tabs`, *Keyboard*).
// Smoozy's Window menu has no Close item, so the key is free. **Delete never
// closes a tab**: in Smoozy Delete always means deleting.
function theCloseKeyIsPressed(press) {
  if (press.defaultPrevented || press.altKey || press.shiftKey) return;
  if (press.key !== "w" && press.key !== "W") return;
  for (const panel of panels.values()) {
    const sheet = panel.body && panel.body.parentElement;
    if (!sheet || !panel.shown || !panel.words || !sheet.contains(document.activeElement)) continue;
    if (!(panel.words.closes_with === "meta" ? press.metaKey : press.ctrlKey)) return;
    if (sheet.querySelector("[role=dialog]")) return;
    press.preventDefault();
    theTabIsClosed(panel, panel.shown);
    return;
  }
}
if (typeof document.addEventListener === "function") {
  document.addEventListener("pointerdown", aPressShutsTheList, true);
  document.addEventListener("keydown", theCloseKeyIsPressed);
}

/// **The header names the folder too where open tabs share a name**, so it is
/// never vaguer than its tab (`§ Tabs`, the second pass, point 10).
function theHeadsFolderIsDrawn(panel) {
  const view = panel.shown;
  const heading = panel.head && panel.head.querySelector ? panel.head.querySelector("h2") : null;
  if (!view || !heading) return;
  const named = theNameOf(panel, view);
  let folder = heading.querySelector(".hfold");
  if (!named || !named.folder) {
    if (folder) folder.remove();
    return;
  }
  if (!folder) {
    heading.appendChild(document.createTextNode(" "));
    folder = document.createElement("span");
    folder.className = "hfold";
    heading.appendChild(folder);
  }
  theValueIsDrawnInto(folder, named.folder);
}

// ════════════════════════════════════════════════════════════════════════════
// Asking
// ════════════════════════════════════════════════════════════════════════════

/// **`Dependency Upload & Remap` G14d: a byte report asks for the bars
/// alone.** The progress ask reads only what the run holds and takes no lock
/// of the record; its mark says whether anything but bytes moved, and where it
/// did, the whole panel is asked for. One ask at a time per tab, and one more
/// after it where another was owed — a whole one if any owed was whole. **A
/// tab not shown asks too, and draws nothing**: what it says is kept for its
/// mark and for when it is shown.
async function theCheckIsAskedFor(held, progressOnly = false) {
  if (!held || !held.open || !held.panel.head || !held.panel.body) return;
  if (held.asking) { held.askAgain = true; held.fullAskAgain = held.fullAskAgain || !progressOnly; return; }
  held.asking = true;
  const server = held.server;
  const file = held.file;
  try {
    if (progressOnly && held.said) {
      const bars = await shell.core.invoke("the_dependency_check_progress", { server, file });
      if (bars && bars.the_sends_stand && bars.the_sends_stand === held.said.the_sends_stand) {
        if (held.body && held.rows) theProgressesAreDrawn(held, bars);
        return;
      }
    }
    const said = await shell.core.invoke("the_dependency_check_panel", { server, file });
    if (!held.open) return;
    held.said = said;
    theCheckIsDrawn(held, said);
    theTabRowIsDrawn(held.panel);
    await theRowsOutOfViewAreLetGo(held);
  } finally {
    held.asking = false;
    if (held.askAgain) {
      const onlyBytes = !held.fullAskAgain; held.askAgain = false; held.fullAskAgain = false;
      theCheckIsAskedFor(held, onlyBytes).catch(() => {});
    }
  }
}

// `Dependency Upload & Remap` G14c and `Dependency Upload & Remap` G14d: bytes arrive on Transfers' existing
// event, which also comes when a file ends; the progress ask's mark tells them apart.
// **Every tab of a panel that is not folded asks**, the hidden ones for their
// marks.
whenTold("transfers:moved", (delivery) => {
  for (const panel of panels.values()) {
    if (!panel.body || panel.body.closest("[hidden]")) continue;
    for (const view of panel.views) theCheckIsAskedFor(view, true).catch(() => {});
  }
});

// **The server's connection moved, and its panel asks again** — `Design/
// Dependency Upload & Remap § When the connection drops mid-check`, 2026-11-28
// (the Creator's note 10 on the Mac test copy: after a Disconnect the check
// still said it was uploading). `WHAT_IS_OBSERVED` and
// `THE_CONNECTION_CONDITION` in `src/servers/published.rs`, as
// `web/a-server.js` hears them; copy carefully. **Only that server's panel
// asks**, every tab of it, for the whole panel, and **folded to its strip
// too**, since the strip says it. The application composes what the
// connection means; the event says only that it moved.
const WHAT_IS_OBSERVED = "servers:what-is-observed";
const THE_CONNECTION_CONDITION = "servers:the-connection-condition";
for (const kind of [WHAT_IS_OBSERVED, THE_CONNECTION_CONDITION]) {
  whenTold(kind, (delivery) => {
    const server = delivery && delivery.subject;
    const panel = server && panels.get(server);
    if (!panel) return;
    for (const view of panel.views) theCheckIsAskedFor(view).catch(() => {});
  });
}

// **An act answers, and the page asks again.** The event carries only what the
// panel cannot: the answer, where the act could not happen.
whenTold(AN_ACT_ON_THIS_PANEL, async (delivery) => {
  const said = delivery.said || {};
  const panel = panels.get(said.server);
  if (!panel) return;
  // **The event names the file as the application keys it**, so a tab is found
  // by that name from the moment it opens, before its panel has answered; one
  // for a closed tab is dropped (`§ Tabs`, 2026-12-19). It went to the tab
  // shown until then, so one file's message stood on another's.
  const its = panel.views.find((view) => theFileAsItIsKeyed(view.file) === (said.file || ""));
  if (its) {
    its.answer = said.said || null;
    // ***Install Blender…*, where the answer is that the server has none** —
    // the application says when (the demo's fault 4).
    its.installBlender = said.install_blender || null;
  }
  // **Every tab of the server asks again**: an act on one file can start or
  // end another's round or upload, which its mark says (`§ Tabs`).
  await Promise.all(panel.views.map((view) => theCheckIsAskedFor(view)));
});

/// **An act on a tab's file** — the tab shown, unless one is named.
function theActIsTaken(server, act, row, view) {
  const held = view || theViewShownOn(server);
  return shell.core.invoke("an_act_on_the_check", {
    server,
    file: (held && held.file) || [],
    act,
    row: row === undefined || row === null ? null : Number(row),
    ...(act === "choose-a-range" || act === "let-go-of-folded-rows" ? { folded: theGroupsFolded(held) } : {}),
  });
}

/// **Two acts open the machine's own words rather than asking the application
/// to act**, and the subject is the application's, never this file's.
function theControlIsPressed(server, said, act, row) {
  if (act === "blender-output" || act === "what-the-server-said") {
    theMachinesOwnWordsFor(said.the_machines_words_subject, server);
    return;
  }
  // **`§ When the file could not be read at all`: *Set up again* folds this panel
  // down and asks for the Set up tab's own ready action there**, whose warning and
  // answers arrive on that tab as events, as they do for its own control.
  if (act === "set-up-again") {
    thePanelCollapsesAsItsChevronDoes(server);
    theCurrentTabIs(SET_UP);
    shell.core.invoke("a_set_up_act_that_needs_a_connection", {
      act: "the-ready-action",
      server,
      version: null,
      waiting: null,
      path: null,
    });
    return;
  }
  theActIsTaken(server, act, row);
}

/// ***Install Blender…* beside *This server has no Blender.*** — `Design/
/// Dependency Upload & Remap § When the file could not be read at all`, the
/// demo's fault 4 (2026-11-07). **The panel folds down as its chevron does,
/// the Set up tab is shown, and its Blender section is brought into view**, as
/// Render Settings' *Set it up* goes to the same tab.
function theSetUpTabIsShownAtItsBlender(server) {
  thePanelCollapsesAsItsChevronDoes(server);
  theCurrentTabIs(SET_UP);
  theBlenderSectionIsBroughtIntoView();
}

/// **The Set up tab's Blender section, in view** — the second of its two
/// sections (`Design/Server Setup § Two sections, and no third`). Where the tab
/// has not drawn it yet, it is brought into view once it is, unless the tab
/// was left by then.
function theBlenderSectionIsBroughtIntoView() {
  const tab = document.querySelector(`[data-tab-host="${SET_UP}"]`);
  const blender = tab ? tab.querySelectorAll("section.sus")[1] : null;
  if (!blender) return;
  const inView = () => blender.scrollIntoView({ block: "start" });
  if (blender.firstChild) {
    inView();
    return;
  }
  const drawn = new MutationObserver(() => {
    if (!blender.firstChild) return;
    drawn.disconnect();
    if (!tab.hidden) inView();
  });
  drawn.observe(blender, { childList: true });
}

// ════════════════════════════════════════════════════════════════════════════
// Drawing it
// ════════════════════════════════════════════════════════════════════════════

/// **A tab's panel, drawn** — only the tab shown has a head and a body to draw
/// into, so a tab not shown draws nothing.
function theCheckIsDrawn(held, said) {
  const server = held.server;
  if (!held.head || !held.body) return;
  const hadFocus = document.activeElement;
  // **An arrow names the row the focus goes to**; otherwise the focus goes
  // back where it was.
  const anArrowMovedIt = Boolean(held.focusTo);
  const menuOpener = held.rowMenu?.menu.contains(hadFocus) ? held.rowMenu.from : null;
  const theBoxThatHadFocus =
    held.focusTo || menuOpener?.dataset.box ||
    (hadFocus && held.body.contains(hadFocus) ? hadFocus.dataset.box : null);
  held.focusTo = null;
  // **The row the user was looking at stays in view**, its group opened if it
  // was folded — rows arriving while the check's upload is read, and the one
  // rebuild after it (`Design/Dependency Upload & Remap`, 2026-11-09).
  const inView = theRowInView(held);
  // **The rows the redraw must draw wherever they are** (`Dependency Upload &
  // Remap` G14e): the one in view, the one an arrow moved to, and the one the
  // focus is in, so each can be found again below.
  held.pinned = new Set(
    [inView && inView.at, theRowOfTheBox(theBoxThatHadFocus), theRowHolding(held, hadFocus)].filter((one) => one !== null && one !== undefined)
  );
  held.anchorKey = inView ? inView.key : null;

  held.head.replaceChildren();
  // **The list is kept and only what is in it is drawn again**, so it keeps
  // its place — `Design/Whole app.md`, *a list drawn again with the same
  // things in it keeps its place*. A new list starts at its top, and until
  // the Creator's twenty-ninth notes, note 3, every click on a row made one.
  const kept = theListOf(held);
  for (const piece of Array.from(held.body.children)) if (piece !== kept) held.body.removeChild(piece);
  held.theListIsPlaced = false;
  theRowsMenuIsShut(held);
  for (const box of held.boxes) box.remove();
  held.boxes = [];

  theHeadIsDrawn(server, said, held.head);
  theHeadsFolderIsDrawn(held.panel);
  if (said.instead) {
    const told = document.createElement("p");
    told.className = "cempty";
    told.textContent = said.instead;
    thePieceIsPut(held, told);
  } else {
    theBodyIsDrawn(server, said, held);
  }
  if (kept && !held.theListIsPlaced) {
    held.body.removeChild(kept);
    held.rows = null;
  }
  if (!held.rows || !held.theListIsPlaced) theWindowIsLetGo(held);

  // **The focus goes back without scrolling** (the twenty-ninth notes, note
  // 3): a focus given by script scrolls a row out of view to the middle.
  let again = null;
  if (theBoxThatHadFocus) {
    again = held.body.querySelector(`[data-box="${theBoxThatHadFocus}"]`);
    if (again) theFocusMovesTo(again, { preventScroll: true });
  }
  if (inView) theRowIsKeptInView(held, inView);
  if (again && anArrowMovedIt) theRowIsBroughtIntoView(held, again);
  // **And the rows around where the list now stands are drawn**, the list
  // laid out at last.
  theWindowIsDrawn(server, held);
  held.pinned = new Set();
  held.anchorKey = null;
  // **The panel lets go of its header and foot where its list would be short**
  // (`web/panes.js`, UI audit 2026-12-16), and what is said above the list
  // changes its room. Asked of the module already loaded, as Render settings
  // asks it; nothing is lost where it cannot be had.
  import("./panes.js").then((panes) => panes.thePagesAreMarked()).catch(() => {});

  // **The strip keeps counting**, and no strip carries a mark: *the strip's
  // job is to keep counting, and the figures do it* (the Creator's tenth
  // notes, note 5, made that true of both strips). **It names the tab shown,
  // and only an upload or the connection beside it** — never the summary
  // sentence, since the Creator's ruling on folding (2026-11-28).
  theStripReads(server, THE_DEPENDENCY_CHECK, {
    title: said.the_strip_title,
    // In parts, since *Uploading 4 of 12* puts words between two figures.
    reading: said.the_strip_reading.length ? said.the_strip_reading : null,
  });
}

/// **The list of rows, where it is drawn** — the drawing's `.rows`, which is
/// the one part of this panel that scrolls (`the-dependency-check.css`).
function theListOf(held) {
  return held.rows && held.rows.parentElement === held.body ? held.rows : null;
}

/// **A piece of the body, put in its order around the kept list**: what
/// comes before the list goes in before it, the list stays where it stands,
/// and what comes after goes at the end.
function thePieceIsPut(held, piece) {
  const kept = theListOf(held);
  if (piece === held.rows) {
    if (!kept) held.body.appendChild(piece);
    held.theListIsPlaced = true;
  } else if (kept && !held.theListIsPlaced) {
    held.body.insertBefore(piece, kept);
  } else {
    held.body.appendChild(piece);
  }
  return piece;
}

/// **How far down the page an element starts**, by its own offsets — the panel
/// measures its rows against itself, never against the window.
function theTopOf(element) {
  let top = 0;
  for (let at = element; at; at = at.offsetParent) top += at.offsetTop;
  return top;
}

/// **The first row the user can see, and where it stands in the panel**, where
/// the panel has been scrolled at all. Rows are known by what the file says and
/// their name, which a rebuild keeps.
function theRowInView(held) {
  const scroller = theListOf(held);
  if (!scroller || !(scroller.scrollTop > 0)) return null;
  const seen = theTopOf(scroller) + scroller.scrollTop;
  for (const row of held.body.querySelectorAll(".row[data-key]")) {
    if (!row.offsetParent) continue;
    const top = theTopOf(row);
    if (top + row.offsetHeight > seen) return { key: row.dataset.key, at: row.dataset.row, offset: top - seen, scroller };
  }
  return null;
}

/// **That row back where it stood**, its folded group opened.
function theRowIsKeptInView(held, inView) {
  const row = Array.from(held.body.querySelectorAll(".row[data-key]")).find((one) => one.dataset.key === inView.key);
  if (!row) return;
  const folded = row.closest("details");
  if (folded && !folded.open) {
    folded.open = true;
    if (folded.dataset.group) held.foldedOpen[folded.dataset.group] = true;
  }
  inView.scroller.scrollTop = theTopOf(row) - theTopOf(inView.scroller) - inView.offset;
}

/// **A row an arrow reached, brought into view by the shortest scroll** —
/// never to the middle (`Dependency Upload & Remap § Keyboard shortcuts`,
/// 2026-11-10). A row already in view does not move the list.
function theRowIsBroughtIntoView(held, row) {
  const list = theListOf(held);
  if (!list || !list.contains(row)) return;
  const top = theTopOf(row) - theTopOf(list);
  const end = top + row.offsetHeight;
  if (top < list.scrollTop) list.scrollTop = top;
  else if (end > list.scrollTop + list.clientHeight) list.scrollTop = end - list.clientHeight;
}

// ── The header ──────────────────────────────────────────────────────────────

function theHeadIsDrawn(server, said, head) {
  const heading = document.createElement("h2");
  // **The file's name is a link into Files** where the application sent
  // somewhere to go — the ninth notes, note 5.
  const where = said.show_in_files;
  saidInto(heading, said.title, {
    valueTag: where ? "button" : "span",
    eachValue: where ? (named) => theNameShowsTheFileInFiles(server, named, where) : null,
  });
  const title = document.createElement("div");
  title.className = "cktitle";
  title.appendChild(heading);
  if (said.header_status) {
    const status = document.createElement("span");
    status.className = "ckstatus";
    status.textContent = said.header_status;
    title.appendChild(status);
  }
  head.appendChild(title);
  if (!said.the_reading_line.length && !said.still_reading) return;

  const line = document.createElement("div");
  // **`ckline`: its turning mark is Render Settings' read line's**, on the
  // line's text (`§ While it is still reading below a linked file`, as changed
  // 2026-11-13, the Creator's notes on the test copy, second round, note 16).
  line.className = "sub ckline";
  let first = true;
  // **Each dot is its own piece**, so the line can hold its words on one row
  // and keep *Stop* at its right end (round 4 on the 0.4.0 test copy, note 1).
  const between = () => {
    if (!first) {
      const dot = document.createElement("span");
      dot.className = "cksep";
      dot.textContent = " · ";
      line.appendChild(dot);
    }
    first = false;
  };
  for (const part of said.the_reading_line) {
    between();
    const read = line.appendChild(saidInto(document.createElement("span"), part, { valueTag: "span" }));
    // Cut short only in a narrow panel; whole on hover (round 4, note 1).
    read.title = read.textContent;
  }
  // **The header's own line, not a row and not a veil**, carrying the underway
  // mark in the shape that says it cannot say how far along.
  if (said.still_reading) {
    between();
    const still = document.createElement("span");
    still.className = "ckstill";
    // **The drawing's turning mark, on the text** (note 16). Until 2026-11-13
    // it was a row's mark, a box of its own centred on the line's middle,
    // which sat seven pixels below the words beside it.
    still.appendChild(theMarkOnALine());
    // **A count's figures are the sentence's own**; a linked file's name is a path.
    const counts = [];
    saidInto(still, said.still_reading, said.the_line_counts ? { valueTag: "span", eachValue: (node) => counts.push(node) } : { valueTag: "span", valueClass: "mono" });
    // **A long name is cut short with an ellipsis, and the whole line shows
    // on hover** (round 4 on the 0.4.0 test copy, note 1).
    still.title = still.textContent;
    theCountHoldsItsWidth(counts);
    line.appendChild(still);
    // ***Stop* beside the line for the whole check** (`§ While it is still
    // reading below a linked file`, 2026-11-13), the same act as *Stop*
    // beside a search.
    // **The window's small button, as Transfers' *Stop* is** (the Creator's
    // notes on the test copy, second round, note 13: *"is it a button
    // even?"*), held to the line's height (`.mini.inl`).
    // **At the line's right end, the same place whatever the line says**
    // (`.ckstop`): it followed the line's last word and moved with every
    // linked file's name (round 4 on the 0.4.0 test copy, note 1).
    if (said.the_walks_stop) {
      const stop = anInlineButton(said.the_walks_stop, "stop-the-search", () => theActIsTaken(server, "stop-the-search"));
      stop.classList.add("ckstop");
      line.appendChild(stop);
    }
  }
  // ***Changed on the server since this check.***, bold, after the line's
  // parts (`Dependency Upload & Remap` G17c).
  if (said.changed_on_the_server) {
    const changed = document.createElement("span");
    changed.className = "ckchanged";
    const bold = document.createElement("b");
    bold.textContent = said.changed_on_the_server;
    changed.appendChild(bold);
    line.appendChild(document.createTextNode(" "));
    line.appendChild(changed);
  }
  // ***Check again* beside the line, where *Stop* sits while a check runs** —
  // `§ Tabs`, the second pass (2026-11-28): one *Checked* line, as Render
  // Settings has *Read again* beside its time. The failure shapes' small
  // button, held to the line's height; unavailable with why on hover.
  if (said.the_check_again) {
    const act = said.the_check_again.act;
    const again = anInlineButton(said.the_check_again.label, act, () => theActIsTaken(server, act));
    again.classList.add("ckagain");
    theCheckWaits(again, said);
    line.appendChild(again);
  }
  head.appendChild(line);
}

// ── The body ────────────────────────────────────────────────────────────────

function theBodyIsDrawn(server, said, held) {
  const statements = document.createElement("div");
  statements.className = "cstate";
  // **The summary sentence is gone from the panel** — `§ Tabs`, the second
  // pass after the Creator's review (2026-11-28): every figure in it was also
  // on a group heading or the button, and its verdict was the status word.
  // **While the check's upload runs, its bar and *12 of 41 files***, the one
  // figure only the sentence said.
  held.uploadSummary = statements;
  theUploadBarIsDrawnInto(statements, said.the_upload_bar, said.the_upload_count);
  if (held.answer) {
    const told = statements.appendChild(theAnswer(held.answer));
    if (held.installBlender) {
      told.appendChild(document.createTextNode(" "));
      told.appendChild(aLink(held.installBlender, "install-blender", () => theSetUpTabIsShownAtItsBlender(server)));
    }
  }
  // **A search folder added while this check runs, at once** — `§ The
  // search folders on this panel`, as changed 2026-11-13 (the Creator's notes
  // on the test copy, second round, note 14): *Added Archive.* and, in grey,
  // *Searched in this check.*, even while the file itself is read.
  if (said.the_added_while_it_runs) {
    const added = said.the_added_while_it_runs;
    const line = document.createElement("p");
    line.dataset.statement = "added-while-it-runs";
    saidInto(line, added.said, { valueClass: "mono", fullPaths: added.the_full_paths });
    line.appendChild(document.createTextNode(" "));
    const quiet = document.createElement("span");
    quiet.className = "q";
    quiet.textContent = added.quiet;
    line.appendChild(quiet);
    statements.appendChild(line);
  }
  // **The lines above the rows in their order** (`§ Round 5 on the 0.4.0
  // test copy`, the Creator's ruling 6, round 5) — the answers to a press,
  // the cut band and the connection, the once statement, then the folded
  // *Notes*. **No bullets on single lines** (`§ Tabs`, the second pass). *(The
  // red missing line and the line naming the other busy files went on
  // 2026-11-28: every missing row has *Locate…*, and the tabs carry the
  // other files.)*
  for (const one of said.the_statements) {
    const line = document.createElement("p");
    line.dataset.statement = one.which;
    // **A folder named by its last folder name shows its full path on hover**
    // — what *Add* found (the Creator's note 5 on 0.1.8).
    const opens = one.its_folders_open_with;
    saidInto(line, one.said, {
      firstIsBold: one.its_first_sentence_is_bold,
      lastIsBold: one.its_last_sentence_is_bold,
      valueClass: "mono",
      fullPaths: one.the_full_paths,
      folderOpened: opens ? (at) => theActIsTaken(server, opens, at) : null,
    });
    if (one.control) {
      line.appendChild(document.createTextNode(" "));
      const act = one.control.act;
      const button = line.appendChild(aSmallButton(one.control.label, act, () => theActIsTaken(server, act)));
      theCheckWaits(button, said);
    }
    statements.appendChild(line);
  }
  if (said.the_once) statements.appendChild(aFailure(server, said, said.the_once));
  if (said.the_notes) statements.appendChild(theNotes(said.the_notes, held));
  if (statements.childElementCount) thePieceIsPut(held, statements);

  if (said.the_tools) thePieceIsPut(held, theTools(server, said, held));
  if (said.the_shift) thePieceIsPut(held, theShift(server, said));

  // **All four endings take the whole-app failure shape, attached to the check
  // itself**, and none of them shows a list.
  if (said.the_ending) {
    const ending = document.createElement("div");
    ending.className = "ckend";
    ending.appendChild(aFailure(server, said, said.the_ending));
    thePieceIsPut(held, ending);
  }
  if (said.nothing_was_read) {
    const empty = document.createElement("p");
    empty.className = "cempty";
    empty.textContent = said.nothing_was_read;
    // **Where no check of the file is held, the sentence and under it the one
    // button that starts the check**, *Check dependencies* as the drawing's
    // `.btn`, centred together in `.cnone` (`chk-none`; the Creator's
    // thirteenth notes, note 2). An ending's *File not checked yet* stands alone.
    const start = said.the_check_to_start;
    if (start) {
      const none = document.createElement("div");
      none.className = "cnone";
      none.appendChild(empty);
      const button = document.createElement("button");
      button.type = "button";
      button.className = "btn";
      button.dataset.box = start.act;
      button.textContent = start.label;
      button.addEventListener("click", () => theActIsTaken(server, start.act));
      theCheckWaits(button, said);
      none.appendChild(button);
      thePieceIsPut(held, none);
    } else {
      thePieceIsPut(held, empty);
    }
  }
  // ***No dependencies.***, where a finished check found no rows.
  if (said.no_dependencies) {
    const none = document.createElement("p");
    none.className = "cempty";
    none.dataset.box = "no-dependencies";
    none.textContent = said.no_dependencies;
    thePieceIsPut(held, none);
  }

  if (said.the_table) thePieceIsPut(held, theTable(server, said, held));
  // **The bar over the chosen rows sits under the rows, over the foot**, so
  // choosing a second row never drops the list under the pointer (UI
  // consistency, finding 26; it was inserted above them).
  if (said.the_selection) thePieceIsPut(held, theSelectionBar(server, said));
  if (said.the_foot) thePieceIsPut(held, theFoot(server, said));

  if (said.the_overwrite) theOverwriteIsDrawn(server, said, held);
  else if (said.the_may_not_fit) theMayNotFitIsDrawn(server, said, held);
  if (held.folderBoxOpen) theFolderBoxIsDrawn(server, said, held);
}

/// **The folded *Notes* group, one line per kind** — `§ Round 5 on the 0.4.0
/// test copy`, in the row groups' own heading (`details.cside`), closed at first
/// and kept as the user leaves it. **A line with items opens to them.**
function theNotes(notes, held) {
  const folded = document.createElement("details");
  folded.className = "cside";
  folded.dataset.notes = "notes";
  folded.open = Boolean(held.foldedOpen.notes);
  folded.addEventListener("toggle", () => {
    held.foldedOpen.notes = folded.open;
  });
  const summary = document.createElement("summary");
  summary.className = "cgrp";
  const title = document.createElement("span");
  title.textContent = notes.heading;
  summary.appendChild(title);
  const count = document.createElement("span");
  count.className = "k";
  count.textContent = notes.how_many;
  summary.appendChild(count);
  folded.appendChild(summary);
  const lines = document.createElement("div");
  for (const one of notes.lines) {
    const key = "notes-" + one.which;
    const said = saidInto(document.createElement(one.items.length ? "span" : "p"), one.said, { valueTag: "span" });
    said.dataset.statement = one.which;
    if (!one.items.length) {
      lines.appendChild(said);
      continue;
    }
    const line = document.createElement("details");
    line.dataset.statement = one.which;
    line.open = Boolean(held.foldedOpen[key]);
    line.addEventListener("toggle", () => {
      held.foldedOpen[key] = line.open;
    });
    const opens = document.createElement("summary");
    opens.appendChild(said);
    line.appendChild(opens);
    const items = document.createElement("div");
    for (const item of one.items) {
      items.appendChild(saidInto(document.createElement("p"), item, { valueTag: "span", valueClass: "mono" }));
    }
    line.appendChild(items);
    lines.appendChild(line);
  }
  folded.appendChild(lines);
  return folded;
}

function theAnswer(answer) {
  const told = document.createElement("p");
  told.className = "ckanswer";
  told.dataset.box = "answer";
  told.textContent = answer;
  return told;
}

/// **The one failure shape, handed its parts.** The order of the controls is
/// the application's and this file draws the list it is handed.
function aFailure(server, said, failure) {
  const cross = failure.controls.find((one) => one.is === "cross");
  return theFailureShape({
    sentence: failure.sentence,
    whatToDoAboutIt: failure.the_second_sentence,
    kind: "condition",
    identityOrMark: failure.which,
    values: failure.values.map((one) => [one.name, one.value]),
    controls: failure.controls.map((one) => ({
      is: one.is,
      label: one.label,
      act: one.act,
    })),
    room: EXPANDED,
    onAct: (act) => theControlIsPressed(server, said, act),
    onClear: () => {
      if (cross) theActIsTaken(server, cross.act);
    },
  });
}

// ── Above the rows ──────────────────────────────────────────────────────────

/// **The folders bar** — `§ Tabs`, the second pass after the Creator's
/// review (2026-11-28): the folders line and the bar holding *Search
/// folders…* are one bar. The search's progress and *Stop* while it runs, or
/// the folders it searched, each a link that opens it with its full path on
/// hover; *Search folders changed since this search.* in bold where true; in
/// red, where files are missing, the search folders that could not be read,
/// their paths on hover; *Search folders…* at the right.
function theTools(server, said, held) {
  const tools = said.the_tools;
  const bar = document.createElement("div");
  bar.className = "ctools";
  if (tools.how_far) {
    const far = document.createElement("span");
    far.className = "prog";
    // **One run inside the drawing's `.prog`**, which lays its children out as
    // a column.
    const counts = [];
    far.appendChild(saidInto(document.createElement("span"), tools.how_far, { valueTag: "span", eachValue: (node) => counts.push(node) }));
    theCountHoldsItsWidth(counts);
    bar.appendChild(far);
  }
  if (tools.stop) {
    bar.appendChild(anInlineButton(tools.stop, "stop-the-search", () => theActIsTaken(server, "stop-the-search")));
  }
  if (tools.searched || tools.the_folders_changed) {
    const folders = document.createElement("span");
    folders.className = "cfold";
    folders.dataset.statement = "the-folders";
    const opens = tools.its_folders_open_with;
    if (tools.searched) {
      saidInto(folders, tools.searched, {
        valueClass: "mono",
        fullPaths: tools.the_full_paths,
        folderOpened: opens ? (at) => theActIsTaken(server, opens, at) : null,
      });
    }
    if (tools.the_folders_changed) {
      if (tools.searched) folders.appendChild(document.createTextNode(" "));
      const changed = document.createElement("b");
      changed.textContent = tools.the_folders_changed;
      folders.appendChild(changed);
    }
    bar.appendChild(folders);
  }
  if (tools.not_read) {
    const unread = document.createElement("span");
    unread.className = "ckunread";
    unread.dataset.statement = "folders-not-read";
    saidInto(unread, tools.not_read, { valueTag: "span" });
    if (tools.the_folders_not_read.length) unread.title = tools.the_folders_not_read.join("\n");
    bar.appendChild(unread);
  }
  const grow = document.createElement("span");
  grow.className = "grow";
  bar.appendChild(grow);
  bar.appendChild(
    aLink(tools.search_folders, "search-folders", () => {
      held.folderBoxOpen = true;
      theFolderBoxIsDrawn(server, said, held);
    })
  );
  return bar;
}

/// **A count that ticks holds the width of its whole**, so the words after it,
/// *Stop* and the folders line stay still while it counts (UI audit,
/// 2026-12-16: *1,204 → 12* moved them 17.7 pixels). Of a line's two values
/// the first is the count and the second its whole; the whole is laid unseen
/// under the count, in even-width digits, and the count is drawn at its right
/// edge.
function theCountHoldsItsWidth(values) {
  if (values.length !== 2) return;
  const count = values[0];
  const shown = document.createElement("span");
  while (count.firstChild) shown.appendChild(count.firstChild);
  const room = document.createElement("span");
  room.className = "ckroom";
  room.setAttribute("aria-hidden", "true");
  room.textContent = values[1].textContent;
  count.classList.add("ckcount");
  count.append(shown, room);
}

/// **The bar over two or more chosen rows** — `§ Acting on many rows`. It
/// says how many are chosen apart from how many *Accept* will take, and draws
/// only the acts the application sent, which are the ones that apply to at
/// least one chosen row.
function theSelectionBar(server, said) {
  const chosen = said.the_selection;
  const bar = document.createElement("div");
  bar.className = "bulk";
  const many = document.createElement("span");
  many.className = "n";
  saidInto(many, chosen.how_many, { valueTag: "span" });
  bar.appendChild(many);
  if (chosen.accept) {
    const accept = aLink("", "accept-over-the-selection", () => theActIsTaken(server, "accept"));
    saidInto(accept, chosen.accept, { valueTag: "span" });
    bar.appendChild(accept);
  }
  if (chosen.choose_a_folder) {
    bar.appendChild(aLink(chosen.choose_a_folder, "choose-a-folder", () => theActIsTaken(server, "choose-a-folder")));
  }
  if (chosen.ignore) {
    bar.appendChild(aLink(chosen.ignore, "ignore-over-the-selection", () => theActIsTaken(server, "set-aside")));
  }
  if (chosen.undo_the_guess) {
    bar.appendChild(aLink(chosen.undo_the_guess, "undo-over-the-selection", () => theActIsTaken(server, "undo-the-guess")));
  }
  // **Retry and Verify over the chosen rows** — the four questions, scout
  // 4.9. No row is named, so the application takes the chosen ones.
  if (chosen.retry) {
    bar.appendChild(aLink(chosen.retry, "retry-over-the-selection", () => theActIsTaken(server, "try-again")));
  }
  if (chosen.verify) {
    bar.appendChild(aLink(chosen.verify, "verify-over-the-selection", () => theActIsTaken(server, "confirm")));
  }
  return bar;
}

/// **A shift, in one sentence counting files, and *Undo this change* only
/// where it found any** — the Creator's twenty-eighth notes, note 15. The
/// count is the sentence's first value, bold as the drawing has it.
function theShift(server, said) {
  const shift = said.the_shift;
  const band = document.createElement("div");
  band.className = "shift";
  // **The count, where the sentence opens with one, is a figure and not a
  // path**: bold, and not in the paths' type.
  const first = shift.said.pieces[0];
  let values = 0;
  const theCountComesFirst = Boolean(first && first.value !== null && first.value !== undefined);
  band.appendChild(saidInto(document.createElement("span"), shift.said, {
    valueClass: "mono",
    eachValue: (value) => {
      value.classList.add("selectable");
      if (values === 0 && theCountComesFirst) value.classList.remove("mono");
      values += 1;
    },
  }));
  if (shift.undo) {
    const undo = document.createElement("button");
    undo.type = "button";
    undo.className = "undo";
    undo.dataset.box = "undo-the-shift";
    undo.textContent = shift.undo;
    undo.addEventListener("click", () => theActIsTaken(server, "undo-the-shift"));
    band.appendChild(undo);
  }
  return band;
}

// ── The rows ────────────────────────────────────────────────────────────────

function theTable(server, said, held) {
  const table = said.the_table;
  const rows = theListOf(held) || theListIsMade(server, held);
  // Drawn aside and put in at once, so the list is never empty in between.
  const drawn = [];

  // **Only the rows on screen are drawn** (`Dependency Upload & Remap` G14e,
  // the Creator's note 5 on the 0.4.0 test copy, round 5): every group's
  // heading, count and fold as before, and of its rows those in view of the
  // list with a margin above and below; the rest keep their room. At 16,600
  // rows every answer built 332,000 elements and froze the whole page for one
  // and a half seconds laying them out.
  // **The rows drawn before this answer stay drawn where they still stand
  // near the list's view**, so a redraw puts back the same rows and the list
  // does not move by the rounding of a room put in their place.
  held.drawnBefore = new Set(held.lines ? held.lines.keys() : []);
  held.theGroups = [];
  held.lines = new Map();
  held.drawnWith = said;
  held.theBars = new Map();
  for (const group of table.groups) {
    for (const row of group.rows) if (row.upload_progress) held.theBars.set(row.at, row.upload_progress);
  }
  // **The row the user was looking at has moved into a folded group**: that
  // group opens, as it did when every row was drawn.
  if (held.anchorKey) {
    const theGroupNow = table.groups.find((group) => group.rows.some((row) => theKeyOf(row) === held.anchorKey));
    const opened = theGroupNow && Object.prototype.hasOwnProperty.call(held.foldedOpen, theGroupNow.which) ? held.foldedOpen[theGroupNow.which] : theGroupNow && !theGroupNow.folded;
    if (theGroupNow && !opened) held.foldedOpen[theGroupNow.which] = true;
    const theRow = theGroupNow && theGroupNow.rows.find((row) => theKeyOf(row) === held.anchorKey);
    if (theRow) held.pinned.add(theRow.at);
  }

  // **Grouped by state, in the order of what the user has to do about them**,
  // and the order is the application's. **The heading says the state once**:
  // its dot, its word and how many rows, in the state's colour; a group with
  // no colour has no dot. **There are no column headings and no checkbox**
  // (`§ A row`, since the dependency check's fresh look).
  for (const group of table.groups) drawn.push(aFoldedGroup(server, said, held, group));
  // **Where the list stood before its groups were put in afresh**, since the
  // list holds only headings for a moment and the browser would pull it up.
  held.theListStood = rows.scrollTop || 0;
  rows.replaceChildren(...drawn);
  theWindowIsDrawn(server, held);
  // **And the list is put back where it stood**, its rows and their room in
  // again, whether or not the row in view is found again below.
  if (rows.scrollTop !== held.theListStood) rows.scrollTop = held.theListStood;
  held.theListStood = null;
  held.drawnBefore = null;
  return rows;
}

// ── Only the rows on screen ─────────────────────────────────────────────────
//
// `Dependency Upload & Remap` G14e, the Creator's note 5 on the 0.4.0 test
// copy, round 5. **Every group's heading, count and fold is drawn as before;
// of its rows, only those in view of the list and a margin above and below.**
// Each run of rows not drawn keeps its room as one empty piece (`.cpad`) as
// tall as those rows, measured where they were drawn before and guessed from
// the rows measured where not, so the list scrolls, keeps its place and keeps
// its length as it did. A row the focus, an arrow or the place kept on a redraw
// needs is drawn wherever it is.

// **The margin drawn above and below what the list shows**, in pixels — about a
// hundred rows each way, so a short scroll or an arrow never meets an undrawn
// row. **A row already drawn stays drawn until it is twice that far away**, so
// scrolling to and fro does not draw the same rows again and again.
const THE_MARGIN_DRAWN = 6000;
// **Where the list is not laid out** — the panel put away, or a page under test
// with no layout — **the first rows of each group are drawn**, and the window
// is drawn again once the list is laid out.
const THE_ROWS_DRAWN_UNSEEN = 120;
// **A row's height before any row has been measured**: one name and one
// location.
const A_ROWS_FIRST_GUESS = 52;

/// **What names a row across redraws** — what the file says and its name, as
/// the place kept on a redraw has always known it.
function theKeyOf(row) {
  return `${row.the_file_says}\u001f${row.name}`;
}

/// The row a box is drawn on, from `row-12` — or nothing.
function theRowOfTheBox(box) {
  const found = /^(?:row|more)-(\d+)$/.exec(box || "");
  return found ? found[1] : null;
}

/// The row an element sits in, where it sits in this panel's list.
function theRowHolding(held, element) {
  if (!held.rows || !element || !held.rows.contains(element)) return null;
  for (let at = element; at && at !== held.rows; at = at.parentNode) {
    if (at.classList && at.classList.contains("row") && at.dataset) return at.dataset.row;
  }
  return null;
}

/// **What a row's measured height is kept under** — its place and its name,
/// worked out once for each row of an answer.
const heightsKeys = new WeakMap();
function theHeightsKeyOf(row) {
  let key = heightsKeys.get(row);
  if (key === undefined) {
    key = `${row.at}\u001f${theKeyOf(row)}`;
    heightsKeys.set(row, key);
  }
  return key;
}

/// **The window is let go** with the list it drew into.
function theWindowIsLetGo(held) {
  held.theGroups = null;
  held.lines = null;
  held.theBars = null;
}

/// **How tall a row is**: as measured where it was drawn, else the rows
/// measured so far on average.
function theHeightOf(held, row) {
  const measured = held.heights && held.heights.get(theHeightsKeyOf(row));
  if (measured) return measured;
  return held.heightsSeen ? held.heightsSum / held.heightsSeen : A_ROWS_FIRST_GUESS;
}

/// **Draw the rows in view, keep the rest's room, and keep the list's place.**
function theWindowIsDrawn(server, held) {
  const list = held.rows;
  // **A tab not shown draws no rows.**
  if (!list || !held.theGroups || !held.body) return;
  if (!held.heights) {
    held.heights = new Map();
    held.heightsSum = 0;
    held.heightsSeen = 0;
  }
  const laidOut = list.clientHeight > 0;
  // **The first row seen, and where it stands**, so the list does not move
  // when rows above it are drawn and turn out taller or shorter than guessed.
  const kept = laidOut && list.scrollTop > 0 && typeof held.theListStood !== "number" ? theFirstDrawnRowSeen(held) : null;
  const pinned = new Set(held.pinned || []);
  const focused = theRowHolding(held, document.activeElement);
  if (focused !== null) pinned.add(focused);
  const listTop = laidOut ? theTopOf(list) : 0;
  const stands = typeof held.theListStood === "number" ? held.theListStood : list.scrollTop;
  const from = laidOut ? stands - THE_MARGIN_DRAWN : 0;
  const to = laidOut ? stands + list.clientHeight + THE_MARGIN_DRAWN : 0;
  const drawnNow = new Set(held.lines.keys());
  for (const at of held.drawnBefore || []) drawnNow.add(at);
  for (const one of held.theGroups) {
    const wanted = new Set();
    if (one.folded.open || !laidOut) {
      if (laidOut) {
        let y = theTopOf(one.summary) - listTop + one.summary.offsetHeight;
        for (const row of one.group.rows) {
          const tall = theHeightOf(held, row);
          const near = y + tall > from && y < to;
          const stillNear = y + tall > from - THE_MARGIN_DRAWN && y < to + THE_MARGIN_DRAWN;
          if (near || (stillNear && drawnNow.has(row.at))) wanted.add(row.at);
          y += tall;
        }
      } else {
        for (const row of one.group.rows.slice(0, THE_ROWS_DRAWN_UNSEEN)) wanted.add(row.at);
      }
      for (const row of one.group.rows) if (pinned.has(row.at)) wanted.add(row.at);
    }
    theGroupsRowsAre(server, held, one, wanted);
  }
  if (laidOut) theDrawnRowsAreMeasured(held);
  if (kept && kept.line.parentNode) {
    const moved = theTopOf(kept.line) - listTop - list.scrollTop - kept.offset;
    if (Math.abs(moved) >= 1) list.scrollTop += moved;
  }
}

/// **The first drawn row the user can see, and how far below the list's top
/// it stands.**
function theFirstDrawnRowSeen(held) {
  const list = held.rows;
  const listTop = theTopOf(list);
  for (const one of held.theGroups) {
    if (!one.folded.open) continue;
    for (const row of one.group.rows) {
      const line = one.lines.get(row.at);
      if (!line) continue;
      const top = theTopOf(line) - listTop - list.scrollTop;
      if (top + line.offsetHeight > 0) return { line, offset: top };
    }
  }
  return null;
}

/// **One group's rows, drawn as `wanted` says**: a row still wanted keeps its
/// element, so its focus and its bar stay; a row no longer wanted goes; each
/// run of rows between them is one empty piece as tall as they are.
function theGroupsRowsAre(server, held, one, wanted) {
  for (const [at, line] of one.lines) {
    if (wanted.has(at)) continue;
    line.remove();
    one.lines.delete(at);
    held.lines.delete(at);
  }
  const order = [];
  let room = 0;
  let pads = 0;
  const aPad = () => {
    let pad = one.pads[pads];
    if (!pad) {
      pad = document.createElement("div");
      pad.className = "cpad";
      pad.setAttribute("aria-hidden", "true");
      one.pads.push(pad);
    }
    pads += 1;
    const tall = Math.round(room * 100) / 100;
    if (pad.tall !== tall && pad.style) pad.style.setProperty("--cpad-h", `${tall}px`);
    pad.tall = tall;
    room = 0;
    return pad;
  };
  one.group.rows.forEach((row, at) => {
    if (!wanted.has(row.at)) {
      room += theHeightOf(held, row);
      return;
    }
    if (room > 0) order.push(aPad());
    let line = one.lines.get(row.at);
    if (!line) {
      line = aGroundedRow(server, held.drawnWith, row, at);
      const what = held.theBars && line.querySelector(".what");
      if (what) theUploadProgressIsDrawnInto(what, held.theBars.get(row.at) || null, row.name);
      one.lines.set(row.at, line);
      held.lines.set(row.at, line);
    }
    order.push(line);
  });
  if (room > 0) order.push(aPad());
  for (const pad of one.pads.splice(pads)) pad.remove();
  // **In order after the heading, moving nothing that stays**: what goes was
  // taken out above, so what stays is already in its order and only new rows
  // and the pieces between are put in.
  order.forEach((piece, at) => {
    const there = one.folded.children[at + 1];
    if (there === piece) return;
    if (there) one.folded.insertBefore(piece, there);
    else one.folded.appendChild(piece);
  });
  while (one.folded.children.length > order.length + 1) one.folded.removeChild(one.folded.children[order.length + 1]);
}

/// **Every drawn row's height, kept** for the room of rows not drawn — read as
/// the distance from its own top to the top of what follows it, so the heights
/// of a run of rows add up to the run's true length, never a pixel off for
/// each row rounded (a room one pixel short moved the list by one).
function theDrawnRowsAreMeasured(held) {
  for (const one of held.theGroups) {
    for (const row of one.group.rows) {
      const line = one.lines.get(row.at);
      if (!line) continue;
      const next = line.nextElementSibling;
      const tall = next ? next.offsetTop - line.offsetTop : line.offsetHeight;
      if (!(tall > 0)) continue;
      const key = theHeightsKeyOf(row);
      const before = held.heights.get(key);
      if (before === tall) continue;
      if (before) held.heightsSum -= before;
      else held.heightsSeen += 1;
      held.heightsSum += tall;
      held.heights.set(key, tall);
    }
  }
}

/// **The list of rows, made once** and kept across redraws, with ↑ and ↓ on
/// it.
function theListIsMade(server, held) {
  const rows = document.createElement("div");
  rows.className = "rows";
  rows.addEventListener("keydown", (press) => theArrowIsPressed(server, held, rows, press));
  // **The user's scrolling, and the list's own size changing, draw the rows
  // that come into view** — answers to the user and to the page's layout, never
  // a timer (P9, P10).
  rows.addEventListener("scroll", () => {
    if (held.rows === rows) theWindowIsDrawn(server, held);
  });
  if (typeof ResizeObserver === "function") {
    new ResizeObserver(() => {
      if (held.rows === rows) theWindowIsDrawn(server, held);
    }).observe(rows);
  }
  held.rows = rows;
  return rows;
}

/// **↑ and ↓ choose the row above or below; Shift with ↑ or ↓ widens the
/// choice by one row**, as in Files — `Dependency Upload & Remap § Keyboard
/// shortcuts` (2026-11-10, the Creator's twenty-ninth notes, note 4). The
/// choosing is the application's, so an arrow is the act a click or a
/// Shift-click on the next row would be, and the focus goes to that row when
/// the panel is drawn again. **The browser's own use of the key, scrolling
/// the list, is refused.** Rows inside a folded group are skipped while it is
/// shut. A press before the last one's redraw goes on from the row it reached.
function theArrowIsPressed(server, held, rows, press) {
  if (press.key !== "ArrowDown" && press.key !== "ArrowUp") return;
  if (press.metaKey || press.ctrlKey || press.altKey) return;
  // **Read from the answer, not from the rows drawn** (`Dependency Upload & Remap` G14e): the row above or
  // below may be one the list has not drawn.
  const reachable = theRowsAnArrowReaches(held);
  const waiting = held.focusTo && reachable.includes(held.focusTo) ? held.focusTo : null;
  const from = waiting || (press.target && press.target.dataset ? press.target.dataset.box : null);
  const at = reachable.indexOf(from);
  if (at < 0) return;
  press.preventDefault();
  const next = reachable[at + (press.key === "ArrowDown" ? 1 : -1)];
  if (!next) return;
  held.focusTo = next;
  theActIsTaken(server, press.shiftKey ? "choose-a-range" : "choose-a-row", theRowOfTheBox(next));
}

/// **Every row an arrow can reach, in order** — the choosable rows of the
/// groups that are open, by the box each row is drawn with.
function theRowsAnArrowReaches(held) {
  const reachable = [];
  for (const one of held.theGroups || []) {
    if (!one.folded.open) continue;
    for (const row of one.group.rows) if (row.choosable) reachable.push(`row-${row.at}`);
  }
  return reachable;
}

/// **The rows alternate ground, afresh under each group's heading** — `§ How
/// the rows are grouped and sorted`, the Creator's twenty-eighth notes, note
/// 21: every second row of a group carries the drawing's `.alt`, in the same
/// neutral shade the Queue's and Transfers' rows take. The colour stays on the
/// heading; no group is tinted.
function aGroundedRow(server, said, row, at) {
  const line = aRow(server, said, row);
  if (at % 2 === 1) line.classList.add("alt");
  return line;
}

/// **The up arrow on *To upload*'s heading** — the arrow of Files' Upload
/// control without its tray, the drawing's `#i-up`, drawn here from the same
/// path data since a symbol would be markup in `index.html`.
const SVG_NS = "http://www.w3.org/2000/svg";
function theUpArrow() {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.classList.add("cup");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "2");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  for (const d of ["M8 13.6V2.4", "M4.8 5.6 8 2.4l3.2 3.2"]) {
    const path = document.createElementNS(SVG_NS, "path");
    path.setAttribute("d", d);
    svg.appendChild(path);
  }
  return svg;
}

/// **A group folded away** — *Already on the server*, green, with its size on
/// its heading, *Not used by any scene* with its size and *Include all*, and
/// *Ignored* at the bottom — the drawing's `details.cside`.
/// Whether the user opened it is kept across redraws.
function aFoldedGroup(server, said, held, group) {
  const folded = document.createElement("details");
  folded.className = "cside";
  if (group.colour) folded.classList.add(group.colour);
  folded.dataset.group = group.which;
  folded.open = Object.prototype.hasOwnProperty.call(held.foldedOpen, group.which) ? Boolean(held.foldedOpen[group.which]) : !group.folded;
  folded.addEventListener("toggle", () => {
    if (held.rows && !Array.from(held.rows.children).includes(folded)) return;
    held.foldedOpen[group.which] = folded.open;
    // **A group opened draws its rows in view, and one shut lets them go.**
    if (held.theGroups) theWindowIsDrawn(server, held);
    if (!folded.open) theRowsOutOfViewAreLetGo(held).catch(() => {});
  });
  const summary = document.createElement("summary");
  summary.className = "cgrp";
  summary.addEventListener("click", (press) => {
    if (!press.defaultPrevented) held.foldedOpen[group.which] = !folded.open;
  });
  if (group.marked_with_an_up_arrow) summary.appendChild(theUpArrow());
  else if (group.colour) { const dot = document.createElement("span"); dot.className = "cdot"; summary.appendChild(dot); }
  const title = document.createElement("span");
  title.textContent = group.heading;
  summary.appendChild(title);
  const count = document.createElement("span");
  count.className = "k";
  saidInto(count, group.how_many, { valueTag: "span" });
  summary.appendChild(count);
  // **A thin back-and-forth bar while a row of the group uploads**, shown only
  // while the group is folded — `§ A folded group with an upload running`, the
  // Creator's note 4 on the 0.4.0 test copy. It does not fill: how much is left
  // is not known. Opened, the rows show their own bars.
  if (group.uploading && !(group.marked_with_an_up_arrow && said.the_upload_bar)) {
    const running = document.createElement("span");
    running.className = "crun";
    running.setAttribute("role", "progressbar");
    running.setAttribute("aria-label", group.uploading);
    const mark = document.createElement("i");
    // Rebuilding the heading starts a new animation. Keep its phase on the
    // page's clock so the next file's heading picks up where this one left off.
    mark.style?.setProperty("animation-delay", `${-performance.now()}ms`);
    running.appendChild(mark);
    summary.appendChild(running);
  }
  const grow = document.createElement("span");
  grow.className = "grow";
  summary.appendChild(grow);
  // ***Include all*, on the heading of the rows no scene uses** — the
  // twenty-eighth notes, note 14. Pressing it includes them and neither opens
  // nor closes the group.
  if (group.include_all) {
    const all = document.createElement("button");
    all.type = "button";
    all.className = "lnk";
    all.dataset.box = "include-all";
    all.textContent = group.include_all;
    all.addEventListener("click", (press) => {
      press.preventDefault();
      press.stopPropagation();
      theActIsTaken(server, "include-all");
    });
    summary.appendChild(all);
  }
  const open = document.createElement("span");
  open.className = "open";
  summary.appendChild(open);
  folded.appendChild(summary);
  // **In the panel the window draws the rows** (`Dependency Upload & Remap` G14e); a group drawn on its
  // own draws them all.
  if (held.theGroups) held.theGroups.push({ group, folded, summary, lines: new Map(), pads: [] });
  else group.rows.forEach((row, at) => folded.appendChild(aGroundedRow(server, said, row, at)));
  return folded;
}

/// **A row names the file once** — `§ A row`: the name, then its kind; one
/// location, the file's own text for it on hover; the notes, every one the
/// application sent, in its order; the size; at most one visible action; ⋯.
///
/// **Rows are chosen the way a file manager chooses them** — `§ Acting on
/// many rows`: a click chooses the row, Shift-click the range from the last
/// one clicked, and Cmd-click (Ctrl-click on Windows; the application says
/// which key) adds a row or takes it away. **Pressing a row's own button or
/// its ⋯ never changes what is chosen.** The selection is the application's
/// (`Dependency Upload & Remap` F22), so a press is an act and the page asks
/// again.
function aRow(server, said, row) {
  const line = document.createElement("div");
  line.className = "row";
  line.dataset.row = row.at;
  line.dataset.key = theKeyOf(row);
  if (row.chosen) line.classList.add("sel");

  const what = document.createElement("span");
  what.className = "what";
  // **The name and the location read in the order their bytes run** —
  // `Desktop app and delivery` X9, drawn by `web/the-value-drawn.js` — and
  // a Windows path the file was saved with is cut at its `\` the same way
  // (step 10c's dependency wave piece 10b).
  const name = document.createElement(row.show_in_files ? "button" : "span");
  name.className = row.a_linked_blend ? "nm mono lib" : "nm mono";
  name.appendChild(theValueDrawn(row.name));
  let feedback;
  if (row.show_in_files) {
    name.type = "button";
    name.classList.add("golink");
    name.dataset.box = `show-in-files-${row.at}`;
    name.title = row.show_in_files.hover;
    feedback = document.createElement("span");
    feedback.className = "note bad";
    feedback.setAttribute("role", "status");
    let checking = false;
    name.addEventListener("click", async () => {
      if (checking) return;
      checking = true;
      feedback.textContent = "";
      const where = row.show_in_files;
      try {
        await shell.core.invoke("the_dependency_reveal_is_checked", {
          server,
          folder: where.folder,
          name: where.name,
        });
        if (name.isConnected && !name.closest("[hidden]")) theFileIsShownInFiles(server, where);
      } catch (failure) {
        if (name.isConnected) feedback.textContent = failure;
      } finally {
        checking = false;
      }
    });
  }
  what.appendChild(name);
  const kind = document.createElement("span");
  kind.className = "kd";
  saidInto(kind, row.kind, { valueTag: "span" });
  what.appendChild(kind);
  const where = document.createElement("span");
  where.className = "loc";
  where.title = row.the_file_says;
  saidInto(where, row.location, { valueTag: "span", valueClass: "mono" });
  what.appendChild(where);
  for (const note of row.notes) what.appendChild(aNote(server, row, note));
  if (feedback) what.appendChild(feedback);
  theUploadProgressIsDrawnInto(what, row.upload_progress, row.name);
  line.appendChild(what);

  const size = document.createElement("span");
  size.className = row.size ? "sz mono" : "sz";
  size.textContent = row.size || "—";
  line.appendChild(size);

  const acts = document.createElement("span");
  acts.className = "acts";
  if (row.action) {
    const action = aRowControl(server, said, row.action, row.at);
    action.className = "a";
    acts.appendChild(action);
  }
  const more = document.createElement("button");
  more.type = "button";
  more.className = "more";
  more.setAttribute("aria-label", row.more);
  more.setAttribute("aria-haspopup", "dialog");
  more.setAttribute("aria-expanded", "false");
  more.dataset.box = `more-${row.at}`;
  more.textContent = "⋯";
  more.addEventListener("click", () => theRowsMenuIsOpened(server, said, row, more));
  acts.appendChild(more);
  // **A failure still standing carries its cross here, after the action and
  // ⋯** — the drawing's *Failed* rows (`chk-sel`). Its reason is a plain red
  // note among the notes above.
  const standing = row.notes.find((note) => note.failure);
  if (standing) acts.appendChild(theCrossOn(server, row, standing.failure));
  else {
    // **Where there is no cross its room is kept**, the drawing's `.fx.held`,
    // so ⋯ and the size sit at one place on every row (UI consistency,
    // finding 12).
    const room = document.createElement("span");
    room.className = "fx held";
    room.setAttribute("aria-hidden", "true");
    room.textContent = "\u00d7";
    acts.appendChild(room);
  }
  line.appendChild(acts);

  if (row.choosable) {
    const adds = said.the_table.adds_a_row_with;
    line.tabIndex = 0;
    line.dataset.box = `row-${row.at}`;
    line.setAttribute("aria-selected", String(Boolean(row.chosen)));
    // **A press on a row never scrolls the list** (the Creator's twenty-ninth
    // notes, note 3): the row takes the focus here, without scrolling, before
    // the browser can give it the focus and scroll a half-hidden row into
    // view.
    line.addEventListener("mousedown", (press) => {
      if (press.button !== 0 || aControlOnTheRowWasPressed(press.target, line)) return;
      press.preventDefault();
      theFocusMovesTo(line, { preventScroll: true });
    });
    line.addEventListener("click", (press) => {
      if (aControlOnTheRowWasPressed(press.target, line)) return;
      theActIsTaken(server, theWayARowIsChosen(press, adds), row.at);
    });
    line.addEventListener("keydown", (press) => {
      if (press.key !== " " || press.target !== line) return;
      press.preventDefault();
      theActIsTaken(server, theWayARowIsChosen(press, adds), row.at);
    });
  }
  return line;
}

// `Dependency Upload & Remap` G14c and `Dependency Upload & Remap` G14d: byte reports keep every control in
// place — only each drawn row's bar moves, and a row the answer has no bar for
// loses its own.
function theProgressesAreDrawn(held, bars) {
  if (held.uploadSummary) {
    theUploadBarIsDrawnInto(held.uploadSummary, bars.the_upload_bar, held.said.the_upload_count);
  }
  const moving = new Map(((bars && bars.rows) || []).map((one) => [one.at, one.bar]));
  // **Only the rows that had a bar or have one now, and only those drawn**
  // (`Dependency Upload & Remap` G14e): a row drawn later takes its bar from what is kept here. Walking
  // every row cost a fifth of a second a report at 16,600 rows.
  if (held.lines) {
    const before = held.theBars || new Map();
    held.theBars = moving;
    for (const at of new Set([...before.keys(), ...moving.keys()])) {
      const line = held.lines.get(at);
      const what = line ? line.querySelector(".what") : null;
      if (what) theUploadProgressIsDrawnInto(what, moving.get(at) || null);
    }
    return;
  }
  for (const line of held.rows.querySelectorAll(".row")) {
    const what = line.querySelector(".what");
    if (what) theUploadProgressIsDrawnInto(what, moving.get(line.dataset.row) || null);
  }
}
/// **The check's upload, under the header** — its bar and *12 of 41 files*
/// beside it (`§ Tabs`, the second pass: the header already says
/// *Uploading…*). The bar is the one Transfers draws for the same request.
function theUploadBarIsDrawnInto(statements, bar, count) {
  let line = Array.from(statements.children).find((one) => one.classList && one.classList.contains("ckbar"));
  if (!bar && !count) {
    if (line) line.remove();
    return;
  }
  if (!line) {
    line = document.createElement("p");
    line.className = "cprogress ckbar";
    line.appendChild(document.createElement("span"));
    // **First under the header**, as the statements start empty.
    if (statements.children.length) statements.insertBefore(line, statements.children[0]);
    else statements.appendChild(line);
  }
  // **The bar is kept and moved**, so a byte report moves it in place.
  let drawn = Array.from(line.children).find((one) => one.tagName === "PROGRESS");
  const counted = Array.from(line.children).find((one) => one.tagName === "SPAN");
  if (bar && !drawn) {
    drawn = document.createElement("progress");
    drawn.className = "underway-bar";
    line.removeChild(counted);
    line.appendChild(drawn);
    line.appendChild(counted);
  } else if (!bar && drawn) {
    drawn.remove();
    drawn = null;
  }
  if (count) {
    counted.textContent = "";
    saidInto(counted, count);
  }
  if (drawn) {
    drawn.max = Math.max(1, bar.max);
    drawn.value = bar.value;
    drawn.setAttribute("aria-label", counted.textContent);
  }
}

function theUploadProgressIsDrawnInto(what, bar, name) {
  let progress = what.querySelector(".cprogress");
  if (!bar) { if (progress) progress.remove(); return; }
  if (!progress) {
    progress = document.createElement("span"); progress.className = "cprogress";
    const drawn = document.createElement("progress"); drawn.className = "underway-bar";
    progress.appendChild(drawn); progress.appendChild(document.createElement("span")); what.appendChild(progress);
  }
  const drawn = progress.querySelector("progress");
  drawn.max = Math.max(1, bar.max); drawn.value = bar.value;
  if (name !== undefined) drawn.setAttribute("aria-label", name);
  progress.children[1].textContent = `${Math.min(100, Math.floor(100 * drawn.value / drawn.max))}%`;
}

/// **Which choosing a press is**: Shift for the range, the computer's own
/// adding key for one row more or less, otherwise the row alone.
function theWayARowIsChosen(press, adds) {
  if (press.shiftKey) return "choose-a-range";
  if (adds === "meta" ? press.metaKey : press.ctrlKey) return "add-or-take-a-row";
  return "choose-a-row";
}

/// Whether the press landed on one of the row's own controls — its action,
/// its ⋯, a failure's cross — rather than on the row.
function aControlOnTheRowWasPressed(target, line) {
  for (let at = target; at && at !== line; at = at.parentElement) {
    if (at.tagName === "BUTTON" || at.tagName === "A") return true;
  }
  return false;
}

/// **One note, in its colour**, with what it names in full on hover. **A
/// failure still standing is a plain red note** — its reason and nothing more,
/// as the drawing's *Failed* rows write it; its cross is among the row's
/// buttons (`theCrossOn`).
function aNote(server, row, note) {
  const holder = document.createElement("span");
  holder.className = "note";
  if (note.colour) holder.classList.add(note.colour);
  if (note.hover) holder.title = note.hover;
  if (note.failure) {
    holder.textContent = note.failure.sentence;
    return holder;
  }
  saidInto(holder, note.said, { valueTag: "span", valueClass: "mono" });
  // **An arbitrary pick's matches, after its note** (`§ A row`, the four
  // questions, scout 2.17): the one in use plain, the others links that use
  // that file, as *Locate…* does; the whole location on hover.
  for (const match of note.matches || []) {
    holder.appendChild(document.createTextNode(" \u00b7 "));
    const one = document.createElement(match.in_use ? "span" : "button");
    one.className = match.in_use ? "mono" : "lnk mono";
    one.title = match.whole;
    one.textContent = match.place;
    if (!match.in_use) {
      one.type = "button";
      one.dataset.box = `pick-a-match-${match.at}`;
      one.addEventListener("click", (press) => {
        press.stopPropagation();
        shell.core.invoke("an_act_on_the_check", {
          server,
          file: (theViewShownOn(server) && theViewShownOn(server).file) || [],
          act: "pick-a-match",
          row: Number(row.at),
          pick: Number(match.at),
        });
      });
    }
    holder.appendChild(one);
  }
  return holder;
}

/// **The cross on a failed row, last among its buttons** — the drawing's `fx`,
/// after the action and ⋯. A row's failure that refused a write is a live
/// condition, so the cross is there to clear it; once pressed the reason stays
/// as a red note and the cross goes.
function theCrossOn(server, row, failure) {
  const cross = document.createElement("button");
  cross.type = "button";
  cross.className = "fx";
  cross.title = failure.clear_this;
  cross.setAttribute("aria-label", failure.clear_this);
  // A glyph rather than a word: nothing here is prose.
  cross.textContent = "\u00d7";
  cross.addEventListener("click", () => theActIsTaken(server, "clear-a-rows-failure", row.at));
  return cross;
}

/// **The rest of a row's actions, behind its three dots** — drawn in the
/// drawing's own menu classes, over this panel only.
function theRowsMenuIsOpened(server, said, row, from) {
  const held = theViewShownOn(server);
  const sheet = held && held.body && held.body.parentElement;
  if (!sheet) return;
  if (held.rowMenu?.from === from) {
    theRowsMenuIsShut(held, true);
    return;
  }
  theRowsMenuIsShut(held);
  const menu = document.createElement("div");
  menu.className = "ctx ck-row-menu";
  menu.setAttribute("role", "menu");
  menu.setAttribute("aria-label", row.more);
  menu.tabIndex = -1;
  for (const item of row.more_items) {
    const control = aRowControl(server, said, item, row.at);
    control.setAttribute("role", "menuitem");
    control.tabIndex = -1;
    control.addEventListener("click", () => theRowsMenuIsShut(held, true));
    menu.appendChild(control);
  }
  const away = (press) => {
    if (!from.contains(press.target) && !menu.contains(press.target)) theRowsMenuIsShut(held);
  };
  const scrolled = (press) => {
    if (press.target.contains?.(from)) theRowsMenuIsShut(held, true);
  };
  menu.addEventListener("keydown", (key) => theMenuKeyIsPressed(menu, key, () => theRowsMenuIsShut(held, true)));
  menu.addEventListener("focusout", (event) => {
    if (event.relatedTarget && !menu.contains(event.relatedTarget) && event.relatedTarget !== from) theRowsMenuIsShut(held);
  });
  sheet.appendChild(menu);
  const inside = menu.offsetParent;
  const anchor = theOffsetWithin(from, inside);
  const sheetPlace = theOffsetWithin(sheet, inside);
  const { left, top } = theRowMenuPlace(
    { ...anchor, bottom: anchor.top + from.offsetHeight },
    { width: menu.offsetWidth, height: menu.offsetHeight },
    { ...sheetPlace, right: sheetPlace.left + sheet.offsetWidth, bottom: sheetPlace.top + sheet.offsetHeight },
  );
  menu.style.setProperty("--ck-menu-x", `${left}px`);
  menu.style.setProperty("--ck-menu-y", `${top}px`);
  const resized = () => theRowsMenuIsShut(held, true);
  held.rowMenu = { from, menu, away, scrolled, resized };
  window.addEventListener("resize", resized);
  document.addEventListener("pointerdown", away, true);
  document.addEventListener("scroll", scrolled, true);
  from.setAttribute("aria-expanded", "true");
  theFocusMovesTo(menu.querySelector("button:not(:disabled)") || menu, { preventScroll: true });
}

/// **Where `element` stands inside `container`**, from offsets and scrolls
/// alone: each offset is read from the padding edge of the box it is measured
/// in, so the borders between are added, and every scrolled box between takes
/// its scroll off.
function theOffsetWithin(element, container) {
  let left = 0;
  let top = 0;
  for (let at = element; at && at !== container; at = at.offsetParent) {
    left += at.offsetLeft;
    top += at.offsetTop;
    const next = at.offsetParent;
    if (next && next !== container) {
      left += next.clientLeft;
      top += next.clientTop;
    }
  }
  for (let at = element.parentElement; at && at !== container; at = at.parentElement) {
    left -= at.scrollLeft;
    top -= at.scrollTop;
  }
  return { left, top };
}

function theRowsMenuIsShut(held, restore = false) {
  const open = held.rowMenu;
  if (!open) return;
  held.rowMenu = null;
  open.menu.remove();
  open.from.setAttribute("aria-expanded", "false");
  document.removeEventListener("pointerdown", open.away, true);
  document.removeEventListener("scroll", open.scrolled, true);
  window.removeEventListener("resize", open.resized);
  if (restore) theFocusMovesTo(open.from, { preventScroll: true });
}

// ── Along the bottom ────────────────────────────────────────────────────────

/// **Only the button along the bottom**, naming the number of files and their
/// size — `§ Along the bottom`, since the dependency check's fresh look. The
/// figures are the summary sentence's, at the top.
function theFoot(server, said) {
  const foot = said.the_foot;
  const bar = document.createElement("div");
  bar.className = "cfoot";
  const grow = document.createElement("span");
  grow.className = "grow";
  bar.appendChild(grow);
  const upload = document.createElement("button");
  upload.type = "button";
  upload.className = "btn";
  upload.dataset.box = "upload";
  upload.disabled = foot.upload_is_unavailable;
  // **Why it waits, on hover** — `Dependency Upload & Remap` A9i: a check runs.
  if (foot.why_it_waits) upload.title = foot.why_it_waits;
  saidInto(upload, foot.upload, { valueTag: "span" });
  // **The upload is this panel's act and it runs in Transfers** —
  // `Design/Dependency Upload & Remap`: *"its uploads run in Transfers"*. The
  // panel holds the rows and the file's exact bytes, so the act is taken here
  // (step 10c's dependency wave piece 6). **The press leaves the user here**:
  // the strip, the summary and the rows say it runs (2026-11-11, the four
  // questions, scout 1.9; the drawing's `data-go="t"` went with it).
  upload.addEventListener("click", () => theActIsTaken(server, "upload"));
  bar.appendChild(upload);
  return bar;
}

// ── The two boxes over the panel ────────────────────────────────────────────

/// **Replace or stop, and never the browser's four** — and the live-job line is
/// the browser's own composition, handed over whole.
function theOverwriteIsDrawn(server, said, held) {
  const sheet = held.body.parentElement;
  if (!sheet) return;
  const asked = said.the_overwrite;
  const box = document.createElement("div");
  box.className = "modal top";
  box.setAttribute("role", "dialog");
  box.dataset.box = "overwrite";
  const inner = document.createElement("div");
  inner.className = "mbox";

  const title = document.createElement("h3");
  title.textContent = asked.title;
  inner.appendChild(title);
  const read = document.createElement("p");
  read.className = "msub";
  asked.what_was_read.forEach((sentence, at) => {
    if (at > 0) read.appendChild(document.createTextNode(" "));
    read.appendChild(document.createTextNode(sentence));
  });
  inner.appendChild(read);
  const location = document.createElement("div");
  location.className = "clist mono";
  // The location a replace would write over, in the order its bytes run (X9,
  // `web/the-value-drawn.js`).
  theValueIsDrawnInto(location, asked.location);
  inner.appendChild(location);

  if (asked.live_jobs) {
    const warn = document.createElement("p");
    warn.className = "mwarn hard";
    saidInto(warn, asked.live_jobs.said);
    for (const sentence of [
      asked.live_jobs.only_the_blend_and_its_folder,
      asked.live_jobs.a_render_may_finish_anyway,
    ]) {
      if (!sentence) continue;
      warn.appendChild(document.createTextNode(" "));
      warn.appendChild(document.createTextNode(sentence));
    }
    inner.appendChild(warn);
  }
  if (asked.the_folder) {
    const folder = document.createElement("p");
    folder.className = "msub";
    saidInto(folder, asked.the_folder, { firstIsBold: true, valueTag: "span" });
    inner.appendChild(folder);
  }
  if (asked.may_not_fit) {
    const fit = document.createElement("p");
    fit.className = "mwarn";
    const lead = document.createElement("b");
    lead.textContent = asked.may_not_fit.sentence;
    fit.appendChild(lead);
    fit.appendChild(document.createTextNode(" "));
    saidInto(fit, asked.may_not_fit.sizes, { valueTag: "span", valueClass: "mono" });
    inner.appendChild(fit);
  }
  if (held.answer) inner.appendChild(theAnswer(held.answer));

  const row = document.createElement("div");
  row.className = "mrow";
  const grow = document.createElement("span");
  grow.className = "grow";
  row.appendChild(grow);
  const stop = document.createElement("button");
  stop.type = "button";
  stop.className = "btn quiet";
  stop.dataset.box = "stop-the-overwrite";
  stop.textContent = asked.stop;
  stop.addEventListener("click", () => theActIsTaken(server, "stop-the-overwrite"));
  row.appendChild(stop);
  const replace = document.createElement("button");
  replace.type = "button";
  replace.className = "btn";
  replace.dataset.box = "replace";
  replace.textContent = asked.replace;
  replace.addEventListener("click", () => theActIsTaken(server, "replace"));
  row.appendChild(replace);
  inner.appendChild(row);

  box.appendChild(inner);
  box.addEventListener("keydown", (press) => {
    if (press.key !== "Escape") return;
    press.preventDefault();
    theActIsTaken(server, "stop-the-overwrite");
  });
  sheet.appendChild(box);
  held.boxes.push(box);
  if (!held.body.contains(document.activeElement)) theFocusMovesTo(stop);
}

/// **The pre-flight *may not fit* warning** (`Dependency Upload & Remap` A9j):
/// shown before any byte moves when the upload's total is known and larger than
/// free space at the assets area.
function theMayNotFitIsDrawn(server, said, held) {
  const sheet = held.body.parentElement;
  if (!sheet) return;
  const asked = said.the_may_not_fit;
  const box = document.createElement("div");
  box.className = "modal top";
  box.setAttribute("role", "dialog");
  box.dataset.box = "may-not-fit";
  const inner = document.createElement("div");
  inner.className = "mbox";

  const title = document.createElement("h3");
  title.textContent = asked.headline;
  inner.appendChild(title);
  const sizes = document.createElement("p");
  sizes.className = "msub";
  saidInto(sizes, asked.sizes, { valueTag: "span", valueClass: "mono" });
  inner.appendChild(sizes);
  if (held.answer) inner.appendChild(theAnswer(held.answer));

  const row = document.createElement("div");
  row.className = "mrow";
  const grow = document.createElement("span");
  grow.className = "grow";
  row.appendChild(grow);
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = "btn quiet";
  cancel.dataset.box = "cancel-may-not-fit";
  cancel.textContent = asked.cancel;
  cancel.addEventListener("click", () => theActIsTaken(server, "cancel-may-not-fit"));
  row.appendChild(cancel);
  const proceed = document.createElement("button");
  proceed.type = "button";
  proceed.className = "btn";
  proceed.dataset.box = "upload-anyway";
  proceed.textContent = asked.upload_anyway;
  proceed.addEventListener("click", () => theActIsTaken(server, "upload-anyway"));
  row.appendChild(proceed);
  inner.appendChild(row);

  box.appendChild(inner);
  box.addEventListener("keydown", (press) => {
    if (press.key !== "Escape") return;
    press.preventDefault();
    theActIsTaken(server, "cancel-may-not-fit");
  });
  sheet.appendChild(box);
  held.boxes.push(box);
  if (!held.body.contains(document.activeElement)) theFocusMovesTo(cancel);
}

/// **Adding a search folder without leaving the check.** The list, its order
/// and what the order decides are Settings' and are not copied here.
function theFolderBoxIsDrawn(server, said, held) {
  const sheet = held.body.parentElement;
  if (!sheet) return;
  for (const box of held.boxes.filter((one) => one.dataset.box === "search-folders-box")) {
    box.remove();
  }
  const asked = said.the_folder_box;
  const box = document.createElement("div");
  box.className = "modal top";
  box.setAttribute("role", "dialog");
  box.dataset.box = "search-folders-box";
  const inner = document.createElement("div");
  inner.className = "mbox";

  const title = document.createElement("h3");
  title.textContent = asked.title;
  inner.appendChild(title);
  // **Settings' folders first, full paths, one line each, in Settings' order,
  // to read and not to edit**, with *Change them in Settings* opening Settings'
  // own list — the Creator's note 7 on the test copy. Each path reads in the
  // order its bytes run (`Desktop app and delivery` X9).
  if (asked.the_folders.length) {
    const heading = document.createElement("p");
    heading.className = "msub";
    heading.textContent = asked.your_search_folders;
    inner.appendChild(heading);
    const list = document.createElement("div");
    list.className = "clist mono";
    list.dataset.box = "the-search-folders";
    for (const folder of asked.the_folders) {
      const line = document.createElement("div");
      theValueIsDrawnInto(line, folder);
      list.appendChild(line);
    }
    inner.appendChild(list);
    const changeRow = document.createElement("div");
    changeRow.className = "mrow";
    const change = document.createElement("button");
    change.type = "button";
    change.className = "lnkb";
    change.dataset.box = "change-them-in-settings";
    change.textContent = asked.change_them_in_settings;
    change.addEventListener("click", () => {
      close();
      theSettingsSectionIsOpened(SEARCH_FOLDERS_SECTION);
    });
    changeRow.appendChild(change);
    inner.appendChild(changeRow);
  }
  const chooseRow = document.createElement("div");
  chooseRow.className = "mrow";
  const choose = document.createElement("button");
  choose.type = "button";
  choose.className = "mini";
  choose.dataset.box = "choose-a-search-folder";
  choose.textContent = asked.choose_a_folder;
  choose.addEventListener("click", () => theActIsTaken(server, "choose-a-search-folder"));
  chooseRow.appendChild(choose);
  // **The folder chosen and not yet added**, drawn in the order its bytes run
  // (`Desktop app and delivery` X9, `web/the-value-drawn.js`).
  if (asked.chosen) {
    const chosen = document.createElement("span");
    chosen.className = "mono";
    theValueIsDrawnInto(chosen, asked.chosen);
    chooseRow.appendChild(chosen);
  }
  inner.appendChild(chooseRow);
  for (const words of asked.what_adding_does) {
    const line = document.createElement("p");
    line.className = "msub";
    saidInto(line, words);
    inner.appendChild(line);
  }
  if (held.answer) inner.appendChild(theAnswer(held.answer));

  const close = () => {
    held.folderBoxOpen = false;
    box.remove();
    held.boxes = held.boxes.filter((one) => one !== box);
    const opener = held.body.querySelector('[data-box="search-folders"]');
    if (opener) theFocusMovesTo(opener);
  };
  const row = document.createElement("div");
  row.className = "mrow";
  const grow = document.createElement("span");
  grow.className = "grow";
  row.appendChild(grow);
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = "btn quiet";
  cancel.dataset.box = "cancel-the-folder";
  cancel.textContent = asked.cancel;
  cancel.addEventListener("click", close);
  row.appendChild(cancel);
  const add = document.createElement("button");
  add.type = "button";
  add.className = "btn";
  add.dataset.box = "add-a-search-folder";
  add.textContent = asked.add;
  // **Add closes the box, and the panel then says once what it did** —
  // `Design/Dependency Upload & Remap § The search folders on this panel`.
  // Until the Creator's note 5 on 0.1.8 the box was drawn again, empty, with
  // nothing said. **It waits for a folder to be chosen.**
  add.disabled = !asked.chosen;
  add.addEventListener("click", () => {
    close();
    theActIsTaken(server, "add-a-search-folder");
  });
  row.appendChild(add);
  inner.appendChild(row);

  box.appendChild(inner);
  box.addEventListener("keydown", (press) => {
    if (press.key !== "Escape") return;
    press.preventDefault();
    close();
  });
  sheet.appendChild(box);
  held.boxes.push(box);
  if (!box.contains(document.activeElement)) theFocusMovesTo(choose);
}

// ════════════════════════════════════════════════════════════════════════════
// The small pieces every part uses
// ════════════════════════════════════════════════════════════════════════════

// **What stands between a figure and the words after it, where the application
// marks them bound** — U+00A0, so *24 GB* or *2 jobs* never parts across two
// lines. `Design/Whole app § Typography`; the character's one home is
// `src/typography.rs` (`BETWEEN_A_FIGURE_AND_ITS_UNIT`), and this page writes
// it only where the mark says, never by reading which word is a unit.
const BETWEEN_A_FIGURE_AND_ITS_UNIT = "\u00A0";

/// **Draw a sentence as the pieces the application composed** — words, or a
/// value, never both — and join nothing. Whether a piece follows the one before
/// it with nothing between them is the sentence's own fact, and it arrives with
/// the piece.
function saidInto(holder, words, options) {
  if (!words || !words.pieces) return holder;
  const valueTag = (options && options.valueTag) || "b";
  const valueClass = options && options.valueClass;
  let boldStillOwed = Boolean(options && options.firstIsBold);
  // **The last words bold** — the folders line where the folders changed.
  let lastWords = -1;
  if (options && options.lastIsBold) {
    words.pieces.forEach((piece, at) => {
      if (piece.value === null || piece.value === undefined) lastWords = at;
    });
  }
  // **The full path behind each of the first values**, shown on hover.
  const fullPaths = (options && options.fullPaths) || [];
  let values = 0;
  let first = true;
  words.pieces.forEach((piece, at) => {
    const isAValue = piece.value !== null && piece.value !== undefined;
    let node;
    // **A moment arrives as seconds and is rendered here**, on the 24-hour
    // clock, as a server's *last seen* is — *Checked 14:02.* (`Dependency
    // Upload & Remap` G17c). It is no folder, so it takes no full path.
    if (isAValue && piece.moment) {
      node = document.createElement("span");
      node.textContent = theMomentOnTheClock(piece.value);
    } else if (isAValue) {
      const fullPath = fullPaths[values];
      values += 1;
      // **A name standing for a path is plain, with the path on hover** —
      // or, where the line opens its folders, **a link drawn as the page's
      // other links** (`a.ckfl`, as the drawing writes the folders line).
      const opened = fullPath && options && options.folderOpened;
      node = document.createElement(opened ? "a" : fullPath ? "span" : valueTag);
      if (opened) {
        const at = values - 1;
        node.href = "#";
        node.className = "ckfl";
        node.addEventListener("click", (event) => {
          event.preventDefault();
          opened(at);
        });
      }
      if (fullPath) node.title = fullPath;
      else if (valueClass) node.classList.add(valueClass);
      if (options && options.eachValue) options.eachValue(node);
      // **Every value reads in the order its bytes run** — a path Smoozy
      // found, a folder, a name — `Desktop app and delivery` X9, drawn by
      // `web/the-value-drawn.js`.
      theValueIsDrawnInto(node, piece.value);
    } else {
      node = document.createElement(boldStillOwed || at === lastWords ? "b" : "span");
      boldStillOwed = false;
      node.textContent = piece.said || "";
    }
    if (!first && !piece.joins) {
      holder.appendChild(document.createTextNode(piece.binds ? BETWEEN_A_FIGURE_AND_ITS_UNIT : " "));
    }
    first = false;
    holder.appendChild(node);
  });
  return holder;
}

/// **A moment, as a server's *last seen* reads it** — the time today, the day
/// and the time before that, on the 24-hour clock whatever the computer's own
/// style (`Design/Whole app § Words`, the Creator's note 5 on the test copy of
/// 2026-11-12). The same rule as `web/servers.js`' own; this page imports
/// nothing from that one.
function theMomentOnTheClock(seconds) {
  const at = new Date(Number(seconds) * 1000);
  if (Number.isNaN(at.getTime())) return "";
  const now = new Date();
  const sameDay =
    at.getFullYear() === now.getFullYear() && at.getMonth() === now.getMonth() && at.getDate() === now.getDate();
  if (sameDay) return at.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
  return at.toLocaleString([], { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
}

/// **The file's name in the title is a link into Files** — `Design/Whole app §
/// Panels over a server`, added 2026-10-12 (the Creator's ninth notes, note
/// 5), and the drawing's `.golink` inside the `h2`, hover *Show in Files*.
/// Pressing it collapses the panel as its chevron does and shows Files on the
/// file's folder with the file chosen. **The folder and the name are the
/// application's**, sent with the panel; this page composes no path. Render
/// Settings' title does the same.
function theNameShowsTheFileInFiles(server, link, where) {
  link.type = "button";
  link.className = "golink";
  link.title = where.hover;
  link.addEventListener("click", () => theFileIsShownInFiles(server, where));
}

function theFileIsShownInFiles(server, where) {
  thePanelCollapsesAsItsChevronDoes(server);
  theBrowserIsOpenedAt(server, where.folder, where.name);
  theCurrentTabIs(FILES);
}

/// **The small button the failure shapes carry** (`mini`), for *Check again*
/// on the folders line.
function aSmallButton(label, box, pressed) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "mini";
  button.dataset.box = box;
  button.textContent = label;
  button.addEventListener("click", pressed);
  return button;
}

/// **A control that starts a check, unavailable while one cannot start, and
/// why on hover** — `Design/Whole app § While other work runs` (the Creator's
/// notes on the test copy, second round, note 17).
function theCheckWaits(button, said) {
  if (!said.why_a_check_waits) return;
  button.disabled = true;
  button.title = said.why_a_check_waits;
}

/// **The small button, held to the height of the line it sits in** — the
/// check's *Stop* (the Creator's notes on the test copy, second round, note 13).
function anInlineButton(label, box, pressed) {
  const button = aSmallButton(label, box, pressed);
  button.classList.add("inl");
  return button;
}

function aLink(label, box, pressed) {
  const link = document.createElement("button");
  link.type = "button";
  link.className = "lnk";
  link.dataset.box = box;
  link.textContent = label;
  link.addEventListener("click", pressed);
  return link;
}

function aRowControl(server, said, control, at) {
  const button = document.createElement("button");
  button.type = "button";
  button.dataset.box = `${control.act}-${at}`;
  button.textContent = control.label;
  button.disabled = Boolean(control.unavailable);
  button.addEventListener("click", () => theControlIsPressed(server, said, control.act, at));
  return button;
}
