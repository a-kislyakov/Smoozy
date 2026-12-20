// **Keys, on the page** — the list in the rail, and the same list opened from a
// server dialog to pick a key. The application half is `src/surface/keys.rs`,
// whose head carries the whole account of the piece.
//
// **Read the head of `smoozy.js` and the mounting contract at the head of
// `the-rail.js` first.** This module keeps every part of both: it registers one
// place, it makes its own elements inside the host it is given, it adds nothing
// to `index.html`, and it draws only what an event handed it.
//
// ## What is drawn, and where each part goes
//
// - **The screen** — the head, the one line above the list, the list, and the
//   foot — goes inside the host the shell gives this module. It is built once
//   and kept, which is the contract's own answer: a scroll position and a
//   half-open dialog survive going away and coming back for nothing.
// - **Every box of this screen's own** — the New key dialog, the refusals, the
//   statement, and the box that takes a key away — is appended to the host too.
//   The drawing's `.modal` is `position: absolute; inset: 0`, so each covers the
//   main pane and leaves the rail, which is exactly where the mockup draws them.
// - **The passphrase box is not this screen's and is not in the host.** Design:
//   *"the box is the connection's, not this screen's"*, and the drawing puts it
//   over the server list. It is appended to `.main` instead, because a box
//   inside this screen's host would go away with the screen — and the connect
//   that raises it is one the user started from somewhere else.
//
// ## Four things this file must never do
//
// - **Never write a word of prose into this file.** A6 and X1: the typography
//   point is the only way prose reaches a screen, and the enforcement is
//   structural on both sides. Every word below arrived on the event.
// - **Never join a value into a sentence.** X7. A key's name is the user's own
//   comment, a fingerprint is what they copy, a path is a path and a server's
//   name is a server's name — each arrives as its own node beside the words.
// - **Never build a failure shape of its own.** The mockup draws that shape
//   eleven times in five class prefixes and two of them are on this screen —
//   `.ky-why` on a row and `.rdfail` in a box. **`theFailureShape` is the one
//   shape** and both are drawn with it.
// - **Never copy the mockup's markup.** That file carries 88 inline `style=`
//   attributes and four uses of `innerHTML`, every one inert under this
//   application's content policy. H32: values are content, never markup. H33:
//   no inline style; the rules are in `keys.css`.
//
// **P9 and P10: nothing here polls and nothing here ticks.** The list is asked
// for when the user arrives and after an act, and at no other moment.

import { anAllServersSection, theHalvesAreDrawnInto, theRowMenuPlace, thePlusMenuPlace } from "./the-sections.js";
import { whenTold } from "./event-route.js";
import { theFailureShape, EXPANDED } from "./the-failure-shape.js";
import { theMarkOnAControl, theMarkComesOffAControl } from "./the-underway-shape.js";
import { theValueIsDrawnInto } from "./the-value-drawn.js";
import { theFocusMovesTo } from "./the-focus-moves.js";

const shell = window.__TAURI__;

// These event names are declared beside the service that posts them in
// `src/surface/keys.rs`.
const THE_KEYS_SCREEN = "keys:the-screen";
const A_KEYS_VERDICT = "keys:a-verdict";
const THE_KEY_LIST_IS_READY = "keys:the-list-is-ready";
const AN_ANSWER = "keys:an-answer";
const THE_PASSPHRASE_ASK = "keys:the-passphrase-ask";

// ── What this module holds ──────────────────────────────────────────────────

// Each visible key list owns its read and rows (`Keys` U10b).
let currentView = null;
let screen = null;
let nextAsk = 0;
let nextBox = 0;
// **The picking mode's own two values**, run-held and gone with the run: what
// the caller handed over, and what to call when the user picks or cancels.
let picking = null;
let makingForServer = null;
// identity → a sentence about the last act on that row, until the next act.
const rowNotes = new Map();

// ── The one contract a server dialog uses ───────────────────────────────────

/// **`Keys` U11 to `Keys` U13.** Keep the picker over the caller (K15a). The callback belongs
/// to this opening and carries either the chosen key pair or a cancel.
export function aServerDialogPicksAKey(context, whenItEnds, caller) {
  const parent = caller?.closest(".modal")?.parentElement || document.querySelector(".main");
  if (!parent || picking || makingForServer) return;
  const { root, box, heading } = aBox();
  box.classList.add("ky-picker");
  box.addEventListener("keydown", (press) => {
    if (press.defaultPrevented || press.isComposing || press.shiftKey || press.altKey || press.ctrlKey || press.metaKey) return;
    if (press.key === "Escape") {
      press.preventDefault();
      cancelSshKeyPicker();
    }
  });
  const view = theScreenIsBuilt(box, false, heading, root);
  picking = { context: context || {}, whenItEnds, view, root };
  parent.appendChild(root);
  screen = view;
  theBoxIsOpened({ root });
  theApplicationIsAsked();
}

// `Keys` U13a. The draft's New key control opens only a creation box.
export function aServerDialogMakesAKey(caller, whenItEnds) {
  const parent = caller.closest(".modal")?.parentElement;
  if (!parent || picking || makingForServer) return;
  const newKey = theNewKeyBox();
  const view = { boxes: { newKey } };
  makingForServer = { view, whenItEnds, root: newKey.root };
  parent.appendChild(newKey.root);
  screen = view;
  theNewKeyDialogIsOpened();
}

/// **The caller was closed or the user went elsewhere.** `Keys` U13 gives the
/// picker and direct creation one ending each, even with a child open.
export function cancelSshKeyPicker() {
  if (picking) thePickEnds(null);
  if (makingForServer) theServerMakeEnds(null);
}

export function theScreenIsPickingAKey() {
  return picking !== null;
}

document.addEventListener("smoozy:place-changed", cancelSshKeyPicker);

// ── The screen ──────────────────────────────────────────────────────────────

export function mountSshKeysSection(host) {
  const view = theScreenIsBuilt(host, true);
  return {
    itIsCurrentNow() { theViewIsOpened(view); },
    itIsPutAway() { theViewIsClosed(view); },
    reveal(key, refresh) {
      if (currentView !== view) return;
      if (!key && view.heading.textContent) {
        revealSshKey(view);
        return;
      }
      if (refresh && key) theApplicationIsAsked(view);
      view.reveal = { ask: view.ask, key };
    },
  };
}

// ── The **+** menu of SSH keys ──────────────────────────────────────────────
//
// **Sketch 8 of 2026-12-06: *New key…* and *Add existing key…*, the app's
// normal menu look** — the drawing's `.ctx`, opened under the **+**. Arrows
// move, Return chooses, Escape or a press elsewhere closes and hands the focus
// back to the **+**.

function theKeyMenuIsOpened(view, plus) {
  if (!view) return;
  if (view.menu) {
    theKeyMenuIsClosed(view, true);
    return;
  }
  const panel = document.createElement("div");
  panel.className = "ctx svctx ky-plusmenu";
  panel.setAttribute("role", "menu");
  for (const item of [view.make, view.choose]) {
    item.setAttribute("role", "menuitem");
    item.tabIndex = -1;
    panel.appendChild(item);
  }
  document.body.appendChild(panel);
  // **Under the +, or over it where only that fits** (UI review of
  // 2026-12-17, D-1: near the window's foot it opened over its own +).
  const { left, top } = thePlusMenuPlace(plus.getBoundingClientRect(), panel.getBoundingClientRect());
  panel.style.setProperty("--svctx-x", `${left}px`);
  panel.style.setProperty("--svctx-y", `${top}px`);
  const away = (press) => {
    if (panel.contains(press.target) || plus.contains(press.target)) return;
    theKeyMenuIsClosed(view, false);
  };
  const keys = (press) => {
    const items = Array.from(panel.querySelectorAll('[role="menuitem"]')).filter((one) => !one.disabled);
    if (press.key === "Escape" || press.key === "Tab") {
      press.preventDefault();
      press.stopPropagation();
      theKeyMenuIsClosed(view, true);
    } else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(press.key)) {
      press.preventDefault();
      press.stopPropagation();
      if (!items.length) return;
      const at = items.indexOf(document.activeElement);
      const next = press.key === "Home" ? 0 : press.key === "End" ? items.length - 1
        : (at + (press.key === "ArrowUp" ? -1 : 1) + items.length) % items.length;
      theFocusMovesTo(items[next]);
    }
  };
  view.menu = { panel, plus, away, keys };
  plus.setAttribute("aria-expanded", "true");
  document.addEventListener("mousedown", away, true);
  document.addEventListener("keydown", keys, true);
  const first = Array.from(panel.querySelectorAll('[role="menuitem"]')).find((one) => !one.disabled);
  theFocusMovesTo(first || panel);
}

function theKeyMenuIsClosed(view, giveTheFocusBack = false) {
  const menu = view?.menu;
  if (!menu) return;
  view.menu = null;
  document.removeEventListener("mousedown", menu.away, true);
  document.removeEventListener("keydown", menu.keys, true);
  menu.plus.setAttribute("aria-expanded", "false");
  menu.panel.remove();
  if (giveTheFocusBack) theFocusMovesTo(menu.plus);
}

function theViewIsOpened(view) {
  if (!view) return;
  currentView = view;
  if (!picking && !makingForServer) screen = view;
  view.rows.clear();
  view.list.replaceChildren();
  theApplicationIsAsked(view);
}

function theViewIsClosed(view) {
  if (!view || currentView !== view) return;
  theKeyMenuIsClosed(view);
  theViewDraws(view, theBoxesAreShut);
  currentView = null;
  if (!picking && !makingForServer) screen = null;
  view.rows.clear();
  view.ask = null;
  view.reveal = null;
}

// A delivery may belong to the grid below the picker. Drawing is synchronous;
// restore the current interaction's view before any user action can run.
function theViewDraws(view, draw) {
  const active = screen;
  screen = view;
  try {
    draw();
  } finally {
    screen = active;
  }
}

function theApplicationIsAsked(view = screen) {
  if (!view) return;
  view.ask = String(++nextAsk);
  view.reveal = null;
  const isPicking = picking?.view === view;
  shell.core.invoke("the_keys_screen", {
    ask: view.ask,
    picking: isPicking,
    pickingFor: isPicking ? theCallerNames(picking.context) : null,
  });
}

function theViewsAreAsked() {
  if (currentView) theApplicationIsAsked(currentView);
  if (picking) theApplicationIsAsked(picking.view);
}

function theViewFor(ask) {
  if (!ask) return null;
  if (picking?.view.ask === ask) return picking.view;
  return currentView?.ask === ask ? currentView : null;
}

// **An indexed field's name on the event.** The application writes `row0Name`,
// `usedBy1Badge`, `file2`; this is the other end of that, and it is a function
// rather than a template literal written where the value is used — a literal
// standing in the same statement as a `textContent` is exactly the shape the
// page-wide prose sweep catches, and it should catch it.
function field(...parts) {
  return parts.join("");
}

// **The name the caller hands over, or nothing.** `Keys` U11's own shape: what
// exists, and nothing where there is none. The application composes the same
// answer for the ask it raises; this is the picking side of it.
function theCallerNames(context) {
  const label = (context.label || "").trim();
  if (label) return label;
  const username = (context.username || "").trim();
  const host = (context.host || "").trim();
  return username && host ? `${username}@${host}` : null;
}

