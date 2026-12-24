//! Driving the file-transfer subsystem — the requests, in Smoozy's own
//! process.
//!
//! **No `sftp` or `scp` program is run** (`Servers` K1a). What this drives is
//! the machine's own file-transfer server, over a subsystem session on the
//! connection [`crate::transport::ssh::Connection`] holds — which is why the
//! surface is available *"before the server package exists"* and after it is
//! destroyed: the subsystem is the machine's, and no Smoozy component is
//! needed at either phase.
//!
//! **Every value crosses as a protocol field.** §1.1's first carriage route,
//! kept by construction: there is no request on this channel that takes a
//! command string, so a path with a leading dash, a space, a newline or
//! non-UTF-8 bytes is a value and never syntax.
//!
//! **The write path is pipelined and that is a requirement rather than an
//! optimisation** (R6a, measured). The same loop against the same server ran at
//! **99–102 KB/s against a 384 KB/s cap** when each chunk waited a full round
//! trip for its reply, and at **384.0 KB/s exactly** with the writes pipelined
//! — *"A synchronous write path makes the cap not the binding constraint at
//! all"*. [`Subsystem::send_a_write`] and [`Subsystem::settle_the_writes`] are
//! that pair, and one consequence travels to S10a: a pipelined loop counts a
//! chunk when it hands it over, which is why a dropped connection leaves the
//! record **ahead** of the disk.
//!
//! **The read path is held to the same rule** (R6a, from 2026-09-30):
//! [`Subsystem::send_a_read`] and [`Subsystem::the_read_answered`] are its
//! pair, and the byte loop keeps several reads in flight with them.
//!
//! **Markers used below that belong to another document, each with the
//! document it belongs to.** `Servers` K1a. `Job files and outputs` K4.

use std::collections::HashMap;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};

use super::wire::{extension, kind, open_flag, Composed, Fields, StatusCode};
use super::{
    Announcement, Attributes, Entry, FilesystemStatistics, Handle, Limits, SubsystemFailure,
    THE_LARGEST_PACKET_TAKEN, THE_MOST_ONE_LISTING_HOLDS, THE_MOST_REPLIES_HELD,
};

/// A file-transfer subsystem channel, driven.
///
/// **One of these is one channel.** §1.1: the reading traffic normally holds
/// one long-lived channel on the primary connection, opened at the first
/// reading and held for the connected period, and **each transfer opens its own
/// channel beside it** (T1).
pub struct Subsystem<S> {
    stream: S,
    next_id: u32,
    announcement: Announcement,
    /// Replies that arrived for a request other than the one being awaited —
    /// the ordinary case while writes are in flight, since *"There is no limit
    /// on the number of outstanding (non-acknowledged) requests that the client
    /// may send to the server"* and every request is identified by a
    /// client-chosen `id`.
    stashed: HashMap<u32, (u8, Vec<u8>)>,
    /// What those replies come to, held under [`THE_MOST_REPLIES_HELD`].
    stashed_bytes: usize,
    /// **What arrived while a request was still being written**, in the order
    /// it came and not yet read as replies (`Server protocol and transfers`
    /// C19's paragraph of 2026-12-23). Held under [`THE_MOST_REPLIES_HELD`].
    arrived: Vec<u8>,
    /// How much of `arrived` has been read.
    arrived_read: usize,
    /// **What each folder being listed has come to**, by its handle, held under
    /// [`THE_MOST_ONE_LISTING_HOLDS`]. Counted here, so a listing read one
    /// reply at a time is held to it as a whole one is.
    listed: HashMap<Vec<u8>, usize>,
    /// The identifiers of writes handed over and not yet settled.
    writes_in_flight: Vec<u32>,
    /// **Set while a request is being written or a reply read, and left set
    /// where that was dropped part-way** — `Server protocol and transfers`
    /// C19's paragraph of 2026-11-12. The stream then stands inside a packet,
    /// so every later ask is answered *the channel is gone* without touching
    /// it. The Fable review's seventh sitting, fault 5.
    a_packet_was_cut: bool,
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Subsystem<S> {
    /// Opens the subsystem on a stream and negotiates — §1.2 items 1 and 2.
    ///
    /// **Three things are negotiated and none is inferred from a version
    /// number.** The version and the extension set come from the server's own
    /// opening reply; the operation limits come from the extension that reports
    /// them **where the server announces it**, and otherwise from the draft's
    /// own recommended pair.
    pub async fn negotiate(mut stream: S) -> Result<Subsystem<S>, SubsystemFailure> {
        let mut composed = Composed::new();
        composed.u32(Announcement::REVISION_THIS_DOCUMENT_USES);
        stream
            .write_all(&composed.framed(kind::INIT))
            .await
            .map_err(|_| SubsystemFailure::TheChannelIsGone)?;
        stream
            .flush()
            .await
            .map_err(|_| SubsystemFailure::TheChannelIsGone)?;

        let (packet_kind, payload) = read_one_packet(&mut stream).await?;
        if packet_kind != kind::VERSION {
            return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
        }
        let mut fields = Fields::over(&payload);
        let version = fields
            .u32()
            .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
        // **A revision that is not the one this code's operations are written
        // against is refused here, and the refusal names what was offered.**
        //
        // Reading on would parse the rest of the reply, and every attribute
        // structure after it, to revision 3's shape — so a server on another
        // revision would hand back wrong sizes and wrong times rather than a
        // refusal, and §1.3's *no value is read as a cause* would be broken by
        // the values themselves. **§1.2's own answer is taken**: the surface is
        // reported unavailable against this connection, which is a statement
        // about the connection rather than a failure of the work, and the
        // module that wanted it decides.
        if version != Announcement::REVISION_THIS_DOCUMENT_USES {
            return Err(SubsystemFailure::TheServerOfferedAnotherRevision(version));
        }
        let mut extensions = Vec::new();
        // The extension pairs run to the end of the packet; a server that
        // announces none simply ends here.
        while let Some(name) = fields.string() {
            if fields.string().is_none() {
                break;
            }
            if let Ok(text) = std::str::from_utf8(name) {
                extensions.push(text.to_string());
            }
        }

        let mut subsystem = Subsystem {
            stream,
            next_id: 1,
            announcement: Announcement {
                version,
                extensions,
                limits: Limits::RECOMMENDED_WHERE_NONE_ARE_ANNOUNCED,
            },
            stashed: HashMap::new(),
            stashed_bytes: 0,
            arrived: Vec::new(),
            arrived_read: 0,
            listed: HashMap::new(),
            writes_in_flight: Vec::new(),
            a_packet_was_cut: false,
        };
        if subsystem.announcement.announces(extension::LIMITS) {
            if let Some(limits) = subsystem.ask_for_the_limits().await {
                subsystem.announcement.limits = limits;
            }
        }
        Ok(subsystem)
    }

    /// What the server announced. **Held against the connected period**, never
    /// against the server row.
    pub fn announcement(&self) -> &Announcement {
        &self.announcement
    }

    /// **The channel this subsystem runs on, to be looked at and never
    /// driven** — so a caller whose transfer failed can ask the channel which
    /// connection it sat on, and whether that connection has ended. Added
    /// 2026-10-19 for `Desktop app and delivery`'s extra-connection repair.
    pub fn the_channel(&self) -> &S {
        &self.stream
    }

    /// **§1.2 item 2's own extension**, asked for only where it is announced.
    async fn ask_for_the_limits(&mut self) -> Option<Limits> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(extension::LIMITS.as_bytes());
        self.send(kind::EXTENDED, &composed).await.ok()?;
        let (packet_kind, payload) = self.reply_to(id).await.ok()?;
        if packet_kind != kind::EXTENDED_REPLY {
            return None;
        }
        let mut fields = after_the_identifier(&payload)?;
        Some(Limits {
            largest_packet: fields.u64()?,
            largest_read: fields.u64()?,
            largest_write: fields.u64()?,
            open_handles: fields.u64()?,
        })
    }

