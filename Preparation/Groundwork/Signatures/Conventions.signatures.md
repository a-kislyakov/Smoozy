# Signatures — Conventions

- 2026-07-13 — Claude Opus 4.8 (Claude Code) — created the document
- 2026-07-14 — Claude Opus 4.8 (Claude Code) — expanded to three folders and modules; settled stage-first organization, audit filing, code commit-signing, and signposts; added conventions for module connections, topic documents, and between-round record lines; set daily signatures to brief summaries backed by git; gave each round a Round info.md holding its starting commit
- 2026-07-15 — Claude Opus 4.8 (Claude Code) — added the plain-writing convention (plain, functional prose over purple; register, not vocabulary)
- 2026-07-16 — Claude Opus 4.8 (Claude Code) — aligned the illustrative module names to the real ones (File Browser as the running example; a real Rendering example for module connections); added the "every fact has one home" convention, widening the signpost rule to any fact, with an exemption for frozen input snapshots
- 2026-07-17 — Fable 5 (Claude Code) — set signature granularity to one line per sitting (practice had already gone there), and exempted frozen snapshots' `[PENDING]`s from the pre-production sweep
- 2026-07-20 — Claude Opus 4.8 (Claude Code) — updated the one-home example so a written module's full scope lives in its own spec, not the module map (from the module map's round 1, item 5)
- 2026-07-21 — Claude Opus 4 (Gemini CLI) — moved signatures from inline sections to companion .signatures.md files; rewrote the signing convention to describe the new location; updated the audit-documents note to say companion files instead of inline sections
- 2026-07-21 — Claude Opus 4.8 (Claude Code) — gave scenarios a home at `Preparation/Scenarios/Sourcess/Sources/`, outside the stage folders, and settled that a scenario is fixed once written
- 2026-07-22 — Claude Opus 4.8 (Claude Code) — added the convention splitting outside-world citations into a companion `.source.md` file while the label stays in the document, and ruling that decisions Smoozy made earn no sources entry at all; stated that companion files carry no companion files of their own
- 2026-07-22 — Claude Opus 4.8 (Claude Code) — settled which copy wins where a sources entry's label and the document's label disagree: the document, since it owns the claim
- 2026-07-26 — Claude Opus 5 (Claude Code) — removed the plain-writing convention, which moved into Rule 1 when that rule was hardened
- 2026-07-26 — Claude Opus 5 (Claude Code) — generalised the signpost examples, which named a Cursor stub that was deleted once the Creator stopped using that tool
- 2026-07-30 — Claude Opus 5 (Claude Code) — changed audit trails from `Audits/<Stage> — <Subject>/` to a stage folder with the Subject inside it, on the Creator's ruling that a flat list will not survive Blender Research and Build; noted that a stage may add one more level where it would otherwise hold an unreadable list, as Blender Research does for its version-and-topic Subjects
- 2026-07-30 — Claude Opus 5 (Claude Code) — replaced the Blender Research folder example: its Subject is a topic, with the per-version citation checks sitting beside the rounds inside it
- 2026-07-30 — Claude Opus 5 (Claude Code) — recorded Blender Sources as a top-level folder that is none of the three and is not ours, kept apart so a researcher reading it is nowhere near the planning documents, and kept out of git
- 2026-07-30 — Claude Opus 5 (Claude Code) — recorded that the root carries the same signpost under several names, because different tools read different files and this project is worked on from several; and that the Blender-researcher warning is deliberately repeated at every door, which the no-restating rule otherwise forbids
- 2026-07-30 — Claude Opus 5 (Claude Code) — redrew the Blender Research audit folder now that it holds no rounds: audits and checks are named for the model that did them so a second pass sits beside the first, the hand-test list has a home, and a chat with no round to open writes the commit it read at the top of its own file
- 2026-07-31 — Claude Opus 5 (Claude Code) — said which Blender Research records carry a companion signatures file and which sign inside, since that stage has no Verdict and the rule named one
- 2026-08-01 — Claude Opus 5 (Claude Code) — added how a relative link is written and checked, after a sweep found three hundred and nine broken ones across the project: they count folders from the file doing the linking, a companion file in a subfolder needs the extra step, every link gets followed once before it is left, and a path merely being named is written as plain text rather than as a link that can rot
- 2026-08-12 — Claude Opus 5 (Claude Code) — a commit names its files and never the whole working folder, with the three times this has gone wrong recorded. It had only ever been written into a Blender Research tracker, where it would die with that stage
- 2026-08-12 — Claude Opus 5 (Claude Code) — put `Comparison trail.md` into the Blender Research audit-folder example, since a comparison's paperwork now lives there rather than inside the comparison
- 2026-08-14 — GPT-5.6 Sol (Codex) — expanded Round info to hold the audit boundary and independent reason for opening, making the finite-round rule durable rather than chat memory
- 2026-08-17 — Claude Opus 5 (Claude Code) — added the *Keys and credentials live in `~/.smoozy-keys/`* convention, at the Creator's request that agents know where to look without being pointed there every time. It is now the folder's one home in the project: where it is, the one-file-per-service lower-case naming and why the form is fixed, read only the file the work needs, stop rather than guess where it is missing, redact in any output, and a chat costing a rotation. `Preparation/Architecture/Method.md` was reduced to a pointer at the same time, so the fact has one home

2026-10-27 — Codex Sol 6.1 high (gpt-6.1-sol) — Applied the wave 7b privacy fixes.
- 2026-11-29 — GPT-6.2 Sol at medium (Codex) — recorded where the website's plans and pages live.

2026-12-04 — GPT-6 (Codex) — Recorded the location of the local release archive and test fixtures.

2026-12-22 — Claude Opus 5.6 (Claude Code subagent) — four project folders throughout.