function theScreenIsBuilt(host, embedded = false, pickerHeading = null, boxesHost = host) {
  const rows = new Map();
  // **On All servers the SSH keys section takes the shared heading** — a fold
  // arrow, the name and a square **+** whose small menu holds *New key…* and
  // *Add existing key…* (`Design/Keys § The SSH keys section, 2026-12-06`).
  // **The picker keeps its own head**: its title, *for user@host* under it in
  // the grey, and the two acts as quiet controls beside the title.
  let section = null;
  let menuView = null;
  if (embedded) {
    section = anAllServersSection("keys", () => theKeyMenuIsOpened(menuView, section.plus), host);
  }
  const head = embedded ? section.head : document.createElement("div");
  if (!embedded) head.className = pickerHeading ? "ky-pickhead" : "svhead";
  const heading = pickerHeading || (embedded ? section.name : document.createElement("h2"));
  if (embedded) {
    heading.id = "ssh-keys-heading";
    heading.tabIndex = -1;
    host.setAttribute("aria-labelledby", heading.id);
  }
  const pickLine = document.createElement("span");
  pickLine.className = "qsub";
  pickLine.hidden = true;
  const pickWords = document.createElement("span");
  const pickName = document.createElement("b");
  pickLine.appendChild(pickWords);
  pickLine.appendChild(document.createTextNode(" "));
  pickLine.appendChild(pickName);
  const grow = document.createElement("span");
  grow.className = "grow";
  const choose = document.createElement("button");
  choose.type = "button";
  choose.className = embedded ? "" : pickerHeading ? "lnkb" : "mini";
  choose.addEventListener("click", () => {
    theKeyMenuIsClosed(menuView);
    screen.pointRequest = String(++nextAsk);
    shell.core.invoke("a_key_is_pointed_at", {
      offer: "a-first-point", row: null, request: screen.pointRequest,
    });
  });
  const make = document.createElement("button");
  make.type = "button";
  make.className = embedded ? "" : pickerHeading ? "lnkb" : "btn";
  make.addEventListener("click", () => {
    theKeyMenuIsClosed(menuView);
    theNewKeyDialogIsOpened();
  });
  if (!embedded) {
    if (!pickerHeading) head.appendChild(heading);
    if (pickerHeading) {
      // The title and the line under it stand together; the acts sit beside.
      const titled = document.createElement("div");
      titled.className = "ky-titled";
      titled.appendChild(pickerHeading);
      titled.appendChild(pickLine);
      head.appendChild(titled);
    } else {
      head.appendChild(pickLine);
    }
    head.appendChild(grow);
    head.appendChild(choose);
    head.appendChild(make);
  }

  // **`Keys` U6a and G6: one line above the list, never a message per key.**
  const noTools = document.createElement("div");
  noTools.className = "ky-notool";
  noTools.hidden = true;
  const noToolsLead = document.createElement("b");
  const noToolsUntil = document.createElement("span");
  noTools.appendChild(noToolsLead);
  noTools.appendChild(document.createTextNode(" "));
  noTools.appendChild(noToolsUntil);

  const list = document.createElement("div");
  list.className = embedded ? "ky-list ky-lines" : "ky-list";

  const foot = document.createElement("div");
  foot.className = "svfoot";
  const footWords = document.createElement("span");
  foot.appendChild(footWords);

  const cancelFoot = document.createElement("div");
  cancelFoot.className = "svfoot";
  cancelFoot.hidden = !pickerHeading;
  const cancelGrow = document.createElement("span");
  cancelGrow.className = "grow";
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = pickerHeading ? "btn quiet" : "mini";
  cancel.addEventListener("click", () => {
    thePickEnds(null);
  });
  cancelFoot.appendChild(cancelGrow);
  cancelFoot.appendChild(cancel);

  // **`Design/Keys § Keyboard shortcuts`: *"Return chooses the key where this
  // screen was opened to pick one, and does nothing otherwise. The delete key
  // deletes or removes, whichever the chosen row offers, asking exactly as the
  // control does."*** The chosen row is the one the keyboard is on. Return on a
  // control inside a row is that control's own press, so it is left alone; a
  // key pressed inside one of this screen's boxes is the box's.
  host.addEventListener("keydown", (press) => {
    if (press.defaultPrevented) return;
    if (pickerHeading && press.key === "Enter") {
      if (press.isComposing || press.shiftKey || press.altKey || press.ctrlKey || press.metaKey) return;
      const button = press.target.closest?.("button");
      if (button && !button.disabled) {
        press.preventDefault();
        button.click();
        return;
      }
      if (press.target === host) {
        press.preventDefault();
        return;
      }
    }
    const row = press.target.closest && press.target.closest(".ky-row");
    if (!row) return;
    const drawn = rows.get(row.dataset.row);
    if (!drawn) return;
    if (press.key === "Enter" && press.target === row) {
      press.preventDefault();
      if (drawn.isPicking && !drawn.choose.hidden) drawn.choose.click();
      return;
    }
    if (!pickerHeading && (press.key === "Delete" || press.key === "Backspace")) {
      press.preventDefault();
      drawn.away.click();
    }
  });

  const body = embedded ? section.body : host;
  if (!embedded) host.appendChild(head);
  body.appendChild(noTools);
  body.appendChild(list);
  body.appendChild(foot);
  if (pickerHeading) {
    // **The picker's own box parts**: the rows between two rules, and the
    // footer band reaching the box's edges.
    cancelFoot.className = "ky-pickfoot";
  }
  body.appendChild(cancelFoot);

  menuView = {
    host,
    embedded,
    picker: Boolean(pickerHeading),
    rows,
    heading,
    pickLine,
    pickWords,
    pickName,
    choose,
    make,
    noTools,
    noToolsLead,
    noToolsUntil,
    list,
    foot,
    footWords,
    cancelFoot,
    cancel,
    section,
    menu: null,
    boxes: theBoxesAreBuilt(boxesHost, embedded),
  };
  return menuView;
}

// ── The list ────────────────────────────────────────────────────────────────

whenTold(THE_KEYS_SCREEN, (delivery) => {
  const view = theViewFor(delivery.said.ask);
  if (view) theViewDraws(view, () => theScreenIsDrawn(delivery.said));
});

// `Servers` P16c. The first list can precede discovery of a key that returned
// at a new path. Resolve the recovery target once this request's list is ready.
whenTold(THE_KEY_LIST_IS_READY, ({ said }) => {
  const view = theViewFor(said.ask);
  const reveal = view?.reveal;
  if (!reveal || reveal.ask !== said.ask) return;
  view.reveal = null;
  if (!picking && view === currentView) revealSshKey(view, reveal.key);
});

function revealSshKey(view, key) {
  // **A folded section opens to show what was asked for** (`Servers` P16c).
  view.section?.open(true);
  let target = view.section ? view.section.fold : view.heading;
  if (key) {
    const byId = view.rows.get(key.id);
    const match = byId && (!key.fingerprint || byId.fingerprint === key.fingerprint)
      ? byId
      : key.fingerprint && [...view.rows.values()].find((row) => row.fingerprint === key.fingerprint);
    if (match) target = match.root;
  }
  theFocusMovesTo(target, { preventScroll: true });
  target.scrollIntoView({ block: "nearest", inline: "nearest" });
}

function theScreenIsDrawn(said) {
  screen.heading.textContent = (screen.picker ? said.choosingAKey : said.sshKeysHeading) || "";
  screen.choose.textContent = said.chooseAKey || "";
  screen.make.textContent = said.newKey || "";
  screen.cancel.textContent = said.cancelAndGoBack || "";
  if (screen.section) {
    const plus = screen.section.plus;
    plus.title = said.addAKey || "";
    plus.setAttribute("aria-label", said.addAKey || "");
    plus.setAttribute("aria-haspopup", "menu");
    plus.setAttribute("aria-expanded", screen.menu ? "true" : "false");
  }
  // **The foot says what an act came to and then goes back to being the
  // foot.** A statement left standing under a list nobody has touched since is
  // a statement about nothing.
  screen.foot.replaceChildren(screen.footWords);
  screen.footWords.textContent = said.whatGoesToAProvider || "";

  // **`Design/Keys § Opened from a server dialog`: the same list, with a control
  // per row, and it says which server it is choosing for where anything names
  // one.**
  const isPicking = said.picking === "yes";
  screen.list.classList.toggle("picking", isPicking);
  screen.pickLine.hidden = !isPicking || (screen.picker && !said.theServerNamed);
  screen.foot.hidden = isPicking;
  screen.cancelFoot.hidden = !isPicking;
  if (isPicking) {
    // **One piece of prose either way**, composed by the application (step 10a
    // round 1, fix-here item 30). Where nothing names the server the line is
    // the act alone.
    screen.pickWords.textContent = (said.theServerNamed ? said.choosingAKeyFor : said.choosingAKey) || "";
    theValueIsDrawnInto(screen.pickName, said.theServerNamed || "");
  }

  // **`Keys` U6a: the cause is a property of the computer and is said once.**
  // *New key…* reads unavailable with this line as its reason, and no row
  // carries a verdict.
  const missing = said.theToolsAreMissing === "yes";
  screen.noTools.hidden = screen.embedded || !missing;
  screen.make.disabled = missing;
  screen.list.classList.toggle("noverdict", missing);
  if (missing) {
    screen.noToolsLead.textContent = said.theToolsAreNotInstalled || "";
    screen.noToolsUntil.textContent = said.untilTheyAre || "";
  }

  // **The list is rebuilt from the event.** `Keys` R1 makes the verdict derived
  // and never durable, so nothing of a previous draw is carried over: a stale
  // verdict beside a fresh row is exactly what `Keys` U10a's *no verdict is drawn that
  // has not been read* forbids.
  // Keep the focused action on an SSH key tile across redraws. A menu action
  // which has since closed gives focus back to its summary.
  const active = document.activeElement;
  const focused = active?.closest?.(".ky-row");
  const chosen = focused && screen.list.contains(focused) ? focused.dataset.row : null;
  const action = active?.closest?.(".ky-copy-icon") ? "copy" :
    active?.closest?.(".ky-tile-add") ? "add" : "more";
  screen.list.replaceChildren();
  const { rows } = screen;
  rows.clear();
  const many = Number(said.rowCount || 0);
  const short = theShortFingerprints(said, many);
  for (let at = 0; at < many; at += 1) {
    const row = theRowIsDrawn(said, at, isPicking, short.get(at));
    if (row) screen.list.appendChild(row.root);
  }
  // **An empty list says so** (the UI at every size, B-28), **in the shape
  // the empty Servers section takes** (`Design/Keys § The SSH keys section,
  // 2026-12-06`): *No SSH keys yet. Make one for each provider you rent
  // from.*, grey, where the names start; the **+** is there and nothing else.
  // **The empty picker centres *No SSH keys yet* with *New key…* and *Add
  // existing key…* as ordinary buttons under it**, and its head drops the two
  // quiet controls.
  if (screen.picker) {
    screen.choose.hidden = !many;
    screen.make.hidden = !many;
  }
  screen.foot.hidden = screen.foot.hidden || !many;
  if (!many) {
    const none = document.createElement("div");
    none.className = screen.picker ? "ky-none ky-pickempty" : "ky-none";
    const words = document.createElement("p");
    if (screen.picker) {
      words.textContent = said.noSshKeysYet || "";
      none.appendChild(words);
      const acts = document.createElement("div");
      acts.className = "ky-pickacts";
      for (const [label, control] of [[said.newKey, screen.make], [said.chooseAKey, screen.choose]]) {
        const one = document.createElement("button");
        one.type = "button";
        one.className = "btn quiet";
        one.textContent = label || "";
        one.disabled = control.disabled;
        one.addEventListener("click", () => control.click());
        acts.appendChild(one);
      }
      none.appendChild(acts);
    } else {
      theHalvesAreDrawnInto(words, [said.noSshKeysYetSentence, said.makeOneForEachProvider]);
      none.appendChild(words);
    }
    screen.list.appendChild(none);
  }
  if (screen.picker) theMadeKeyUseIsDrawn(screen);
  const row = rows.get(chosen);
  if (row && screen.embedded) {
    const control = row[action];
    // A copy control is only attached after its new verdict arrives.
    const available = control.isConnected && !control.hidden && !control.disabled;
    theFocusMovesTo(available ? control : row.more);
  } else if (row) {
    theFocusMovesTo(row.root);
  }
}

