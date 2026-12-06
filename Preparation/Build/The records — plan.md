# The records — plan

Adjudicated by Claude Opus 5.5 (Claude Code), 2026-11-29, from two independent read-only reviews: Gemini 4 Neon (High) through `agy`, and GPT-6.2 Sol at medium through `codex`.

Revised the same day by the lead agent (DeepSeek Harness) for the Creator's four answers below. The changes are named in *What changed from the adjudication*.

## The Creator's answers, 2026-11-29

- **No standing roster.** The Creator names the seats for each job, case by case. Nothing in the project names a standing seat.
- **The compiler is pinned.** It moves at the start of a release cycle and never during one. This replaces the ruling of 2026-09-03 that the Mac stays on the current stable of everything.
- **GitHub's secret scanning may be turned on** for the two public repositories.
- **The public stories are dropped.** The Creator's words: *"This actually sounds a little too marketingy to me, let's drop it altogether."*

---

## 1. The change, in one place

| # | Item | Decision | Size | Why |
|---|---|---|---|---|
| 1 | The model names leave the documents | **change** | small | No roster file. The seats are named by the Creator in each job's brief; an audit round records them in its `Round info.md`; the consolidator checks them against the audits. |
| 2 | A now page | **folded into 4** | small | Once the board is short, its newest handover is the now page. The block gets three fixed labels, and a check fails without them. |
| 3 | Start Here becomes stable | **keep** | small | Move the stage log, word for word, to a file beside it. Six boxes and pointers take its place. |
| 4 | The board rotates | **change** | medium | Done by a script, never by hand. Old blocks move word for word to month files in the same folder, so their links still work. A check enforces it. |
| 5 | A ledger of rulings | **drop** | — | Nothing can catch a ruling that was never written down, so it would be a second home that drifts. |
| 6 | An index of every document | **change** | small | A generated map of the content documents, plus a check that fails on *new* broken links. |
| 7 | The numbers are checked | **change** | small | Check only, never rewrite prose. A short named list: the Coverage totals, the workspace version, the release floors. |
| 8 | The word rules become a check | **change** | small | Rule 9 only, over the app's strings and the website's pages. Not Rules 1 and 6 in documents. |
| 9 | The build is pinned and vetted | **change** | medium | Pin the compiler (approved). Licence compatibility through the notices script. Advisories reported only. No format gate, no update bots. A secret check on the public tree. |
| 10 | Break the code on purpose | **change** | medium | One capped pilot on queue recovery. Never a gate. Last. |
| 11 | The public stories | **drop** | — | The Creator's call, 2026-11-29: too marketingy. |
| 12 | Split the drawing | **drop** | — | 75 per cent of its 4.5 MB is licence data, and 412 states are read by many tests and the quote gate. Leave it whole. |
| 13 | Website in the front door | **keep** | — | One line in Start Here and one in Conventions. |
| N1 | The public export done by script | **keep** | medium | Replaces nine line-number hand patches; proven by rebuilding the published 0.4.2 tree exactly. |
| N2 | One records check, run by a hook, the scout and the Release Runner | **keep** | small | The backbone every other check lives in. Tool-agnostic, so Codex and `agy` get the same result as Claude. |
| N3 | A "frozen at close" banner on closed-stage summaries | **keep** | small | `What Build inherits` is read by every builder and still carries pre-FOSS counts. |
| N4 | A receipt for each release | **keep** | small | Release Runner step 8 writes one; the next export refuses to start without the previous one. |
| N5 | A coverage note for every changed promise | **drop for now** | — | It would add work to every small drawing change. Revisit if a promise slips past again. |

---

## 2. How this plan treats the project's own rules

- **Records are never rewritten.** Every word already in `Preparation/` and `Audits/` stays. Corrections are struck and kept, the way `Auditing.md` already corrects its roster. Struck figures stay struck; they are part of the visible record.
- **Live instructions are corrected, not silently replaced.** The Method, the templates, the board's header and the seat rules are instructions, not records. There the project's own pattern applies: the old sentence stays, struck, and the corrected sentence sits beside it with a date.
- **A move is byte-checked.** Text moves only where a script proves the moved copy is byte-for-byte the same. Nothing is reworded during a move.
- **Everything ends in a check or a one-off.** A habit will not survive a tired agent; a failing check will.
- **No money is spent, nothing is rented, no account setting changes** except the two GitHub switches the Creator approved.
- **Nothing depends on the Creator remembering a convention.** The seats come from them by explanation, and the check is on the written round file.

