// **Wherever the keyboard moves the focus, the ring shows; where the pointer
// moved it, none does** — `Preparation/Design/Whole app.md`, *Keyboard
// shortcuts*, added 2026-11-10 from the Creator's twenty-ninth notes, note 1:
// *"when I tab into a list (keys) it doesn't highlight it … it's everywhere in
// the UI."* And beside it, note 7: **Tab into a text field chooses its whole
// text.** The account is `Audits/Build/Twenty-ninth notes/Part A — what each
// one is.md`, notes 1 and 7.
//
// **The one way every page script moves the focus.** No script calls
// `.focus(` itself; a guard test in `src/surface/focus.rs` finds any that do.
//
// **Why it is needed.** The Mac's engine decides by itself whether a focus
// moved by a page script shows its ring, and after any click it decides no,
// even when a key was pressed since. Every Tab Smoozy moves itself, every box
// opening, every redraw giving the focus back is such a move. So the page
// keeps what the user did last — a key or the pointer — and says it with the
// move: `focusVisible`, which the engine puts before its own guess. An engine
// that does not know the option ignores it and keeps its own guess.
//
// **What a move carries.**
// - `preventScroll`: the list does not scroll to the control, as before.
// - `byTab`: the move is a Tab or Shift+Tab. A one-line text field that can be
//   typed in then has its whole text chosen, as the engine's own Tab does, so
//   what is typed replaces it. A field of several lines, a read-only field and
//   every other move keep the caret where the engine puts it: a box still opens
//   with the caret in its first field, and a redraw gives a field its caret
//   back.

let theLastWasAKey = false;

// Heard first, before any page script answers the same key or press. A page
// run with no window — a test drawing one module on its own — has nothing to
// hear.
if (typeof window !== "undefined" && typeof window.addEventListener === "function") {
  window.addEventListener("keydown", () => { theLastWasAKey = true; }, true);
  for (const kind of ["pointerdown", "mousedown"]) {
    window.addEventListener(kind, () => { theLastWasAKey = false; }, true);
  }
}

// **A field Tab chooses the whole text of**: one line, typed into, not
// read-only. Kept to the kinds this application draws and the ones a text
// field could become.
const ONE_LINE = new Set(["text", "password", "search", "number", "email", "url", "tel"]);

function aFieldTabChoosesAllOf(element) {
  return (
    element.tagName === "INPUT" &&
    ONE_LINE.has(element.type) &&
    !element.readOnly &&
    !element.disabled &&
    typeof element.select === "function"
  );
}

/** Whether the user's last input was a key rather than the pointer. A control
 * redrawn under the focus gives the focus back only after a key, so a click
 * never leaves a ring behind (the Creator's Mac test-copy note 9). */
export function theLastInputWasAKey() {
  return theLastWasAKey;
}

/** Moves the focus to `element`, if there is one; see the head of this file. */
export function theFocusMovesTo(element, { preventScroll = false, byTab = false } = {}) {
  if (!element || typeof element.focus !== "function") return;
  element.focus({ preventScroll, focusVisible: theLastWasAKey });
  if (byTab && document.activeElement === element && aFieldTabChoosesAllOf(element)) {
    element.select();
  }
}

// ── Menu placement and focus ──────────────────────────────────────
//
// **One rule for the menus a row's ⋯ and a heading's + open** (UI review of
// 2026-12-17, B-3 and D-1): a server's ⋯ and a key's ⋯ open to the left of the
// button, 4 pixels clear of it, level with its top, or level with its bottom
// where the window has no room below; a + opens 4 pixels under itself, or
// over itself where only that fits. Each stays 8 pixels inside the window.

const THE_GAP = 4;
const THE_MARGIN = 8;
const theWidth = () => (typeof window !== "undefined" ? window.innerWidth : 1180);
const theHeight = () => (typeof window !== "undefined" ? window.innerHeight : 720);

function insideTheWindow(left, top, room, bounds = { left: 0, top: 0, right: theWidth(), bottom: theHeight() }) {
  return {
    left: Math.round(Math.max(bounds.left + THE_MARGIN, Math.min(left, bounds.right - room.width - THE_MARGIN))),
    top: Math.round(Math.max(bounds.top + THE_MARGIN, Math.min(top, bounds.bottom - room.height - THE_MARGIN))),
  };
}