/// **Every key's short fingerprint** (`Design/Keys § The SSH keys section,
/// 2026-12-06`): the eight characters after the hash's name, longer only where
/// another key on the list starts the same way. The full one is in Details.
function theShortFingerprints(said, many) {
  const bare = [];
  for (let at = 0; at < many; at += 1) {
    const fingerprint = said[field("row", at, "Fingerprint")] || "";
    bare.push(fingerprint.slice(fingerprint.indexOf(":") + 1));
  }
  const short = new Map();
  bare.forEach((one, at) => {
    if (!one) return;
    let end = 8;
    while (end < one.length && bare.some((other, i) => i !== at && other.startsWith(one.slice(0, end)))) end += 1;
    short.set(at, one.slice(0, end));
  });
  return short;
}

function theRowIsDrawn(said, at, isPicking, shortFingerprint) {
  const identity = said[field("row", at, "Identity")];
  if (!identity) return null;
  const itsName = said[field("row", at, "Name")];
  const itsFingerprint = said[field("row", at, "Fingerprint")];
  const itsKind = said[field("row", at, "Kind")];
  const itHoldsAPassphrase = said[field("row", at, "PassphraseHeld")] === "yes";
  const theServersAreUnread = said[field("row", at, "ServersUnread")] === "yes";
  let clearRemembered = null;

  const root = document.createElement("div");
  root.className = "ky-row";
  if (!screen.embedded) root.tabIndex = 0;
  root.dataset.row = identity;
  if (screen.picker) root.hidden = true;

  const main = document.createElement("span");
  main.className = "ky-main";

  const name = document.createElement("span");
  name.className = "ky-name";
  // Names and paths read in the order their bytes run (X9,
  // `web/the-value-drawn.js`), here and below.
  theValueIsDrawnInto(name, itsName || "");
  name.hidden = !itsName;

  // **`Design/Keys § A row`: the fingerprint is under the name, in the
  // fixed-width face, always.** It is what tells one key from another.
  const fingerprint = document.createElement("span");
  fingerprint.className = isPicking ? "ky-fp mono" : "ky-fp mono selectable";
  fingerprint.textContent = itsFingerprint || "";
  fingerprint.hidden = !itsFingerprint;

  const where = document.createElement("span");
  where.className = "ky-where";
  theKeyPathIsDrawnInto(where, said, field("row", at, "Path"));

  main.appendChild(name);
  main.appendChild(fingerprint);
  main.appendChild(where);

  // **`Keys` W11a's line: named rather than counted.**
  const usedBy = theUsedByLine(said, at);
  if (usedBy) main.appendChild(usedBy);
  if (theServersAreUnread) {
    const unread = document.createElement("span");
    unread.className = "ky-use";
    unread.textContent = said.couldNotCheckTheSavedServers || "";
    main.appendChild(unread);
  }

  // **`Design/Keys § A remembered passphrase`: one line, only where there is
  // one, with the control that clears it.**
  if (itHoldsAPassphrase) {
    const line = document.createElement("span");
    line.className = "ky-pass";
    const words = document.createElement("span");
    words.textContent = said.aPassphraseIsRemembered || "";
    const clear = document.createElement("button");
    clear.type = "button";
    clear.className = "ky-lnk ky-asalink";
    clear.textContent = (screen.embedded ? said.clearRememberedPassphrase : said.clearIt) || "";
    clear.addEventListener("click", () => {
      rowNotes.clear();
      shell.core.invoke("a_remembered_passphrase_is_cleared", { row: identity });
    });
    line.appendChild(words);
    if (screen.embedded) clearRemembered = clear;
    else {
      line.appendChild(document.createTextNode(" · "));
      line.appendChild(clear);
    }
    main.appendChild(line);
  }

  // **What the last act on this row came to, where it did not all go** (step
  // 10a round 1, fix-here item 18).
  if (rowNotes.has(identity)) {
    const note = document.createElement("span");
    note.className = "ky-use ky-last-act";
    note.textContent = rowNotes.get(identity);
    main.appendChild(note);
  }

  // **`Keys` U10a: the one place the verdict would go carries the underway mark
  // until the reading answers.** It is the whole-app *underway on the control*
  // shape at its smallest, which is Design's own sentence — the mockup draws a
  // pulse of its own instead and that is one of the copies this application has
  // one shape in place of.
  const verdictSlot = document.createElement("span");
  verdictSlot.className = "ky-why ky-slot";
  theMarkOnAControl(verdictSlot, said.checking || "");
  main.appendChild(verdictSlot);

  const acts = document.createElement("span");
  acts.className = "ky-acts";

  const choose = document.createElement("button");
  choose.type = "button";
  choose.className = "mini choose";
  choose.textContent = said.useThisKey || "";
  choose.hidden = true;
  choose.addEventListener("click", () => {
    if (choose.hidden || screen !== picking?.view) return;
    thePickEnds({
      row: identity,
      fingerprint: itsFingerprint || null,
    });
  });

  // **The controls sit in fixed slots** — `Design/Keys § A row`. The row with no
  // copy keeps the slot and leaves it empty rather than closing it up.
  const copySlot = document.createElement("span");
  copySlot.className = "ky-copy";
  const copy = document.createElement("button");
  copy.type = "button";
  copy.className = "mini";
  copy.textContent = said.copyPublicKey || "";
  copy.addEventListener("click", () => {
    shell.core.invoke("a_public_half_is_copied", { row: identity });
  });

  // **`Keys` W2's derivation, at the draw.** *Delete* takes the files, *Remove*
  // drops the reference and leaves them where they sit, and the control is the
  // whole of the difference.
  const managed = itsKind === "managed";
  const away = document.createElement("button");
  away.type = "button";
  away.className = managed ? "mini danger ky-go" : "mini ky-go";
  away.textContent = (managed ? said.delete : said.remove) || "";
  // **Each says what it does on hover** — `Design/Keys § The two kinds`, sixth
  // notes, note 7. The words are the application's; this only puts them here.
  away.title = (managed ? said.deleteOnHover : said.removeOnHover) || "";
  away.addEventListener("click", () => {
    shell.core.invoke("what_taking_a_key_away_costs", { row: identity });
  });

  acts.appendChild(choose);
  acts.appendChild(copySlot);
  acts.appendChild(away);

  root.appendChild(main);
  root.appendChild(acts);
  if (screen.picker) {
    away.hidden = true;
    where.hidden = true;
  }

  const drawn = {
    root,
    main,
    acts,
    choose,
    copySlot,
    copy,
    away,
    verdictSlot,
    isPicking,
    said,
    at,
  };
  if (screen.embedded || screen.picker) {
    theKeyLineIsDrawn(drawn, itsName, shortFingerprint, clearRemembered, itsFingerprint);
  }
  screen.rows.set(identity, drawn);
  return drawn;
}