---

## 3. Phases

### Rules for the builder

- **You are GPT-6.2 Sol at medium through Codex, named by the Creator for this job.** Do not start other agents. Do not run the app or any file under `App/target*/`. Do not rent anything. Do not use the Telegram bot. No wait loops.
- Read `Preparation/Groundwork/Start Here.md`, `Rules.md` and `Conventions.md` first. Every changed document gets one appended line in its `Signatures/… .signatures.md` file in the form `date — model (tool) — what it did`. Code is signed through its commit message, which must name the model.
- **Commit each phase as it finishes and push it.** A phase is not done until it is pushed. Never leave the tree dirty. If a push fails, stop and say so.
- Cargo runs: `CARGO_TARGET_DIR=target-b`, `-j 2`, one at a time. Before a build, `df -h .`. If free space is under 5 GB, stop and say so. Never delete `target-b` or `target`.
- Never edit a file under `Preparation/Architecture/Rows/`, and never change a word a row quotes: the Coverage gate searches for the exact string.
- A link from `Preparation/` into `Audits/` is plain text in backticks, never a markdown link. The public export may hold no link into `Audits/`.
- Tooling goes in `App/Release/`, beside `Scout before a hosted run.py`. Tests go in `App/Release/tests/`. Fixtures go in `App/Release/tests/records fixtures/`.
- To back out a phase, `git revert` its commits. Never reset, stash or checkout while another agent may be in the tree.

---

### Phase 1: Start Here becomes stable, Website joins, closed summaries marked (items 3, 13, N3)

Docs only. Safe before a release.

- **Create** `Preparation/Groundwork/Start Here — the stage log to 2026-11-04.md`.
  - It opens with two new lines: what the file is, and that it was moved word for word from Start Here on the day of the move.
  - Then the moved span, both ends included: the line `### Where the project is` through the line `*(Corrected 2026-08-22. Every box below Groundwork was unticked…)*`.
  - The paragraph beginning `A stage is not ticked complete until its **seams**…` is standing guidance. It stays in Start Here.
- **Change** `Start Here.md`:
  - Replace the moved span with a new `### Where the project is` section marked as a live tracker. Six boxes (stages 1–5 ticked, Build open), no dates and no counts, and a link to the moved log.
  - One line: current work is on the board, `Audits/Build/Progress.md` (plain text).
  - One line pointing at the map, once Phase 6 has made it.
  - Under `## The three folders`, add a line in front saying there are four: `Website/` holds the website's plans and pages and is not part of the public source. Add the same line in front of `Conventions.md`'s "The three top folders never mix".
- **Change** `Preparation/Architecture/What Build inherits.md`: a blockquote at the very top saying it is frozen at the Architecture close, its counts are as they were then, and the live counts are in `Coverage.md`. Before writing it, search `Rows/` for the file's opening words to be sure no row quotes that line.
- **Collisions:** the Release Runner patches lines 22, 39, 41 and 51 of `Start Here.signatures.md`; append only. Search `Preparation/` for `Where the project is` and `Stage 6's tracker` before moving anything.
- **Check:** a script compares the moved span with `git show HEAD:Preparation/Groundwork/Start Here.md` and proves it byte-identical; every relative link in both files resolves; `Start Here.md` is under 15 KB.
- **Must not change:** the researcher warning, the six-stage list, the job triggers, the Groundwork list.

---

### Phase 2: the model names leave the documents (item 1)

No roster file is created. Docs only. Safe before a release.

- **The rule, written once in `Preparation/Groundwork/Auditing.md`**, above its `CHANGED 2026-10-22` blockquote:
  - The Creator names the seats for each job. For an audit round that naming is written in the round's `Round info.md` before the round opens. For any other job it is written at the top of the brief.
  - The two auditors in a round must differ from each other.
  - If a named seat cannot sit, fix what can be seen and try once. If it still fails, stop before the consolidator starts and tell the Creator what failed and what fixing it takes.
  - No other model fills the seat without the Creator's word for that round.
  - The consolidator compares the audits in the folder with `Round info.md`. A mismatch stops the round.
  - No document names a standing seat.
