// **Return finishes typing in a one-line field** — `Design/Whole
// app`, *Keyboard shortcuts*. Leaving the field lets its change handler
// apply the edit. The next Return from outside a control in Add or Edit
// server presses the same button as a click.
//
// **One listener for every box, because the rule is one rule.** Until
// 2026-09-19 no box in the page had it — the Gemini catch-up of step 10a, Area 5,
// found it missing on the passphrase box (F-4), and the build runner asked for
// every box to be given it. **Every box in `web/` is built as a `.mbox`**, so
// a listener keyed on that class reaches all of them, and any box built later,
// by construction rather than by each builder remembering.
//
// **Which control is the affirmative.** Each box's action row carries its
// controls as `.btn`; the ones that step back — *Cancel*, *Keep*, *Not now* —
// are `.btn.quiet`, and a red act is `.btn.danger`. So the affirmative is the
// box's visible, enabled `.btn` that is not quiet. **Where it is red, Return
// does nothing at all**, including on a focused control, so a red act is never
// taken by the Return key. **Where a box has no affirmative** — a removal box
// offering two choices, a box with only *Cancel* — Return does nothing either.
//
// A field with an explicit edit action, such as a file rename, handles it
// first and prevents the default. Pickers and ticks also keep their own
// actions. In Add and Edit, a focused button keeps its usual activation.
//
// **The page composes nothing here and posts nothing**: pressing the control
// is exactly the user's own press, through that control's own handler.

import { aFieldCanBeTypedInto } from "./the-typed-text.js";

// The roles whose own use of Return a box must not take over.
const ROLES_THAT_KEEP_RETURN = new Set([
  "checkbox",
  "radio",
  "switch",
  "option",
  "menuitem",
  "menuitemcheckbox",
  "menuitemradio",
  "tab",
  "combobox",
  "listbox",
  "textbox",
]);

function isShown(element) {
  return (
    element.isConnected &&
    !element.closest("[hidden],[inert]") &&
    element.getClientRects().length > 0
  );
}

// Match Tab's stacking order when a box is marked as a top layer.
function theOpenBox() {
  const open = Array.from(document.querySelectorAll(".mbox")).filter(isShown);
  const top = open.filter((box) => box.closest(".modal.top"));
  const drawn = top.length ? top : open;
  return drawn[drawn.length - 1];
}

function keepsReturnForItself(target) {
  if (!(target instanceof Element)) return false;
  return target.isContentEditable || target.matches("input,textarea,select,summary") ||
    target.classList.contains("ky-path") ||
    ROLES_THAT_KEEP_RETURN.has((target.getAttribute("role") || "").toLowerCase());
}

// **The affirmative control, or nothing.** The last one in the box, since an
// action row puts the step-back controls before the one that goes ahead.
function theAffirmativeIn(box) {
  const controls = Array.from(box.querySelectorAll("button.btn")).filter(
    (control) =>
      !control.classList.contains("quiet") && !control.disabled && isShown(control),
  );
  return controls.length ? controls[controls.length - 1] : null;
}

document.addEventListener("keydown", (press) => {
  if (press.key !== "Enter" || press.defaultPrevented || press.isComposing) return;
  if (press.shiftKey || press.altKey || press.ctrlKey || press.metaKey) return;
  const target = press.target;
  if (target === document.activeElement && aFieldCanBeTypedInto(target) && !target.matches("textarea")) {
    press.preventDefault();
    target.blur();
    return;
  }
  const box = theOpenBox();
  if (!box) return;
  if (box.contains(target) && keepsReturnForItself(target)) return;
  if (box.classList.contains("svserver-form") && box.contains(target) &&
      target.closest?.("button,a[href]")) return;
  const affirmative = theAffirmativeIn(box);
  // **Never a red one**, and never a focused control in its place.
  press.preventDefault();
  if (press.repeat || !affirmative || affirmative.classList.contains("danger")) return;
  affirmative.click();
});