/// **One key, one line, on the server list's grid** (`Design/Keys § The SSH
/// keys section, 2026-12-06`): a small key mark and the name | how many
/// servers use it | the short fingerprint with the copy icon after it | **Add
/// server**, the connect toggle's width | ⋯. A verdict or a failure goes under
/// the line, which grows to hold it. **In the picker** the same line ends in
/// **Use** and has no copy and no ⋯.
function theKeyLineIsDrawn(row, name, shortFingerprint, clearRemembered, fingerprint) {
  const { root, copy, copySlot, away, said, at } = row;
  const picking = screen.picker;
  root.classList.add("ky-line");

  // The name, or the key's path where it has none.
  const label = document.createElement("span");
  label.className = "ky-namecell";
  label.id = `ssh-key-name-${picking ? "p" : ""}${at}`;
  label.appendChild(theKeyMark());
  const heading = document.createElement("span");
  heading.className = "ky-name";
  if (name) theValueIsDrawnInto(heading, name);
  else theKeyPathIsDrawnInto(heading, said, field("row", at, "Path"));
  label.appendChild(heading);

  // How many servers use it, and those servers outlined above while the
  // pointer is on the count (the menu's outline, note 5 of 2026-12-05).
  const count = document.createElement("span");
  count.className = "ky-count";
  const many = Number(said[field("row", at, "UsedByCount")] || 0);
  if (said[field("row", at, "ServersUnread")] === "yes") {
    count.textContent = "—";
    count.classList.add("none");
  } else if (many) {
    theValueIsDrawnInto(count, said[field("row", at, "UsedByCountSaid")] || "");
  } else {
    count.textContent = said.notUsedYet || "";
    count.classList.add("none");
  }
  const using = [];
  for (let which = 0; which < many; which += 1) {
    const server = said[field("row", at, "UsedBy", which, "Server")];
    if (server) using.push(server);
  }
  if (using.length && !picking) {
    const lit = (on) => () => {
      for (const one of document.querySelectorAll(".svrow")) {
        if (using.includes(one.dataset.server)) one.classList.toggle("ky-lit", on);
      }
    };
    count.addEventListener("mouseenter", lit(true));
    count.addEventListener("mouseleave", lit(false));
  }

  // The short fingerprint, and the copy icon straight after it.
  const print = document.createElement("span");
  print.className = "ky-fpcell";
  const short = document.createElement("span");
  short.className = "ky-fp mono";
  theValueIsDrawnInto(short, shortFingerprint || "");
  print.appendChild(short);

  const addCell = document.createElement("span");
  addCell.className = "ky-addcell";
  const under = document.createElement("span");
  under.className = "ky-under";
  const failureSlot = document.createElement("span");
  failureSlot.className = "ky-failslot";
  failureSlot.hidden = true;
  const detailsBody = row.main;
  const lastAct = detailsBody.querySelector(".ky-last-act");
  if (lastAct) under.appendChild(lastAct);

  if (picking) {
    under.appendChild(failureSlot);
    // **Use**, in the button column. The row itself stays hidden until its
    // verdict says usable, as before.
    row.choose.className = "mini choose ky-tile-add";
    row.choose.textContent = said.use || "";
    row.choose.setAttribute("aria-labelledby", label.id);
    addCell.appendChild(row.choose);
    addCell.appendChild(row.verdictSlot);
    root.replaceChildren(label, count, print, addCell, under);
    row.main = under;
    row.failureSlot = failureSlot;
    row.under = under;
    row.line = true;
    theUnderIsShown(row);
    return;
  }

  const more = document.createElement("details");
  more.className = "ky-more";
  const summary = document.createElement("summary");
  summary.className = "more";
  summary.tabIndex = 0;
  summary.setAttribute("aria-label", said.moreKeyActions || "");
  summary.setAttribute("aria-describedby", label.id);
  summary.title = said.moreKeyActions || "";
  summary.textContent = "⋯";
  summary.setAttribute("aria-haspopup", "menu");
  summary.setAttribute("aria-expanded", "false");
  // **A server's ⋯ menu, drawn and worked the same** (UI review of
  // 2026-12-17, C-2 and F-1): the app's menu panel, flat rows and a rule before
  // Delete; the focus starts on the first item, the arrows move it, and Tab,
  // Escape or the focus going elsewhere closes the menu. Tab and Escape hand
  // the focus back to the ⋯, so it never lands on a control under the menu.
  const actions = document.createElement("div");
  actions.className = "ky-tile-menu ctx";
  actions.setAttribute("role", "menu");
  more.appendChild(summary);
  more.appendChild(actions);
  const items = () => Array.from(actions.querySelectorAll("button")).filter((one) => !one.hidden && !one.disabled);
  more.addEventListener("toggle", () => {
    summary.setAttribute("aria-expanded", String(more.open));
    if (!more.open) return;
    if (currentView?.list) {
      for (const other of currentView.list.querySelectorAll(".ky-more[open]")) {
        if (other !== more) other.open = false;
      }
    }
    theKeyRowMenuIsPlaced(summary, actions);
    const first = items()[0];
    if (first) theFocusMovesTo(first);
  });
  more.addEventListener("keydown", (event) => {
    if (!more.open) return;
    if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      event.stopPropagation();
      more.open = false;
      theFocusMovesTo(summary);
    } else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
      event.preventDefault();
      event.stopPropagation();
      const all = items();
      if (!all.length) return;
      const at = all.indexOf(document.activeElement);
      const next = event.key === "Home" ? 0 : event.key === "End" ? all.length - 1
        : (at + (event.key === "ArrowUp" ? -1 : 1) + all.length) % all.length;
      theFocusMovesTo(all[next]);
    }
  });
  more.addEventListener("focusout", (event) => {
    if (more.open && event.relatedTarget && !more.contains(event.relatedTarget)) more.open = false;
  });
  actions.addEventListener("click", (event) => {
    if (!event.target.closest("button")) return;
    more.open = false;
    theFocusMovesTo(summary);
  }, true);

  const detail = document.createElement("button");
  detail.type = "button";
  detail.textContent = said.keyDetails || "";
  detail.addEventListener("click", () => {
    const box = screen.boxes.details;
    box.heading.textContent = said.keyDetails || "";
    box.body.replaceChildren(detailsBody);
    box.close.textContent = said.closeKeyDetails || "";
    theBoxIsOpened(box);
  });
  actions.appendChild(detail);
  if (clearRemembered) {
    clearRemembered.className = "";
    actions.appendChild(clearRemembered);
  }

  const replacement = document.createElement("button");
  replacement.type = "button";
  replacement.hidden = true;
  replacement.textContent = said.chooseAReplacement || "";
  replacement.addEventListener("click", () => {
    shell.core.invoke("a_key_is_pointed_at", { offer: "a-replacement", row: root.dataset.row });
  });
  const replacementNote = document.createElement("span");
  replacementNote.className = "ky-note";
  replacementNote.hidden = true;
  replacementNote.textContent = said.whatAReplacementCosts || "";
  actions.appendChild(replacementNote);
  actions.appendChild(replacement);
  actions.appendChild(document.createElement("hr"));
  // Delete in the menu's red, as a server's Remove.
  away.className = away.classList.contains("danger") ? "dg ky-go" : "ky-go";
  actions.appendChild(away);
  for (const item of [detail, clearRemembered, replacement, away]) {
    if (!item) continue;
    item.setAttribute("role", "menuitem");
    item.tabIndex = -1;
  }

  const copyLabel = document.createElement("span");
  copyLabel.id = `ssh-key-copy-${at}`;
  copyLabel.hidden = true;
  copyLabel.textContent = copy.textContent;
  copy.classList.add("ky-copy-icon");
  copy.setAttribute("aria-labelledby", `${copyLabel.id} ${label.id}`);
  copy.title = copyLabel.textContent;
  const copyIcon = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  copyIcon.setAttribute("viewBox", "0 0 16 16");
  copyIcon.setAttribute("aria-hidden", "true");
  const stroke = document.createElementNS("http://www.w3.org/2000/svg", "path");
  stroke.setAttribute("d", "M6 4V3a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-1M3 6h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1z");
  copyIcon.appendChild(stroke);
  copy.replaceChildren(copyIcon, copyLabel);
  print.appendChild(copySlot);
  print.appendChild(failureSlot);

  const add = document.createElement("button");
  add.type = "button";
  add.className = "mini ky-tile-add";
  add.setAttribute("aria-haspopup", "dialog");
  add.hidden = true;
  const addLabel = document.createElement("span");
  addLabel.id = `ssh-key-add-${at}`;
  addLabel.textContent = said.addServerWithKey || "";
  add.appendChild(addLabel);
  add.setAttribute("aria-labelledby", `${addLabel.id} ${label.id}`);
  add.addEventListener("click", () => {
    if (add.hidden || !fingerprint) return;
    document.dispatchEvent(new CustomEvent("servers:add-requested", {
      detail: { key: root.dataset.row, fingerprint },
    }));
  });
  const locate = document.createElement("button");
  locate.type = "button";
  locate.className = "mini ky-tile-add ky-locate";
  locate.hidden = true;
  const locateLabel = document.createElement("span");
  locateLabel.id = `ssh-key-locate-${at}`;
  locateLabel.textContent = said.chooseItsNewLocation || "";
  locate.appendChild(locateLabel);
  locate.setAttribute("aria-labelledby", `${locateLabel.id} ${label.id}`);
  locate.addEventListener("click", () => {
    if (locate.hidden) return;
    shell.core.invoke("a_key_is_pointed_at", { offer: "its-new-location", row: root.dataset.row });
  });
  // **While the key is checked, the mark sits where the answer will appear**
  // — in the button column, where *Add server* comes when it reads usable, or
  // *Locate…* when unusable (`Design/Keys § The SSH keys section`, Option B).
  addCell.appendChild(add);
  addCell.appendChild(locate);
  addCell.appendChild(row.verdictSlot);

  root.replaceChildren(label, count, print, addCell, more, under);
  row.main = under;
  row.under = under;
  row.failureSlot = failureSlot;
  row.line = true;
  row.embedded = true;
  row.replacement = replacement;
  row.replacementNote = replacementNote;
  row.add = add;
  row.locate = locate;
  row.more = summary;
  row.fingerprint = fingerprint;
  theUnderIsShown(row);
}

/// **The line under a key shows only while it holds something.**
function theUnderIsShown(row) {
  if (!row.under) return;
  row.under.hidden = !Array.from(row.under.children).some((one) => !one.hidden && one.textContent.trim());
}

/// The small key mark before a key's name.
function theKeyMark() {
  const mark = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  mark.setAttribute("viewBox", "0 0 16 16");
  mark.setAttribute("aria-hidden", "true");
  mark.classList.add("ky-mark");
  const stroke = document.createElementNS("http://www.w3.org/2000/svg", "path");
  stroke.setAttribute("d", "M5 11a3 3 0 1 1 0-6 3 3 0 0 1 0 6zM8 8h7M12.5 8v2.5M14.5 8v1.5");
  mark.appendChild(stroke);
  return mark;
}

/// **Places a key row's ⋯ menu over the viewport**, beside its button and
/// clamped inside the window (`Design/Keys § The SSH keys section`, fresh test
/// copy note 4). Fixed positioning keeps it out of any scrolling container so
/// it is never clipped and never spawns a scrollbar that shifts the list.
function theKeyRowMenuIsPlaced(summary, actions) {
  if (typeof summary.getBoundingClientRect !== "function" || typeof actions.getBoundingClientRect !== "function") return;
  const anchor = summary.getBoundingClientRect();
  const room = actions.getBoundingClientRect();
  if (!room.width && !room.height) return;
  // The rule a server's ⋯ menu follows (`web/the-sections.js`).
  const { left, top } = theRowMenuPlace(anchor, room);
  actions.style.setProperty("--ky-menu-x", `${left}px`);
  actions.style.setProperty("--ky-menu-y", `${top}px`);
}

function theOpenKeyRowMenusAreClosed(scrolledTarget = null) {
  if (!currentView?.embedded) return;
  for (const menu of currentView.list.querySelectorAll(".ky-more[open]")) {
    if (scrolledTarget && scrolledTarget !== document && !scrolledTarget.contains?.(menu)) continue;
    const held = menu.contains(document.activeElement);
    menu.open = false;
    // The focus inside a menu that closes goes back to its ⋯.
    if (held) theFocusMovesTo(menu.querySelector("summary"), { preventScroll: true });
  }
}

document.addEventListener("pointerdown", (press) => {
  if (!currentView?.embedded) return;
  for (const menu of currentView.list.querySelectorAll(".ky-more[open]")) {
    if (!menu.contains(press.target)) menu.open = false;
  }
});
document.addEventListener("keydown", (press) => {
  if (press.key !== "Escape" || press.defaultPrevented || !currentView?.embedded) return;
  const open = currentView.list.querySelector(".ky-more[open]");
  if (!open) return;
  press.preventDefault();
  press.stopPropagation();
  open.open = false;
  theFocusMovesTo(open.querySelector("summary"));
});
document.addEventListener("scroll", (event) => theOpenKeyRowMenusAreClosed(event.target), true);
if (typeof window !== "undefined" && typeof window.addEventListener === "function") {
  window.addEventListener("resize", () => {
    // **The + menu too**, as a server's menu closes (UI review of 2026-12-17, W-2).
    if (currentView?.menu) theKeyMenuIsClosed(currentView, true);
    theOpenKeyRowMenusAreClosed();
  });
}

// **The drawing's own badge.** The colour arrived as a value and is one of the
// eight the application already refused to widen; the classes are named
// severally rather than composed into a string.
function theBadge(colour) {
  const mark = document.createElement("span");
  mark.classList.add("badge", "sm", colour);
  return mark;
}

function theUsedByLine(said, at) {
  const many = Number(said[field("row", at, "UsedByCount")] || 0);
  if (!many) return null;
  const line = document.createElement("span");
  line.className = "ky-use";
  const lead = document.createElement("span");
  lead.textContent = said.usedBy || "";
  line.appendChild(lead);
  for (let which = 0; which < many; which += 1) {
    if (which > 0) {
      const joining = document.createElement("span");
      joining.className = "ky-and";
      joining.textContent = said.and || "";
      line.appendChild(joining);
    }
    const badge = said[field("row", at, "UsedBy", which, "Badge")];
    const called = said[field("row", at, "UsedBy", which)];
    line.appendChild(aServerNamed(badge, called));
  }
  return line;
}

/// **A server's badge and its name are one piece**, so a line that wraps never
/// leaves a badge at the end of one line and its name at the start of the next,
/// and a long name breaks inside its own piece (the UI at every size, B-24 and
/// B-27).
function aServerNamed(badge, called) {
  const one = document.createElement("span");
  one.className = "ky-one";
  if (badge) one.appendChild(theBadge(badge));
  const named = document.createElement("span");
  theValueIsDrawnInto(named, called || "");
  one.appendChild(named);
  return one;
}

// ── One key's verdict, arriving behind its row ──────────────────────────────

whenTold(A_KEYS_VERDICT, (delivery) => {
  const said = delivery.said;
  const view = theViewFor(said.ask);
  const row = view?.rows.get(said.row);
  if (!row) return;
  theViewDraws(view, () => {
    theVerdictIsDrawn(row, said);
    if (!view.picker || row.choose.hidden) return;
    if (view.madeRow === said.row) theMadeKeyUseIsDrawn(view);
    if (view.importedRow === said.row) {
      view.importedRow = null;
      if (document.activeElement === view.choose) theFocusMovesTo(row.choose);
    }
  });
});