- **The same rule's second half in `Preparation/Build/Method.md` §5:** for every job other than an audit round, the seats are in the brief. Nothing else changes there.
- **Correct these live instructions, old words struck and kept:**
  - `Preparation/Build/Method.md` §5, the sentence naming `Claude Opus 5` and `Gemini 3.8 Flash High` (about line 133).
  - `Preparation/Build/Method.md`'s `Allowance stop` paragraph (about line 183): add a dated line in front saying the current limits are the ones in the newest handover on the board, and that the paragraph's figures are the ones true on 2026-10-30. **Do not place anything between that paragraph and the one beginning `It says when a fresh chat is wanted`** — the Release Runner finds the paragraph by being directly before it.
  - `Preparation/Groundwork/Auditing.md`, the model names in its roster paragraphs (leave the dated history and the signatures file alone).
  - `Preparation/Groundwork/Templates/Code Consolidator.md`, its seat line.
  - `Preparation/Groundwork/Templates/Design Mockup Seam Runner.md`, its model lines.
  - Any other template that names a model as a live seat. Search `Preparation/Groundwork/Templates/` for `Opus`, `Gemini`, `Sol`, `GPT`, `Carbon`, `Argon`, `Neon`, `Flash`. Leave dated examples and quoted history.
  - `Audits/Build/Progress.md`'s first block (about line 9): strike the model names, the command lines and the three private memory file names. Keep the shape — several tools, read each one's remaining allowance before starting, never start a job its tool cannot finish — and point to the newest handover for the limits.
- **Replace the private memory with an in-repo paragraph** in the board's header, under *What this file is*: how to read each vendor's remaining allowance — Claude's `/usage`; Codex's newest `~/.codex/sessions/**/*.jsonl`, the `limit_id":"codex"` line; `agy -p "/usage"`. No model names. This is because Codex and `agy` cannot read the runner's private Claude memory, and the board is excluded from the public export.
- **Do not touch:** `Audits/Blender Research/`, any dated decisions record, any `Signatures/` file, and any historical statement of who did what.
- **Check:** the records check (Phase 3) confirms that `Auditing.md` holds the seat rule and that every file named above carries its correction line.

---

### Phase 3: the records check and the hook (N2, items 6-links and 7)

Before Phases 4 to 8, which add checks to it. Safe before a release.

- **Create** `App/Release/Check the records.py`. Python standard library only, under five seconds, no arguments, runs from anywhere. Prints each failure with both places and both values, then exits non-zero.
  1. The Coverage totals on `Coverage.md`'s summary line equal the counts derived from `Preparation/Architecture/Rows/*.md`, by the counting rule Coverage already states. Do not invent one.
  2. Every place the workspace version is repeated agrees with `App/Cargo.toml`. Find them by searching for the current version string and list them in the script.
  3. New broken relative links: only on lines the staged diff *adds*. Skip `Preparation/Architecture/Rows/` and lines starting with `>`. Old breakage is never flagged.
  4. The seat rule exists in `Auditing.md`, and the Phase 2 corrections are present.
- **Create** `App/Release/hooks/pre-commit`, which runs the check. Record `git config core.hooksPath App/Release/hooks` in `App/Release/About this folder.md` and set it.
- **Change:** add the check to `Scout before a hosted run.py`; a dated line in `Templates/Release Runner.md` saying run it before step 1 and a failure stops the release; a line in the board's *What this file is* saying run it before filing.
- **Test:** `App/Release/tests/the_records_check.rs`, with passing and failing fixtures.
- **Check:** passes on today's tree, or reports only true faults, which are filed as ordinary work and not fixed in this phase.

---

### Phase 4: the board rotates, and its top is the now page (items 4 and 2)

Between sittings, never during a release or while a runner is mid-sitting. Only the runner writes the board.

