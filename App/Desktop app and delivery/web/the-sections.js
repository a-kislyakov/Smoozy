// **The two sections of All servers, and a sentence kept in its halves.**
//
// Shared by `web/servers.js` and `web/keys.js`, which draw the two sections
// of All servers (`Design/Servers § The All servers redesign, 2026-12-06`),
// and by whatever draws running text by the two text rules
// (`Design/Whole app § Two text rules, 2026-12-06`). It asks the application
// nothing and listens for nothing.

// ── The two sections of All servers ─────────────────────────────────────────
//
// **`Design/Servers § The All servers redesign, 2026-12-06`.** Servers and SSH
// keys are two equal sections with one heading: a fold arrow, the name, and a
// small square **+**. No counts. Each folds by its heading and keeps its fold
// **for the run** — the app has no store for a page's own state, so a restart
// opens both (recorded in that section).

const theFoldsHeld = new Map();

/// **One section's heading and body**, built into `section` where the caller
/// already made one. `which` names the section for its fold.
export function anAllServersSection(which, onPlus, section = document.createElement("section")) {
  section.classList.add("as-sec");
  const opened = theFoldsHeld.get(which) !== false;
  section.dataset.open = opened ? "true" : "false";
  const head = document.createElement("div");
  head.className = "as-head";
  const title = document.createElement("h2");
  const fold = document.createElement("button");
  fold.type = "button";
  fold.className = "as-fold";
  fold.setAttribute("aria-expanded", opened ? "true" : "false");
  const chev = document.createElement("span");
  chev.className = "chev";
  chev.setAttribute("aria-hidden", "true");
  chev.textContent = "▼";
  const name = document.createElement("span");
  name.className = "as-name";
  fold.appendChild(chev);
  fold.appendChild(name);
  title.appendChild(fold);
  const plus = document.createElement("button");
  plus.type = "button";
  plus.className = "as-plus";
  plus.addEventListener("click", onPlus);
  head.appendChild(title);
  head.appendChild(plus);
  const body = document.createElement("div");
  body.className = "as-body";
  body.id = `as-${which}`;
  fold.setAttribute("aria-controls", body.id);
  const open = (yes) => {
    theFoldsHeld.set(which, yes);
    section.dataset.open = yes ? "true" : "false";
    fold.setAttribute("aria-expanded", yes ? "true" : "false");
  };
  fold.addEventListener("click", () => open(section.dataset.open !== "true"));
  section.appendChild(head);
  section.appendChild(body);
  return { section, head, name, fold, plus, body, open };
}

/// **A sentence's halves, each kept whole when the line wraps** —
/// `Design/Whole app § Typography`, the two rules of 2026-12-06. Each unit is
/// a string or a node, or several together, exactly as handed in; one space
/// stands between units, and a unit too long for the line still wraps inside
/// itself rather than being cut.
export function theHalvesAreDrawnInto(holder, units) {
  units.forEach((unit, at) => {
    if (at) holder.appendChild(document.createTextNode(" "));
    const half = document.createElement("span");
    half.className = "half";
    for (const part of [].concat(unit)) {
      if (part === null || part === undefined) continue;
      half.appendChild(typeof part === "string" ? document.createTextNode(part) : part);
    }
    holder.appendChild(half);
  });
  return holder;
}

// The two section menus use the same placement rules as the other screens.
export { theRowMenuPlace, thePlusMenuPlace } from "./the-focus-moves.js";