/// Beside a row's ⋯, to its left.
export function theRowMenuPlace(anchor, room, bounds) {
  const fitsBelow = anchor.top + room.height + THE_MARGIN <= (bounds?.bottom ?? theHeight());
  return insideTheWindow(anchor.left - room.width - THE_GAP, fitsBelow ? anchor.top : anchor.bottom - room.height, room, bounds);
}

/// Under a heading's +, or over it.
export function thePlusMenuPlace(anchor, room) {
  const below = anchor.bottom + THE_GAP;
  const above = anchor.top - THE_GAP - room.height;
  const fitsBelow = below + room.height + THE_MARGIN <= theHeight();
  const fitsAbove = above >= THE_MARGIN;
  const top = fitsBelow || !fitsAbove ? below : above;
  return insideTheWindow(anchor.left, top, room);
}

/// At the pointer, opening upwards when the menu would cross the lower gutter.
export function thePointerMenuPlace(x, y, room, above = y) {
  const top = y + room.height + THE_MARGIN <= theHeight() ? y : above - room.height;
  return insideTheWindow(x, top, room);
}

/// Whole app: menus return to their opener on Tab or Escape and share arrow keys.
export function theMenuKeyIsPressed(panel, key, close, scroll = false) {
  if (["Escape", "Tab", "ContextMenu"].includes(key.key) || (key.shiftKey && key.key === "F10")) {
    key.preventDefault();
    key.stopPropagation();
    close();
    return;
  }
  const items = Array.from(panel.querySelectorAll("button:not(:disabled)"));
  const at = items.indexOf(document.activeElement);
  if (["ArrowDown", "ArrowUp", "Home", "End"].includes(key.key)) {
    key.preventDefault();
    key.stopPropagation();
    if (!items.length) return;
    const step = key.key === "ArrowUp" ? -1 : 1;
    const next = key.key === "Home" ? 0 : key.key === "End" ? items.length - 1
      : at < 0 ? (step < 0 ? items.length - 1 : 0) : (at + step + items.length) % items.length;
    const item = items[next];
    theFocusMovesTo(item, { preventScroll: true });
    if (scroll) theMenuItemIsShown(panel, item);
  } else if ((key.key === "Enter" || key.key === " ") && at >= 0) {
    key.preventDefault();
    key.stopPropagation();
    items[at].click();
  }
}

/// Move only the menu's own scroll position to reveal its focused item.
export function theMenuItemIsShown(panel, item) {
  const room = panel.getBoundingClientRect();
  const box = item.getBoundingClientRect();
  if (box.top < room.top) panel.scrollTop += box.top - room.top;
  else if (box.bottom > room.bottom) panel.scrollTop += box.bottom - room.bottom;
}

// ── A box left open on a screen ───────────────────────────────────
//
// **A screen shown again with one of its boxes still open gives that box the
// focus** (the UI review of 2026-12-17, F4). A box over a screen leaves the
// sidebar in reach, so the user can go elsewhere and come back to it: the
// Telegram walkthrough came back with the focus on the sidebar behind it.
// The focus goes back to where it last was inside the box, or to the box's
// first control. `./the-rail.js` asks this of every screen it shows.

const theLastFocusInABox = new WeakMap();

if (typeof document !== "undefined" && typeof document.addEventListener === "function") {
  document.addEventListener("focusin", (arrived) => {
    const box = arrived.target && arrived.target.closest ? arrived.target.closest(".modal") : null;
    if (box) theLastFocusInABox.set(box, arrived.target);
  });
}

function itCanTakeTheFocus(element) {
  return (
    element.isConnected &&
    !element.disabled &&
    !element.closest("[hidden],[inert]") &&
    element.getClientRects().length > 0 &&
    getComputedStyle(element).visibility !== "hidden"
  );
}

export function theBoxLeftOpenTakesTheFocus(host) {
  if (!host || typeof host.querySelectorAll !== "function" || typeof getComputedStyle !== "function") return;
  const open = Array.from(host.querySelectorAll(".modal")).filter(itCanTakeTheFocus);
  const box = open[open.length - 1];
  if (!box || box.contains(document.activeElement)) return;
  const was = theLastFocusInABox.get(box);
  const first = Array.from(box.querySelectorAll("a[href],button,input,select,textarea,[tabindex]"))
    .find((one) => one.tabIndex >= 0 && itCanTakeTheFocus(one));
  theFocusMovesTo(was && box.contains(was) && itCanTakeTheFocus(was) ? was : first);
}