- **Create** `App/Release/File the board.py`. It splits `Progress.md` only at lines beginning `**HANDOVER, 2026-`, `> **HANDOVER, 2026-` or `## `. A block's month is the first date on its first line; a block with no readable date stays joined to the block above, never guessed. It keeps the header and the newest three handover blocks; everything else moves, in order, into `Audits/Build/Progress — YYYY-MM.md` in the same folder. Each month file opens with two new lines saying what it is and that it was moved word for word. The dead September sections (about line 6448, *Waiting on the Creator* and *Stubbed, faked…*) move with September.
- **The script refuses to write** unless the kept board plus every month body equals the old board byte for byte, apart from the added header lines and one pointer line.
- **Change:** a line in the board's *What this file is* pointing at the month files; a rule in Method and the board that each new handover opens with three labelled lines, **Next:**, **Waiting on the Creator:** and **Checks owed:**, and that a later update in the same sitting is a new block, never an edit. Open Threads' Due now is pointed to, never copied.
- **Search** `Preparation/` and the templates for instructions that send readers to the board's *Waiting on the Creator* or *Stubbed* sections; give each a pointer line naming the September file.
- **Add to the records check:** fail if the board holds more than five handovers, if it is over twice its size after the first rotation, or if the newest block lacks the three labels. Apply the label rule only to blocks dated after this phase.
- **Check:** the byte test passes; every relative link in the month files resolves to the same target it had in the old board.

---

### Phase 5: the public export as a script, receipts, secret scanning (N1, N4, item 9's secret check and floors)

Land between releases. The first release after this runs the script and the hand steps and compares them.

- **Create** `App/Release/Make the public tree.py <commit> <empty folder>`. It does exactly what `Release Runner.md` step 5a says: the `git archive` list, the two drafts copied to the root, the nine signature-line patches and the one Method paragraph patch — each found by its starting words, never a line number, and stopping if not found; a check that each patched file differs only in its named line or paragraph; no link into `Audits/`; and a privacy scan that stops on `/Users/`, `/private/`, `~/.ssh/` (except the one allowed patch), private key headers, the Creator's personal email, IPv4 addresses outside fenced examples, and token-shaped strings. The leak allow-list the board already names becomes a list in the script, each entry with a reason.
- **Floors preflight**, in the same script with `--release`: read the last published release with `smoozy-release check` and compare it with the three floor values in `trust.rs`, by Release Runner step 3a. A mismatch stops the release.
- **Receipt:** Release Runner step 8 gains a dated line to write `Audits/Build/Releases/<version>.md` with the commit, toolchain, platforms, skips, first result, reruns and the evidence files it rests on. With `--release` the script refuses if the previous version's receipt is missing. Before the first run, write the 0.4.2 receipt from the board's 0.4.2 account.
- **Secret scanning, approved 2026-11-29.** Turn on secret scanning and push protection on `a-kislyakov/Smoozy` and `a-kislyakov/Smoozy-releases` with `gh api -X PATCH repos/<owner>/<repo> -F security_and_analysis.secret_scanning.status=enabled -F security_and_analysis.secret_scanning_push_protection.status=enabled`, then read the setting back and paste the result into the receipt. If the token is refused, say so and leave it to the Creator; do not retry with different credentials.
- **Change** `Release Runner.md`: a dated line in front of step 5a saying run the script; keep the hand steps below word for word, because they are the specification it follows.
- **Check (the proof):** run the script on the 0.4.2 release commit, diff the folder against a fresh read-only clone of the public source at tag `v0.4.2`; they must be identical. Report any difference either way.

---

### Phase 6: the map (item 6)

- **Create** `App/Release/Make the map.py`. It writes `Preparation/Groundwork/Map.md`: one line per markdown file in `Preparation/`, `Website/` and the `App/*/About this folder.md` files, skipping `Signatures/` and `Sources/`. Each line has the path as a link, the stage, and the file's opening purpose line, which Conventions requires. A file without one is listed under *No purpose line*, not failed. It also writes `Audits/Map.md`, one line per folder: path, file count, first and last dates in the file names.
- Link the map from Start Here.
- **Records check:** fail if either map differs from a fresh run, with the command to rerun. **Check:** a fresh run changes nothing and every link resolves.

---

### Phase 7: the build pinned and vetted (item 9)

Not in the week before a release.