function theVerdictIsDrawn(row, said) {
  const usable = said.verdict === "usable";
  const unusable = said.verdict === "unusable";
  const focused = document.activeElement;

  // **`Design/Keys § An unusable key`: it stays in the list, dimmed, and says
  // what is wrong in the row.** The dim says one thing — *this key cannot be
  // chosen* — and the message is the failure shape beside it.
  row.root.classList.toggle("ky-gone", unusable);
  if (row.embedded) {
    row.replacement.hidden = !unusable;
    row.replacementNote.hidden = !unusable;
    row.add.hidden = !usable || !row.fingerprint;
    row.locate.hidden = !unusable;
  }

  // The underway mark goes wherever a verdict has arrived.
  row.verdictSlot.replaceChildren();
  row.verdictSlot.classList.remove("uway");
  row.verdictSlot.removeAttribute("aria-disabled");
  row.verdictSlot.hidden = true;

  if (unusable) {
    // **The one failure shape, in the row.** No cross: `Design/Keys` settled
    // that an unusable key cleared would look like a key that was never there,
    // and the two ways out stand where a cross would.
    const shape = theFailureShape({
      sentence: said.whatIsWrong,
      whatToDoAboutIt: said.andWhatToDo,
      room: EXPANDED,
      controls: row.embedded ? [] : [
        { is: "try-again", label: row.said.chooseItsNewLocation, act: "its-new-location" },
        {
          is: "the-screens-own-way-past",
          label: row.said.chooseAReplacement,
          act: "a-replacement",
        },
      ],
      onAct: (act) => {
        shell.core.invoke("a_key_is_pointed_at", { offer: act, row: said.row });
      },
    });
    shape.classList.add("ky-failure");
    // **What a replacement costs, said before it is pressed** — `Keys` F12. It
    // is the screen's own line beside the shape rather than a part of it: the
    // shape's second sentence is about the failure, and this is about a control.
    if (!row.embedded) {
      const note = document.createElement("span");
      note.className = "ky-note";
      note.textContent = row.said.whatAReplacementCosts || "";
      shape.querySelector(".failure-acts").appendChild(note);
    }
    // **On a key's line the failure goes under the line**, which grows to
    // hold it (`Design/Keys § The SSH keys section, 2026-12-06`).
    const into = row.line ? row.failureSlot : row.verdictSlot;
    into.replaceChildren(shape);
    into.hidden = false;
    if (!row.line) row.verdictSlot.className = "ky-slot";
  } else if (row.line) {
    row.failureSlot.replaceChildren();
    row.failureSlot.hidden = true;
  }

  // **`Design/Keys § When there is no public key file beside the key`: the copy
  // control is absent, not dimmed, and one line says why.**
  // **Copy needs no verdict and it needs no tool.** Its own reading is whether
  // the `.pub` is beside the key, which is the filesystem's answer — so a key on
  // a computer with no SSH tools keeps the control, which is `Keys` U6a's rule
  // read as it is written: *not checked* withholds a **verdict** and nothing
  // else. **`Keys` W7a's comparison is what the missing tool costs**, and the
  // copy says so when it is pressed.
  const hasPublic = said.thePublicHalfIsBesideIt === "yes";
  if (unusable || !hasPublic) row.copy.remove();
  else if (row.copy.parentElement !== row.copySlot) row.copySlot.appendChild(row.copy);
  if (row.embedded && ((focused === row.copy && !row.copy.isConnected) ||
      (focused === row.add && row.add.hidden) ||
      (focused === row.locate && row.locate.hidden))) {
    theFocusMovesTo(!row.add.hidden ? row.add : !row.locate.hidden ? row.locate : row.more);
  }
  // **The line is only where a reading answered.** *The key itself works* is a
  // statement about the key, and on a computer with no tool nothing established
  // it.
  if (usable && !hasPublic) {
    const why = document.createElement("span");
    why.className = "ky-why ky-state";
    const first = document.createElement("span");
    first.textContent = said.noPublicKeyFile || "";
    const second = document.createElement("span");
    second.textContent = said.theKeyItselfWorks || "";
    why.appendChild(first);
    why.appendChild(document.createTextNode(" "));
    why.appendChild(second);
    row.main.appendChild(why);
  }

  // **Unusable keys are not offered in the picking mode**, and the choose
  // control is absent rather than dimmed.
  row.choose.hidden = !row.isPicking || !usable;
  if (screen?.picker) row.root.hidden = !usable;
  theUnderIsShown(row);
}

// `Keys` W13. The name is verbatim. Only its application-issued reference
// goes back to the file-reveal command.
function theKeyPathIsDrawnInto(host, said, pathField) {
  const path = said[pathField];
  host.replaceChildren();
  host.hidden = !path;
  if (!path) return;
  const button = document.createElement("button");
  button.type = "button";
  button.className = "lnkb mono ky-path";
  button.title = said.showInFolder || "";
  theValueIsDrawnInto(button, path);
  const status = document.createElement("span");
  status.className = "ky-path-status";
  status.setAttribute("role", "status");
  const reference = said[field(pathField, "Reveal")];
  let pending = false;
  button.addEventListener("click", async () => {
    if (pending) return;
    pending = true;
    status.textContent = "";
    try {
      if (reference !== undefined && await shell.core.invoke("a_key_file_is_revealed", { reference: Number(reference) })) return;
    } catch {
      // The command's refusal and an unavailable bridge have the same outcome.
    } finally {
      pending = false;
    }
    status.textContent = said.revealFailed || "";
  });
  host.appendChild(button);
  host.appendChild(status);
}

// ── The boxes ───────────────────────────────────────────────────────────────

function theBoxesAreBuilt(host, embedded) {
  const boxes = {
    newKey: theNewKeyBox(),
    refusal: theRefusalBox(),
    sameName: theSameNameBox(),
    takingAway: theTakingAwayBox(),
  };
  if (embedded) {
    const details = aBox();
    details.heading.id = "ssh-key-details-heading";
    details.box.setAttribute("role", "dialog");
    details.box.setAttribute("aria-labelledby", details.heading.id);
    details.box.setAttribute("aria-modal", "true");
    details.body = document.createElement("div");
    details.body.className = "ky-details";
    details.close = document.createElement("button");
    details.close.className = "btn";
    details.close.type = "button";
    details.close.addEventListener("click", () => { details.root.hidden = true; });
    // **Close at the right, where every box ends** (UI review of 2026-12-17,
    // C-4: it sat alone at the left).
    const foot = document.createElement("div");
    foot.className = "mact";
    foot.appendChild(details.close);
    details.box.appendChild(details.body);
    details.box.appendChild(foot);
    boxes.details = details;
  }
  for (const box of Object.values(boxes)) {
    // **On All servers a key's box covers the window as a server's does**,
    // centred on it and hanging from the same top (UI review of 2026-12-17,
    // C-3: New key shaded only the pane and sat 107 pixels off Add a server).
    if (embedded) box.root.classList.add("over-window");
    host.appendChild(box.root);
  }
  return boxes;
}

function theBoxesAreShut() {
  if (!screen) return;
  for (const box of Object.values(screen.boxes)) box.root.hidden = true;
  // **A screen put away ends whatever its boxes were standing in the middle
  // of**, and *Create and copy public key* comes back with them.
  theMakeControlComesBack();
}

function aBox() {
  const root = document.createElement("div");
  root.className = "modal";
  root.hidden = true;
  const box = document.createElement("div");
  box.className = "mbox";
  box.tabIndex = -1;
  const heading = document.createElement("h3");
  heading.id = `keys-dialog-${++nextBox}`;
  box.setAttribute("role", "dialog");
  box.setAttribute("aria-modal", "true");
  box.setAttribute("aria-labelledby", heading.id);
  box.appendChild(heading);
  root.appendChild(box);
  return { root, box, heading };
}

/// **A box opens with the focus inside it** — `Design/Whole app`, *Keyboard
/// shortcuts*, *Tab stays inside the box on top* (the Creator's twenty-eighth
/// notes, note 2): in its first field where it asks for typing, otherwise on
/// the box itself, so the first Tab lands on its first control. **A box
/// already holding the focus keeps it where it is**, unless the control that
/// held it has just been hidden.
function theBoxIsOpened(box, field) {
  box.root.hidden = false;
  const on = document.activeElement;
  if (on && box.root.contains(on) && !on.closest("[hidden]")) return;
  const into = field || box.root.querySelector(".mbox");
  if (into) theFocusMovesTo(into);
}

// ── Making a key ────────────────────────────────────────────────────────────

function theNewKeyBox() {
  const { root, box, heading } = aBox();

  const form = document.createElement("div");
  form.className = "ky-form";

  const nameLabel = document.createElement("label");
  nameLabel.className = "ky-fl";
  const nameCell = document.createElement("span");
  nameCell.className = "ky-fi";
  const nameField = document.createElement("input");
  nameField.type = "text";
  nameField.id = `${heading.id}-name`;
  nameLabel.htmlFor = nameField.id;
  nameField.className = "fld";
  const nameNote = document.createElement("span");
  nameNote.className = "ky-nt";
  nameCell.appendChild(nameField);
  nameCell.appendChild(nameNote);

  const passLabel = document.createElement("label");
  passLabel.className = "ky-fl";
  const passCell = document.createElement("span");
  passCell.className = "ky-fi";
  const passField = document.createElement("input");
  passField.type = "password";
  passField.id = `${heading.id}-passphrase`;
  passLabel.htmlFor = passField.id;
  passField.className = "fld";
  passCell.appendChild(passField);

  const advLabel = document.createElement("span");
  advLabel.className = "ky-fl";
  const advCell = document.createElement("span");
  advCell.className = "ky-fi";
  const advOpen = document.createElement("button");
  advOpen.type = "button";
  advOpen.className = "ky-lnk ky-asalink";
  advCell.appendChild(advOpen);

  const typesLabel = document.createElement("label");
  typesLabel.className = "ky-fl";
  typesLabel.hidden = true;
  const typesCell = document.createElement("span");
  typesCell.className = "ky-fi";
  typesCell.hidden = true;
  const types = document.createElement("span");
  types.className = "rads";
  const typesNote = document.createElement("span");
  typesNote.className = "ky-nt";
  typesNote.hidden = true;
  typesCell.appendChild(types);
  typesCell.appendChild(typesNote);

  // **The control goes and its cell stays.** `.ky-form` is a two-column grid
  // and a hidden cell leaves the grid, which puts every cell after it in the
  // wrong column — the label lands where the field goes and the choices land
  // under the labels. Found by looking at it.
  // **Opened, the link's row goes whole, label and cell together**, so the
  // pairs stay in their columns and no empty strip is left above *Key type*
  // (UI consistency, finding 60).
  advOpen.addEventListener("click", () => {
    const open = typesCell.hidden;
    typesCell.hidden = !open;
    typesLabel.hidden = !open;
    advOpen.hidden = open;
    advLabel.hidden = open;
    advCell.hidden = open;
  });

  form.appendChild(nameLabel);
  form.appendChild(nameCell);
  form.appendChild(passLabel);
  form.appendChild(passCell);
  form.appendChild(advLabel);
  form.appendChild(advCell);
  form.appendChild(typesLabel);
  form.appendChild(typesCell);

  // **The ending, and it is the one moment the user has any reason to know the
  // file's name** — `Design/Keys § Making a key`.
  const made = document.createElement("div");
  made.className = "ky-made";
  made.hidden = true;
  const madeWhere = document.createElement("p");
  madeWhere.className = "msub";
  const madeWords = document.createElement("span");
  const madePath = document.createElement("span");
  madeWhere.appendChild(madeWords);
  madeWhere.appendChild(document.createTextNode(" "));
  madeWhere.appendChild(madePath);
  madeWhere.appendChild(document.createTextNode("."));
  const madeCopied = document.createElement("p");
  madeCopied.className = "msub";
  const madeCopiedFirst = document.createElement("span");
  const madeCopiedSecond = document.createElement("span");
  madeCopied.appendChild(madeCopiedFirst);
  madeCopied.appendChild(document.createTextNode(" "));
  madeCopied.appendChild(madeCopiedSecond);
  // Where the public key is shown when the copy did not work, and the line
  // under it that says what to do with it (`Design/Keys § Making a key`).
  const madeKey = document.createElement("div");
  const madeByHand = document.createElement("p");
  madeByHand.className = "msub";
  madeByHand.hidden = true;
  // **`Security and licence` S34's one sentence, said once for the life of the
  // installation** where this make was the first act to find there is nowhere
  // to keep a passphrase — `Design/Keys § On a computer with nowhere to keep a
  // passphrase`, mockup state `keys-madenostore`. The words are the
  // application's.
  const madeNowhere = document.createElement("p");
  madeNowhere.className = "msub";
  madeNowhere.hidden = true;
  made.appendChild(madeWhere);
  made.appendChild(madeCopied);
  made.appendChild(madeNowhere);
  made.appendChild(madeKey);
  made.appendChild(madeByHand);

  const failed = document.createElement("div");
  failed.hidden = true;

  const acts = document.createElement("div");
  acts.className = "mact";
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = "btn quiet";
  cancel.addEventListener("click", () => {
    root.hidden = true;
    theMakeControlComesBack();
    if (screen === makingForServer?.view) theServerMakeEnds(null);
  });
  const go = document.createElement("button");
  go.type = "button";
  go.className = "btn";
  go.addEventListener("click", () => {
    theKeyIsAskedFor();
  });
  acts.appendChild(cancel);
  acts.appendChild(go);

  const done = document.createElement("div");
  done.className = "mact";
  done.hidden = true;
  const doneControl = document.createElement("button");
  doneControl.type = "button";
  doneControl.className = "btn quiet";
  doneControl.addEventListener("click", () => {
    root.hidden = true;
    if (screen === makingForServer?.view) theServerMakeEnds(screen.madeKey);
  });
  const use = document.createElement("button");
  use.type = "button";
  use.className = "btn";
  use.hidden = true;
  use.addEventListener("click", () => screen.rows.get(screen.madeRow)?.choose.click());
  done.appendChild(doneControl);
  done.appendChild(use);

  box.appendChild(form);
  box.appendChild(failed);
  box.appendChild(made);
  box.appendChild(acts);
  box.appendChild(done);

  return {
    root,
    heading,
    form,
    nameLabel,
    nameField,
    nameNote,
    passLabel,
    passField,
    advOpen,
    advLabel,
    advCell,
    typesLabel,
    typesCell,
    types,
    typesNote,
    made,
    madeWords,
    madePath,
    madeCopiedFirst,
    madeCopiedSecond,
    madeNowhere,
    madeKey,
    madeByHand,
    failed,
    acts,
    cancel,
    go,
    done,
    doneControl,
    use,
    chosen: null,
  };
}

