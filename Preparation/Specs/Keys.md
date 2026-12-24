# Keys

*What the Keys module does, in plain terms: how the user creates and manages the SSH keys Smoozy uses to reach servers. Not one word about how it's built.*

## Where Keys fits

An SSH key is how Smoozy logs in to a server. The user usually makes one for a provider on a given computer and reuses it as they rent servers there.

**All servers is the home for SSH keys.** A new list is empty. Only creating a key or choosing an existing private key file adds one. Smoozy never searches the computer for other keys. The same list serves Add Server and Edit Server. From All servers the user can also copy the public half, locate or replace an unusable key, clear a remembered passphrase, remove a key from Smoozy or start [Add Server](Servers.md#adding-a-server) with a usable key selected.

**Upgrading from automatic discovery.** Older lists do not say how a key was added. Once, on upgrade, keep every entry whose fingerprint a saved server uses, including unavailable keys. Forget all other entries and their saved passphrases without touching any files. Users can add those keys again. A key added after the upgrade stays listed even if no server uses it. *Creator-approved, 2026-12-21. No auditor has seen this change.*

**Connections.** Keys hands a selected key to Add Server or Edit Server. Keys also reads from Servers which saved servers rely on a given key, so the removal warning can name them. The [module map](Whole%20app.md) settles who supplies the passphrase and who connects. Giving a provider the public key is the user's step.

From Add Server or Edit Server, the user can pick an existing usable key, create one, or point Smoozy at an existing key. Finishing the key work returns to the same draft with the key selected and the other fields and choices intact. Cancelling returns to the same draft with its original values and rereads the key the draft was holding.

## Making a key

Creating a key takes the same details from All servers and from a server dialog. The user gives:

- **A name.** A key has one name, and it is the name of its file. The key's *comment*, the human-readable tag SSH keeps inside a key, says the same, and it travels with the public half. *(documented — see [Sources](Sources/Keys.sources.md))* The public half is the half that gets put on the machine the user wants to log in to. *(documented — see [Sources](Sources/Keys.sources.md))* For Smoozy that machine is the rented server, so the public half is the one the user later hands over.

  Smoozy **suggests naming the key after the provider it is being made for**. A key is made for a provider once and then used for every machine rented there, so the name is the only thing that later says which key belongs where — the fingerprint tells two keys apart but says nothing about which provider holds which. Without that, the user picks between keys in the Add Server dialog with nothing to go on, and a wrong pick is not caught until the connection fails. The suggestion is meant to be prominent rather than tucked away, and it stays a suggestion: the user can type anything, and a key left unnamed is called *smoozy*. This is one of the places Smoozy speaks in provider terms without knowing any provider (see the [module map](Whole%20app.md)). Label: **Creator-stated** (2026-07-27). Settled at Design (2026-08-23): the name field leads the dialog. Changed 2026-12-23, Creator-stated: the field opens empty with *Your provider's name* in grey, and the grey text goes as the user types.
- **A passphrase, optionally.** A key can be left without one, or protected with a passphrase (see [Passphrases](#passphrases)).
- **The key type.** Smoozy picks a sensible modern default, so the user can just accept it; an advanced choice lets them pick a different type.

Smoozy generates the private and public halves and stores them where the operating system keeps SSH keys. Each operating system Smoozy supports keeps its keys in its own place (the supported platforms are listed in the [module map](Whole%20app.md)). The exact locations, and the premise that each supported OS has just one of them, are outside facts to be confirmed and sourced in Architecture per Rule 2 — not asserted here. The user can then **copy the public half to the clipboard** to paste at their provider. If the copy fails, Smoozy says so and shows the public half for the user to copy themselves. *(Added 2026-11-16: on Windows the copy after making a key failed, and the box read two sentences run together. No auditor has seen it.)*

**On a computer that does not have what Smoozy needs, Smoozy makes no key and checks none, and says so.** Making a key and checking one both rest on a small program that comes with the operating system. Almost every computer has it; a few do not — a stripped-down Linux, or a work machine built to somebody else's recipe. Where it is missing, Smoozy says so plainly and once, where the user is looking: it makes nothing, checks nothing, and **does not call the keys the user already has broken**, because they are not. On Windows the line names Optional features and OpenSSH Client, so the user knows where to add it. On other systems the user is not asked to install anything. Ruled by the build runner, 2026-11-16, on the Creator’s standing word. What is said, and where, is Design's. Label: **Creator-stated** (2026-08-25).

**One name everywhere.** The name the user types is the key's filename, its comment and what every list shows: a key named *hyperstack* is stored as `hyperstack` and `hyperstack.pub`, and a second one is *hyperstack_2* in all three places. A key added from elsewhere shows the name of the file the user picked, never its comment. Label: **Creator-stated** (2026-10-08, sixth notes, note 6; widened 2026-12-23: a file's name and a key's name were two things and nobody could tell them apart). Keys already made are not renamed, and a key already listed keeps the name it shows; one listed with no name takes its file's. The rest of the filename scheme is an Architecture detail, but one rule holds at this level: a key file is a local file, so the whole-app promise that Smoozy never silently overwrites one covers it (see [Whole app](Whole%20app.md)). How a collision is resolved is part of the filename scheme left to Architecture. Settled at Design (2026-08-23): it is never shown, because the scheme takes the next free number rather than asking.

## Using a key that already exists

A key is **usable** when it is a supported type that Smoozy can read and verify. A key is **unusable** when its file is missing, unreadable, not a supported type, or no longer the same key Smoozy knew. How each view treats an unusable key depends on where the user is looking.

For any existing key, the user **points Smoozy at it** by selecting its **private key file** — the private half is the one needed to connect, so that's what the user points at *(documented — see [Sources](Sources/Keys.sources.md))* — and Smoozy references it where it sits: it does not move or copy the file.

For any key Smoozy knows, copying the public half stays available when the public half is present alongside the private one. When only the private file is present, Smoozy does not go looking for a public half that isn't there, and copy stays unavailable until a public file is present. **For a key with no passphrase that is the whole of what the missing public file costs: the key still works and only the copy is gone. For a key with a passphrase it costs more — Smoozy reads a protected key's fingerprint from the public file, so with that file missing it cannot read the key at all, and the key is unusable until the public file is beside it.** Smoozy says which of the two it is met, rather than reporting a fault in a file that has none. *(Narrowed on 2026-09-03, out of the `Keys` code round 1, on the consolidator's ruling after the question was put to the Creator and handed back. No promise is added and nothing new is built; what changes is that a promise which was always false for this one case now says so. No auditor has seen this change.)*

Only a usable key can be added. A key that becomes unusable stays listed. If the user points at something that isn't a usable key, Smoozy says so plainly and does not add it.

A key's file can change outside Smoozy at any time. It can be moved, deleted, become unreadable, or be swapped for a different key.

**Smoozy checks keys when All servers shows its key and server lists.** Servers checks again when it connects using the check that Keys supplies. These checks run in response to the screen or the connection attempt.

Where the computer is missing what the check needs, no key is marked unusable on that account — the keys are fine and the check could not run (see [Making a key](#making-a-key)).

When a key becomes unusable, that mark stops a different key being used in its place without the user knowing. How each view treats the mark differs:
- In **All servers**, an unusable key stays visible with its condition and recovery actions.
- The **Add Server dialog** never offers unusable keys.
- The **Edit Server dialog** offers no *other* unusable key, but may keep the server's current key selected even when unusable, as settled in the Servers spec.

For an unusable key, Smoozy offers to point at the key's new location, or at a replacement key:
- **New location:** Must be the same key (the fingerprint matches).
- **Replacement:** A different key (new fingerprint). The remembered passphrase does not carry across, and servers still holding the old fingerprint show as needing a new key per the Servers spec. Settled at Design (2026-08-23): it is one of the two ways out on an unusable key's own row, and it says what it costs before it is pressed — the remembered passphrase goes, and every server holding the old key needs a new one.

Existing keys protected with a passphrase are supported the same as ones Smoozy made itself — **on macOS and Linux, and where the key's public file sits beside it**. Two limits sit under that, and both are stated here rather than met as a surprise:

- **A key with a passphrase needs its public file beside it**, as [above](#using-a-key-that-already-exists). Without it Smoozy cannot read the key at all.
- **On Windows, Smoozy cannot make a key with a passphrase and cannot use one.** The way a passphrase is handed to the computer's own SSH tools has never been arranged on Windows, and Smoozy refuses rather than guessing at it, so the act is reported as failed. Everything that needs no passphrase works there as it does anywhere: keys are listed, checked and made, and a key with no passphrase connects.

*(Both qualifiers added on 2026-09-03, out of the `Keys` code round 1, on the consolidator's ruling after the questions were put to the Creator and handed back. **Neither is a promise that anything is coming**, and nothing new is built: what changes is that a sentence which was already false on Windows and for that one class of key now says so. No auditor has seen this change.)*

## Telling keys apart

A key's name is its file's name, and it can repeat: two files in two folders can both be called *id_rsa*. Smoozy never changes it after creation (see [What Keys does not do](#what-keys-does-not-do)). So the name alone can't reliably identify a key.

Smoozy makes each key's full **fingerprint** available in its details. The fingerprint is a short code effectively unique to each key. *(documented — see [Sources](Sources/Keys.sources.md))* Where names alone cannot tell keys apart, the list shows enough of the fingerprint to distinguish them.

While Keys knows a key, it keeps that key's fingerprint and uses it to tell the key apart and detect a swapped file. It drops the fingerprint only when the key is removed from Smoozy.

The fingerprint is also what identifies a key as **the same key over time** — including one that was removed from Smoozy entirely and later pointed at again. After a key has left Keys, only a saved server that still holds the fingerprint can recognise the key when it is pointed at again (see Servers) — Keys itself cannot.

If the user points at a key whose fingerprint Smoozy already knows, Smoozy refuses the second reference with a plain message and keeps one entry.

If a new or newly referenced key would share the name of one Smoozy already knows but has a **different fingerprint**, Smoozy points that out, since the two are different keys under one name.

Settled at Design (2026-08-23): the fingerprint sits on the row in the fixed-width face and stays there while a key is unusable, being the only thing that can say whether a file the user points at is the same key; the duplicate-name warning is a statement when the second key arrives, naming the other key's fingerprint, and never a refusal.

## Passphrases

A passphrase is optional. **Smoozy remembers one the moment it is entered, wherever it is entered — including as the key is being made.** A user who sets a passphrase on a new key is not asked for it again at the first connection — **wherever this computer has somewhere to remember, and the remembering goes through**. Where the computer has nowhere, the [Whole app spec](Whole%20app.md)'s security concern sets that out per system; where the remembering fails, nothing is held, and the first connection asks exactly as it does for any passphrase Smoozy is not holding. *(Qualified in two steps on 2026-08-29 by the architecture runner, on the Creator's delegation; **no promise is added and no mechanism is invented.** The sentence was flat where the arrangement has always been conditional in two cases: a computer with nowhere to remember, where a connection asks every time for the life of the installation, and a save that fails, where the passphrase is simply not held. The first step added the pointer this section had never carried; the second added the failed save, which the pointer does not reach and which the architecture states outright. No auditor has seen either change.)* On a connect the user starts, if the key needs a passphrase Keys is not holding, the user is asked and Keys keeps what they enter; Keys supplies the held passphrase when Servers connects. Smoozy **remembers it, and keeps remembering it across restarts**, so they aren't asked again — it stays remembered until the key is removed from Smoozy. The user can also **clear a remembered passphrase** at any time, so the next connection asks for it fresh. Remembering always, and until the passphrase is cleared — with no "don't remember this" option at the moment it's entered — is a deliberate choice to keep the flow simple, not an oversight.

**A remembered passphrase belongs to the key, not to where its file sits.** Keys tells one key from another by fingerprint (see [Telling keys apart](#telling-keys-apart)), and the passphrase is held against that. Everything else follows from it:

- **A key's file going missing does not cost the passphrase.** The key shows as unusable, and Smoozy keeps what it remembers, so a drive unplugged for an afternoon costs the user nothing. When the file comes back — in the same place, or somewhere else the user points Smoozy at — it is the same key, and the passphrase is still there.
- **A different key means a different passphrase.** Where the fingerprint changes, the remembered passphrase goes: it belonged to the key that left. That is already the rule when the user points an unusable key at a **replacement** (see [Using a key that already exists](#using-a-key-that-already-exists)), and it holds the same way for a key **with no passphrase** quietly swapped for another at the same place. **A key that has a passphrase is the one case Smoozy cannot see the swap in**: reading such a key's fingerprint needs its public file, and a public file says nothing about which private key is sitting next to it, so the row goes on showing the key Smoozy knew. What happens instead is that the remembered passphrase stays until the next connection, that connection fails to open the key that arrived, and Smoozy then forgets the passphrase and asks for it fresh — the rule below. So the passphrase is still not kept against a key it does not belong to; what is lost is the row saying a swap happened, at the cost of one failed connection. *(Narrowed on 2026-09-03, out of the `Keys` code round 1, on the consolidator's ruling after the question was put to the Creator and handed back. **Nothing is built and nothing new is promised**: the sentence described a check that could never run for a key with a passphrase, which is the only kind of key a remembered passphrase ever exists for. No auditor has seen this change.)*
- **A passphrase that stops working is forgotten, not retried.** The user can change a key's own passphrase outside Smoozy, which Keys never does itself (see [What Keys does not do](#what-keys-does-not-do)). When a remembered passphrase no longer unlocks its key, Smoozy drops it and asks for it fresh rather than failing again with the same stale one.

Label: **Creator-stated** (2026-07-27).

## Removing a key

**Remove from Smoozy** forgets the entry and its saved passphrase. It never deletes or changes the private key, the public key or a certificate. This applies to every key, wherever it lives and whoever created it.

If saved servers rely on the key, Smoozy names them and asks before removing it. If Smoozy cannot check, it says so before asking. Otherwise removal needs no confirmation. The [Servers spec](Servers.md) covers open connections, future connections and adding the same key again.

## What Keys does not do

- It does not rename keys. A key's name is set once, at creation, and not changed afterwards. Where the user renames the file themselves and points Smoozy at it again, the key takes the file's new name.
- It does not add, change, or remove the passphrase on an existing key. Clearing a *remembered* passphrase is a different thing — that only forgets Smoozy's saved copy, and the key's own passphrase is never changed. Like the no-rename stance above, this is a deliberate exclusion, not a gap.
- It does not move or copy a referenced key file — it references the file where it sits.
- It does not produce certificates for the keys it generates.
- It does not give the public key to the provider — that's the user's own step.
- It does not connect to servers; that belongs to **Servers**.

## Design-level detail left for Design

The body of this specification holds further Design markers; this section is not the full set.

Settled at Design (2026-08-11 onward) — see [the Design document](../Design/Keys.md), which carries the row, its controls and their wording.
