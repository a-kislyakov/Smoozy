# File Browser

*What a server's files look like, how they are managed, and what the user meets when uploading onto something already there or deleting something in use. The conventions it follows are the [whole-app Design](Whole%20app.md)'s and are not restated here.*

## Where it sits

**It is a server's main face**, the first of that server's two tabs, and it fills the server's screen. That follows from the [File Browser spec](../Specs/File%20Browser.md): one server is browsed at a time, and an upload lands wherever the user is standing, so moving between servers is the rail's job rather than a control inside the browser.

**Connections.** It serves the [File Browser spec](../Specs/File%20Browser.md). A double-click on a `.blend`, or *Render settings…* with one chosen, opens [Render Settings](Render%20Settings.md) as a panel over it. *(Corrected 2026-10-06: this said choosing a `.blend` opened it.)* It shares its screen with [Server Setup](Server%20Setup.md), the other tab. Transfers it starts are watched in [Transfers](Transfers.md).

**Each server keeps its own folder for as long as Smoozy is open.** Going to another server and back opens the folder you were in on that server. Where that folder is gone, Files opens the server's home folder, or `/` where the server reports none. ~~A server not yet browsed opens at `/`, as before.~~ **A server not yet browsed opens in the login's home folder**, or `/` where the server reports none, and the path shows the whole of it — `/`, `home`, then the house and `ubuntu` — so going up shows where home sits. *(Changed 2026-11-17, the Creator's note 6 on the 0.4.0 test copy: on a server whose home is `/home/ubuntu`, Files opened at `/`, the house sat inside a folder called `home`, and the user did not know where to go first. The build runner's ruling; the [architecture](../Architecture/File%20Browser.md) N1a. No auditor has seen it.)* **On a set-up server whose `projects` folder is there and the login can write to it, Files opens in `projects` instead of the home folder, and there too where the folder kept for the server is gone** — *Server / ephemeral / projects*, the real path. Everywhere else it opens as above. *(Changed 2026-11-29, Creator-stated: want 1 of the product review, confirmed 2026-11-28; the design approved 2026-11-29. The [architecture](../Architecture/File%20Browser.md) N1b. No auditor has seen it.)* A folder handed over from another screen (*Show outputs*, a panel's file name) still opens that folder, and it becomes that server's folder. *(Added 2026-11-17, the Creator's note 8 on the 0.4.0 test copy: switching servers sometimes went back to the top folder. The build runner's ruling; the [architecture](../Architecture/File%20Browser.md) N1a. No auditor has seen it.)*

## The list

**A path along the top**, each part of it clickable, with the actions beneath.

**A refresh icon sits at the toolbar's right end**, after everything else on it, so nothing that comes and goes in the toolbar moves it. Its word on hover is *Refresh*, opening leftward, inside the window. The path bar holds the path alone. It reads the folder being shown again, with its free space, exactly as opening it does, so a folder size counted earlier goes back to a dash. While the listing is stale it is unavailable, like every act that needs the server, and while the read runs it takes the underway shape on the control. *Added 2026-11-09, the twenty-eighth notes, note 9: "A refresh button in the file browser." The build runner's ruling; the act is the [architecture](../Architecture/File%20Browser.md)'s L17 re-read of the folder the browser stands in, and L27 already says a counted size goes. No auditor has seen it.* *Changed 2026-11-10, the Creator's twenty-ninth notes, note 2: "I think it should be in the same button bar as the other file browser buttons." Until then it sat at the path's right end, where file managers keep it, not among the acts on files. The build runner's ruling. No auditor has seen it.*

**The file manager's eight are icons; Smoozy's two are words.** Upload, download, new folder, rename, cut, copy, paste and delete are the same eight in every file manager an artist has ever used, so the shape is read faster than the word — and eight words across the top spends most of the row's width on controls rather than on files. **Render settings…** and **Check dependencies…** keep their words, because they are Smoozy's own and nobody has an icon for them. Label: **Creator-stated** (2026-08-13).

**Every icon carries its word on hover and on keyboard focus.** An icon is a reminder, never a first explanation, and the one time a user has to hunt is the time they are new.

**Four things per file**, which is what the [File Browser spec](../Specs/File%20Browser.md) settles Smoozy knows: name, kind, size, and when it last changed. A `.blend` carries a fifth — the Blender version it was saved with — as a small tag on its name rather than a column, since only one kind of file has one. The tag keeps its width when a long name shortens; the whole name reads on hover.

**A folder's Size shows a dash until the user asks.** *Calculate size* on the folder's menu puts *Calculating…* in that row's Size cell, then the total in the same form a file's size takes — *12.4 GB*. Where some folder inside could not be read, the cell says *at least 12.4 GB*. Hovering a total shows what it counted — *1,204 files, 87 folders* — and on *at least*, *Some folders could not be read.* as a second line. A count that fails says *Failed* in the cell, with the reason on hover. The figure stays until the folder's parent is listed again — opening the folder and coming back, or any act that reads the parent again — and then the dash returns. A sort by size uses the figure where a folder has one; an uncounted folder sorts as before. Added 2026-10-30, Creator-stated, the twenty-third notes, note 2: *"let's add a button in the right-click menu to calculate a folder's size."* Bounded by the [architecture](../Architecture/File%20Browser.md)'s L24 to L28. No auditor has seen it.

**Every row carries an icon, and a folder is solid where a file is outlined.** That contrast is what separates the two before either shape is read; the shape itself only says which kind of file. Label: **Creator-stated** (2026-08-11).

**Five icons, and the ones that matter are not pages.** A folder, a plain page, a solid cube for a `.blend`, a landscape frame for an image, and a page with a zip for an archive. Anything else is the plain page.

**A page with a small drawing inside is a smudge at sixteen pixels, and two of them are the same smudge.** That was the first attempt and it failed exactly there: the `.blend` and the image could not be told apart. So the kinds the user actually picks between get a silhouette of their own rather than a shared page outline. Label: **Creator-stated** (2026-08-11).

**The cube is the one icon that is not a page at all**, which is right: a `.blend` is the only file in the list the user acts on differently, and its row is the only one with two actions of its own.

**They are drawn in grey, never in colour, and in the theme's own grey in light and dark alike.** Colour is reserved in Smoozy and a row of coloured icons would spend it on nothing. The [whole-app Design](Whole%20app.md) owns that rule and this is the place it would most easily be broken.

**The login's home folder carries a house in place of the folder icon**, as Finder and Explorer mark home: on its row, and before its name in the path. On hover it says *Home folder*. It is the folder the server reports as the login's own, `/root` or `/home/ubuntu` or whatever it is: the file-transfer server's own answer for where the login starts, read once per connection, the same reading Server Setup takes for the login's home area. It is never guessed from the login's name, and where it cannot be read there is no house. The house is solid and grey, like the folder it replaces. Nothing else changes: ~~the browser opens where it opens,~~ ~~the browser first opens in the home folder (§ Where it sits, 2026-11-17),~~ the browser first opens in the home folder, or in `projects` where it stands (§ Where it sits, changed 2026-11-29, want 1 of the product review; `projects` gets no mark, and the house stays on the home folder alone), nothing is hidden, the Kind column still says *Folder*, and no other folder gets a mark. *Added 2026-11-12, the Creator, 2026-11-11: "How about we give some 100% safe folder a different icon, like a house?" The Creator was against more than this. The builder of `Audits/Build/The four questions/Brief — a house on the home folder.md` (Claude Opus 5.5). Drawn as `#i-home`. No auditor has seen it.*

**The home folder's row also says *Home folder*, in grey after its name.** `root` reads *root  Home folder*; the path keeps the house alone. A server's top holds a folder called `home` that is not the login's home, and the house by itself did not tell the two apart. Nothing else changes. *Added 2026-11-13, the Creator's notes on the test copy of 2026-11-12, note 0: "there is a folder named home and it's not the... well, home folder. Do you think we can do something else to avoid the confusion?" The build runner's pick; Claude Opus 5.5 built it. Drawn as `fb-home`. No auditor has seen it.*

**The `.blend` icon is a plain cube, and it is generic on purpose.** Smoozy uses no Blender logo or mark of any kind — the Blender Foundation was asked and declined, which the [whole-app Design](Whole%20app.md) records. A cube says *3D file* to an artist without borrowing anything.

**The headers sort.** Free space for the open folder sits along the bottom. The server header uses the same units for the job disk, with the path available on hover. *Changed 2026-11-25, Creator-stated, note 12 on 0.4.1.* **A sort reorders the rows Smoozy already holds and never reads the folder from the server again**, as *Show hidden files* does not (the [architecture](../Architecture/File%20Browser.md) L14 and L21): the list keeps its place in the folder, its selection and its count, and only the order changes. *(Added 2026-10-29, Creator-stated, the twenty-first notes, note 2: "Changing file ordering in the file browser seemingly reloads the folder in which the user is … simply rearranging stuff already loaded on screen shouldn't reload the folder altogether." Design conforming to L14's cache and L21's rule under Rule 10. No drawing state: nothing on the screen changes but the order. No auditor has seen it.)*

**The bottom bar carries two more things beside the free disk**: a standing line saying where an upload will land — *Uploads go to `kitchen/`* — and a count of what is in the folder. An upload lands where the user is standing, so that answer changes as they browse, and the drop zone and the moved-browser line each give it at the moment it is asked. *(Corrected 2026-10-06: this also named the upload confirmation, struck from* Uploading *on 2026-10-04.)* The standing line gives it on a quiet screen, before anything is asked. **The count and the free disk are one line, with a dot between them and a space on either side**, as every dotted line is drawn: *5 files, 3 folders · 61 GB free in this folder*. *(Added 2026-11-29, the build runner's small fix beside want 3 of the product review: the drawing read* 3 files, 0 folders ·61 GB*, the space on the wrong side of the dot, and the app drew no dot. No auditor has seen it.)*

**The bottom bar also carries *Show hidden files*, a checkbox, unticked until the user ticks it.** The [File Browser spec](../Specs/File%20Browser.md) settles what it does: names starting with a period leave the list, Smoozy's own staging folders with them, and nothing else changes. ~~**It sits beside the count**, because the count is the thing it changes,~~ **It sits at the bar's right end, so nothing beside it moves it as the figures change from folder to folder**, and not in the toolbar, which holds acts on files. **Ticked, it shows a tick mark on its box**, as every other checkbox in Smoozy does. *Changed 2026-10-03, the Creator's note 2 on the test copy: "Show hidden files should not jump around … A regular checkmark would be better." It sat beside the count, and the count and free disk change width per folder. Settled at Design by the build runner; no auditor has seen it.* **The count is of what the list shows**, and *1 selected* likewise: unticking the box takes a hidden name out of the selection. Label: **Creator-stated** (2026-10-01) for the checkbox and its default; its place was settled at Design on 2026-10-02.

**With the box ticked, a hidden row is drawn grey.** A row whose name starts with a period draws its icon, its name and its details in the quiet ink, so it reads as hidden at a glance, as a file manager draws it. Smoozy's staging folder is one of them and keeps its kind, *Smoozy staging folder*. **Nothing else about the row changes**: it is chosen, opened, renamed, moved and deleted as any other, and chosen it takes the ordinary highlight. A row that carries a refusal keeps the refusal's own look. *(Added 2026-10-29, Creator-stated, the twenty-first notes, note 3: "Hidden files should be grayed out, like they are in Finder, for example." A want touching only the look, so it enters at Design. Drawn as `fb-hidden`. No auditor has seen it.)*

**It is a checkbox because the Creator asked for one**, though it turns one thing on or off, which the [whole-app Design](Whole%20app.md) would make a switch. File managers draw this exact control as a checkbox, and so does the delete box's *Don't warn me* line, so it is the familiar form.

**While any transfer to or from this server is running or waiting, the bottom bar says how many — *3 transfers* — as a link to [Transfers](Transfers.md).** It counts every kind, as one number, and says nothing when there are none. No figure and no bar: Transfers carries those. ~~An upload started here therefore says nothing above the list while it runs, and says there only how it ended.~~ **An upload started here is said on the line above the list from the moment the pick or the drop lands: *Counting files…* until the walk ends, then *Uploading 12 of 40 files to `kitchen/`* ~~with a thin bar in bytes under it~~, then how it ended. *(Its bar moved to the toolbar's lower edge on 2026-11-18, the Creator's note 11 on the 0.4.0 test copy: see* Upload and download bars*, below.)* Files never switches to Transfers for it.** ~~The figures are the ones Transfers holds for uploads into the folder being shown, never counted a second time, and several uploads into that folder add up into one line.~~ The figures are the ones Transfers holds for this server's uploads from Files, into any folder, never counted a second time, and several uploads add up into one line, said in whatever folder is open *(changed 2026-11-28: see* Upload and download bars*, below)*. The count in the bottom bar stays. *Changed 2026-11-09, Creator-stated, the twenty-eighth notes, note 10: "I'm often very uncertain of whether something is happening or not", and "Uploading shouldn't automatically switch the user to Transfers. This UI response, whatever it ends up being, should happen inside the File Browser itself." The figures are the [architecture](../Architecture/File%20Browser.md)'s U11, n of m files and a bar in bytes. No auditor has seen it.* *Added 2026-10-02, the Creator's note 10 on 0.1.7: "some indication that a transfer is happening (at this very server of course) is definitely needed." Under Rule 10: the count is read from what Transfers lists for this server and never counted a second time.*

**Download, from the list or the picture viewer, leaves the user in Files too.** The bottom bar's count says it is running, and ~~Transfers carries its bar~~ its bar runs along the toolbar's lower edge, as an upload's does *(changed 2026-11-18, the Creator's note 11 on the 0.4.0 test copy: see* Upload and download bars*, below)*. **Only a download that could not start goes to Transfers**, where its reason is said. *Download to…* goes there once its folder is chosen, as before. *(Added 2026-11-11, the four questions, scout 1.9: someone saving three frames one at a time was sent away three times; the Creator's own rule for uploads above, carried over. Claude Opus 5.5. No auditor has seen it.)*

**The line above the list belongs to the server it was said on.** Going to another server clears it. An upload's or an act's ending that comes while the user is on another server is shown on that server's line the next time its Files is shown, once, and nowhere else. Only the newest is kept, and not past closing Smoozy; Transfers still lists the upload. *Added 2026-10-02: a hole a fault exposed. **Creator-stated**, notes 2 and 3 on 0.1.8: "Uploaded 1 file into /root. — this information is displayed on a server the file wasn't uploaded to", and "Uploading 1 file into /home/ubuntu. — … this message does not reflect reality." Nothing said how long the line lasts, and Smoozy said something false (Rule 8).*

**It also belongs to the folder and the act that made it.** Opening another folder clears it, and a new act's line replaces it. Reading the same folder again after an act keeps it. *Added 2026-10-03, the build runner's ruling (c), under the Creator's standing delegation of 2026-08-31: the Vast pass before 0.1.9 watched the line follow the user into other folders and stay up while a different act ran. No auditor has seen it.*

**Files stays in the folder it shows.** Only the user moves it, or a link that names a folder. An upload ending, a refresh, a reconnect, or the server's page being drawn again reads the folder shown again and never moves away from it. A reading that comes back for a folder the user has since left is dropped. **The same holds while a move is still on its way**: a refresh then reads the folder the user opened, not the one still drawn, and an older reading never undoes a newer one, whether of the same folder, from an earlier visit to the server, or from an admin retry the user has since moved away from. Refreshes that come while one is still out are joined into one. *Widened 2026-11-13 after Sol's look at the window notes, points 1 to 3. Claude Opus 5.5. No auditor has seen it.* *Added 2026-11-13, the Creator's notes on the test copy of 2026-11-12, note 1: "Something makes the file browser reset to the / folder after an upload … I expected file browser to stay in the folder I was uploading to." A fault: an older reading, held up while an upload wrote its progress, was drawn over the folder the user had opened since. Claude Opus 5.5. No auditor has seen it.*

**A folder the login cannot read stays in the list.** Smoozy cannot tell before it is opened whether the login can read into it — the [architecture](../Architecture/File%20Browser.md) P2a rules out the per-entry probe and settles that a free one would not answer the question either — so nothing marks it in advance. Opening it is what produces the answer: the row says the login cannot read the folder, and where the machine allows one, the offer to try again with admin access is beside it. It is not silently absent: the spec's rule is to show what can be shown and say plainly what could not.

**The greying comes with the refusal rather than standing before it, and says the folder cannot be opened and nothing more.** It is not the whole-app grey for a reading taken from memory, and it is not the failure. **The note and the offer beside it are the failure, and they take the whole-app failure shape**: the red dot, one plain sentence saying the login cannot read the folder, and *Retry with admin access* as the act that would try again.

**The same offer follows a refused action, not only a folder that could not be read.** The [spec](../Specs/File%20Browser.md) gives both the same two responses, and this document had it on the listing alone. A delete, a rename, a move or a new folder the login is not permitted to make says so where it was attempted, with *Retry with admin access* beside it.

**Whether the offer appears at all is decided per machine and at the moment of the refusal.** The [architecture](../Architecture/File%20Browser.md) P5 settles five cases — the four in its table, and one more stated beside it — and three of them offer nothing. Passwordless elevation offers it and asks nothing; a systemd machine offers it and the password is asked at that moment. **A container under a login that is not its root offers nothing at all**, because the route needs a password Smoozy does not have and never will — there the refusal says the login cannot do it on this machine, and stops. **A refusal met by a login that is already root offers nothing either, and takes those same words**: there is nothing above root to try, so the sentence is true as it stands. Where root really is root the case does not arise, a permission refusal not being possible there; where it holds less than root, the refusal is what the user gets and the words fit it for the same reason as the container. **And a machine Smoozy cannot place offers nothing either**: the refusal is shown as it stands, with nothing added, because nothing is established about what admin access would do on that machine and the container's sentence would name a wrong reason. An offer that could not work is worse than none. **This paragraph counted four until 2026-09-02**, which is the table's own number and left out the case sitting beside the table.

**Pressing *Retry with admin access* runs the refused act again, once, with admin access.** Added 2026-11-12 by the builder of `Audits/Build/The four questions/Brief — the admin password in Files.md`. Where the login needs no password, it runs at once. Where it needs one, a password already held for this server (*While connected* or *Save*) is used; otherwise the same box Server Setup's admin step uses opens, with the same three choices — *Don't save*, *While connected*, *Save* — titled *This needs the server's login password* and naming the act: *Delete /data/old was refused: permission denied.* Several items read *Delete 3 items were refused: permission denied.* A delete refused before anything went says so on the line above the list, with the same offer beside it. **So does a delete refused part-way inside a folder, where everything refused was refused for permission**: the line keeps its report of what was deleted and what was not, and the offer follows it; the retry deletes what the user chose. *Added 2026-11-12, outside any round, out of the live pass of that date (new fault 6): a root-owned folder holding a link said* 0 deleted, 1 failed, 1 skipped. *and offered nothing. No auditor has seen it.* What follows says only what happened:

- Done: the list is read again. A folder read with admin access shows its rows. **The refusal on the line above the list goes with its offer.** *Added 2026-11-12, the second live pass, new fault 4: after a successful retry of a delete refused part-way, the line kept the first report and offered the retry again. No auditor has seen it.*
- *Wrong password. Nothing was changed.* — the held password is forgotten, and the offer stays.
- *Admin access refused.* — the server would not grant it.
- *Failed with admin access:* and the server's own words.
- *Already exists. Nothing was changed.* — a rename never replaces or merges.
- *Could not read this folder with admin access.*
- *No admin access on this server.* — the server changed since the refusal.
- *Not done. Admin access is not allowed on this path.* — a path holding `.` or `..`, or `/` itself, is never sent.
- Several items where some went: *2 of 3 done with admin access.* and then the first reason.

**Changed 2026-11-12, after a read-only look at the work (`Audits/Build/The four questions/The admin password in Files — Sol's look.md`); no auditor has seen it.** The box belongs to the server it was opened on: going to another server closes it, and *Retry* never sends to another server. A password typed with *While connected* or *Save* is kept only once it has worked. A folder refused at a folder above it — a remembered path — keeps its sentence, with *Retry with admin access* beside it. *Could not read this folder with admin access.* now says why after a colon: the server's last line, or *the reply was not a file list.* Three more answers:

- *Not done. The folder path could not be verified.* — admin access acts only where the folder's path holds no link.
- *Folder created, but owned by root.* — the new folder could not be handed to the login.
- *Not done. Another admin action was running. Try again.*

A new folder made with admin access belongs to the login, so files can be uploaded into it.

~~**A refused write on an upload surfaces on the transfer row**, which is [Transfers](Transfers.md)'s surface, and its *Try again* carries the same offer where the machine allows one. That is the one place this answer lands on another screen, and it lands there because that is where the user is looking when it happens.~~ **Corrected 2026-09-27: a refused write on an upload surfaces on the transfer row, which is [Transfers](Transfers.md)'s surface, and carries no offer.** Out of step 10c's fix piece 7; no auditor of this document has seen it. The [architecture](../Architecture/File%20Browser.md) P6a has no elevated upload: the offer is attached to the acts P6 names — a listing and the machine's own remove, move, copy or make-directory — and never to a transfer, so a write refused on an upload is told as it stands. **So this answer never lands on another screen.** Design conforms to Architecture here under Rule 10.

**At every size.** The Kind column is 126 pixels, so *Smoozy staging folder* reads whole (C-12). *Uploads go to* names the folder, `kitchen/`, as above, with the whole path on hover, and the machine's top reads `/` (C-05). Paste's count starts right of the icon's middle and grows rightward, so a three-figure count leaves the icon readable (C-04). *Added 2026-11-11, the UI at every size, third builder (Claude Opus 5.5, `Audits/Build/The UI at every size/The fixes — what landed.md`). No auditor has seen it.*

## Acting on files

**Two groups, and the split is what they touch.** Upload and Download sit together, because both cross the wire and neither changes what is on the server. Everything else — new folder, rename, cut, copy, paste, delete — acts on the server's own files.

**The second group is itself divided three ways**: making and renaming, then the clipboard three, then delete on its own. That is what every file manager does, and it keeps delete — the one act the server cannot undo — from sitting hard against paste.

**There is no Duplicate, and it was taken out rather than never offered.** Copy and paste into the same folder is the same act in one more press, and at sixteen pixels a duplicate icon and a copy icon are the same drawing — so it cost a slot in the toolbar to offer a shortcut the user could not tell from the thing it shortened. Label: **Creator-stated** (2026-08-13).

**Cut, copy and paste rather than *move to* and *copy to*.** A pasteboard holds until something replaces it, so one copy can be pasted into several folders in turn. A cut is let go of once it is pasted. Paste carries a count of what is on it. Label: **Creator-stated** (2026-08-10).

**How many files are chosen is said at the far end of the toolbar**, ~~just before the refresh icon~~ just before *Go to projects* and the refresh icon — *1 selected* *(changed 2026-11-29, want 1 of the product review: see* Go to projects*, below)*. What is on the pasteboard is not said again there: the Paste control's own count is its one home, and the two sit a few controls apart in the same row.

**Rows are chosen the way a file manager chooses them.** A click chooses one row alone; Shift-click chooses the range from the last row clicked, in the order the list draws them; Cmd-click (Ctrl-click on Windows and Linux) adds a row or takes it away. Shift with ↑ or ↓ widens the choice by one row. The toolbar says how many: *3 selected*. **Delete, Download, Cut and Copy act on every chosen row**, and the delete box names how many. **Rename acts on one row and is greyed while several are chosen; Render settings… and Check dependencies… are offered only while exactly one `.blend` is chosen.** A right-click on a chosen row acts on all of them; on a row outside the choice it chooses that row alone first. A double-click chooses its row alone and opens it; Return does nothing while several are chosen. A box dragged over the rows chooses them too *(2026-11-28: see* Selecting with a box*, below)*. *Added 2026-10-18, Creator-stated, the thirteenth notes, note 6: "Why can't I ctrl/cmd+click to select multiple files in the file browser? Same for shift-clicking." The same choosing as the dependency check's rows. Under Rule 10, `File Browser` L22 and P9 already declare acts on several files. No auditor has seen it.*

**Paste has to remember which it was.** The [File Browser spec](../Specs/File%20Browser.md) gives a colliding move *Replace* or *Cancel*, and a colliding copy *Replace*, *Keep both* or *Cancel* — so a paste after a cut and a paste after a copy do not offer the same answers. *A copy also offers **Skip existing**, level with the others and never put forward, so a copy cut off part-way can be pasted again and finish (added 2026-11-14, the leftovers of the Rough what-if answers, 176, the [architecture](../Architecture/File%20Browser.md) M8a; no auditor has seen it).*

**Delete is the one in red**, because it is the one the server cannot undo.

**What the toolbar offers changes with what is chosen, and only a `.blend` changes it.** ~~Choosing one puts **Render settings…** and **Check dependencies…** at the head of the toolbar, before Upload and Download.~~ Choosing one puts **Render settings…** and **Check dependencies…** at the end of the toolbar, after Delete, so the file manager's own controls never move when a `.blend` is chosen. *Changed 2026-10-08, Creator-stated, the fifth notes, note 1: "so that the latter don't move."* *(2026-10-18: several rows chosen also change it — Rename greys, and the two `.blend` actions show only for exactly one `.blend`; see* Rows are chosen the way a file manager chooses them*.)* Choosing anything else takes them away rather than greying them: a control that cannot apply to what is selected is not a control, it is a question. Label: **Creator-stated** (2026-08-13).

**Check dependencies… on a `.blend` whose check finished since Smoozy was opened opens that check as it stands and starts nothing**, saying when it ran and whether anything changed on the server since, with *Check again* beside; a check that was stopped or cut, read with another Blender, or not held since a restart is checked again. *Added 2026-11-23, the Creator's note 4 on the 0.4.0 test copy (round 5) and their ruling 4: a ten-minute check, finished, was started again by a press. The words and the rest are the [dependency check](Dependency%20Upload%20&%20Remap.md#a-check-that-has-finished)'s. Claude Opus 5.5, builder. No auditor has seen it.*

**One click chooses any row — a folder, a file or a `.blend` — so the toolbar, the keys and right-click act on it; a double-click opens it**: a folder opens, and a `.blend` opens its settings, as *Render settings…* does, and a picture opens over the window *(added 2026-10-31: see* Looking at a picture*, below)*. **A click on the list's empty space lets the choice go.** Both Creator-stated 2026-10-06, the third notes on the test copy: *"Clicking a blend file should not automatically open render settings"* (note 7) and *"clicking in empty space should deselect everything"* (note 6). *Changed 2026-10-12, Creator-stated, the Creator's eighth notes (2026-10-11), note 2: "let's do opening stuff double-click for everything. Single-click should just select an item in the file browser." The sentence began* One click chooses a `.blend` like any other file*, and one click on a folder opened it.* The path along the top and *Up* are not rows and stay one click.

~~**They go first because that is what the browser was opened for.** Every other control there belongs to a file manager; these two are why Smoozy has a file browser at all, and putting them after Paste would bury the only two actions that lead anywhere.~~ **They go last so nothing else moves when they appear**, and being the toolbar's only words they are still found at a glance. *Changed 2026-10-08 with line 73, the fifth notes, note 1.*

**Right-click gives what acts on the thing clicked.** *(2026-10-18: on a row inside a choice of several, what is chosen is the thing clicked, and the menu acts on all of it; Rename is greyed there.)* Three menus: a folder, an ordinary file, and a `.blend`. All three carry download, cut, copy, rename and delete. **Only the folder menu carries paste**, a folder being the one thing clicked that a paste can go into. **Upload and new folder are on no menu at all**, because both act on the folder being browsed rather than on the thing clicked, and a menu item about somewhere else is not what a right-click is for. The `.blend` menu puts the same two at the top, these two being why Smoozy has a file browser at all. *(Reason restated 2026-10-08, when the toolbar's own reason changed; the menu is unchanged.)*

**The folder menu carries *Calculate size*, in a group of its own right under *Download* and *Download to…*.** Finder's own words; it is not a transfer, so it does not join their group. On a choice of several, it counts each chosen folder, each row filling in on its own; chosen files keep the size they already show. On a folder showing *Calculating…* the item is greyed. On a folder already counted, it counts again. Like every act that needs the server, it is greyed while the listing is stale. **Where the server cannot count** (the architecture's L28), the item is greyed and says *Set up this server to calculate folder sizes.* on hover, or *Update* in place of *Set up* where Smoozy there is older than the app — the words Copy uses. Added 2026-10-30, Creator-stated, the twenty-third notes, note 2. No auditor has seen it.

**Two items came off the folder menu.** *Open* went because a double-click already opens it *(changed 2026-10-12 with line 75, the Creator's eighth notes, note 2; it read* clicking the folder already opens it*)*, and a menu item for the thing a click does is a menu item nobody reads. *New folder inside* went because the toolbar already makes a folder wherever the user is standing, and two ways to make a folder is one more than the question deserves. Label: **Creator-stated** (2026-08-13).

**What the screen says around an act.** Added 2026-10-02, out of step 10c's map of Files' owed acts, ruled by the build runner; no auditor of this document has seen it. None of it meets an [architecture](../Architecture/File%20Browser.md) clause beyond the ones it names.

- **A move or a copy the server refused part-way, onto a disk with no space left, says so after its counts**: *3 moved, 9 failed, 0 skipped. Server disk is full.* *Added 2026-11-14, the leftovers of the Rough what-if answers (449), the [architecture](../Architecture/File%20Browser.md) M6b. No auditor has seen it.*

- **A new folder's row starts named *New folder*, selected, so typing replaces it.** Where the list already shows that name, the row says so as the user types, the same hint a rename gets.
- **A row being typed into keeps the row's height.** Its field takes the list's own font and size, sits exactly where the name sits and as wide as the name column, and shows it has the focus by a one-pixel accent border, never the system's glow. The same holds for a rename. *Added 2026-10-03, the Creator's note 4 on the test copy ("I think there's something very wrong with this design"); the plain typing row had never been drawn. No auditor has seen it.*
- **A press anywhere outside the row being typed puts it back as it was, as Escape does.** *Added 2026-10-06, Creator-stated, the third notes on the test copy, note 8: "Clicking in empty space … should discard the attempted renaming."*
- **A control pressed with nothing chosen says so in one line**: *Select a file or folder to rename.*, and the same for cut, copy and delete. The delete key with nothing chosen does nothing.
- **A long act is told on the line above the list**, where the moved-browser line sits: what is under way and how far it has got — file by file for many files, nothing in between for one large copy (the architecture's M7) — and then how it ended: what was done, what was refused, what was not attempted. The list is read again at the end. **Where some went and some did not, the line then names each that did not, with its reason**, three at most and then *And 4 more.*: *8 deleted, 2 failed, 2 skipped. tex/a.png: refused by the server. tex: skipped, something inside was not deleted.* An item the server never answered for reads *no reply — it may have been deleted.* (*moved*, *copied*), since Smoozy cannot say whether it happened. *Added 2026-11-11, the four questions, batch 2 (scout 3.34; Claude Opus 5.5). No auditor has seen it.*
- **Where the server refused an item for permission, its reason says so**: *0 copied, 1 failed, 0 skipped. Tiles.blend: permission denied.* Any other refusal still reads *refused by the server.* A paste offers no *Retry with admin access*: the [architecture](../Architecture/File%20Browser.md) P6b withdrew it for move and copy, and a copy's staging sits in the folder the login may not write. **A paste that gets no answer for five minutes** lets go of its busy rows and Paste, and the line reads *Paste timed out. Result unknown.* The paste is not cancelled: when it ends, the line says how, and the list is read again. Until then another paste on that server reads *A paste is still running on this server.* **A copy that is still working does not time out**: bytes landing count as an answer, so one large file that takes longer than five minutes keeps its row and Paste busy until it ends. On a server that allows only one or two SSH sessions at a time, a copy Smoozy's own program makes cannot be watched, and there it can still time out. *(Added 2026-11-17, the build runner's ruling on the gap the paste limit left; the [architecture](../Architecture/File%20Browser.md) M19b. No auditor has seen it.)* *(Added 2026-11-17, the Creator's note 16 on the 0.4.0 test copy: the line read* Tiles.blend: refused by the server., *and the row stayed* Copying… *with Paste turning. The build runner's ruling; the [architecture](../Architecture/File%20Browser.md) M6c and M19a. No auditor has seen it.)*
- **A name the row refuses before trying** (the architecture's M9: empty, a `/`, `.` or `..`, too long, or Smoozy's staging folder's name) keeps the row in editing, red, with one plain line under it, as a taken name does.
- **A rename to a name starting with a period, with *Show hidden files* off,** takes the row out of the list, so the line above the list says it was renamed and is now hidden.
- **A paste into itself.** A folder pasted into itself, or into a folder inside it, is refused in one line before anything is sent. A cut pasted back into the folder it came from does nothing, and the line says *Already in this folder.* A copy pasted into its own folder asks the ordinary question, and *Keep both* is the duplicate.
- **Where the server cannot copy files on itself** (the architecture's M7), Copy says *Set up Smoozy on this server to copy files.*, and a move between disks says *Set up this server to move files between disks.* Where Smoozy there is older than the app, *Update* replaces *Set up*.

## Uploading

**One Upload control, not two.** Files and folders go up together where the user picks them together.

**Dragging onto the list uploads into the folder being browsed.** The list takes a dashed border and says where the files will land and how many there are. **A drop on a folder's row uploads into that folder**, and the border's line names it while the pointer is over the row; anywhere else in the list, the drop goes into the folder being browsed. A row that refuses is not a target. *Added 2026-11-12, the four questions, scout 2.19: a drop on a folder landed in the open folder. Claude Opus 5.5. No auditor has seen it.* Drag-and-drop is not in the [File Browser spec](../Specs/File%20Browser.md), and does not need to be — the spec leaves Design *how uploading is started*, and this is a how. **While a box is open, a drag shows no border and a drop is not taken**: the box is answered first. *(Added 2026-11-14, the Rough what-if answers, share 1 (24): a second drop drew a second, identical overwrite box over the first, and its check could not see the first drop's files. Claude Opus 5.5. No auditor has seen it.)*

**Where the system file picker cannot take files and folders in one go, the same Upload control asks which kind first.** That is one control either way: the fallback is a question inside Upload, never a second control beside it. **On Windows the picker cannot** — its dialog offers a choice of folders rather than files, and never both at once. **On Linux the shared picker the desktop itself provides cannot either**, and which of the two a Linux Smoozy actually meets — that shared one, or a dialog the interface toolkit draws on its own — is not settled, so Upload asks the question there too. **On macOS it looks as though it can**, but that rests on two documented settings that no page names together, so it is checked once at Build rather than assumed. Label: **settled at Architecture** (2026-08-23). **It was checked, and it can** ([architecture](../Architecture/File%20Browser.md) H3, observed 2026-09-04): **on a Mac, Upload opens one panel that takes files and folders together, and asks nothing first.** On Windows and Linux the question stays, worded for that computer. *Added 2026-10-04, the Creator's note 2 on the test copy: on their Mac the question said the picker could not take both, which is not true there.*

**Windows and Linux keep file and folder selection inside Upload.** The two Windows shortcuts in the title-bar menu were removed on 2026-12-20 by the Creator’s decision. The destination remains the folder open in Files.

**What a folder upload will do is shown before it goes, and it is a count rather than a tree.** The [architecture](../Architecture/File%20Browser.md) H3a settles what Smoozy actually knows at the moment of dropping: paths and nothing else — no sizes, no counts, no walk of what is inside. So a tree drawn at that moment would be drawn from nothing.

~~**What is shown is what was picked and where it lands**, in the confirmation before the upload starts: the folders by name, the loose files as a count, and the destination. *`textures/` and `sim/`, and 4 files, into `kitchen/`.*~~ **STRUCK 2026-10-04: there is no confirmation. A pick in the system panel, or a drop on the list, starts the upload.** Choosing in the panel is already the decision, and a drag already shows where the files land while it is held. The already-exists question after the walk is unchanged, and Transfers lists the upload from its first moment. Label: **Creator-stated** (2026-10-04), the Creator's note 2 on the test copy: *"There's still a message before an upload starts, do we really need that?"*

**One warning can still stand before the bytes move: when the upload may not fit.** After the walk (and after any already-exists choice is settled), Smoozy compares what will actually be written — leaving out files skipped as already there, and counting the full copy staged before replacing a file — against one free-space reading at the destination folder. Where the upload exceeds that reading, Smoozy asks first: **This upload may not fit**, **`12 GB to upload · 5.0 GB free.`**, and **Cancel** and **Upload anyway** (Escape answers *Cancel*). It says *may not fit*, never *will not fit*, because a rented machine's reading can misstate what the login can write (`Server protocol and transfers` F16). Where it fits, or where free space cannot be read, nothing asks and the 2026-10-04 rule above stands untouched. Drawn in `fb-space`. *Changed 2026-11-30, Creator-stated: wants 7 and 8 of the product review, confirmed 2026-11-28 (`Audits/Build/Product review wants, 2026-11-27/The check.md`, sections 7 and 8). No auditor has seen it.*

**The full count arrives after the walk, not before it**, because the walk runs once the upload has started *(read "once the user has confirmed" until the confirmation was struck, 2026-10-04)*. That is where the already-exists question already lives, and it is where the real number appears. Nothing here promises a figure earlier than Smoozy has one. **Nothing explains any of this** *(read "The confirmation does not explain any of this: it names what goes and where, and nothing about how" until the confirmation was struck, 2026-10-04)*. *Creator-stated 2026-10-02, note 9 on 0.1.7: "Uploading is just uploading, there's no need to explain how exactly it happens."*

**The structure is kept as it was picked**, which the [spec](../Specs/File%20Browser.md) settles: a folder goes up as a folder. So the user's own arrangement is what lands *(this sentence also said the confirmation names the folders rather than their contents, until the confirmation was struck, 2026-10-04)*.

## When the files are already there

**Asked once for the whole upload, leading with how many.** "42 of these 300 files are already in `kitchen/`" is a different decision from one file, and the [File Browser spec](../Specs/File%20Browser.md) requires the number. The colliding names are listed beneath, scrollable, so the user can see which before choosing.

**One line says what the comparison was**, and it stops there: compared by name and location only. Saying afterwards that Smoozy has not compared their contents was the same fact told twice. **Its words are *Matched by name; contents not compared.*** — the fact the user acts on is that contents were not compared. *(Changed 2026-11-12, the four questions, scout 3.50: it read* Compared by name and location only.*, and the box already names the folder. The build runner's ruling. No auditor has seen it.)* **The line over files the dependency check uploaded reads *Replacing them undoes the check's path fixes.*** *(Changed the same day, scout 3.50: it read* Replacing them brings back paths the render cannot find. *No auditor has seen it.)*

**Four answers**: Replace, Keep both, Skip existing, Stop.

**One line above them is a separate warning**, and it is the one that matters: where some of the colliding files were placed by the dependency check, replacing them puts back files pointing at the user's own computer and the render will not find them. It offers to send those through that check instead.

**The live-job warning sits above all four answers, not beside one of them.** The [spec](../Specs/File%20Browser.md) puts it ahead of the answers, and the reason is what it is: it is about the machine's own work, and every one of the four answers can disturb it. Under an answer it would read as a property of that answer.

**Skip existing is put forward, but only where Smoozy knows why.** The [architecture](../Architecture/File%20Browser.md) K1 and K2 have an interrupted upload carry on by itself across a repair, so the ordinary interrupted case never comes back to this box at all. What does come back is an upload the user starts again in a **fresh sitting**, which K3 forbids resuming on its own — and there Smoozy holds the earlier request's record and can say so.

**So the box says why the answer is put forward, in one line.** *Upload interrupted — last file uploaded on 12 Aug. Skip existing uploads only what is missing.* Without the line, a pre-picked answer is Smoozy deciding for the user with no reason given, and the one thing that makes it right is a fact only Smoozy holds. **The moment named is when a file last finished uploading, not when the upload stopped** — nothing is written down at the moment an upload stops, so that moment is the only one Smoozy honestly holds. The two are the same day except where an upload stops after midnight.

**Where there is no such record, nothing is put forward** and the four answers sit level. Smoozy does not guess that a collision means an interrupted upload.

## Renaming into a name that is taken

**It is refused in place, on the row, and the refusal comes from the machine rather than from the list.** The [architecture](../Architecture/File%20Browser.md) M4 is firm about which reading answers: the listing is a cache and may be minutes old, so a refusal composed from it would say a name is taken when the machine holds nothing under it. The rename is attempted and the filesystem's own answer is what reports the collision.

**The row stays in editing with the typed name still in it**, red, with one line under it: *Name already in use.* Nothing is replaced and nothing is lost — the user picks another name and presses again.

**A warning may come earlier, from the list, and it is a warning and not a refusal.** Where the cached listing already shows the name, the row can say so as the user types. That is a hint about what Smoozy last saw; the refusal above is the machine's answer, and only the second one stops anything.

## The browser opened so the user can point at a file

**It is the ordinary browser with nothing withheld, and the [architecture](../Architecture/File%20Browser.md) §12 is explicit about that.** Two callers open it — a job whose `.blend` has gone from a machine still connected, and a re-submission whose own machine is gone. Either way the user points at a file and the file goes back to whoever asked.

**What marks it is a bar along the top, not a different screen.** It says who is asking and for what — *Pick the `.blend` for Kitchen — final* — with a way out beside it. Everything below the bar is the browser exactly as it always is: the same toolbar, the same menus, uploading, deleting, all of it.

**Moving to another server from inside it is allowed and is not an accident.** The [architecture](../Architecture/File%20Browser.md) §12 confirms the ordinary between-machines move stays available, and the pick carries the server it was made on. So a user who opened it for one machine and picked on another gets what they picked, and nothing assumes otherwise.

**Picking a `.blend` gives it to whoever asked, rather than opening [Render Settings](Render%20Settings.md).** That is the whole difference from an ordinary double-click and the one thing the bar has to make true: the caller asked for a file, and the file goes to the caller.

**It ends three ways and all three are on the bar.** The user picks a file; the user presses the way out, and the caller is told nothing was picked; or the user leaves the browser for another screen, which is the same as pressing the way out. Nothing is left half-open behind them.

## When another module moves the browser to a different server

**One machine is browsed at a time, so *show outputs* on a job that ran elsewhere moves the browser.** The [spec](../Specs/File%20Browser.md) asks for that move to be obvious, and gives the reason: an upload lands where the user is browsing, so the move changes where the next file they send would go.

**The badge and the name change, and a line says why.** The server's colour is already the app's answer to *which machine*, and it changes as the browser moves. Above the list, one line: *Moved to Hetzner box to show this job's outputs.* It clears when the user next changes folder by hand.

**Nothing already going is disturbed**, and the line does not claim otherwise. The [spec](../Specs/File%20Browser.md) settles that an upload under way keeps going to the machine it was sent to; only the next one lands here. The line says the second half only where an upload is actually in flight, because on a quiet browser it would be answering a question nobody asked.

**A machine that is not connected is not browsed and the action is not offered.** Smoozy never opens a connection to do this, which is the spec's own rule.

**Where *show outputs* lands on a job's folder that is not there and the job has saved no frames, Files says so in place of the list:** *Does not exist yet: /…/beauty. No frames saved.* Anywhere else a missing folder reads as `File Browser` P3 has it. *Added 2026-10-07, Creator-stated, the fourth notes, note 3: "It has to tell the user that this folder doesn't exist yet because no files have been saved so far." Rule 10: the words still name the missing part of the path and open no other folder. No auditor has seen it.*


## The live-job warning, on all four acts

**The [spec](../Specs/File%20Browser.md) fires it before a delete, a move, a rename and an overwrite, and this document had settled only the delete.** The other three take the same box and the same words. Nothing about it is per act, because nothing about it can be.

**It is uniform across files and different across jobs**, which is the [architecture](../Architecture/File%20Browser.md) W5a's bound stated exactly. A job that is rendering and a job that is waiting are told apart, because Smoozy knows which is which. What a touched file does to a running render is **not** modelled — the research reaches a scene's material picture and a linked `.blend` and nothing else — so the warning covers every touch the same way and promises nothing about what the touch does.

**So the sentence is a *may* and never a description.** *A running render may finish with wrong frames.* **This document said *with the wrong picture in it* until 2026-08-23**, which names one of several behaviours as the consequence — a per-file claim the [architecture](../Architecture/File%20Browser.md) W5a forbids. Corrected under [Rule 10](../Groundwork/Rules.md).

**It names every job that holds the file**, and where Smoozy's set for a job is only the `.blend` and its folder it says so rather than implying it checked more. That is the [spec](../Specs/File%20Browser.md)'s own smaller-set clause arriving at its widest.

**It cannot be switched off, on any of the four.** Creator-stated, and there is no suppression row for it.

## Deleting

**Two warnings of different weight, in one box, and the difference is the design problem.**

The **live-job warning** comes first, in red, naming the jobs and telling the truth about each — a running render may finish with wrong frames. It is the same warning the three other acts carry and is set out above. It cannot be switched off.

**Where unfinished transfers are stored in what is being deleted, one amber line says so**: *3 partial transfers are stored here. Deleting restarts them from the beginning.* It is the [architecture](../Architecture/File%20Browser.md) M3's, and it cannot be switched off. *(Added 2026-12-23: the app had it and this document did not. No auditor has seen it. — Claude Opus 5.6.)*

The **permanence warning** follows, quieter: *This can't be undone.* It can be switched off.

**So the checkbox sits under the permanence warning and says in one line that it does not cover the other.** Without that, switching off "warn me about deleting" would read as switching off both.

## Disturbing a file nothing live is using

**There is a second warning with no live job behind it, and it is quieter for a reason.** The [architecture](../Architecture/File%20Browser.md) W1 fires it from the local record rather than from any job: deleting something the dependency check found other references pointing at, or a fixed `.blend` that would be left pointing at nothing. No render is at risk this second; what is at risk is the next one.

**It is one line in the same box, under the live-job warning where both are there.** Where there is no live job it is the whole box. It names what depends on the file and says the check would have to run again.

**It is [Dependency Upload & Remap](Dependency%20Upload%20&%20Remap.md)'s trigger and this screen's wording**, which is why it says what the file is *for* rather than what the record is: *3 other files on this server depend on this file* reads to an artist; a record naming a machine location does not. *(Words changed 2026-11-11, the four questions, scout 3.35 as Sol narrowed it: it read *3 other references point at this file*, with *Their files would need a new dependency check.*, now *Deleting it breaks them until you check their dependencies again.* A counted reference is a file — a fixed `.blend` or a placed source — and not always a scene file, so the words say *files*. No auditor has seen it.)*

**A job the record holds no name for is *Another job* in the live-job warning**, never its inner identity, and the path's top reads *Server*, never *Root* beside a home folder called *root*. *Added 2026-11-11, the four questions, scouts 3.31 and 3.32. No auditor has seen it.*

**And it never claims the file is in use.** Nothing here reads the machine — the [architecture](../Architecture/File%20Browser.md) W1 answers it from the local record before any write — so a record outliving a file the user removed with their own tools produces no line at all, and a line that does appear is about what points at the file rather than about what is happening to it.

## Looking at a picture

*Added 2026-10-31, the Creator's seventeenth notes, note 11: "Can we include an image viewer in the file browser? Just a viewer, nothing else. Because I feel like simply double-clicking an image and instantly seeing a preview is something people would surely expect." Asked whether Files should have an image viewer, they said "Yes to both your questions" (2026-10-30). PNG and JPEG only and the 100 MB cap, ruled by the build runner 2026-10-31. The read is the [architecture](../Architecture/File%20Browser.md)'s L29. No auditor has seen it.*

**A double-click or Return on a picture opens it over the whole window**, the way Queue's large preview opens: centred, as large as the window allows with a 24-pixel margin on every side, the picture fitted whole. A picture is a row with the picture icon. No menu item: a double-click already opens it, the reason *Open* came off the folder menu.

**The box's top line names the file, then its size and pixel size, then *Download* and the close button**: *kitchen_0002.png* · *3.9 MB · 1920 × 1080*. *Download* brings the file home through Download, as it does from the list. No *Not colour-accurate*: this is the file itself, not a small copy.

**‹ and › under the picture, and ← and → on the keyboard, step to the previous and next picture in the folder**, in the list's order, so a run of frames is looked through in order. Rows that are not pictures are skipped; pictures Smoozy cannot show are not. At either end the arrow greys. The row chosen in the list follows, so closing leaves the last picture chosen.

**Escape, the close button or a click outside closes it.**

**While the picture is read, the box says *Loading…* where it goes.** Stepping on stops a read the user has left.

**Only PNG and JPEG are shown.** Any other picture opens the same box with one line where the picture goes, naming its format: *Can't preview OpenEXR files.* — or TIFF, Targa, HDR or WebP. The top line gives its size alone. *Download* is right there. *Words changed 2026-11-01 (was *Smoozy can't show OpenEXR files.*): Creator-stated, the second words sweep. No auditor has seen it.*

**A picture with transparency is shown over the grey-and-white checkerboard, in 8-pixel squares, the space around it plain.** The board is drawn under every picture the box shows, so an opaque picture hides it and it shows exactly where the picture is see-through. Its squares are 8 pixels on the screen whatever the picture's size, and its two colours are the light grey and white of the board in the queue's and the phone's copies, in the dark theme too, so a transparent picture reads the same way in all three. The picture itself is never changed. *Changed 2026-11-10, the Creator's twenty-ninth notes, note 12: Files showed a transparent PNG with no checkerboard, where the queue, History and Telegram show one. The board is the Creator's own rule of 2026-10-17 ([Queue & History](Queue%20&%20History.md)); 8-pixel squares are the build runner's ruling after Sol's look. No auditor has seen it.*

**A file over 100 MB is not read**: *Too large to show (over 100 MB).* in the same place. *Words changed 2026-11-01 (was *Too large to show. Smoozy shows pictures up to 100 MB.*): Creator-stated, the second words sweep. No auditor has seen it.*

**A PNG or JPEG that does not open reads *Could not show this file.*; a read that fails reads *Could not read the file.*, with the reason under it and *Retry*.** Nothing retries by itself.

**While the connection is down the rows stop responding**, so no viewer opens. One already open keeps its picture; stepping shows *Not connected.* where the picture goes, and *Download* greys.

**A video opens nothing**, as before.

## Keyboard shortcuts

**Return opens what is chosen. Backspace goes up a folder. The delete key deletes, asking exactly as the control does. F2 renames.** **⌘R on a Mac, and Ctrl+R or F5 elsewhere, refreshes the folder**, as the refresh icon does. *(Added 2026-11-09, the twenty-eighth notes, note 9. No auditor has seen it.)* The clipboard three are the menu bar's own set acting on what has focus, which is this screen's files when the list has it.

**↑ and ↓ move the chosen row.** *(Corrected 2026-10-06: this said Shift with either widens the choice, the way a click and a Shift-click already choose. Files chooses one row and has no Shift-click, so there was nothing to widen; Shift waits for choosing several rows, which is parked in Open Threads.)* **Shift with ↑ or ↓ widens the choice by one row**, the way a Shift-click chooses a range. *(Restored 2026-10-18 with choosing several rows, the thirteenth notes, note 6.)* **Return does what a double-click does: it opens a chosen folder, a chosen `.blend`'s settings or a chosen picture, and does nothing on any other file.** *(The picture added 2026-10-31.)* *(2026-10-18: and nothing while several rows are chosen.)* *(Changed 2026-10-12 with line 75, the Creator's eighth notes, note 2, so the keyboard and the mouse keep one rule; it read* Return opens a chosen folder and does nothing on a file, since Files has no act that opens a file.*)* **On a Mac the keys are the Mac's own**: the key a Mac keyboard labels *delete* deletes, asking exactly as the control does, and **⌘↑ goes up a folder**, as the Mac's own file manager does — on a Mac that key reports itself as Backspace, so the line above sent it up a folder and left nothing on most Mac keyboards that deletes. **Elsewhere the keys are as written above.** No key acts under a box, in a field being typed in, or while a panel is open. *Added 2026-10-04, the Creator's note 4 on the test copy: "Hotkeys and arrow navigation in the file browser — for some reason this has been completely forgotten." Arrows were in no plan; Return was drawn and never built; the Mac's delete key was a fault. Settled at Design by the build runner; no auditor has seen it.*

**⌘F on a Mac, Ctrl+F on Windows and Linux, puts the cursor in the filter; Esc there clears it** — [Filtering the folder](#filtering-the-folder-2026-11-29), below. *(Added 2026-11-29. Changed 2026-11-29, Creator-stated: want 10 of the product review, confirmed 2026-11-28. No auditor has seen it.)*

**Nothing that crosses the wire has a key.** Upload, download and the two `.blend` actions are all pressed deliberately, and a key pressed by accident that starts a 4 GB upload is the one mistake this screen must not make. *(Corrected 2026-10-12 by the build runner, found by the builder of the eighth notes' piece E2: since Return does what a double-click does, Return opens a chosen `.blend`'s settings, which asks the server for its Blender list. That is a reading, not an act a mistake can make costly, so it is the one exception. Upload, download and* Check dependencies… *still have no key. No auditor has seen it.)* *(Added 2026-10-31: Return on a picture reads it to show it — a reading too, capped at 100 MB, and nothing lands — so it is the second exception. No auditor has seen it.)* *(Added 2026-11-09: refreshing reads the folder again and moves nothing, so it is the third exception. No auditor has seen it.)* The whole-app rules are in [Whole app](Whole%20app.md).

## While the connection is down

**The listing stays and says it is offline**, with when it was last updated. Throwing away what the user was reading helps nobody, and they may still want a name off it.

**Everything needing the server goes unavailable rather than failing on a click** — the controls dim, the rows stop responding, and the free-space figure says it is what was last seen: *61 GB free when last checked*. That matches what the server itself reads as, so the two parts of the app do not disagree.

**A folder read before the line went still opens**, from its row, the path or the keys, as it was last read; the [architecture](../Architecture/File%20Browser.md) L15 has it so. No other folder does. *Reconnecting.* is said only while Smoozy is reconnecting. **When the connection is back the folder is read again under the rows**, so nothing jumps. *(Added 2026-12-23, out of the check that the documents and the app agree: the app emptied the list at a drop and read* Not listed yet.* No auditor has seen it. — Claude Opus 5.6.)*

***Show hidden files* still works**, because it only changes what is shown from what Smoozy already has. The [architecture](../Architecture/File%20Browser.md) L21 settles that it never reads the server. **So does the filter**, for the same reason (the [architecture](../Architecture/File%20Browser.md)'s L22a). *(Added 2026-11-29, want 10 of the product review. No auditor has seen it.)*

**_Go to projects_ greys with the rest**, where it shows, and keeps its room where it does not. *(Added 2026-11-29, want 1 of the product review. No auditor has seen it.)*

## What this document left open, and how it was answered

**Nothing, and nothing was ever parked here.** Every marker this document carried was closed in the body where it stood, so this section has been an empty heading rather than a list. It is kept so the shape matches the other screen documents, and it says so rather than sitting blank.


**The UI at every size, 2026-11-11.** A folder status reads as one sentence, with its turning mark before it, and long paths break inside the list. A rename hint or refusal brings the whole editing row into view. Size details stay inside the window, opening above a bottom row; the explanation beside a menu opens leftward when there is no room on the right.

**Copy needs the server software.** Where setup has not placed it, Copy is disabled in the toolbar and each menu. Its hover says *Set up this server to copy files.* The keyboard shortcut follows the same rule. Paste keeps its own rule about servers.

**Several jobs in a file warning use plural verbs.** The names keep their commas and *and*. Several waiting jobs read *Kitchen and Hallway are waiting on it.* The same rule gives *are rendering with this file* where several jobs are named as rendering.


## Last words sweep, 2026-11-12

The admin path comparison can fail for a symbolic link or for another spelling of the resolved folder. Its answer reads *Not done. The folder path could not be verified.* It does not claim that a symbolic link was found. Folder creation uses *create*. Permission messages use *can't*. Setup hints use *Set up this server*. A failed database read names *Smoozy's database*.

*Wording only, under the Creator’s last words sweep. No auditor has seen these changes.*

## Keeping things still, 2026-11-13

What the UI consistency check of 2026-11-13 asked of this screen. The Creator asked for it: *"alignment issues, sizes and positions of things jumping around if stuff around them or inside them moves"*, and then: *"Yes please, fix them."* Each line names its finding in `Audits/Build/UI consistency — the check, 2026-11-13.md`. Claude Opus 5.5. No auditor has seen it.

- **The bottom bar's *Show hidden files* sits at its right end in every folder; a `.blend`'s version sits right after its name.** (Findings 10 and 11.)
- **Where Paste is not offered, its room is kept, empty** — nothing seen, pressed or read, so `File Browser` M15 stands — so Delete and the two `.blend` buttons stay where they are. (Finding 25.)
- ***Changed* has digits of one width. A row being renamed keeps its Kind, Size and Changed; a new folder reads *Folder*. A refused name keeps its weight. A sort mark hangs after a right-aligned header.** (Findings 27, 28, 57 and 58.)
- ***Go to projects* keeps its room wherever it is not shown** — in `projects` itself, and on a server with no `projects` — so *1 selected* and Refresh stay where they are. *(Added 2026-11-29, want 1 of the product review: see* Go to projects*, below. Changed 2026-12-01, Creator-stated: note 3 on the 2026-12-01 Mac test copy; it read "inside `projects`". No auditor has seen it.)*
- **The reading cover sits over the part of the list in view**, wherever the list is scrolled. The list keeps a scroll bar's room, and the path draws no sideways bar. The whole list's admin offer is a link, as a row's is. (Findings 29, 56 and 59.)


## Smoozy's own files and the login's keys — batch 2

**Two red lines, at the top of the box, before any other warning.** Where what is deleted, renamed or moved is Smoozy's own folder on that server, a folder holding it, or anything in it — the root and the package area wherever it sits — the box says ***Includes Smoozy's own files.*** *Setup and jobs on this server need them.* Where it is the login's `.ssh` folder, a folder holding it, or anything in it, it says ***Includes this server's SSH keys.*** *Smoozy may not be able to connect again.* Both show in the delete box even where the user switched the delete warning off. A rename or a move is asked about for either line alone, in the live-job box, with no live job named. A copy is never asked about for them. Drawn as `delete-own` and `fb-live-ssh`.

*2026-11-14 — batch 2 of the Bad what-if answers (Claude Opus 5.5). No auditor has seen this change.*

**A third red line, in the delete box alone: a system folder.** Where what is deleted is `/usr`, `/etc` or another of the server's own system folders (the [architecture](../Architecture/File%20Browser.md) M3b lists them), or anything inside one, the box says ***Includes a system folder.*** *Deleting it can stop the server from working.* It cannot be switched off, and the box is asked for it even where the delete warning is. It stands in the delete box because every delete passes through it, so it comes before the refusal that offers *Retry with admin access*. **And it stands again beside *Retry with admin access*:** where a delete refused for permission offers the retry and what it would delete reaches a system folder, the same red line sits under the refusal, so the press that deletes with admin access is made with it in view. *Added 2026-11-14, the runner's ruling on 181. No auditor has seen it.*

*2026-11-14 — the leftovers of the Rough what-if answers, 181, the Creator's ruling (Claude Opus 5.5). No auditor has seen this change.*


## The 0.4.0 rough notes, 2026-11-16

This section replaces the earlier spacing and single-line toolbar rules. An absent Paste leaves no empty slot. Each divider has the same gap on either side. The toolbar wraps between groups before shortening a label; Render settings… and Check dependencies… keep their full labels.

A file action shows work on its control and its affected rows from the press until its answer. The control shows the shared turning mark, cannot be pressed twice, and the row says Deleting…, Renaming…, Creating folder…, Moving… or Copying… as appropriate. Cut says Cutting… while its selection is saved. A menu that has closed leaves the mark on the matching toolbar control. The same applies to Retry with admin access. The final answer stays on the status line as before. This replaces the whole-app rule against showing work on both a control and its rows for these actions.

The small upload line has a × labelled Stop upload. It uses Transfers' Stop with no question. Where several uploads share the line, each upload has its own labelled ×, so the press stops only the named upload.


## Long actions, corrected 2026-11-17

A paste draws its destination rows at once, with their names and Moving… or Copying…. Each is laid out as a real row at every window size: an empty icon cell, the name in the name column with Moving… or Copying… under it as on any busy row, and the value columns empty. *(Added 2026-11-17, the Creator's note 16 on the 0.4.0 test copy: the row was drawn narrow, reading T… over Co. Creator-stated.)* They remain through a redraw and disappear when the action ends or fails. Only affected rows and actions on their paths are unavailable. During a delete, other folders, the toolbar's unrelated actions and the right-click menu on other rows remain usable. Progress updates are grouped. The server's single-folder delete counts selected folders; the file-service route keeps its file counts. No size is invented for a temporary paste row.


## Upload and download bars, 2026-11-18

**While an upload ~~into the folder shown~~ to this server, or a download from it, is running or waiting, a thin bar across the window's width sits on the toolbar's lower edge, filled by bytes**, in whatever folder is open *(changed 2026-11-28, below)*. An upload's bar is blue and a download's is green, as in [Whole app](Whole%20app.md). When both run, each has its own bar, the upload's above the download's. Each has a fixed place, so one bar coming or going never moves the other.

**Nothing in Files moves when a bar comes or goes.** The bars are drawn over the toolbar's own bottom padding, which is there with or without them, so the path bar, the toolbar and the list keep their places with no bar, one or two. That space was chosen over a reserved line because a reserved line would be an empty band above the list most of the time, and the toolbar already has the room.

**The upload bar's figures are the line's**: uploads ~~into the folder shown~~ from Files to this server, into any folder, bytes sent of bytes to send (the [architecture](../Architecture/File%20Browser.md)'s U11). **The download bar adds up every download from Files on this server that is running or waiting**, from any folder, bytes received of bytes to receive (`Download` M16). A download lands on this computer, not in a server folder, so its bar follows the server, not the folder shown. ~~Downloads of a whole job and auto-downloads are not on it; Transfers carries those.~~ A whole job's download, from Queue or History, is on it too; an auto-download is not *(changed 2026-11-28, below)*. Each bar is named for screen readers: *Uploading 12 of 40 files to `kitchen/`*, *Downloading 2 of 5 files*.

**The line above the list keeps its words and no longer carries a bar**, so it is one height at *Counting files…*, at *Uploading 12 of 40 files to `kitchen/`* and at how it ended. A download says nothing on that line; the bottom bar's count says it is running.

**The line keeps its room when it says nothing**, so the list does not move down when an upload starts or back up when it ends, nor when an answer comes and goes. With nothing to say, the room stays blank: no ground, no rule, no words. *(Added 2026-11-18, the build runner's ruling, the part of the Creator's note 11 the bars left open: the line still pushed the list down at* Counting files… *and back up at the end. Not drawn: the drawing's line is hidden between states. No auditor has seen it.)*

*Added 2026-11-18, the Creator's note 11 on the 0.4.0 test copy: "Uploads and downloads at the same time get one bar each: uploads green, downloads blue. With no bars, one bar or two, the file browser must never shift." The colours are the Creator's *(changed by the Creator on 2026-11-25: uploads are blue and downloads green, in [Whole app](Whole%20app.md); noted here 2026-12-23)*; the place is the builder's pick under the build runner's ruling. Under Rule 10 the figures are U11's and `Download` M16's. Drawn in `fb-uploading`, with a download running beside the upload. No auditor has seen it.*

## A row at work, 2026-11-28

**While a file action runs on a row, the row says only that it is working.** The last attempt's refusal and hint go while *Creating folder…*, *Renaming…* or the like shows, and the refusal comes back only if the new attempt is refused too. A second press of Return, or *Retry with admin access*, drew *Creating folder…* under the old refusal, with the pressed control's turning mark on a line of its own. *Retry with admin access* goes with its refusal while its attempt runs; the toolbar's control keeps the turning mark, as the 0.4.0 rough notes above have it.

*Added 2026-11-28, the Creator's note 4 on the Mac test copy of 2026-11-27, the fourth screenshot. Claude Opus 5.5, builder. No auditor has seen it.*


## The bars in every folder, 2026-11-28

**An upload's line and bar, and a download's bar, show in every folder of their server.** Opening another folder, or a folder still loading, leaves them where they are; the line still names the folder the upload goes into, and each *Stop* stops its own upload (U11b). Where uploads go into several folders, the line names none: *Uploading 15 of 51 files*. Another server shows its own transfers only, the moment it is shown.

**An act's answer on the line, or another upload's *Counting files…*, is not written over.** While it shows, the upload's words wait, and the bar still moves; the words come back when the answer goes, as an act's answer does when the user opens another folder.

**What the bars count.** The upload bar: Files' own uploads (U11). The download bar: every manual download from the server, Files' own and a whole job's from Queue or History (`Download` M16: both totals exist before the first file moves). **Not on either**: an auto-download, which has no byte whole (`Download` N8; its bar is an estimate Transfers draws, never said as a size); the dependency check's uploads, said on the check's strip and by Render, where a growing send has no byte whole (`Dependency Upload & Remap` G14b) and Transfers' *Stop* asks first while this line's asks nothing; a Blender build's upload, which Server Setup shows. The bottom bar's count still counts every kind.

**A reading that could not be taken changes nothing**: the bars stay as they were. *Until this date the download bar was asked for only while the bottom bar's count said something ran, so a count that could not be read hid it during a redraw.*

*Added 2026-11-28, the Creator's note 3 on the Mac test copy of 2026-11-27: "Keep active upload and download progress bars visible while browsing, including in folders other than the transfer's source or destination." Under Rule 10 the figures stay U11's and `Download` M16's. Not drawn: `fb-uploading` already shows the line and both bars, and they look the same in any folder. Claude Opus 5.5, builder. No auditor has seen it.*


## Selecting with a box, 2026-11-28

**Pressing on empty space in the list and dragging draws a box; the rows it touches are chosen as it moves.** Empty space is the list below the last row, and any part of a row but its icon and its name, as in Finder's list view, so a folder whose rows fill the list still has room to start one. A press that does not move is a click, as before.

- **Shift, or Cmd on a Mac (Ctrl on Windows and Linux), adds** the rows the box touches to what was chosen.
- **The list scrolls** a step each time the pointer moves at or past its top or bottom edge, further the further past, and the box grows with it. It follows the wheel or trackpad too. A pointer held still at the edge does not scroll the list: under the [architecture](../Architecture/Desktop%20app%20and%20delivery.md)'s P9 and P10 nothing on the page repeats by itself (Rule 10).
- **Esc puts back what was chosen before the drag.** The release sends no click, so a box ending on empty space does not let its rows go.
- **A hidden row, a refused row and a row being typed are never chosen.** A press on a row being typed starts no box, and a press outside it puts it back as it was, as any press does.
- After a box, a Shift-click runs from the row the box started at, and ↑ and ↓ step from the row at its far end. Every act takes what the box chose, as it takes a choice made by clicking.

*Added 2026-11-28, the Creator's note 2 on the Mac test copy of 2026-11-27: "Add mouse drag selection using a marquee in the file browser." Drawn in `fb-marquee`. Files has no drag out of the list, so nothing else starts from a press on a row; dragging files in from the computer is the system's and is unchanged. Claude Opus 5.5, builder. No auditor has seen it.*


## Go to projects, 2026-11-29

**One toolbar control, *Go to projects*, shows in every folder except `projects` itself** on a server that has one — including subfolders inside `projects` as well as folders outside `projects` (`/`, the home folder, another disk, Smoozy's own folder, a job's folder *Show outputs* opened) — and disappears only in `projects` itself. One press opens `projects`. It is a word, as *Render settings…* is, because no file manager has an icon for it.

- **It sits between *1 selected* and Refresh**, so a changing choice never pushes it. **Its room is kept everywhere** — in `projects` itself, and on a server with no `projects` or not set up — so nothing moves when it comes or goes.
- **On hover it gives the real path**, `/ephemeral/projects`, opening leftward, inside the window, as Refresh's word does.
- **While the connection is down it greys with every other control.**
- **Nothing else changes.** No banner, no colour, no question, no mark on any folder; the path along the top stays the real one; the house stays on the home folder; deleting or renaming `projects` gets only the ordinary delete warning.

*Added 2026-11-29, Creator-stated: want 1 of the product review, confirmed 2026-11-28; the design approved 2026-11-29 (`Audits/Build/Product review wants, 2026-11-27/Want 1 design/The design — what we settled.md`), the Creator: "You had some questions and your leans on all of them — I agree." Under Rule 10 the folder and the reading are the [architecture](../Architecture/File%20Browser.md)'s N1b. Drawn in `fb-projects`. Claude Opus 5.5, builder. No auditor has seen it.*

*Changed 2026-12-01, Creator-stated: note 3 on the 2026-12-01 Mac test copy (it read "shows whenever Files is outside `projects`" and hid the control in subfolders inside `projects`; now it hides only in `projects` itself and stays visible in subfolders inside `projects` as well as outside `projects`). Gemini 4 Neon at high (agy), builder. No auditor has seen it.*

## Filtering the folder, 2026-11-29

**A box in the bottom bar, just before *Show hidden files*, narrows the list to the names in the open folder that hold what is typed.** It reads *Filter this folder* until something is typed, so it is never taken for a search of the server. It sits in the bottom bar and not the toolbar for the reason *Show hidden files* does: it changes only what is shown, and the toolbar holds acts on files. It is one width, so *Show hidden files* stays at the bar's right end and nothing beside it moves.

- **It filters the rows Smoozy already holds and never reads the folder again**, as a sort and *Show hidden files* do not, so it works while the connection is down. Only the names in the folder are matched, nothing inside its folders. Case does not count and an accent does (*é* is not *e*), as Smoozy compares names elsewhere.
- **A row the filter hides leaves the selection**, as a hidden file does. *1 selected*, the bottom bar's count, the box selection, a Shift-click range, ↑ and ↓, and every act take only the rows on screen. Files has no select-all of rows: ⌘A is the Edit menu's, on text.
- **Nothing shown says so in one line in the list: *No matches.***
- **Opening another folder, or going to another server, clears it**, as Finder ends a search when another folder is opened. Reading the same folder again — Refresh, an upload landing, a reconnect — keeps it, and a new name that matches shows.
- **⌘F on a Mac, Ctrl+F on Windows and Linux, puts the cursor in it; Esc in it clears it.**

*Added 2026-11-29. Changed 2026-11-29, Creator-stated: want 10 of the product review, confirmed 2026-11-28 (`Audits/Build/Product review wants, 2026-11-27/The check.md`, section 10). Under Rule 10 the list is filtered on composition over the cache, the [architecture](../Architecture/File%20Browser.md)'s L22a. Drawn in `fb-filter`; *No matches.* is not drawn. Claude Opus 5.5, builder. No auditor has seen it.*

## File list layout, 2026-12-16

The toolbar reserves room for *Render settings…*, *Check dependencies…* and the selection count. The two buttons only appear when one .blend file is selected. The toolbar wraps by available width and keeps its height as the selection changes.

The folder path opens at the current folder. A fade at the left edge shows when earlier folders are offscreen. The current folder's name stays readable. In the bottom bar the upload path shortens first and reads in full on hover. The item count and free space stay whole.

The file rows share one Tab stop. Up and Down move between rows, including a row with a permission refusal. Screen readers announce the name, kind and size. Refusal actions are available from the active row. A .blend version keeps its grey tag when selected and stays on the name's line. Long names end in an ellipsis.

*Creator-stated, 2026-12-16, from the UI audit.*

## Toolbar and menus, 2026-12-17

In a narrow window, the selection count keeps its space after the toolbar buttons. A wrapped row starts with a control at the left edge. Picking a file leaves the buttons and toolbar height in place.

File row menus follow the shared menu rules in [Whole app](Whole%20app.md#menus-and-boxes-on-one-screen-2026-12-17).

## Choices and questions stay where they belong, 2026-12-18

*Added 2026-12-18, from the render completion review (`Audits/Build/Smoozy-render-completion-review.md`). No auditor has seen it.*

- **A choice belongs to its server and folder.** Going to another folder lets it go, with the row a Shift-click runs from, even where that folder holds a file of the same name. The same folder read again keeps both.
- **A file another screen asks for is chosen when its own folder is drawn**, never looked up in the list still on screen. Until then nothing is chosen. A filter that hides it is cleared; one that does not is kept. A file that is gone, or hidden while hidden files are off, chooses nothing.
- **Going to another server takes the last one's path, toolbar and rows off the screen at once.** Boxes asking about its files close.
- **A name being typed is selected whole once**, as typing begins. A redraw after that keeps the text and the cursor.
- **A paste is of the Cut or Copy it was pressed on.** Where another was taken since: *Clipboard changed. Nothing was pasted.* *Replace* answers only for the files its question named; where another file is now in the way, the question is asked again.
- **A paste's question is shown only over its own server.** Where the user has gone to another, it waits and is shown on the way back. It goes when that server's connection is replaced. Its heading names no server, because it never stands over another one.
- **So are an upload's questions**, *N already exist* and *This upload may not fit*. Each waits for its own server, and its follow-up does too. Several waiting on one server show one at a time, in the order they came up. A question is never shown again once it is answered, or once its upload is stopped in Transfers. It stays through a reconnect, since the upload is still waiting on it. An upload that could not start says so on its own server. *(Added 2026-12-19, from the workflow review (`Audits/Build/Smoozy-workflow-review.md`), item 24. No auditor has seen it.)*
- **A paste's result names the folder where another is in view**: *Moved scene.blend.* in the folder it landed in, *Moved scene.blend to /home/ubuntu.* anywhere else on that server. A paste that only partly ran keeps its counts and adds *Destination: /home/ubuntu.*