function theNewKeyDialogIsOpened() {
  const box = screen.boxes.newKey;
  box.root.hidden = false;
  box.form.hidden = false;
  box.acts.hidden = false;
  box.go.hidden = false;
  box.made.hidden = true;
  box.done.hidden = true;
  box.failed.hidden = true;
  box.failed.replaceChildren();
  box.nameField.value = "";
  box.passField.value = "";
  box.typesCell.hidden = true;
  box.typesLabel.hidden = true;
  box.advOpen.hidden = false;
  // The link's row comes back whole with it (finding 60; Sol's point 1).
  box.advLabel.hidden = false;
  box.advCell.hidden = false;
  // **`Keys` T2a: the dialog draws first and the type control fills in behind
  // it.** Three generations, each its own process, are exactly what P5 keeps
  // off the drawing thread, so the set is asked for here and arrives on the
  // queue.
  box.types.replaceChildren();
  box.chosen = null;
  // **A dialog opened again opens ready to be used** — it is the same control
  // and the act it was marked for is long over.
  theMakeControlComesBack();
  screen.madeRow = null;
  screen.madeKey = null;
  box.use.hidden = true;
  box.copyFinished = false;
  box.makeRequest = null;
  box.typeRequest = String(++nextAsk);
  shell.core.invoke("the_types_the_dialog_may_offer", { request: box.typeRequest });
  // **The caret in its first field**, `Design/Whole app`, *A box that asks
  // for typing opens with the caret in its first field*.
  theBoxIsOpened(box, box.nameField);
}

function theKeyIsAskedFor() {
  const box = screen.boxes.newKey;
  if (box.go.disabled) return;
  // **The underway mark on *Make it*, and the control takes no second press
  // until the answer comes** — two presses made two keys (step 10a round 1,
  // fix-here item 20). **It comes back whenever the act ends without a key** —
  // refused, failed, or the dialog closed — which is `theMakeControlComesBack`'s
  // three callers plus this one's answers (the close check's repair,
  // 2026-09-17).
  box.go.disabled = true;
  theMarkOnAControl(box.go, box.goLabel || "");
  // **A press with no type chosen is sent rather than swallowed** (item 32): the
  // page holds no sentence of its own, so the refusal is the application's to
  // word and to draw where the user pressed. ~~The press returned here in
  // silence~~ when it was made before the type probe answered.
  box.makeRequest = String(++nextAsk);
  shell.core.invoke("a_key_is_made", {
    request: box.makeRequest,
    name: box.nameField.value,
    passphrase: box.passField.value,
    keyType: box.chosen || "",
  });
}

function theTypesAreDrawn(said) {
  const box = screen.boxes.newKey;
  box.heading.textContent = said.newKeyHeading || "";
  box.nameLabel.textContent = said.theNameField || "";
  box.nameNote.textContent = said.nameItAfterTheProvider || "";
  box.passLabel.textContent = said.thePassphraseField || "";
  box.passField.placeholder = said.optional || "";
  // **`Design/Keys` as added 2026-11-11: on Windows no passphrase field**, and
  // the sentence about the limit in its place; the words come from the
  // application. The four questions, scout 2.13.
  const noPassphrase = Boolean(said.thePassphraseCannotBeUsed);
  box.passField.hidden = noPassphrase;
  box.passField.value = "";
  if (!box.passNote) {
    box.passNote = document.createElement("span");
    box.passNote.className = "ky-nt";
    box.passField.parentNode.appendChild(box.passNote);
  }
  box.passNote.textContent = said.thePassphraseCannotBeUsed || "";
  box.passNote.hidden = !noPassphrase;
  box.advOpen.textContent = said.advancedKeyType || "";
  box.typesLabel.textContent = said.keyType || "";
  box.cancel.textContent = said.cancel || "";
  box.goLabel = said.makeItAndCopy || "";
  if (!box.go.disabled) box.go.textContent = box.goLabel;

  // **`Keys` G6: where the probe answers *no generator*, the dialog is replaced
  // by the statement rather than opened beside it** — a dialog whose one control
  // can offer nothing is not a screen the user asked for.
  if (said.theToolsAreMissing === "yes") {
    if (screen === makingForServer?.view) {
      box.form.hidden = true;
      box.go.hidden = true;
      box.failed.hidden = false;
      box.failed.replaceChildren(theFailureShape({
        sentence: said.theToolsAreNotInstalled,
        whatToDoAboutIt: said.untilTheyAre,
        room: EXPANDED,
        controls: [],
      }));
      theBoxIsOpened(box);
    } else box.root.hidden = true;
    return;
  }
  if (said.stillReading === "yes") return;

  box.types.replaceChildren();
  const many = Number(said.typeCount || 0);
  for (let at = 0; at < many; at += 1) {
    const named = said[field("type", at)];
    if (!named) continue;
    const choice = document.createElement("button");
    choice.type = "button";
    choice.className = "rad";
    const dot = document.createElement("i");
    const label = document.createElement("span");
    label.textContent = named;
    choice.appendChild(dot);
    choice.appendChild(label);
    if (said[field("type", at, "IsTheDefault")] === "yes") {
      choice.classList.add("on");
      box.chosen = named;
      // **The default is marked as the default and nothing more** — not
      // *recommended*, which implies a comparison nobody made.
      const tag = document.createElement("span");
      tag.className = "tag";
      tag.textContent = said.theDefaultMark || "";
      choice.appendChild(tag);
    }
    choice.addEventListener("click", () => {
      for (const other of box.types.children) other.classList.remove("on");
      choice.classList.add("on");
      box.chosen = named;
    });
    box.types.appendChild(choice);
  }

  // **Where the usual one cannot be made, one line says so** — a user who
  // opened Advanced expecting it is owed the reason. The type's own name is a
  // value beside the words.
  const fallback = said.theUsualCannotBeMade;
  box.typesNote.hidden = !fallback;
  if (fallback) {
    box.typesNote.replaceChildren();
    const named = document.createElement("span");
    named.textContent = said.theUsualType || "";
    const words = document.createElement("span");
    words.textContent = fallback;
    box.typesNote.appendChild(named);
    box.typesNote.appendChild(document.createTextNode(" "));
    box.typesNote.appendChild(words);
  }
}

// ── The refusals, and the statement ─────────────────────────────────────────

function theRefusalBox() {
  const { root, box, heading } = aBox();
  // **The file the user pointed at, named in every one of the six boxes.**
  const path = document.createElement("p");
  path.className = "msub";
  const body = document.createElement("div");
  // **`Keys` F4's own sentence, which names the existing entry by its name and
  // by where it sits.** Four nodes, because two of them are values (X7).
  const already = document.createElement("p");
  already.className = "msub";
  const alreadyLead = document.createElement("span");
  const alreadyName = document.createElement("b");
  const alreadyAt = document.createElement("span");
  const alreadyPath = document.createElement("span");
  already.appendChild(alreadyLead);
  already.appendChild(document.createTextNode(" "));
  already.appendChild(alreadyName);
  already.appendChild(document.createTextNode(", "));
  already.appendChild(alreadyAt);
  already.appendChild(document.createTextNode(" "));
  already.appendChild(alreadyPath);
  already.appendChild(document.createTextNode("."));
  const after = document.createElement("p");
  after.className = "msub";
  const acts = document.createElement("div");
  acts.className = "mact";
  const back = document.createElement("button");
  back.type = "button";
  back.className = "btn";
  back.addEventListener("click", () => {
    root.hidden = true;
  });
  acts.appendChild(back);
  box.appendChild(path);
  box.appendChild(body);
  box.appendChild(already);
  box.appendChild(after);
  box.appendChild(acts);
  return {
    root,
    heading,
    path,
    body,
    already,
    alreadyLead,
    alreadyName,
    alreadyAt,
    alreadyPath,
    after,
    back,
  };
}

function theRefusalIsDrawn(said) {
  const box = screen.boxes.refusal;
  // **`Keys` U6a: the statement about a missing tool is the screen's own, said
  // once above the list**, so a refusal never composes a second one.
  if (said.theToolsAreMissing === "yes") {
    theApplicationIsAsked();
    return;
  }
  box.heading.textContent = said.heading || "";
  theKeyPathIsDrawnInto(box.path, said, "thePickedPath");
  box.back.textContent = said.back || "";
  box.after.textContent = said.useChooseAReplacement || "";
  box.after.hidden = !said.useChooseAReplacement;

  // **`Keys` F4: one key, one entry, and the message names the row that holds
  // it.** Mockup state `keys-here`.
  box.already.hidden = !said.itIsInTheListAs;
  box.alreadyLead.textContent = said.itIsInTheListAs || "";
  theValueIsDrawnInto(box.alreadyName, said.theOtherName || "");
  box.alreadyAt.textContent = said.at || "";
  theKeyPathIsDrawnInto(box.alreadyPath, said, "theOtherPath");

  // **The one failure shape, in the box.** The mockup draws `.rdfail` here,
  // which is one of the five prefixes this application has one shape in place
  // of.
  const shape = theFailureShape({
    sentence: said.whatIsWrong,
    whatToDoAboutIt: said.andWhatToDo || said.nothingHasChanged,
    room: EXPANDED,
    values: theTwoFingerprints(said),
    controls: [],
  });
  box.body.replaceChildren(shape);
  theBoxIsOpened(box);
}

