# Open Threads

Deferred items and open questions that don't belong to any single document yet — parked here so they're not lost, and revisited at the right stage.

This is a **live tracker**, like the checklists in `Start Here`: it describes work that is still open, and each item is deleted as it closes.

## How this file stays alive

Every item ends with a **Due** line, in one of three shapes: a stage (`at Architecture`), an event (`when Blender 5.3.0 is released`), or a condition that may never fire (`only if auditor blindness proves leaky`). The line is there so that *what is due now* can be answered by scanning rather than reading the whole file. Anything added here without one is not parked, it is lost.

Whatever has fired is lifted into **Due now**, at the top. Opening this file should answer the question in seconds.

The read happens at every **close** — a research topic closing, an audit round closing, a stage closing. That runner moves what fired into **Due now**, deletes anything that closed, and offers what fired to the Creator as work rather than as a note.

**Two standing rules about Due lines:**

- **Nothing is added here with a Due naming unapproved Blender research or a rented machine to answer a question** (Creator-stated, 2026-08-31, unless lifted by the Creator for a specific topic). An item that would have wanted either is written as permanently unresolved in the document that owns it, with what breaks stated there, rather than parked here waiting for an event that will not happen.
- **A close that finishes work deletes its item here on the same day.** Leaving closed items marked in place turns a live tracker into an archive nobody can scan; git and `Audits/` hold the history.

---

## Due now

### Manual update dialog