    // ------------------------------------------------------------- the files

    /// Opens a path. **The path is a protocol field** and the flags are the
    /// caller's.
    pub async fn open(
        &mut self,
        path: &[u8],
        flags: u32,
        attributes: Attributes,
    ) -> Result<Handle, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(path)
            .u32(flags)
            .attributes(&attributes);
        self.send(kind::OPEN, &composed).await?;
        self.expect_a_handle(id).await
    }

    /// **The exclusive create a staging path is opened with.** `SSH_FXF_EXCL`
    /// refuses an existing target, so two attempts can never land on one
    /// object — observed on all three rentals read, with a plain create
    /// succeeding as the control.
    pub async fn create_exclusively(&mut self, path: &[u8]) -> Result<Handle, SubsystemFailure> {
        self.open(
            path,
            open_flag::WRITE | open_flag::CREATE | open_flag::EXCLUSIVE,
            Attributes::permissions(0o600),
        )
        .await
    }

    /// Opens an existing staging path for writing **without truncating it** —
    /// which is what a resume needs, and what S12 step 4's *"carry on from that
    /// checkpoint"* is performed with.
    pub async fn open_to_carry_on(&mut self, path: &[u8]) -> Result<Handle, SubsystemFailure> {
        self.open(path, open_flag::WRITE, Attributes::none()).await
    }

    pub async fn open_to_read(&mut self, path: &[u8]) -> Result<Handle, SubsystemFailure> {
        self.open(path, open_flag::READ, Attributes::none()).await
    }

    /// **One file read whole, up to a limit the caller names** (§1.1 item 2,
    /// *every answer has a limit*, 2026-12-22): a file that goes on past it is
    /// an answer that could not be read. **The handle is closed on every path
    /// out**, and the close's own refusal is not the read's answer.
    pub async fn read_whole_up_to(&mut self, path: &[u8], most: usize) -> Result<Vec<u8>, SubsystemFailure> {
        let handle = self.open_to_read(path).await?;
        let chunk = self.announcement.limits.read_chunk();
        let mut whole = Vec::new();
        let outcome = loop {
            match self.read_at(&handle, whole.len() as u64, chunk).await {
                // The subsystem's own end of file is an empty piece.
                Ok(piece) if piece.is_empty() => break Ok(()),
                Ok(piece) => whole.extend_from_slice(&piece),
                Err(failure) => break Err(failure),
            }
            if whole.len() > most {
                break Err(SubsystemFailure::TheAnswerCouldNotBeRead);
            }
        };
        let _ = self.close(&handle).await;
        outcome.map(|()| whole)
    }

    pub async fn close(&mut self, handle: &Handle) -> Result<(), SubsystemFailure> {
        self.listed.remove(handle.bytes());
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(handle.bytes());
        self.send(kind::CLOSE, &composed).await?;
        self.expect_ok(id).await
    }

    /// One byte-offset read against an open handle. **The end of the file
    /// arrives as `SSH_FX_EOF` and is returned as an empty answer** rather than
    /// as a failure, because a short file is not a fault.
    pub async fn read_at(
        &mut self,
        handle: &Handle,
        offset: u64,
        length: usize,
    ) -> Result<Vec<u8>, SubsystemFailure> {
        let id = self.send_a_read(handle, offset, length).await?;
        self.the_read_answered(id).await
    }

    /// **Hands one read over without waiting for its answer** — R6a's read
    /// path, added 2026-09-30 after step 10c's eleventh pass: *"a download
    /// keeps several reads in flight, and so does the read-back that verifies
    /// a staged prefix (S12)"*. The caller collects each answer with
    /// [`Subsystem::the_read_answered`], by the identifier this returns.
    ///
    /// **The case this was first written for** was one read at a time, the
    /// whole of [`Subsystem::read_at`], which is still the pair of these two.
    /// **The case it now also meets** is a far end a whole round trip away,
    /// where a read that waits for its answer before the next is sent moves
    /// one 261,120-byte chunk per round trip whatever the line carries.
    pub async fn send_a_read(
        &mut self,
        handle: &Handle,
        offset: u64,
        length: usize,
    ) -> Result<u32, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(handle.bytes())
            .u64(offset)
            .u32(u32::try_from(length).unwrap_or(u32::MAX));
        self.send(kind::READ, &composed).await?;
        Ok(id)
    }

    /// **The answer to a read handed over earlier**, matched by its
    /// identifier and never by arrival order (C2). The end of the file is an
    /// empty answer, as [`Subsystem::read_at`]'s is.
    pub async fn the_read_answered(&mut self, id: u32) -> Result<Vec<u8>, SubsystemFailure> {
        let (packet_kind, payload) = self.reply_to(id).await?;
        match packet_kind {
            kind::DATA => {
                let mut fields = after_the_identifier(&payload)
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                let data = fields
                    .string()
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                Ok(data.to_vec())
            }
            kind::STATUS => match status_in(&payload) {
                Some(StatusCode::EndOfFile) => Ok(Vec::new()),
                Some(code) => Err(SubsystemFailure::TheServerRefused(code)),
                None => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
            },
            _ => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }

    /// **Hands one write over without waiting for its reply** — R6a's whole
    /// requirement. The caller settles them with [`Subsystem::settle_the_writes`].
    pub async fn send_a_write(
        &mut self,
        handle: &Handle,
        offset: u64,
        data: &[u8],
    ) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(handle.bytes())
            .u64(offset)
            .string(data);
        self.send(kind::WRITE, &composed).await?;
        self.writes_in_flight.push(id);
        Ok(())
    }

    /// Collects every outstanding write's answer. **A refusal is the first one
    /// met and the rest are still collected**, so the channel is not left with
    /// replies nobody read.
    pub async fn settle_the_writes(&mut self) -> Result<(), SubsystemFailure> {
        let in_flight = std::mem::take(&mut self.writes_in_flight);
        let mut first_refusal = None;
        for id in in_flight {
            match self.expect_ok(id).await {
                Ok(()) => {}
                Err(failure) => {
                    if first_refusal.is_none() {
                        first_refusal = Some(failure);
                    }
                }
            }
        }
        match first_refusal {
            Some(failure) => Err(failure),
            None => Ok(()),
        }
    }

    /// How many writes are handed over and unsettled — what a loop's own
    /// accounting reads to bound its depth.
    pub fn writes_in_flight(&self) -> usize {
        self.writes_in_flight.len()
    }

    pub async fn stat(&mut self, path: &[u8]) -> Result<Attributes, SubsystemFailure> {
        self.attributes_of(kind::STAT, path).await
    }

    /// **The reading a publication's recovery takes**, and the one that tells
    /// a link from what it points at.
    pub async fn lstat(&mut self, path: &[u8]) -> Result<Attributes, SubsystemFailure> {
        self.attributes_of(kind::LSTAT, path).await
    }

    async fn attributes_of(
        &mut self,
        packet_kind: u8,
        path: &[u8],
    ) -> Result<Attributes, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(packet_kind, &composed).await?;
        self.the_reading_answered(id).await
    }

    /// **B10's attribute-setting operation, composed as permissions alone.**
    ///
    /// It is the step that makes a verified staged artifact executable, and
    /// **the ordering is not this method's to keep** — B10 puts the at-rest
    /// comparison before it, and
    /// [`crate::release::verifying::make_the_artifact_executable`] is where
    /// that is held.
    ///
    /// **Permissions and nothing else.** The operation can carry a size, an
    /// owner and two times as well; sending any of them would be Smoozy
    /// deciding something about a file it was only asked to make runnable.
    pub async fn set_permissions(
        &mut self,
        path: &[u8],
        mode: u32,
    ) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(path)
            .attributes(&Attributes::permissions(mode));
        self.send(kind::SETSTAT, &composed).await?;
        self.expect_ok(id).await
    }

    /// **S15c: the set-attributes call carrying the two times and nothing
    /// else**, handed over without waiting for its answer, so it rides beside
    /// the close rather than costing a round trip of its own. Never in the same
    /// call as a permission change, which stays [`Subsystem::set_permissions`].
    /// The caller collects the answer with [`Subsystem::the_times_answered`].
    pub async fn send_the_times(&mut self, path: &[u8], seconds: u32) -> Result<u32, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(path)
            .attributes(&Attributes::times(seconds));
        self.send(kind::SETSTAT, &composed).await?;
        Ok(id)
    }

    /// The answer to [`Subsystem::send_the_times`].
    pub async fn the_times_answered(&mut self, id: u32) -> Result<(), SubsystemFailure> {
        self.expect_ok(id).await
    }

    /// **S15c's reading of a download's source**, on the handle the transfer
    /// already holds, handed over without waiting so it costs no round trip of
    /// its own. Collected with [`Subsystem::the_reading_answered`].
    pub async fn send_a_reading_of(&mut self, handle: &Handle) -> Result<u32, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(handle.bytes());
        self.send(kind::FSTAT, &composed).await?;
        Ok(id)
    }

    /// The answer to [`Subsystem::send_a_reading_of`].
    pub async fn the_reading_answered(&mut self, id: u32) -> Result<Attributes, SubsystemFailure> {
        let (answered, payload) = self.reply_to(id).await?;
        match answered {
            kind::ATTRS => after_the_identifier(&payload)
                .and_then(|mut fields| fields.attributes())
                .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead),
            kind::STATUS => Err(refusal_in(&payload)),
            _ => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }

    pub async fn remove(&mut self, path: &[u8]) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(kind::REMOVE, &composed).await?;
        self.expect_ok(id).await
    }

    /// **Hands one removal over without waiting for its answer** — a file's,
    /// or an empty folder's where `a_folder` — so a delete of many entries
    /// does not wait a round trip per entry (`File Browser` M2, step 10c's
    /// Files' owed acts piece 4). The caller collects each answer with
    /// [`Subsystem::the_removal_answered`], by the identifier this returns,
    /// and **the order is the caller's to keep**: a folder is handed over only
    /// once what was inside it has answered.
    pub async fn send_a_removal(&mut self, path: &[u8], a_folder: bool) -> Result<u32, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(if a_folder { kind::RMDIR } else { kind::REMOVE }, &composed)
            .await?;
        Ok(id)
    }

    /// **The answer to a removal handed over earlier**, matched by its
    /// identifier and never by arrival order.
    pub async fn the_removal_answered(&mut self, id: u32) -> Result<(), SubsystemFailure> {
        self.expect_ok(id).await
    }

    pub async fn make_directory(&mut self, path: &[u8]) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(path)
            .attributes(&Attributes::permissions(0o700));
        self.send(kind::MKDIR, &composed).await?;
        self.expect_ok(id).await
    }

    /// **One empty directory removed.**
    ///
    /// `Job files and outputs` K4's abandoned-material sweep is what needs it:
    /// its two removals are a staged directory and a job output folder whose
    /// record was never published, and both are directories. **The request kind
    /// is observed rather than read** — see [`crate::subsystem::wire::kind`]'s
    /// own note on it.
    pub async fn remove_directory(&mut self, path: &[u8]) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(kind::RMDIR, &composed).await?;
        self.expect_ok(id).await
    }

    /// **The base rename**, which *"refuses to replace an existing target"* —
    /// observed, status **4 `Failure`**. That refusal is exactly the backstop a
    /// **create-intended** publication wants (S15a), so this is the operation
    /// that intent uses in every case, announced extension or not.
    pub async fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(from).string(to);
        self.send(kind::RENAME, &composed).await?;
        self.expect_ok(id).await
    }

    /// **S16's operation.** `posix-rename@openssh.com`, and the base operation
    /// will not do for a replacement.
    ///
    /// Documented by OpenSSH itself, `PROTOCOL` §4.3: *"On receiving this
    /// request the server will perform the POSIX operation rename(oldpath,
    /// newpath) and will respond with a SSH_FXP_STATUS message."* Observed: it
    /// replaced an existing target wholly, the published file held only the new
    /// content, **its inode had changed**, and the staging name was gone.
    pub async fn posix_rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), SubsystemFailure> {
        if !self.announcement.announces(extension::POSIX_RENAME) {
            return Err(SubsystemFailure::ThatCapabilityWasNotAnnounced);
        }
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(extension::POSIX_RENAME.as_bytes())
            .string(from)
            .string(to);
        self.send(kind::EXTENDED, &composed).await?;
        self.expect_ok(id).await
    }

    /// **`File Browser` M7: the bytes move on the machine and never across the
    /// wire** — OpenSSH's `copy-data`, refused before the wire where the
    /// server did not announce it (§1.2's rule, as [`Self::posix_rename`]
    /// keeps it). Its shape is OpenSSH's own `PROTOCOL` §4.10, read
    /// 2026-10-02: *"string read-from-handle, uint64 read-from-offset, uint64
    /// read-data-length, string write-to-handle, uint64 write-to-offset"*, and
    /// *"If read-data-length is 0, then the server will read data from the
    /// read-from-handle until EOF is reached."* **The whole file, from its
    /// start, to the start of the other**, answered by one status once it is
    /// written. Step 10c's Files' owed acts piece 6.
    pub async fn copy_data(&mut self, from: &Handle, to: &Handle) -> Result<(), SubsystemFailure> {
        if !self.announcement.announces(extension::COPY_DATA) {
            return Err(SubsystemFailure::ThatCapabilityWasNotAnnounced);
        }
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(extension::COPY_DATA.as_bytes())
            .string(from.bytes())
            .u64(0)
            .u64(0)
            .string(to.bytes())
            .u64(0);
        self.send(kind::EXTENDED, &composed).await?;
        self.expect_ok(id).await
    }

    /// **S20's ordering.** `fsync@openssh.com` against an open handle, so the
    /// staged content is durable before the name that publishes it exists.
    ///
    /// **This is ordering rather than atomicity**: it makes a machine that
    /// loses power after publication unable to present a published name over
    /// undurable bytes. It does not close Fact 44.
    pub async fn make_durable(&mut self, handle: &Handle) -> Result<(), SubsystemFailure> {
        if !self.announcement.announces(extension::FSYNC) {
            return Err(SubsystemFailure::ThatCapabilityWasNotAnnounced);
        }
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(extension::FSYNC.as_bytes())
            .string(handle.bytes());
        self.send(kind::EXTENDED, &composed).await?;
        self.expect_ok(id).await
    }

    /// **F2's first route.** `statvfs@openssh.com` **against a named path**.
    ///
    /// Documented — `sftp(1)`: `df` *"Display usage information for the
    /// filesystem holding the current directory (or path if specified) … This
    /// command is only supported on servers that implement the
    /// 'statvfs@openssh.com' extension."*
    pub async fn filesystem_statistics(
        &mut self,
        path: &[u8],
    ) -> Result<FilesystemStatistics, SubsystemFailure> {
        if !self.announcement.announces(extension::STATVFS) {
            return Err(SubsystemFailure::ThatCapabilityWasNotAnnounced);
        }
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed
            .u32(id)
            .string(extension::STATVFS.as_bytes())
            .string(path);
        self.send(kind::EXTENDED, &composed).await?;
        let (packet_kind, payload) = self.reply_to(id).await?;
        if packet_kind == kind::STATUS {
            return Err(refusal_in(&payload));
        }
        if packet_kind != kind::EXTENDED_REPLY {
            return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
        }
        // OpenSSH's `PROTOCOL` §4.4 gives the reply in the order of the C
        // structure: bsize, frsize, blocks, bfree, bavail, files, ffree,
        // favail, fsid, flag, namemax.
        let mut fields = after_the_identifier(&payload)
            .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
        let read = |value: Option<u64>| value.ok_or(SubsystemFailure::TheAnswerCouldNotBeRead);
        let _block_size = read(fields.u64())?;
        let fragment_size = read(fields.u64())?;
        let blocks = read(fields.u64())?;
        let free_blocks = read(fields.u64())?;
        let available_blocks = read(fields.u64())?;
        Ok(FilesystemStatistics {
            fragment_size,
            blocks,
            free_blocks,
            available_blocks,
        })
    }

    /// **§1.1's planted-link carriage, performed.**
    ///
    /// The path is written as the **target of a symbolic link** whose own name
    /// is a class-2 token, so the value crosses as a protocol field and the
    /// constant command names the token, never the value.
    ///
    /// **The argument order is OpenSSH's, which is the reverse of the
    /// specification's.** Documented, `PROTOCOL` §4.1, read 2026-08-22: *"the
    /// order of the arguments to the SSH_FXP_SYMLINK method was inadvertently
    /// reversed … For correct operation, clients should send SSH_FXP_SYMLINK as
    /// follows: uint32 id, string targetpath, string linkpath."* **A builder
    /// who sends the specification's order plants a link the other way round
    /// and points a command at nothing**, which is why the parameter names here
    /// say which is which.
    pub async fn plant_a_link(
        &mut self,
        target_path: &[u8],
        link_path: &[u8],
    ) -> Result<(), SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(target_path).string(link_path);
        self.send(kind::SYMLINK, &composed).await?;
        self.expect_ok(id).await
    }

    /// The absolute form of a path, as the server resolves it.
    pub async fn resolve(&mut self, path: &[u8]) -> Result<Vec<u8>, SubsystemFailure> {
        self.one_name_from(kind::REALPATH, path).await
    }

    /// **A symbolic link's own target, read and never resolved.**
    ///
    /// See [`kind::READLINK`] for the operation, its citation and why this is
    /// not [`Subsystem::resolve`]. **A path that is not a link, or is not there
    /// at all, is the server's own refusal** and is returned as one rather than
    /// turned into an absence here.
    pub async fn read_link(&mut self, path: &[u8]) -> Result<Vec<u8>, SubsystemFailure> {
        self.one_name_from(kind::READLINK, path).await
    }

    /// The one-name reply both of the two above take, read the same way once.
    ///
    /// **The payload begins with the request identifier**, which is what
    /// correlates it, and reading through it rather than past it is the fault
    /// three of this crate's six readers carried on the day they were written.
    async fn one_name_from(
        &mut self,
        request: u8,
        path: &[u8],
    ) -> Result<Vec<u8>, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(request, &composed).await?;
        let (packet_kind, payload) = self.reply_to(id).await?;
        match packet_kind {
            kind::NAME => {
                let mut fields = after_the_identifier(&payload)
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                let count = fields
                    .u32()
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                if count == 0 {
                    return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
                }
                let name = fields
                    .string()
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                Ok(name.to_vec())
            }
            kind::STATUS => Err(refusal_in(&payload)),
            _ => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }

    /// A whole directory listing, read out to its end.
    ///
    /// **A re-opened enumeration re-reads that one directory from its start**,
    /// and what it cannot promise is what no re-opened enumeration can: a
    /// directory whose contents changed between the two openings may yield an
    /// entry twice or not at all.
    pub async fn list(&mut self, path: &[u8]) -> Result<Vec<Entry>, SubsystemFailure> {
        let directory = self.open_a_folder(path).await?;
        let mut entries = Vec::new();
        while let Some(names) = self.the_next_names(&directory).await? {
            entries.extend(names);
        }
        self.close(&directory).await?;
        Ok(entries)
    }

    /// **A directory opened for its names** — the first of [`Self::list`]'s
    /// operations, for a caller that reads them one operation at a time
    /// (§1.1 item 2: *a listing of many names is many operations*, 2026-11-28).
    /// The handle is the caller's to close.
    ///
    /// **A path past [`super::THE_LONGEST_PATH_ASKED_FOR`] is not asked for**
    /// (§1.1 item 2, *every answer has a limit*).
    pub async fn open_a_folder(&mut self, path: &[u8]) -> Result<Handle, SubsystemFailure> {
        if path.len() > super::THE_LONGEST_PATH_ASKED_FOR {
            return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
        }
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(path);
        self.send(kind::OPENDIR, &composed).await?;
        let handle = self.expect_a_handle(id).await?;
        // A server gives a closed folder's handle out again.
        self.listed.remove(handle.bytes());
        Ok(handle)
    }

    /// **The next names of an open directory, as one reply carries them**, or
    /// nothing at its end. **A refusal closes the directory**, as a whole
    /// listing always did; any other failure leaves it to the channel.
    pub async fn the_next_names(&mut self, directory: &Handle) -> Result<Option<Vec<Entry>>, SubsystemFailure> {
        let id = self.take_an_id();
        let mut composed = Composed::new();
        composed.u32(id).string(directory.bytes());
        self.send(kind::READDIR, &composed).await?;
        let (packet_kind, payload) = self.reply_to(id).await?;
        match packet_kind {
            kind::NAME => {
                let mut fields = after_the_identifier(&payload)
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                let count = fields
                    .u32()
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                let mut entries = Vec::new();
                // A reply of no names counts as something, so a run of them
                // ends too.
                let mut came_to = std::mem::size_of::<Entry>();
                for _ in 0..count {
                    let name = fields
                        .string()
                        .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?
                        .to_vec();
                    // **A name in a listing is one name** (§1.1 item 2's
                    // paragraph of 2026-12-22): every caller joins it to the
                    // folder it asked for, so a reply holding anything else is
                    // not read.
                    if name.is_empty() || name.iter().any(|byte| matches!(byte, b'/' | 0)) {
                        return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
                    }
                    // Revision 3 sends a display form beside the name; it
                    // is read past and never used, being a rendering.
                    fields
                        .string()
                        .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                    let attributes = fields
                        .attributes()
                        .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                    came_to += std::mem::size_of::<Entry>() + name.len();
                    entries.push(Entry { name, attributes });
                }
                // **One folder's listing has a limit** (§1.1 item 2,
                // 2026-12-22).
                let so_far = self.listed.entry(directory.bytes().to_vec()).or_default();
                *so_far += came_to;
                if *so_far > THE_MOST_ONE_LISTING_HOLDS {
                    let _ = self.close(directory).await;
                    return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
                }
                Ok(Some(entries))
            }
            kind::STATUS => match status_in(&payload) {
                Some(StatusCode::EndOfFile) => Ok(None),
                Some(code) => {
                    let _ = self.close(directory).await;
                    Err(SubsystemFailure::TheServerRefused(code))
                }
                None => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
            },
            _ => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }

    // ------------------------------------------------------------ the plumbing

    fn take_an_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        id
    }

    /// **A request, written whole or the channel marked** (`Server protocol
    /// and transfers` C19's paragraph of 2026-11-12): a write dropped part-way
    /// leaves half a request on the stream, and one that failed has ended it.
    async fn send(&mut self, packet_kind: u8, composed: &Composed) -> Result<(), SubsystemFailure> {
        if self.a_packet_was_cut {
            return Err(SubsystemFailure::TheChannelIsGone);
        }
        self.a_packet_was_cut = true;
        self.write_and_take_in(&composed.framed(packet_kind)).await?;
        self.stream
            .flush()
            .await
            .map_err(|_| SubsystemFailure::TheChannelIsGone)?;
        self.a_packet_was_cut = false;
        Ok(())
    }

    /// **One request written, taking in what arrives while the write waits**
    /// (C19's paragraph of 2026-12-23). A connection feeds every channel from one loop, and that loop
    /// waits where a channel's replies are not taken. A writer that only wrote
    /// waited for that loop in its turn, and nothing on the connection moved
    /// again, not even a keepalive, until the break was declared. Found
    /// 2026-12-23, before 0.1.3, as an upload that never moved again after a
    /// short silence.
    async fn write_and_take_in(&mut self, framed: &[u8]) -> Result<(), SubsystemFailure> {
        let Subsystem { stream, arrived, arrived_read, .. } = self;
        if *arrived_read == arrived.len() {
            arrived.clear();
            *arrived_read = 0;
        }
        let mut written = 0;
        std::future::poll_fn(|cx| loop {
            match Pin::new(&mut *stream).poll_write(cx, &framed[written..]) {
                Poll::Ready(Ok(0) | Err(_)) => return Poll::Ready(Err(SubsystemFailure::TheChannelIsGone)),
                Poll::Ready(Ok(some)) => {
                    written += some;
                    if written == framed.len() {
                        return Poll::Ready(Ok(()));
                    }
                    continue;
                }
                Poll::Pending => {}
            }
            let mut piece = [0u8; 8 * 1024];
            let mut piece = ReadBuf::new(&mut piece);
            match Pin::new(&mut *stream).poll_read(cx, &mut piece) {
                Poll::Ready(Ok(())) if !piece.filled().is_empty() => {
                    // The same limit as the replies held for other requests:
                    // past it a server is answering what nobody asked.
                    if arrived.len() + piece.filled().len() > THE_MOST_REPLIES_HELD {
                        return Poll::Ready(Err(SubsystemFailure::TheAnswerCouldNotBeRead));
                    }
                    arrived.extend_from_slice(piece.filled());
                }
                Poll::Ready(_) => return Poll::Ready(Err(SubsystemFailure::TheChannelIsGone)),
                Poll::Pending => return Poll::Pending,
            }
        })
        .await
    }

    /// Reads until the reply carrying this identifier arrives, stashing any
    /// other reply on the way. **Correlation is by the identifier and never by
    /// arrival order**, which is C2's rule at this layer.
    async fn reply_to(&mut self, wanted: u32) -> Result<(u8, Vec<u8>), SubsystemFailure> {
        if let Some(stashed) = self.stashed.remove(&wanted) {
            self.stashed_bytes -= stashed.1.len();
            return Ok(stashed);
        }
        loop {
            // **A reply is read whole or the channel is marked** (`Server
            // protocol and transfers` C19's paragraph of 2026-11-12). A wait
            // dropped inside this read loses the bytes it had taken, and the
            // next read would take a payload's bytes for a length.
            if self.a_packet_was_cut {
                return Err(SubsystemFailure::TheChannelIsGone);
            }
            self.a_packet_was_cut = true;
            let mut first = WhatArrivedFirst {
                arrived: &self.arrived,
                read: &mut self.arrived_read,
                then: &mut self.stream,
            };
            let (packet_kind, payload) = read_one_packet(&mut first).await?;
            self.a_packet_was_cut = false;
            let mut fields = Fields::over(&payload);
            let id = fields
                .u32()
                .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
            if id == wanted {
                return Ok((packet_kind, payload));
            }
            // **What is held for other requests has a limit** (§1.1 item 2,
            // 2026-12-22): past it, a server is answering what nobody asked,
            // and the channel is not used again.
            self.stashed_bytes += payload.len();
            if self.stashed_bytes > THE_MOST_REPLIES_HELD {
                self.a_packet_was_cut = true;
                return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
            }
            if let Some((_, replaced)) = self.stashed.insert(id, (packet_kind, payload)) {
                self.stashed_bytes -= replaced.len();
            }
        }
    }

    async fn expect_ok(&mut self, id: u32) -> Result<(), SubsystemFailure> {
        let (packet_kind, payload) = self.reply_to(id).await?;
        if packet_kind != kind::STATUS {
            return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
        }
        match status_in(&payload) {
            Some(StatusCode::Ok) => Ok(()),
            Some(code) => Err(SubsystemFailure::TheServerRefused(code)),
            None => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }

    async fn expect_a_handle(&mut self, id: u32) -> Result<Handle, SubsystemFailure> {
        let (packet_kind, payload) = self.reply_to(id).await?;
        match packet_kind {
            kind::HANDLE => {
                let mut fields = after_the_identifier(&payload)
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                let bytes = fields
                    .string()
                    .ok_or(SubsystemFailure::TheAnswerCouldNotBeRead)?;
                Ok(Handle::of(bytes.to_vec()))
            }
            kind::STATUS => Err(refusal_in(&payload)),
            _ => Err(SubsystemFailure::TheAnswerCouldNotBeRead),
        }
    }
}