- **Pin the compiler, approved 2026-11-29.**
  - Create `App/rust-toolchain.toml` naming the version `rustc --version` reports on the Mac at the time of the work, and record that reading in the commit and the signatures line. Read the file's format from rustup's own documentation and keep the source.
  - Replace `stable` with that version in `.github/workflows/desktop-build.yml` and `.github/workflows/shell-measurement.yml`.
  - A dated line in `Preparation/Build/Method.md` beside the 2026-09-03 ruling: the Creator overruled it on 2026-11-29; the compiler is fixed, and moving up is ordinary maintenance at the start of a release cycle.
  - Update the public README draft's tools line, which says `Rust (stable)`, to name the pinned version.
  - Records check: the toolchain file, both workflows and the README draft name the same version.
- **Licences:** extend `notices.py`. Licence names seen today go into `App/Release/approved licences.txt`, each with a link to its entry on the Free Software Foundation's list of GPL-compatible licences, kept as a source. A licence not on the list fails the notices step.
- **Advisories:** `cargo audit` in `--release` mode in Phase 5's script. Findings go into the receipt and never block.
- **Lint baseline:** run clippy's correctness group once, workspace-wide, `-j 2`, into `Audits/Build/Lint baseline, <date>.md`. If clean, add it to the scout; if not, file the findings as ordinary work.
- **Not done:** format checks, update bots, push-triggered CI.

---

### Phase 8: the word check (item 8)

- **Source of the list:** `Audits/Build/The last words sweep — what landed.md` and the sweep briefs. Take only the phrases those sweeps changed, and the banned words in `Website/Rules.md`, each quoted with where it came from. Find how step 13 derived "every string of prose" and reuse that derivation.
- **Create** a test in `App/Desktop app and delivery/tests/` that walks those strings, including Telegram messages, and fails on a listed phrase. Add a records-check rule that does the same for `Website/Site/*.html`.
- Code comments, documents and verbatim Blender or server output are not checked.
- **Check:** passes on today's tree; a fixture holding one listed phrase fails.

---

### Phase 9: the mutation pilot (item 10)

Last. The build slot must be free. Run in the background.

- Install `cargo-mutants`. Its flags come from its own documentation.
- Run it on queue recovery only: the files in `App/Queue & History — machine/src/` named in `Audits/Build/Fable review/The delicate pieces — the scout's report.md`. Clean baseline first, cap at two hours, `-j 2`.
- Write `Audits/Build/Mutation pilot — queue recovery.md`: for each surviving change, say whether it breaks a written promise, and name the promise. Never a gate.

---

### Also

- Label the two `#[ignore]` tests that have no reason: `App/Release/src/the_mac_bundle.rs:1945` and `App/Rented-server runtime — program/tests/the_program_runs.rs:6270`.

---

## 4. Before or after the next release

- **Safe any time between sittings:** Phases 1, 2, 3, 6, 8, and the two test labels.
- **Not during a release sitting:** Phases 4 and 5.
- **Not in the week before a release:** Phase 7's pin.
- **Whenever the build slot is free:** Phase 9.

## 5. Done means

- Start Here is under 15 KB and its moved log is findable and byte-identical.
- No document names a standing seat; the seat rule is in Auditing and Method; each corrected file carries its correction; a round without its seats in `Round info.md` cannot close.
- The board holds at most five handovers and its history sits beside it, byte-identical.
- `Check the records.py` passes and runs from the hook, the scout and the Release Runner.
- The public tree script rebuilds 0.4.2 exactly.
- The compiler is pinned in one place and the workflows, the Method and the README draft agree with it.
- The map is current, the word test passes, the licence list exists, and the receipts are in place.
- No line was removed from any record or signature except the named, byte-checked moves.
- The board's newest handover says all of the above, with commits, and everything is pushed.

## 6. What stays as it is

- Every existing word in `Preparation/` and `Audits/`, the struck figures, the signatures and decisions records, and the old broken links in the trail.
- `Smoozy.html` as one file, licence data included.
- `Open Threads.md` as it works now.
- The exact `=` pins in `App/Cargo.toml`.
- The hand-started CI.
- The opt-in `#[ignore = "…"]` tests.
- The Coverage gate and its quoted links.
- The audit blindness to `Audits/` and the Blender researchers' entry route.
- Product scope: no split renders, no paid weekly rental test, no public stories.