**Due:** on the next native test copy. Run [Check for updates](../Design/Whole%20app.md#checking-for-updates) with fast and slow replies. Check for a single backdrop, keyboard focus inside the dialog and no flash of About. Exercise Retry and Close, and confirm a skipped offer can be requested again without starting an install.

### SSH keys on All servers

*Creator-approved, 2026-12-03, note 15.* The [mockup](../Design/Mockup/SSH%20keys%20on%20All%20servers.html) and the Specs for [Keys](../Specs/Keys.md), [Servers](../Specs/Servers.md#adding-a-server), and [Whole app](../Specs/Whole%20app.md) describe the move onto All servers, including the draft that starts with a key already selected.

**Due:** on the next native test copy. The grid, Add from a key, picker, and navigation are built and checked at the desk. Walk the same flows in the native window, including the system file chooser and clipboard. Check the [explicit key list and one-time upgrade](../Specs/Keys.md#where-keys-fits) on a disposable profile. Confirm removal leaves the files available to add again.

### Blender 5.3's released documentation, read against the beta's

*Parked 2026-10-18 under the Creator's reopening of research for 5.3 (`Preparation/Blender Research/Method.md`, *Reopened for Blender 5.3 alone*); lifted to Due now on 2026-11-27 because Blender 5.3.0 released on 2026-11-10.*

Every 5.3 answer in `Preparation/Blender Research/` comes from the 5.3.0 Beta built 2026-10-16 and documentation copied on 2026-10-11. Copy 5.3.0's released manual, API documentation and release notes into `Blender Sources/`, compare them page by page with the beta snapshot, and re-ask only the questions whose pages moved. Fold any changed answer into its comparison, the joined answers that cite it, and `Preparation/Blender Research/What 5.3 changed.md`. `Audits/Blender Research/Progress.md` sets out the steps.

**Due:** now, on the Creator's word to run the re-read.

### Simulation stepping — open for discussion with the Creator

*Creator-stated, 2026-11-04: "I think this all needs careful consideration and discussion."*

Nothing changes about *when* Smoozy steps through earlier frames before rendering until that discussion is held. Two points remain on the table from `Audits/Build/Blender 5.3/The film's faults — what each one is.md` and `Audits/Build/Blender 5.3/The Linux check of simulations and the film's faults — what happened.md`:
- Smoozy never reads a simulation's own start and end frames (untested).
- A baked geometry-nodes simulation still pays the full stepping cost unless the user switches *Prepare simulations* off (`Preparation/Specs/Rendering.md` says a baked simulation pays nothing; on the launch film's shot, stepping added 10 minutes before the first sample).

**Due:** when the Creator opens the discussion.

---

## Parked

### Windows signing through SignPath: what stays unknown until tried (2026-11-01)

*From `Audits/Build/Step 10c/Windows signing through the free open-source route, plan pass — what was done.md`; `Preparation/Architecture/Desktop app and delivery.md` E7a, E8a, and Z17 item 6.*

- **Whether SignPath accepts Smoozy.** Two parts may need explaining: the root-certificate list's licence and the update check (`Desktop app and delivery` E7a).
- **Whether SignPath Foundation's certificate chains to Microsoft's Trusted Root Program** (what Smart App Control admits) and **carries a timestamp** so installed copies stay valid after certificate expiry — both read off the first signed file.
- **What Smart App Control and SmartScreen show on a real Windows 11 desktop** for a first download and a self-placed update (`Desktop app and delivery` Z17 item 6), and **whether revocation stops already-installed copies from starting**.

**Due:** the first when SignPath answers the Creator's application; the second at the first signed Windows release; the rest only if desktop Windows 11 hardware is at hand or SignPath revokes.

### A reader for Blender 5.3's colour-substitution lines (2026-11-02)

*Tagged for `Preparation/Architecture/Queue & History.md` E13a and §18 item 27.*

`Queue & History` E13a's colour-substitution note on a finished job is unbuilt across versions. *Dependencies 15* quotes 5.3's printed lines from the Mac beta; once the 5.3.0 release re-read confirms those lines held, a reader for 5.3 can be built. 5.4's text has not been read.

**Due:** after the Blender 5.3.0 documentation re-read in **Due now**.

### Four questions owed to Blender Research (2026-11-11, 2026-11-22)

*From `Audits/Build/Fable review/Sitting 5 — what landed.md` and `Audits/Build/Step 11/Round 4, two files at once — what landed.md` (`Preparation/Architecture/Dependency Upload & Remap.md` A3 and M14b). To be put blind on question sheets if the Creator opens research for them:*

1. A collection is placed in a scene only as an instance on another object. Is an object inside that collection listed among the scene's own objects when read from Python?
2. Such an object carries an unbaked physics simulation. When the scene renders from a frame after the simulation's first frame, what state is the simulation in on that frame?
3. A File Output node writes a frame whose number is below zero. What is the exact file name, with a run of hash marks in the node's file name and without one?
4. Smoozy keeps one path-fixed copy per linked `.blend` on a server, saved by whichever Blender version ran the check (`Dependency Upload & Remap` A3). Does a linked `.blend` saved by one Blender version render the same when opened by another Blender version?

**Due:** when the Creator opens a Blender Research pass for any of them, or if a user hits one.

### Smoozy installing add-ons on a server (2026-10-08)

*Parked on the Creator's ruling (`Audits/Build/Step 10c/The Creator's rulings on add-ons and a file's scripts, 2026-10-08.md`): "Let's ditch add-ons for now... Maybe someday when I have all the add-ons that fit the criteria of running at render time myself I will get back to it. But right now — we're not building it."*

Covers `Preparation/Specs/Server Setup.md` § *Add-ons* and `Preparation/Architecture/Server Setup.md` §6 (`Server Setup` A1 to A9). Pre-load still flags a file whose engine the chosen Blender lacks, and Render Settings says so without offering an install. When revisited, read the two scouts in `Audits/Build/Step 10c/Render engines for Blender — a web scout, 2026-10-08.md` and `Add-ons needed at render time — a web scout, 2026-10-08.md`.

**Due:** when the Creator holds the add-ons that run at render time and asks to revisit it.

### Before any release raises the protocol version above 1 (2026-09-29)

*Tagged for `Preparation/Architecture/Telegram.md` B9a and B12, and `Preparation/Groundwork/Templates/Release Runner.md`.*

`Telegram` B9a's *older version* message rides on an acknowledgement that `Telegram` B12 does not write for button taps or `/status` requests. While every release speaks protocol version 1, nothing meets this. The day a release raises the protocol version, taps against servers still running an older server program will time out as *did not respond* unless `Telegram` B9a and B12 are updated first.

**Due:** before any release raises the protocol version.

### Guarding against a mistyped high release number, and checking signature before floor (2026-11-11)

*From `Audits/Build/Fable review/Sitting 3 — what landed.md` and `Sitting 4 — what landed.md`; `Preparation/Architecture/Server protocol and transfers.md` B9.*

- **No upper-jump guard on the release sequence number:** typing a number far too high at release time is accepted and becomes every updated copy's permanent floor, which would make those copies refuse later lower-numbered releases.
- **Sequence floor checked before manifest signature:** in `App/Server protocol and transfers/src/release/verifying.rs` (`verify_before_download_against`), a release file whose sequence number was tampered downward is refused for its low number (*This Smoozy is older than one used here before*) before its signature is checked. It is still refused, with the wrong reason.

**Due:** when the release tool or `App/Server protocol and transfers/src/release/verifying.rs` is next changed.

### No upper limit on packet length from a server's file service (2026-11-12)

*From `Audits/Build/Fable review/Sitting 7 — what landed.md`; `App/Server protocol and transfers/src/subsystem/client.rs` (`read_one_packet`).*

The client reads a four-byte packet length from the server's file service and allocates that many bytes (up to 4 GB), whereas Smoozy's command channel caps replies at 1 MB. Only a broken or hostile server hits this, costing memory for up to two minutes. Adding a cap requires reading and dating the file-transfer specification's published packet limit first.

**Due:** at the next change to `App/Server protocol and transfers/src/subsystem/client.rs`.

### Hosted-run timing flakes (2026-11-07, 2026-11-24)

*From `Audits/Build/Step 11/The release of 0.3.0 — what happened.md` and `The release of 0.4.2 — what happened.md`.*

On slow hosted Linux runners, `App/Scenarios/tests/the_connection_drops_while_rendering.rs` (line 794) and three timing tests in `sessions.rs`, `a_line_cut_silently_under_a_real_connection.rs`, and `the_found_files_sent.rs` occasionally fail on tight timing windows and pass on rerun.

**Due:** the next build sitting on scenario or test stability.

### On RunPod, Smoozy does not restart after a pod restart (2026-09-27)

*Tagged for `Preparation/Architecture/Server Setup.md` F1 step 3 and `Preparation/Architecture/Rented-server runtime.md` K10.*

RunPod containers survive a pod restart with their disk intact (Smoozy's files, Blender, jobs and frames remain), while Smoozy's background keeper is not started again (`Server Setup` F1 step 3 assumes containers restart their own keeper, and RunPod's `/pre_start.sh` / `/post_start.sh` route was seen once on a base image without published documentation). The app truthfully reports *Smoozy isn't responding.*

**Due:** when RunPod boot handling or `Server Setup` F1 is next opened.

### Old upload requests and transfer records are never retired locally (2026-09-27, 2026-09-29)

*Tagged for `Preparation/Architecture/Desktop app and delivery.md` §5 and `Preparation/Architecture/Server protocol and transfers.md` S28.*

Transfers lists every upload request ever recorded, `the_underway_shape.rs` reads all transfer records, and start-up sweeps every failed, stopped, or stalled download record without retiring old rows.

**Due:** when Transfers history or start-up speed is next opened, or if long use slows either down.

### Untested Linux password store and Windows/Linux notification edges (2026-09-18, 2026-11-01)

*Tagged for `Preparation/Architecture/Security and licence.md` S3 and S4, and `Preparation/Architecture/Desktop app and delivery.md` T28 and T30.*

- `LinuxSecretService` in `App/Desktop app and delivery/src/platform/secrets.rs` ignores its deadline parameter and has never been tested against a real desktop Linux password store.
- On Windows, notifications are popups only and vanish if missed (keeping them in the notification centre requires registering a component server).
- On Linux, desktop focus rules may leave the Smoozy window behind other windows when a notification is clicked (`ActivationToken` is unread).
- Starting a `--throwaway-copy` on Windows would overwrite the user's real `Smoozy.lnk` Start-menu shortcut.

**Due:** before any agent runs a throwaway copy on Windows; the rest if a Linux or Windows user reports an issue or desktop hardware is at hand.

### Older Macs show no focus ring inside boxes after a click and Tab (2026-11-10)

*From `Audits/Build/Twenty-ninth notes/Piece A1, the ring after a key — what landed.md`.*

macOS 11, macOS 12, and Ventura/Sonoma without Safari 18.4+ ignore the focus-ring call after a mouse click, so Tab inside a dialog shows no ring there (Tab navigation and text selection still work).

**Due:** if a user on an older Mac reports it, or when Smoozy's minimum macOS version moves past those releases.

### Smaller open edges from the 5.3 and November reviews

- **Real-line timing of a bake-folder upload** after the 2026-11-06 batching fix (`Audits/Build/Blender 5.3/A bake folder's send, and the stale reading words — what landed.md`).
- **A restarted download of a file that grew on the server** updates the file row's size while keeping the request bar's old total, so the bar can look full shortly before finishing (`Audits/Build/Fable review/Sitting 7 — what landed.md`).
- **A quit during a download's final step** where the local folder later refuses reading holds that server's auto-downloads until a launch where the folder can be read (`Audits/Build/Fable review/Sitting 7 — what landed.md`).
- **A finished job whose files are still auto-downloading** (`Download` E2) shows *ended* with a moving count because `Preparation/Design/Transfers.md` gives that interval no separate label.
- **Server file names that are not valid text** still cannot cross the transfer seam (`Audits/Build/Seam decisions/Paths across the transfer seam — the work list.md`).
- **Process guardrails:** making the Rule 7 decisions-record line mechanical (`Conventions.md`), or enforcing auditor blindness with a stripped folder copy (`Auditing.md`), only if either instruction ever proves leaky in practice.

**Due:** if a live pass or user meets one, or when the owning file is next opened.

---

## Product wants, not yet in any spec

The Creator put the ten notes from the latest Mac test copy (`Audits/Build/The Creator's notes on the Mac test copy, 2026-11-27/Notes.md`) ahead of the parked product wants below.

### Big-picture product review wants — verify before implementing (2026-11-27)

*Raised in a read-only product review with Gemini 4 Neon (High) on 2026-11-27 and agreed by the Creator as candidates worth investigating. **Nothing below is approved for immediate implementation.** All twelve are product wants under Rule 7.*

**Mandatory gate before any work starts (Creator-stated, 2026-11-27):** Before writing specs, changing designs, or building any item below, **Sol or Opus must independently verify every claim against the current code in `App/` and the plans**, check for hidden traps or conflicts with settled rules, and bring any corrections, pushback, or revised shapes back to the Creator. **Implement an item only after its claims are verified and the Creator confirms.**

1. **Default Workspace folder on the biggest disk (NEEDS MULTI-MODEL DISCUSSION FIRST).**
   - **Special process (Creator-stated, 2026-11-27):** Do not design or build this solo. **Talk it out in a back-and-forth between models first; ask the Creator which model to discuss it with before starting.**
   - **The want:** Shield ordinary users from the raw Linux filesystem (`/root`, `/home/ubuntu`, `/mnt/...`, `/usr`, `/etc`) while still letting power users roam freely. Setup already finds the biggest writable disk (`job_disk`); the idea is for Setup to create one visible `Workspace` folder there, have Files open inside it by default (showing a clean path rooted at `Workspace`), allow stepping out into the raw server filesystem whenever needed, and give a clear visual cue plus a one-click way back into `Workspace` if the user veered off into raw Linux folders. Also weigh whether fallback outputs for foreign paths should land in `Workspace` by default.
   - **Enters at:** Specs (`File Browser`, `Server Setup`, `What a job writes`), then Design, Architecture, Build.
   - **Verify:** `App/Desktop app and delivery/src/surface/files.rs`, `App/Server Setup — machine/`, `Preparation/Specs/File Browser.md`, `Preparation/Specs/Server Setup.md`.

2. **Camera override in Render Settings.**
   - **The want:** Let the user pick which camera in the scene renders, alongside scenes, view layers, frame range, samples, resolution percentage, engine, and device (and weigh whether picking multiple cameras is worth it or too much).
   - **Open Blender check:** Timeline markers bound to cameras override `scene.camera` on frame changes. Verify how Blender handles camera overrides alongside camera-bound markers (and remember the standing rule on Blender research / controlled tests) before promising any behaviour.
   - **Enters at:** Specs (`Render Settings`, `Rendering`, `Queue & History`).

3. **Opt-in *Connect on launch* per server.**
   - **The want:** A per-server toggle (off by default) that connects to that server automatically when Smoozy opens, keeping the default explicit-connect behaviour unchanged for any server where it is off.
   - **Enters at:** Specs (`Servers`), then Design, Architecture, Build.

4. **Paste an SSH command into *Edit server* too.**
   - **The want:** Support the same `ssh ...` paste parsing already in *Add a server* inside *Edit server* as well, for paused and restarted rentals (Vast.ai, RunPod, etc.) whose port or host changes on restart.
   - **Enters at:** Specs (`Servers`) and Design (`Servers`).
   - **Verify:** `App/Desktop app and delivery/web/servers.js` and `App/Desktop app and delivery/src/surface/servers.rs` (claimed present only in Add, absent in Edit).

5. **Prevent idle sleep while uploads or downloads are running.**
   - **The want:** Hold an operating-system idle-sleep lock while uploads or downloads are actively moving (never fighting lid-close sleep), either by default or behind a Settings switch.
   - **Rule check:** Deliberately revisits `Preparation/Specs/Whole app.md` (*Where Smoozy's job stops*: *"a laptop that goes to sleep with transfers running is doing what its owner set it to"*). Verify how idle-sleep assertions behave on macOS, Windows, and Linux before promising.
   - **Enters at:** Specs (`Whole app`, `File Browser`, `Download`), then Architecture, Design, Build.

6. **Confirm before quitting while transfers or server setup are running.**
   - **The want:** Ask for confirmation before closing the window or quitting **only** when uploads, downloads, or a server setup are actively running (keeping instant quit when idle), saying that active transfers/setups will stop while renders on servers keep going.
   - **Enters at:** Specs (`Whole app`), then Design, Architecture, Build.
   - **Verify:** `App/Desktop app and delivery/src/main.rs` and `App/Desktop app and delivery/src/surface/menus.rs` (claimed app updates warn about stopping transfers and setups, while plain close/quit exits immediately).

7. **Pre-flight server free-space warning before a big upload.**
   - **The want:** Before starting an upload (plain or Dependency Check), compare total upload size against available space on the destination disk; if it will not fit, warn upfront with *Upload anyway* and *Cancel* rather than uploading until the disk hits 0 bytes.
   - **Enters at:** Specs (`File Browser`, `Dependency Upload & Remap`), then Design, Architecture, Build.
   - **Verify:** `App/Desktop app and delivery/src/uploading.rs` and `App/Desktop app and delivery/src/the_found_files_sent.rs` (claimed free space is only checked after a write refusal).

8. **Pre-flight local free-space warning before a big manual download.**
   - **The want:** Mirror item 7 on the local side: once a manual download finishes counting remote files and sizes, compare total bytes against free space on the destination local drive and warn upfront with *Download anyway* and *Cancel* if it will not fit.
   - **Enters at:** Specs (`Download`), then Design, Architecture, Build.
   - **Verify:** `App/Desktop app and delivery/src/downloading.rs`.

9. **Pause queue / hold waiting jobs on a server (and in Telegram).**
   - **The want:** Let the user pause a server's queue (or hold waiting jobs) so the currently rendering job finishes normally without starting the next job in line, and resume when ready — without cancelling queued jobs and losing their setups. Also weigh mirroring pause/resume queue in Telegram under Telegram's rule that it offers the app's actions.
   - **Enters at:** Specs (`Queue & History`, `Telegram`), then Design, Architecture, Build.
   - **Verify:** Existing held-job machinery in `App/Queue & History — machine/` and `App/Rented-server runtime — program/`.

10. **Search and filter in History and Files.**
    - **The want:** A lightweight filter control (and `Cmd/Ctrl+F`) in History (by job name, file, scene, or server) and in Files for large folders.
    - **Enters at:** Specs (`Queue & History`, `File Browser`) or Design, then Build.
    - **Verify:** `App/Desktop app and delivery/web/the-history.js` and `App/Desktop app and delivery/web/files.js` (claimed neither currently has search or filter).

11. **Pause and resume active transfers.**
    - **The want:** Let the user pause and resume an active upload or download (or pause all transfers) without cancelling the request or discarding partial uploads, for moments like calls on a shared connection.
    - **Enters at:** Specs (`File Browser`, `Download`), then Design, Architecture, Build.
    - **Verify:** Interaction with partial-file staging, auto-download, and transfer queue in `App/Desktop app and delivery/src/uploading.rs`, `downloading.rs`, and `web/transfers.js`.

12. **In-app Light / Dark / System theme switch.**
    - **The want:** An appearance choice (`System`, `Light`, `Dark`) in Settings so artists can keep Smoozy dark while their OS is light or automatic.
    - **Enters at:** Specs (`Whole app`) and Design (`Whole app`, `Settings`), then Build.
    - **Verify:** `App/Desktop app and delivery/src/main.rs` and `web/settings.js` (claimed Smoozy currently only follows OS theme).

**Checked and confirmed, 2026-11-28.** Opus checked every claim (the check: `Audits/Build/Product review wants, 2026-11-27/The check.md`). The Creator: *"As for wants — I agree with your suggestions, including on dropping some."* So: each is built in the check's reshaped form; **11 (pause and resume transfers) is dropped**; 8 is folded into 7 as one free-space rule; 12 goes ahead, replacing the ruling of 2026-08-10; 2 and 5 need their research first; 1 goes to its model talk with Gemini 4 Carbon medium. Work starts after the ten notes. **Want 1 designed and approved, 2026-11-29:** a `projects` folder beside Smoozy's on the biggest disk, Files opening there, *Go to projects* as the only cue, the real path kept, fallback outputs unchanged — the Creator: *"You had some questions and your leans on all of them — I agree."* (the design: `Audits/Build/Product review wants, 2026-11-27/Want 1 design/The design — what we settled.md`)

~~**Due:** when the Creator asks Sol or Opus to review and verify these wants (with item 1, Workspace, explicitly going to a multi-model back-and-forth first, using the partner model the Creator names).~~

---

### Earlier parked wants

- **Reading a file in Render Settings also checks its dependencies, and the reverse** *(Creator-stated, 2026-10-11; deferred 2026-10-13).* Either read starts the other on the same file and Blender where none is already running or done. Planned text from commit `ec71463d` and piece N4 in `Audits/Build/Step 10c/The Creator's eighth notes 1 to 4 and ninth notes — what each piece is, which files it owns, and in what order.md` are ready to restore when wanted. **Due:** when the Creator asks for it (enters at Specs).
- **Files' picture viewer showing OpenEXR, TIFF, Targa and HDR** *(2026-10-31).* Today the viewer shows PNG and JPEG and offers *Download* for working formats; supporting them needs the server's Blender to make a viewing copy. **Due:** when the Creator asks for it (enters at Specs `File Browser`).
- **Leaving Smoozy's own marker lines out of shown or sent output logs** *(2026-10-31).* Hide `SMOOZY-MATERIAL` lines when displaying or sending Blender's output log while keeping the stored log whole. **Due:** when the Creator asks for it.
- ***Copy path* on a job's *Writing to* link and a dependency row's location** *(2026-10-24).* Neither path can be selected as text because clicking acts on the row or link. **Due:** when the Creator asks for it (enters at Design).
- **Matching files whose names differ only in Unicode accent form in the dependency check** *(2026-09-29, 2026-10-01).* A macOS decomposed filename (`и` + combining mark vs `й`) is not matched to a `.blend`'s composed path unless offered like a case difference. Offered to the Creator after the thirteenth pass. **Due:** the Creator's word (enters at Specs `Dependency Upload & Remap`).
- **Telling the user when a render ran out of memory or spilled into system RAM** *(Creator-stated 2026-08-06; 2026-09-30).* Detecting out-of-memory kills (`status -9`) or heavy GPU memory spill onto system RAM and saying so on the job entry. **Due:** when the Creator asks to weigh it (enters at Specs `Rendering` and `Queue & History`).
- **Two computers using one server** *(2026-11-10).* Today Smoozy assumes one desktop per server setup; a second computer can clash with a running render or split journal events. **Due:** when the Creator decides whether to support it, refuse it with a plain message, or leave it past Smoozy's line.
- **Showing the server's own reason when a job submission is refused** *(2026-11-11).* Render Settings says *Not submitted. The server did not accept the job.* without showing the server's reason (such as a full disk or unreadable file). **Due:** when Render Settings' error words are next opened (enters at Design).
- **One-tap Telegram bot creation** *(2026-08-25).* Replacing the BotFather copy-paste walkthrough with Telegram's pre-filled manager-bot flow, at the cost of Smoozy operating a standing manager bot of its own. **Due:** if the Creator ever wants to replace the walkthrough (enters at Specs `Telegram`).
- **Removing empty `.smoozy-staging` folders after an upload finishes** *(2026-09-30).* Hidden by default since *Show hidden files* landed, though still left on disk and visible when hidden files are shown. **Due:** if the Creator wants them cleaned up (enters at Architecture `Server protocol and transfers` S1).
- **Answering or dropping held jobs left by an earlier setup of the same server** *(2026-10-01).* If a server is removed with *Leave it running* while first-frame checks are held and then re-added, those held jobs block replacing Smoozy's server program (`Rented-server runtime` G21 to G23). **Due:** if the Creator wants an in-app way to clear them without renting a fresh server (enters at Specs).