// **`Design/Keys`: a good key with the wrong fingerprint names both**, because
// on this one screen the fingerprint is the only thing that can tell two keys
// apart. They are values beside the sentence and never inside it (X7).
function theTwoFingerprints(said) {
  const out = [];
  if (said.itHolds) out.push([said.itHolds, said.theRowsFingerprint || ""]);
  if (said.youPointedAt) out.push([said.youPointedAt, said.thePickedFingerprint || ""]);
  return out;
}

function theSameNameBox() {
  const { root, box, heading } = aBox();
  const headingName = document.createElement("span");
  heading.appendChild(document.createTextNode(""));
  const said = document.createElement("p");
  said.className = "msub";
  const saidLead = document.createElement("span");
  const saidFingerprint = document.createElement("span");
  saidFingerprint.className = "mono ky-fpv selectable";
  const saidTail = document.createElement("span");
  said.appendChild(saidLead);
  said.appendChild(document.createTextNode(" "));
  said.appendChild(saidFingerprint);
  said.appendChild(document.createTextNode(". "));
  said.appendChild(saidTail);
  const acts = document.createElement("div");
  acts.className = "mact";
  const done = document.createElement("button");
  done.type = "button";
  done.className = "btn";
  done.addEventListener("click", () => {
    root.hidden = true;
  });
  acts.appendChild(done);
  box.appendChild(said);
  box.appendChild(acts);
  return { root, heading, headingName, saidLead, saidFingerprint, saidTail, done };
}

function theSameNameIsSaid(said) {
  const box = screen.boxes.sameName;
  box.heading.replaceChildren();
  const words = document.createElement("span");
  words.textContent = said.anotherKeyIsAlreadyCalled || "";
  const named = document.createElement("span");
  theValueIsDrawnInto(named, said.theName || "");
  box.heading.appendChild(words);
  box.heading.appendChild(document.createTextNode(" "));
  box.heading.appendChild(named);
  box.saidLead.textContent = said.theOneAlreadyInTheListHolds || "";
  box.saidFingerprint.textContent = said.theOtherFingerprint || "";
  box.saidTail.textContent = said.bothAreKept || "";
  box.done.textContent = said.done || "";
  theBoxIsOpened(box);
}

// ── Taking a key away ───────────────────────────────────────────────────────

function theTakingAwayBox() {
  const { root, box, heading } = aBox();
  const said = document.createElement("p");
  said.className = "msub";
  const servers = document.createElement("p");
  servers.className = "mlist";
  const limit = document.createElement("p");
  limit.className = "msub";
  const limitSecond = document.createElement("span");
  limit.appendChild(limitSecond);
  const unread = document.createElement("p");
  unread.className = "msub";
  const filesLead = document.createElement("p");
  filesLead.className = "msub";
  const files = document.createElement("p");
  files.className = "msub mono ky-files";
  const acts = document.createElement("div");
  acts.className = "mact";
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = "btn quiet";
  cancel.addEventListener("click", () => {
    root.hidden = true;
  });
  const go = document.createElement("button");
  go.type = "button";
  go.className = "btn";
  const done = document.createElement("button");
  done.type = "button";
  done.className = "btn";
  done.hidden = true;
  done.addEventListener("click", () => {
    root.hidden = true;
  });
  acts.appendChild(cancel);
  acts.appendChild(go);
  acts.appendChild(done);
  // Where what the act came to is said.
  const outcome = document.createElement("div");
  outcome.hidden = true;
  box.appendChild(outcome);
  box.appendChild(said);
  box.appendChild(servers);
  box.appendChild(limit);
  box.appendChild(unread);
  box.appendChild(filesLead);
  box.appendChild(files);
  box.appendChild(acts);
  return {
    root,
    heading,
    said,
    servers,
    limit,
    limitSecond,
    unread,
    filesLead,
    files,
    cancel,
    go,
    done,
    outcome,
  };
}

/// **What a delete or a remove came to** — `Keys` W9. Nothing to say closes the
/// box; anything to say is said in it, each file left behind by its full path.
function whatTakingAwayCameToIsDrawn(said) {
  const box = screen.boxes.takingAway;
  const lines = [];
  if (said.theKeyWasNotDeleted) lines.push([said.theKeyWasNotDeleted]);
  const many = Number(said.leftBehindCount || 0);
  for (let at = 0; at < many; at += 1) {
    lines.push([said.thisFileWasNotDeleted, field("leftBehind", at)]);
  }
  if (said.thePassphraseWasNotCleared) lines.push([said.thePassphraseWasNotCleared]);
  if (!lines.length) {
    box.root.hidden = true;
    return;
  }
  box.outcome.replaceChildren();
  for (const [words, pathField] of lines) {
    const line = document.createElement("p");
    line.className = "mwarn";
    const sentence = document.createElement("span");
    sentence.textContent = words || "";
    line.appendChild(sentence);
    if (pathField) {
      line.appendChild(document.createTextNode(" "));
      const named = document.createElement("span");
      theKeyPathIsDrawnInto(named, said, pathField);
      line.appendChild(named);
    }
    box.outcome.appendChild(line);
  }
  box.outcome.hidden = false;
  // **The box now says what happened and nothing else**; what the act would
  // cost has been said already.
  if (box.root.hidden) box.heading.textContent = "";
  for (const part of [box.said, box.servers, box.limit, box.unread, box.filesLead, box.files]) {
    part.hidden = true;
  }
  box.go.hidden = true;
  box.cancel.hidden = true;
  box.done.textContent = said.done || "";
  box.done.hidden = false;
  theBoxIsOpened(box);
}

function whatTakingAwayCostsIsDrawn(said) {
  // **`Design/Keys § Taking a key away`: Delete asks; Remove does not.**
  // Removing destroys nothing, so a remove that strands no server and read its
  // servers cleanly is taken at once rather than through a box asking about
  // nothing. The application decides it; this draws what it was told.
  if (said.itAsks === "no") {
    rowNotes.clear();
    shell.core.invoke("a_key_is_taken_away", { row: said.row });
    return;
  }
  const box = screen.boxes.takingAway;
  box.heading.textContent = said.heading || "";
  box.cancel.textContent = said.cancel || "";
  box.go.textContent = said.theControl || "";
  box.go.className = said.managed === "yes" ? "btn danger" : "btn";
  box.outcome.replaceChildren();
  box.outcome.hidden = true;
  box.go.hidden = false;
  box.go.disabled = false;
  box.cancel.hidden = false;
  box.done.hidden = true;
  // **The box stays until the act answers**, so what it came to is said in it
  // (step 10a round 1, fix-here item 18).
  box.go.onclick = () => {
    box.go.disabled = true;
    rowNotes.clear();
    shell.core.invoke("a_key_is_taken_away", { row: said.row });
  };

  // **The servers are named before the confirmation, and the sentence after
  // them is the honest one** — `Design/Keys § Taking a key away`.
  const many = Number(said.usedByCount || 0);
  box.said.textContent = said.theyConnectWithIt || "";
  box.said.hidden = !said.theyConnectWithIt;
  box.servers.replaceChildren();
  box.servers.hidden = !many;
  for (let at = 0; at < many; at += 1) {
    const badge = said[field("usedBy", at, "Badge")];
    const called = said[field("usedBy", at)];
    box.servers.appendChild(aServerNamed(badge, called));
  }
  // **One sentence since 2026-11-06** (the last words read before the release):
  // *Only Smoozy's servers are listed.* went, and the list says it.
  box.limit.hidden = !said.otherToolsAndComputers;
  box.limitSecond.textContent = said.otherToolsAndComputers || "";
  box.unread.textContent = said.couldNotCheckTheSavedServers || "";
  box.unread.hidden = !said.couldNotCheckTheSavedServers;

  // **`Keys` W6: the confirmation names the file set by full path.**
  const fileCount = Number(said.fileCount || 0);
  box.filesLead.textContent = said.theseFilesAreDeleted || "";
  box.filesLead.hidden = !fileCount;
  box.files.replaceChildren();
  box.files.hidden = !fileCount;
  for (let at = 0; at < fileCount; at += 1) {
    const named = document.createElement("span");
    named.className = "ky-file";
    theKeyPathIsDrawnInto(named, said, field("file", at));
    box.files.appendChild(named);
  }
  theBoxIsOpened(box);
}

// ── The answer to the act the user just took ────────────────────────────────

whenTold(AN_ANSWER, (delivery) => {
  const said = delivery.said;
  if (said.answer === "ask-again") {
    theViewsAreAsked();
    return;
  }
  const view = said.request ? [makingForServer?.view, picking?.view, currentView].find((view) => {
    if (!view) return false;
    const box = view.boxes.newKey;
    return view.pointRequest === said.request
      || (!box.root.hidden && (box.typeRequest === said.request || box.makeRequest === said.request));
  }) : currentView;
  if (view) theViewDraws(view, () => theKeyAnswerIsDrawn(said));
});

function theKeyAnswerIsDrawn(said) {
  if (said.request && screen.pointRequest === said.request) {
    screen.pointRequest = null;
    if (screen.picker && said.pointedRow) screen.importedRow = said.pointedRow;
  }
  switch (said.answer) {
    case "the-key-types":
      theTypesAreDrawn(said);
      break;
    case "a-key-was-made":
      theMadeKeyIsDrawn(said);
      break;
    case "the-key-was-not-made":
      theFailedGenerationIsDrawn(said);
      break;
    case "the-make-was-refused":
      theRefusedMakeIsDrawn(said);
      break;
    case "a-point-was-refused":
      theRefusalIsDrawn(said);
      break;
    case "the-same-name":
      theSameNameIsSaid(said);
      break;
    case "taking-a-key-away":
      whatTakingAwayCostsIsDrawn(said);
      break;
    case "copied":
      theCopyIsMade(said);
      break;
    case "copy-unavailable":
      theCopyIsRefused(said);
      break;
    case "taken-away":
      whatTakingAwayCameToIsDrawn(said);
      break;
    case "not-cleared":
      rowNotes.set(said.row, said.thePassphraseWasNotCleared || "");
      break;
    default:
      break;
  }
}

/// **The act ended without a key, so *Make it* comes back.**
///
/// **Every ending calls it and not only the good one** (the close check's
/// repair, 2026-09-17): the key was made, the generation failed, the press was
/// refused, the dialog was cancelled, or the screen was put away. ~~Only an
/// answer brought it back~~, so a press the application refused in silence left
/// the control dead and marked underway for the rest of the run.
function theMakeControlComesBack() {
  if (!screen) return;
  const box = screen.boxes.newKey;
  box.go.disabled = false;
  theMarkComesOffAControl(box.go, box.goLabel || "");
}