/// **Every reply's payload begins with the request identifier**, and this is the
/// one place that is read past.
///
/// `draft-ietf-secsh-filexfer-02` gives every response packet a `uint32 id`
/// first — a `STATUS`, a `HANDLE`, a `DATA`, a `NAME`, an `ATTRS` and an
/// `EXTENDED_REPLY` alike — because that is what correlates it with the request
/// (C2: *"A result is matched to a request by that identity and never by
/// arrival order"*). **A reader that forgets it reads the identifier as the
/// first field of the answer**, which is a wrong value rather than a failure:
/// a `DATA` reply then returns as many bytes as the request's own number.
fn after_the_identifier(payload: &[u8]) -> Option<Fields<'_>> {
    let mut fields = Fields::over(payload);
    fields.u32()?;
    Some(fields)
}

/// The status code inside a `STATUS` payload, which begins with the identifier.
fn status_in(payload: &[u8]) -> Option<StatusCode> {
    let mut fields = Fields::over(payload);
    fields.u32()?;
    Some(StatusCode::from_number(fields.u32()?))
}

fn refusal_in(payload: &[u8]) -> SubsystemFailure {
    match status_in(payload) {
        Some(code) => SubsystemFailure::TheServerRefused(code),
        None => SubsystemFailure::TheAnswerCouldNotBeRead,
    }
}

