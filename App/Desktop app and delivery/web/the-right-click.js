// **The web view's own right-click menu is off, on every system** — Back,
// Forward, Reload, and its own Cut, Copy and Paste (`Desktop app and
// delivery`, *Linux repairs, ruled 2026-11-16*; the Creator's notes on 0.4.0,
// note 8: *Reload* "makes it feel like a Smoozy control, which it is not").
//
// Cancelled at the window in the capture phase, so it runs before any row's
// own handler, and cancelling stops nothing but the web view's menu: Smoozy's
// own row menus still open. The Edit menu and the editing keys are untouched.
window.addEventListener("contextmenu", (press) => press.preventDefault(), true);