function theMadeKeyIsDrawn(said) {
  theMakeControlComesBack();
  const box = screen.boxes.newKey;
  box.root.hidden = false;
  box.form.hidden = true;
  box.acts.hidden = true;
  box.failed.hidden = true;
  box.made.hidden = false;
  box.done.hidden = false;
  // *Make it* has just been hidden under the keyboard, so the box takes it.
  theBoxIsOpened(box);
  box.madeWords.textContent = said.theKeyIsIn || "";
  theKeyPathIsDrawnInto(box.madePath, said, "thePath");
  box.madeNowhere.textContent = said.nowhereToKeepThem || "";
  box.madeNowhere.hidden = !said.nowhereToKeepThem;
  const view = screen;
  view.madeRow = said.madeRow || null;
  if (said.madeRow && said.madeFingerprint) {
    view.madeKey = { row: said.madeRow, fingerprint: said.madeFingerprint };
  }
  box.doneControl.textContent = said.done || "";
  box.use.textContent = said.useThisKey || "";
  box.copyFinished = false;
  theMadeKeyUseIsDrawn(view);
  box.madeCopiedFirst.textContent = "";
  box.madeCopiedSecond.textContent = "";
  box.madeKey.replaceChildren();
  box.madeByHand.textContent = "";
  box.madeByHand.hidden = true;
  // **The dialog ends on the copy**, because pasting the public half at a
  // provider is the reason the key was made at all — **and it says *copied*
  // only where the copy said it worked** (step 10a round 1, fix-here item 25).
  // **Each line says one thing** (2026-11-16, the Creator's first Windows
  // test): copied, then where to paste it; or not copied, the key to copy by
  // hand, then what to do with it.
  theClipboardTakes(said.theContents || "").then((copied) => {
    if (!box.root.isConnected || box.root.hidden || box.makeRequest !== said.request) return;
    box.copyFinished = true;
    theMadeKeyUseIsDrawn(view);
    if (copied) {
      box.madeCopiedFirst.textContent = said.itsPublicKeyIsCopied || "";
      box.madeCopiedSecond.textContent = said.pasteItAtTheProvider || "";
      return;
    }
    box.madeCopiedFirst.textContent = said.thePublicKeyWasNotCopied || "";
    box.madeKey.appendChild(theKeyToCopyByHand(said));
    box.madeByHand.textContent = said.copyItAndPasteItAtTheProvider || "";
    box.madeByHand.hidden = !said.copyItAndPasteItAtTheProvider;
  });
}

function theMadeKeyUseIsDrawn(view) {
  const box = view.boxes.newKey;
  const row = view.rows?.get(view.madeRow);
  box.use.hidden = !view.picker || !box.copyFinished || !row || row.choose.hidden;
}

function theFailedGenerationIsDrawn(said) {
  theMakeControlComesBack();
  const box = screen.boxes.newKey;
  theBoxIsOpened(box);
  box.failed.hidden = false;
  box.failed.replaceChildren(
    theFailureShape({
      sentence: said.theKeyCouldNotBeMade,
      whatToDoAboutIt: said.whyNot,
      room: EXPANDED,
      controls: [],
    }),
  );
}

/// **The press was refused before anything was touched** — a name over the
/// dialog's bound, a passphrase over it, or no type chosen (step 10a round 1,
/// fix-here item 32, repaired 2026-09-17). **It is drawn where a failed
/// generation is drawn, in the same shape**, and the form stays where it is so
/// the user can correct what they entered and press again.
function theRefusedMakeIsDrawn(said) {
  theMakeControlComesBack();
  const box = screen.boxes.newKey;
  theBoxIsOpened(box);
  box.form.hidden = false;
  box.acts.hidden = false;
  box.failed.hidden = false;
  box.failed.replaceChildren(
    theFailureShape({
      sentence: said.theActDidNotLand,
      room: EXPANDED,
      controls: [],
    }),
  );
}

// **`Keys` W7 and `Keys` W7a.** The contents arrived as a value; this puts them where
// the user asked for them.
//
// **The application writes the system clipboard, never the page** (`Desktop
// app and delivery` K26, 2026-11-16): Windows' web view refused the page's own
// write after a key was made, which is not straight after a click.
///
/// **It answers whether the copy landed** — never a copy it cannot vouch for
/// (step 10a round 1, fix-here item 25).
function theClipboardTakes(contents) {
  if (!contents) return Promise.resolve(false);
  try {
    return Promise.resolve(
      globalThis.__TAURI__.core.invoke("the_text_is_copied", { text: contents }),
    ).then(
      (copied) => copied === true,
      () => false,
    );
  } catch (trouble) {
    console.error(trouble);
    return Promise.resolve(false);
  }
}

/// **The public key, shown for the user to copy by hand, with a control that
/// selects all of it** — where the copy did not report success. The screen
/// never claims a copy it cannot vouch for, and the user can still get the key
/// to the provider.
function theKeyToCopyByHand(said) {
  const holder = document.createElement("div");
  holder.className = "ky-byhand";
  const shown = document.createElement("textarea");
  shown.className = "fld mono ky-pubkey";
  shown.readOnly = true;
  shown.value = said.theContents || "";
  const select = document.createElement("button");
  select.type = "button";
  select.className = "mini";
  select.textContent = said.selectTheWholeKey || "";
  select.addEventListener("click", () => {
    theFocusMovesTo(shown);
    shown.select();
  });
  holder.appendChild(shown);
  holder.appendChild(select);
  return holder;
}

function theCopyIsMade(said) {
  theClipboardTakes(said.theContents || "").then((copied) => {
    if (!copied) {
      theSaidOnceOnTheFoot([said.thePublicKeyWasNotCopied]);
      screen.foot.appendChild(theKeyToCopyByHand(said));
      return;
    }
    theSaidOnceOnTheFoot(
      said.theComparisonCouldNotBeRun
        ? [said.thePublicKeyIsCopied, said.theComparisonCouldNotBeRun]
        : [said.thePublicKeyIsCopied],
    );
  });
}

function theCopyIsRefused(said) {
  theSaidOnceOnTheFoot([said.whyNot]);
}

// **What the copy came to, on the screen's own foot.** It is a statement about
// an act the user just took and it goes where the screen already speaks, rather
// than raising a box for something that worked.
function theSaidOnceOnTheFoot(sentences) {
  screen.foot.replaceChildren();
  for (const sentence of sentences) {
    if (!sentence) continue;
    const said = document.createElement("span");
    said.textContent = sentence;
    screen.foot.appendChild(said);
  }
  screen.foot.hidden = false;
}

// ── The pick's own ending ───────────────────────────────────────────────────

function thePickEnds(chosen) {
  const asking = picking;
  if (!asking) return;
  picking = null;
  asking.root.remove();
  screen = currentView;
  asking.whenItEnds(chosen);
}

function theServerMakeEnds(chosen) {
  const making = makingForServer;
  makingForServer = null;
  making.root.remove();
  screen = currentView;
  making.whenItEnds(chosen);
}

// ── `Keys` S14's box, over whatever the user is looking at ──────────────────

let theBox = null;

function thePassphraseBox() {
  if (theBox) return theBox;
  const main = document.querySelector(".main");
  if (!main) return null;
  const { root, box, heading } = aBox();
  root.classList.add("top");
  const headingWords = document.createElement("span");
  const headingName = document.createElement("span");
  heading.appendChild(headingWords);
  heading.appendChild(document.createTextNode(" "));
  heading.appendChild(headingName);

  const server = document.createElement("p");
  server.className = "msub";
  const serverWords = document.createElement("span");
  const serverName = document.createElement("b");
  server.appendChild(serverWords);
  server.appendChild(document.createTextNode(" "));
  server.appendChild(serverName);
  server.appendChild(document.createTextNode("."));

  // **`Security and licence` S34's one sentence, said once for the life of the
  // installation**, under the line naming the server — `Design/Keys § On a
  // computer with nowhere to keep a passphrase`, mockup state `keys-nostore`.
  const nowhere = document.createElement("p");
  nowhere.className = "msub";
  nowhere.hidden = true;

  // **`Keys` S19's line, in three sentences.**
  const again = document.createElement("p");
  again.className = "mwarn";
  again.hidden = true;
  const againFirst = document.createElement("b");
  const againSecond = document.createElement("span");
  again.appendChild(againFirst);
  again.appendChild(document.createTextNode(" "));
  again.appendChild(againSecond);

  const form = document.createElement("div");
  form.className = "frm";
  const label = document.createElement("label");
  label.htmlFor = "ky-typed";
  const field = document.createElement("input");
  field.type = "password";
  field.id = "ky-typed";
  field.className = "fld wide mono";
  form.appendChild(label);
  form.appendChild(field);

  const acts = document.createElement("div");
  acts.className = "mact";
  const cancel = document.createElement("button");
  cancel.type = "button";
  cancel.className = "btn quiet";
  const connect = document.createElement("button");
  connect.type = "button";
  connect.className = "btn";
  acts.appendChild(cancel);
  acts.appendChild(connect);

  box.appendChild(server);
  box.appendChild(nowhere);
  box.appendChild(again);
  box.appendChild(form);
  box.appendChild(acts);
  main.appendChild(root);

  theBox = {
    root,
    heading,
    headingWords,
    headingName,
    server,
    serverWords,
    serverName,
    nowhere,
    again,
    againFirst,
    againSecond,
    label,
    field,
    cancel,
    connect,
  };
  return theBox;
}

// **One box at a time** — `Design/Keys § Where the passphrase is asked for`,
// changed 2026-11-29 (want 3 of the product review): an ask that arrives while
// the box is open waits here, in the order it came, and opens when the one on
// screen is answered or cancelled. Two servers connecting at launch can each
// need the box at once; until then the second replaced the first, and the
// first server was left disconnected with nothing said.
const theAsksWaiting = [];

function theBoxIsOnScreen() {
  return Boolean(theBox && !theBox.root.hidden);
}

function theNextAskOpens() {
  const next = theAsksWaiting.shift();
  if (next) theAskIsDrawn(next);
}

whenTold(THE_PASSPHRASE_ASK, (delivery) => {
  if (theBoxIsOnScreen()) {
    theAsksWaiting.push(delivery);
    return;
  }
  theAskIsDrawn(delivery);
});

function theAskIsDrawn(delivery) {
  const said = delivery.said;
  const box = thePassphraseBox();
  if (!box) return;
  box.headingWords.textContent = said.passphraseFor || "";
  theValueIsDrawnInto(box.headingName, said.theKeyNamed || "");
  box.headingName.classList.toggle(
    "mono",
    said.theKeyIsNamedByItsFingerprint === "yes",
  );
  box.serverWords.textContent = said.connectingTo || "";
  theValueIsDrawnInto(box.serverName, said.theServerNamed || "");
  box.server.hidden = !said.theServerNamed;
  box.nowhere.textContent = said.nowhereToKeepThem || "";
  box.nowhere.hidden = !said.nowhereToKeepThem;
  box.again.hidden = !said.theRememberedPassphraseNoLongerOpensIt;
  box.againFirst.textContent = said.theRememberedPassphraseNoLongerOpensIt || "";
  box.againSecond.textContent = said.smoozyHasForgottenIt || "";
  box.label.textContent = said.thePassphraseField || "";
  box.cancel.textContent = said.cancel || "";
  box.connect.textContent = said.connect || "";
  box.field.value = "";
  // **`Keys` S17: the two outcomes are a value or nothing.** Nothing ends the
  // act — no attempt is made and nothing is put to the store — **and the connect
  // is reported as one that did not happen**. A value opens the connect the box
  // was raised for, carrying what was typed to its one attempt: *"the box is the
  // connection's"* (`Design/Keys § Where the passphrase is asked for`).
  const server = said.server || "";
  box.cancel.onclick = () => {
    box.field.value = "";
    box.root.hidden = true;
    if (server) shell.core.invoke("the_passphrase_box_was_cancelled", { server });
    theNextAskOpens();
  };
  box.connect.onclick = () => {
    const typed = box.field.value;
    // **With nothing typed, *Connect* is `Keys` S17's *nothing*, exactly as *Cancel*
    // is**: the box closes and the connect is reported as one that did not
    // happen. Until 2026-09-19 it closed the box and said nothing; the Gemini
    // catch-up of step 10a, Area 5 (F-3).
    if (!typed) {
      box.cancel.onclick();
      return;
    }
    box.field.value = "";
    box.root.hidden = true;
    // **The next ask waiting opens now** — this one's value and server are
    // already held here, so drawing the next one changes neither.
    theNextAskOpens();
    if (!server) return;
    shell.core.invoke("the_passphrase_box_was_answered", {
      row: said.row,
      passphrase: typed,
      server,
    });
  };
  box.root.hidden = false;
  theFocusMovesTo(box.field);
}