/// **What was taken in while a request was being written, and then the
/// stream** (C19's paragraph of 2026-12-23).
struct WhatArrivedFirst<'a, S> {
    arrived: &'a [u8],
    read: &'a mut usize,
    then: &'a mut S,
}

impl<S: AsyncRead + Unpin> AsyncRead for WhatArrivedFirst<'_, S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, into: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        let left = &self.arrived[*self.read..];
        if left.is_empty() {
            return Pin::new(&mut *self.then).poll_read(cx, into);
        }
        let some = left.len().min(into.remaining());
        into.put_slice(&left[..some]);
        *self.read += some;
        Poll::Ready(Ok(()))
    }
}

/// One framed packet: a four-byte length, then that many bytes, the first of
/// which is the type.
async fn read_one_packet<S: AsyncRead + Unpin>(
    stream: &mut S,
) -> Result<(u8, Vec<u8>), SubsystemFailure> {
    let mut length = [0u8; 4];
    stream
        .read_exact(&mut length)
        .await
        .map_err(|_| SubsystemFailure::TheChannelIsGone)?;
    let length = u32::from_be_bytes(length) as usize;
    // **Read before anything is set aside for it** (§1.1 item 2, 2026-12-22).
    if length == 0 || length > THE_LARGEST_PACKET_TAKEN {
        return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
    }
    let mut whole = vec![0u8; length];
    stream
        .read_exact(&mut whole)
        .await
        .map_err(|_| SubsystemFailure::TheChannelIsGone)?;
    let packet_kind = whole[0];
    Ok((packet_kind, whole[1..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystem::wire::Composed;

    /// **C19's paragraph of 2026-12-23: a server that answers each write before it reads the next is
    /// never waited on for ever.** The line holds less than the answers come
    /// to, so a writer that took nothing in would wait for the server while
    /// the server waited for it. Every answer is then still read, in turn.
    #[tokio::test]
    async fn answers_that_arrive_during_a_write_are_taken_in_and_nothing_waits_for_ever() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
        let (ours, mut theirs) = tokio::io::duplex(256);
        tokio::spawn(async move {
            loop {
                let mut length = [0u8; 4];
                if theirs.read_exact(&mut length).await.is_err() {
                    return;
                }
                let mut whole = vec![0u8; u32::from_be_bytes(length) as usize];
                if theirs.read_exact(&mut whole).await.is_err() {
                    return;
                }
                let mut reply = Composed::new();
                let reply = if whole[0] == kind::INIT {
                    reply.u32(3).framed(kind::VERSION)
                } else {
                    // The fortieth write is refused, so an answer read out of
                    // its turn would show.
                    let id = Fields::over(&whole[1..]).u32().expect("an identifier");
                    reply.u32(id).u32(if id == 40 { 4 } else { 0 }).string(b"").string(b"").framed(kind::STATUS)
                };
                if theirs.write_all(&reply).await.is_err() {
                    return;
                }
            }
        });
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
        let handle = Handle::of(b"h".to_vec());
        let all_sent = async {
            for at in 0..64u64 {
                subsystem.send_a_write(&handle, at * 1024, &[7u8; 1024]).await.expect("a write goes out");
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(10), all_sent)
            .await
            .expect("the writer and the server waited for each other");
        assert_eq!(subsystem.settle_the_writes().await, Err(SubsystemFailure::TheServerRefused(StatusCode::Failure)));
        assert_eq!(subsystem.close(&handle).await, Ok(()), "the channel is still in step");
    }

    /// **The finding this test exists for, and it was found by running rather
    /// than by reading.**
    ///
    /// Every reply's payload begins with the request identifier, and three
    /// readers here read past it and three did not. **The failure is a wrong
    /// value rather than an error**: a `DATA` reply returned as many bytes as
    /// the request's own number, so a download crept forward by a couple of
    /// kilobytes a time and an upload composed one write packet larger than the
    /// server's own maximum and hung. Nothing refused; nothing said anything.
    /// **`Server protocol and transfers` C19's paragraph of 2026-11-12: a
    /// channel on which a reply was cut is not used again.** The Fable
    /// review's seventh sitting, fault 5.
    ///
    /// **The fault as it stood, made exactly.** A read's answer arrives in
    /// part and the wait for it is dropped at a deadline. The bytes already
    /// taken are gone, so the next ask reads from inside that packet — and
    /// here the rest of the cut answer is shaped as a whole *OK* for the next
    /// request, which the client took as its own reply: a close that was
    /// never answered read as done.
    #[tokio::test]
    async fn a_channel_whose_reply_was_cut_is_not_used_again() {
        use tokio::io::AsyncWriteExt as _;
        let (ours, mut theirs) = tokio::io::duplex(64 * 1024);
        let mut version = Composed::new();
        version.u32(3);
        theirs.write_all(&version.framed(kind::VERSION)).await.unwrap();
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");

        let handle = Handle::of(b"h1".to_vec());
        let read = subsystem.send_a_read(&handle, 0, 64).await.expect("the read is sent");

        // What would be a whole *OK* for the request after this one.
        let mut an_ok_for_the_next = Composed::new();
        an_ok_for_the_next.u32(read + 1).u32(0).string(b"").string(b"");
        let an_ok_for_the_next = an_ok_for_the_next.framed(kind::STATUS);
        // The read's answer: its data are a few bytes, then that *OK*.
        let mut data = vec![0xEEu8; 8];
        data.extend_from_slice(&an_ok_for_the_next);
        let mut answer = Composed::new();
        answer.u32(read).string(&data);
        let answer = answer.framed(kind::DATA);
        // It arrives as far as the first eight data bytes, and stops.
        let cut_at = answer.len() - an_ok_for_the_next.len();
        theirs.write_all(&answer[..cut_at]).await.unwrap();
        let waited = tokio::time::timeout(
            std::time::Duration::from_millis(200),
            subsystem.the_read_answered(read),
        )
        .await;
        assert!(waited.is_err(), "the answer was cut, and the wait for it expired");

        // The rest arrives, and the caller asks one thing more on the channel.
        theirs.write_all(&answer[cut_at..]).await.unwrap();
        let closed = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            subsystem.close(&handle),
        )
        .await
        .expect("an ask on a cut channel is answered at once");
        assert_eq!(
            closed,
            Err(SubsystemFailure::TheChannelIsGone),
            "the rest of a cut answer was read as the reply to the next request"
        );
    }

    #[test]
    fn a_reply_is_read_past_its_identifier_and_not_through_it() {
        let mut composed = Composed::new();
        composed.u32(2034).string(b"the answer");
        let framed = composed.framed(kind::DATA);
        let payload = &framed[5..];

        let mut through_it = Fields::over(payload);
        // What the wrong reader did: it took the identifier for the length.
        assert_ne!(through_it.string(), Some(&b"the answer"[..]));

        let mut past_it = after_the_identifier(payload).expect("the identifier is there");
        assert_eq!(past_it.string(), Some(&b"the answer"[..]));
    }

    #[test]
    fn a_status_reply_is_read_past_its_identifier_too() {
        // This one was right all along, and it is asserted beside the one that
        // was wrong so the pair cannot drift apart again.
        let mut composed = Composed::new();
        composed.u32(7).u32(3);
        let framed = composed.framed(kind::STATUS);
        assert_eq!(
            status_in(&framed[5..]),
            Some(crate::subsystem::StatusCode::PermissionDenied)
        );
    }

    /// A far end that reads the client's opening packet and answers with the
    /// revision named, announcing nothing.
    async fn a_server_announcing(revision: u32) -> tokio::io::DuplexStream {
        let (ours, mut theirs) = tokio::io::duplex(4096);
        tokio::spawn(async move {
            let mut length = [0u8; 4];
            if theirs.read_exact(&mut length).await.is_err() {
                return;
            }
            let mut whole = vec![0u8; u32::from_be_bytes(length) as usize];
            if theirs.read_exact(&mut whole).await.is_err() {
                return;
            }
            let mut composed = Composed::new();
            composed.u32(revision);
            let _ = theirs.write_all(&composed.framed(kind::VERSION)).await;
            let _ = theirs.flush().await;
        });
        ours
    }

    #[tokio::test]
    async fn a_server_offering_another_revision_is_refused_and_the_number_is_named() {
        // **The fault this catches was silent.** The version was read into a
        // field and nothing compared it, so a server announcing anything else
        // was parsed as revision 3 anyway — its attributes coming back as wrong
        // sizes and wrong times rather than as a refusal.
        assert_eq!(
            Subsystem::negotiate(a_server_announcing(4).await).await.err(),
            Some(SubsystemFailure::TheServerOfferedAnotherRevision(4))
        );
        assert_eq!(
            Subsystem::negotiate(a_server_announcing(6).await).await.err(),
            Some(SubsystemFailure::TheServerOfferedAnotherRevision(6))
        );
    }

    #[tokio::test]
    async fn the_revision_this_document_uses_is_the_one_that_gets_through() {
        // The control on the other side of the same gate: revision 3 is what
        // four boxes across three sellers announced, and it negotiates.
        let subsystem = Subsystem::negotiate(a_server_announcing(3).await)
            .await
            .expect("revision 3 is the one this code is written against");
        assert_eq!(
            subsystem.announcement().version,
            Announcement::REVISION_THIS_DOCUMENT_USES
        );
    }

    /// **A far end that announces revision 3 and no extension at all, and then
    /// answers every packet it is sent with a status of success** — a server
    /// that would take a request it never offered. Every packet after the
    /// opening one is counted.
    async fn a_server_that_answers_what_it_never_announced(
        heard: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> tokio::io::DuplexStream {
        let (ours, mut theirs) = tokio::io::duplex(4096);
        tokio::spawn(async move {
            let mut first = true;
            loop {
                let mut length = [0u8; 4];
                if theirs.read_exact(&mut length).await.is_err() {
                    return;
                }
                let mut whole = vec![0u8; u32::from_be_bytes(length) as usize];
                if theirs.read_exact(&mut whole).await.is_err() {
                    return;
                }
                let mut composed = Composed::new();
                if first {
                    first = false;
                    composed.u32(3);
                    let _ = theirs.write_all(&composed.framed(kind::VERSION)).await;
                } else {
                    heard.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let id = u32::from_be_bytes([whole[1], whole[2], whole[3], whole[4]]);
                    composed.u32(id).u32(0);
                    let _ = theirs.write_all(&composed.framed(kind::STATUS)).await;
                }
                let _ = theirs.flush().await;
            }
        });
        ours
    }

    /// **§1.2's rule for copy-data, held by the client itself: a server that
    /// never announced it is never sent it.** `File Browser` M7's copy checks
    /// the announcement before it asks, so no test of the act reaches this
    /// guard (step 10c's Files' owed acts piece 6, its bite 6g). **This far
    /// end would answer the request as done if it were sent**, so without the
    /// guard the call reads as a copy that happened. Step 10c's Files' owed
    /// acts piece 7, item 2.
    #[tokio::test]
    async fn copy_data_is_never_sent_to_a_server_that_did_not_announce_it() {
        let heard = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut subsystem = Subsystem::negotiate(a_server_that_answers_what_it_never_announced(heard.clone()).await)
            .await
            .expect("revision 3 negotiates");
        assert!(!subsystem.announcement().announces(extension::COPY_DATA));
        let said = subsystem
            .copy_data(&Handle(b"from".to_vec()), &Handle(b"to".to_vec()))
            .await;
        assert_eq!(said, Err(SubsystemFailure::ThatCapabilityWasNotAnnounced));
        assert_eq!(heard.load(std::sync::atomic::Ordering::SeqCst), 0, "a packet reached the server");
    }

    /// **§1.1 item 2, *a name in a listing is one name*, 2026-12-22**: a reply
    /// carrying a name no folder can hold is an answer that could not be read,
    /// and nothing of the listing is used.
    #[tokio::test]
    async fn a_listing_with_a_name_no_folder_can_hold_is_not_read() {
        for name in [&b"../../outside.txt"[..], b"inside/file.txt", b"/", b"", b"a\0b"] {
            let (ours, mut theirs) = tokio::io::duplex(4096);
            tokio::spawn(async move {
                loop {
                    let mut length = [0u8; 4];
                    if theirs.read_exact(&mut length).await.is_err() {
                        return;
                    }
                    let mut whole = vec![0u8; u32::from_be_bytes(length) as usize];
                    theirs.read_exact(&mut whole).await.unwrap();
                    let mut composed = Composed::new();
                    let answer = if whole[0] == kind::INIT {
                        composed.u32(3);
                        composed.framed(kind::VERSION)
                    } else {
                        composed.u32(u32::from_be_bytes([whole[1], whole[2], whole[3], whole[4]]));
                        if whole[0] == kind::OPENDIR {
                            composed.string(b"h").framed(kind::HANDLE)
                        } else {
                            composed.u32(2);
                            composed.string(b"0001.png").string(b"").u32(0);
                            composed.string(name).string(b"").u32(0).framed(kind::NAME)
                        }
                    };
                    theirs.write_all(&answer).await.unwrap();
                }
            });
            let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
            let folder = subsystem.open_a_folder(b"/jobs/abc").await.expect("it opens");
            assert_eq!(
                subsystem.the_next_names(&folder).await,
                Err(SubsystemFailure::TheAnswerCouldNotBeRead),
                "{:?} was taken as a name",
                String::from_utf8_lossy(name)
            );
        }
    }

    /// **`Server protocol and transfers` §1.1 item 2, 2026-12-23: folders inside
    /// folders without end.** A server whose every folder holds one more is
    /// walked no deeper than the longest path, and the walk ends.
    #[tokio::test]
    async fn folders_that_never_stop_nesting_end_at_the_longest_path() {
        let ours = a_server_that(|kind, id, _| {
            let mut composed = Composed::new();
            composed.u32(id);
            match kind {
                kind::OPENDIR => composed.string(b"h").framed(kind::HANDLE),
                _ => composed.u32(1).string(&[b'd'; 200]).string(b"").u32(0).framed(kind::NAME),
            }
        });
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
        let mut path = b"/jobs".to_vec();
        let mut folders = 0;
        let ended = loop {
            assert!(folders < 1000, "the walk does not end");
            let folder = match subsystem.open_a_folder(&path).await {
                Ok(folder) => folder,
                Err(why) => break why,
            };
            let names = subsystem.the_next_names(&folder).await.expect("it reads").expect("a name");
            path.push(b'/');
            path.extend_from_slice(&names[0].name);
            folders += 1;
        };
        assert_eq!(ended, SubsystemFailure::TheAnswerCouldNotBeRead);
        assert!(folders * 201 > 4096, "a path Linux takes is still asked for");
    }

    /// A far end that negotiates, opens anything, and answers every other
    /// request with what `answer` makes of its kind, its identifier and how
    /// many came before it.
    fn a_server_that(
        answer: impl Fn(u8, u32, usize) -> Vec<u8> + Send + 'static,
    ) -> tokio::io::DuplexStream {
        let (ours, mut theirs) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            let mut answered = 0;
            loop {
                let mut length = [0u8; 4];
                if theirs.read_exact(&mut length).await.is_err() {
                    return;
                }
                let mut whole = vec![0u8; u32::from_be_bytes(length) as usize];
                if theirs.read_exact(&mut whole).await.is_err() {
                    return;
                }
                let mut composed = Composed::new();
                let reply = if whole[0] == kind::INIT {
                    composed.u32(3);
                    composed.framed(kind::VERSION)
                } else {
                    let id = u32::from_be_bytes([whole[1], whole[2], whole[3], whole[4]]);
                    match whole[0] {
                        kind::OPEN | kind::OPENDIR => composed.u32(id).string(b"h").framed(kind::HANDLE),
                        kind::CLOSE => composed.u32(id).u32(0).framed(kind::STATUS),
                        asked => {
                            answered += 1;
                            answer(asked, id, answered - 1)
                        }
                    }
                };
                if theirs.write_all(&reply).await.is_err() {
                    return;
                }
            }
        });
        ours
    }

    fn the_end(id: u32) -> Vec<u8> {
        let mut composed = Composed::new();
        composed.u32(id).u32(1).framed(kind::STATUS)
    }

    /// **§1.1 item 2, *every answer has a limit*: a packet past the largest one
    /// taken is not read**, and one at it is.
    #[tokio::test]
    async fn a_packet_past_the_largest_one_taken_is_not_read() {
        for (over, read) in [(0, true), (1, false)] {
            // The kind, the identifier and the string's own length are nine.
            let bytes = super::super::THE_LARGEST_PACKET_TAKEN - 9 + over;
            let ours = a_server_that(move |_, id, _| {
                let mut composed = Composed::new();
                composed.u32(id).string(&vec![7u8; bytes]).framed(kind::DATA)
            });
            let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
            let handle = subsystem.open_to_read(b"/f").await.expect("it opens");
            let came = subsystem.read_at(&handle, 0, bytes).await;
            assert_eq!(came.is_ok(), read, "{over} over");
        }
    }

    /// **And no read asks for more than fits in one**, whatever a server says
    /// it would send.
    #[test]
    fn no_read_asks_for_more_than_one_packet_holds() {
        let limits = Limits { largest_packet: u64::MAX, largest_read: u64::MAX, largest_write: u64::MAX, open_handles: 1 };
        assert!(limits.read_chunk() < super::super::THE_LARGEST_PACKET_TAKEN);
        assert!(limits.write_chunk() < super::super::THE_LARGEST_PACKET_TAKEN);
    }

    /// **Replies nobody asked after are held up to a limit.**
    #[tokio::test]
    async fn replies_to_requests_never_made_are_held_only_so_far() {
        let ours = a_server_that(|_, id, _| {
            let mut all = Vec::new();
            for other in 0..70u32 {
                let mut composed = Composed::new();
                composed.u32(id + 1_000 + other).string(&vec![7u8; 1_000_000]);
                all.extend(composed.framed(kind::DATA));
            }
            all.extend(the_end(id));
            all
        });
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
        let handle = subsystem.open_to_read(b"/f").await.expect("it opens");
        assert_eq!(
            subsystem.read_at(&handle, 0, 64).await,
            Err(SubsystemFailure::TheAnswerCouldNotBeRead)
        );
    }

    /// One reply of a hundred names, each 255 bytes long.
    fn a_hundred_names(id: u32) -> Vec<u8> {
        let mut composed = Composed::new();
        composed.u32(id).u32(100);
        for _ in 0..100 {
            composed.string(&[b'f'; 255]).string(b"").u32(0);
        }
        composed.framed(kind::NAME)
    }

    /// **A listing that never ends fails at its limit, and a folder of 200,000
    /// frames lists whole.**
    #[tokio::test]
    async fn a_listing_that_never_ends_fails_and_two_hundred_thousand_frames_list() {
        let ours = a_server_that(|_, id, before| {
            if before < 2_000 { a_hundred_names(id) } else { the_end(id) }
        });
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
        assert_eq!(subsystem.list(b"/out").await.expect("it lists").len(), 200_000);

        // It would end by itself well past the limit, so this test ends too.
        let past = super::super::THE_MOST_ONE_LISTING_HOLDS / (255 * 100) + 1_000;
        let ours = a_server_that(move |_, id, before| {
            if before < past { a_hundred_names(id) } else { the_end(id) }
        });
        let mut subsystem = Subsystem::negotiate(ours).await.expect("negotiated");
        assert_eq!(
            subsystem.list(b"/out").await.err(),
            Some(SubsystemFailure::TheAnswerCouldNotBeRead)
        );
    }

    #[test]
    fn a_payload_with_nothing_after_the_identifier_reads_as_nothing() {
        let mut composed = Composed::new();
        composed.u32(1);
        let framed = composed.framed(kind::NAME);
        let mut fields = after_the_identifier(&framed[5..]).expect("the identifier is there");
        assert_eq!(fields.u32(), None);
    }
}
