# Signatures — Keys

- 2026-07-16 — Claude Opus 4.8 (Claude Code) — created the Keys spec from decisions settled with the Creator; sourced the key-comment fact to the OpenSSH manuals
- 2026-07-17 — Claude Opus 4.8 (Claude Code) — applied the round-1 audit fixes to the Keys spec
- 2026-07-17 — Claude Opus 4.8 (Claude Code) — applied the round-2 audit fixes to the Keys spec
- 2026-07-17 — Fable 5 (Claude Code) — outside any round: reworded the broken-key offer in plain words, and generalized the Design pending note to cover all the view's controls
- 2026-07-17 — Claude Opus 4.8 (Claude Code) — applied the round-3 audit fixes to the Keys spec
- 2026-07-17 — Claude Opus 4.8 (Claude Code) — outside any round: resolved the key-deletion `[PENDING]` by pointing to the now-written Servers spec (the server stays, marked as needing a new key); no auditor has seen this change
- 2026-07-20 — Claude Opus 4.8 (Claude Code) — outside any round: added the fingerprint's second job — recognising a key as the same key over time, including one that left Smoozy and came back — which the Servers spec had assigned to this document; no auditor has seen this change
- 2026-07-20 — Claude Opus 4.8 (Claude Code) — applied the round-4 audit fixes to the Keys spec
- 2026-07-21 — Gemini 3.1 Pro (High) (Antigravity) — applied the round-5 audit fixes to Keys.md
- 2026-07-22 — Claude Opus 4.8 (Claude Code) — moved the Sources section out to a companion `Keys.sources.md` file, all five OpenSSH citations intact, and repointed the in-body labels at it
- 2026-07-27 — Claude Opus 5 (Claude Code) — added the suggestion to name a new key after the provider it is made for, closing a hole left by a name that is set once and defaults to something that identifies nothing; decisions-record line added under Rule 7
- 2026-07-27 — Claude Opus 5 (Claude Code) — slimmed the never-silently-overwrite rule to a pointer at the whole-app promise that owns it, keeping only the part that is this spec's; decisions-record line added under Rule 7
- 2026-07-27 — Claude Opus 5 (Claude Code) — settled what becomes of a remembered passphrase when its key changes: it is held against the key's fingerprint rather than its location, survives the file going missing and returning or being pointed at a new place, is dropped whenever the fingerprint changes, and is forgotten and asked for again when it stops working; the body marker for this question is gone, and a decisions-record line was added under Rule 7
- 2026-08-10 — Opus 5 (Claude Code) — applied one fix from the sweeps for disagreements between documents: the marker parking the rest of the hand-off with the server dialogs pointed at the module map, which carries nothing open on it and states the hand-off as settled. Marker cleared and the settled parts pointed at. Decisions-record entry added under Rule 7; no auditor has seen it

- 2026-08-20 — Claude Opus 5 (Claude Code), as architecture runner — cleared the two markers Architecture has now settled and narrowed the third: the key-type marker and the remembered-passphrase marker are gone, and the filename marker names Design alone, since the scheme is settled and only how a collision is *shown* is still owed. **No promise changed and no sentence moved but the markers.** Decisions-record entry added under Rule 7; no auditor has seen it
- 2026-08-25 — Claude Opus 5 (Claude Code) — one wording correction outside any round, 2026-08-25: a passphrase is remembered wherever it is entered, **including as the key is being made**, which is what `Preparation/Specs/Whole app.md` already promised and what `Preparation/Architecture/Keys.md` G5 already builds. This spec described only the ask at connecting and neither stated nor forbade the creation case. Decisions-record line added under Rule 7
- 2026-08-25 — Claude Opus 5 (Claude Code), as architecture runner — added the promise the Creator ruled on that date: on a computer lacking the small program that making and checking a key both rest on, Smoozy makes nothing, checks nothing, says so once, and does not call the user's existing keys broken; plus one pointer sentence in the checking rules. Came up from `Keys` Round 1 must-do 7's promise half. Decisions-record entry added under Rule 7; no auditor has seen it
2026-08-29 — Claude Opus 5 (Claude Code) — architecture runner: carried the Creator's rulings of 2026-08-25 the rest of the way down at the Architecture stage close, out of the second stage-close re-sweep; see the decisions record. No auditor has seen these changes.
2026-08-29 — Claude Opus 5 (Claude Code) — architecture runner, second sitting: the passphrase promise gains its second clause, for a save that fails on a computer that has somewhere to remember; the pointer added that morning reached only the other case. No promise added. See the decisions record. No auditor has seen this change.
2026-09-03 — Claude Opus 5 (Claude Code) — applied the round-1 code-audit fixes to `Preparation/Specs/Keys.md`, from `Audits/Build/Keys/Round 1/Verdict.md` U-2, U-3 and U-4: three sentences narrowed to what Smoozy actually does — a key with a passphrase needs its public file beside it or it cannot be read at all; on Windows Smoozy can neither make a key with a passphrase nor use one; and the swap check does not reach a key with a passphrase, the passphrase instead going at the next connection that fails to open the key that arrived. All three were the Creator's and were handed back, so the code round's consolidator ruled them. **No promise is added, nothing new is built, and none of the three is a promise that anything is coming.** See the decisions record. No auditor has seen these changes.

- 2026-10-08 — Claude Opus 5.5 (Claude Code subagent), the plan and drawing writer holding `Audits/Build/Step 10c/Brief — the Creator's sixth notes, the plan pass and the drawing pass.md`, outside any round — a key's files take the name the user types (sixth notes, note 6).

- 2026-11-16 — Claude Opus 5.5 — a public half that could not be copied is said and shown (the Creator's first Windows test of 0.4.0). No auditor has seen it.

2026-11-16 — GPT-6 (Codex) — Wrote the Windows repairs ruled by the build runner.

2026-12-03 — GPT-6 (Codex) — Put key management on All servers, even with no saved servers. Kept local key work, recovery and full key details available.

2026-12-03 — GPT-6 (Codex) — Clarified the reread of the held key on return to a draft.
2026-12-21 — GPT-6 (Codex) — Only explicit creation or selection adds a key. Removal forgets its passphrase and leaves files intact. On upgrade, keep keys used by saved servers and forget other entries once.
2026-12-23 — Claude Opus 5.6 (Claude Code subagent), builder — The quoted name suggestion is the one on screen.

2026-12-23 — Claude Opus 5.6 (Claude Code), runner — A key has one name, its file's; a key left unnamed is *smoozy*; the name field's grey hint. No auditor has seen it.
