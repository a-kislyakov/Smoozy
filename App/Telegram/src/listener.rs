//! **The listener — the slot and the board acted out.** One role worker's
//! conduct under `Telegram` §3 and §4 J3, against piece 1's one client and one
//! send queue, and a store handed in through [`TheTelegramWorkersState`].
//!
//! **What a turn is.** Every [`THE_READ_CADENCE`] the listener reads the
//! reported pin (B13). **Holding**, it pops the stack to its own board (B11),
//! takes in what the machinery messages said, acts on what is addressed to it,
//! measures deadlines (B12), renews the heartbeat (B4), and writes all of that
//! as one board edit confirmed by read-back (`Rented-server runtime` T12). **Not holding**, it watches
//! the heartbeat without subtracting across clocks (B5), acts on and
//! acknowledges what is addressed to it (B9), announces itself to a holder it
//! has seen alive (B14), proposes (B15), and asks for the slot only when B5
//! allows (B6).
//!
//! **Asking is separate from the turn**, so a holder keeps one ask open to
//! Telegram for most of its life ([`TheListener::the_ask_to_make`]). That is
//! what lets a newer asker's request refuse the holder's (`Rented-server runtime` T4, T6): an ask that
//! has returned cannot be refused.
//!
//! **Markers in this file are all `Telegram`'s** unless another document is
//! named: B1, B3 to B15, B16, B18, B19, J3, F3, R16, C6's heartbeat never
//! deferred by a send in flight, and §19's first three rows.
//! **§19's declarations, kept here:** a slot claim is atomic at Telegram and
//! writes nothing until the ask is won; a board write is one edit, accepted only
//! after read-back; a routed instruction is accepted on the confirmed board,
//! recorded at the addressee before acting, and applied once by identity.
//!
//! **B16: only the board and machinery messages are ever pinned here.** A
//! machine's status message is piece 6's and is never pinned. **B18: the one
//! thing ever deleted is the line a pin of Smoozy's own writes**, by that
//! line's identity, once the holder has processed the pin
//! ([`the_line_a_pin_of_smoozys_wrote`]). A pinned message is never deleted,
//! nor a line from a pin the user made.

use crate::job_messages::{AServerLabel, AMarkedText, a_user_message};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::TryRecvError;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;
use smoozy_state::identities::{Identity, IdentityKind};

use crate::board::hand_over::{
    the_successor, what_the_claimant_does, TheClaimant, TheUnreadableBoardWatch, WhatTheClaimantDoes,
};
use crate::board::instructions::{
    what_the_deadline_owes, without, AKindOfEntry, AnEntry, TheAddressee, WhatADeadlineOwes, WhoIAm,
    THE_DEFAULT_REPORTING_DEADLINE, THE_DEFAULT_RESOLUTION_DEADLINE, THE_PROTOCOL_VERSION,
};
use crate::board::janitor::{what_an_utterance_asks, what_the_janitor_does, NotAdmitted, WhatTheJanitorDoes};
use crate::board::roster::{must_announce, the_display_of, without_the_silent};
use crate::board::staleness::{
    how_often_the_holder_renews, TheProofOfLife, TheStalenessWatch, WhatACompletedReadSaw,
    THE_DEFAULT_RENEWAL_INTERVAL, THE_READ_CADENCE,
};
use crate::board::text::{
    how_long_it_counts, the_moment_in_utc, what_is_pinned, ACommandUnderWay, TheBoard, TheUtterance, WhatIsPinned,
    THE_BOUND_ON_A_MESSAGE,
};
use crate::pacing::{AClassOfSend, ASend, HowASendEnded, TheSendQueue};
use crate::proof::{what_an_update_gets, TheConversation, WhatAnUpdateGets};
use crate::routing::context::{carries_a_command, SENDING_A_FRAME};
use crate::routing::typed::{what_an_update_asks, WhatAnUpdateAsks};
use crate::transport::{ARefusal, TheClient, WhatTheServiceGaveBack, WhyTheCallFailed};
use crate::worker_state::TheTelegramWorkersState;

/// How many pins one turn pops before it gives the rest to the next turn.
const THE_MOST_POPS_IN_ONE_TURN: usize = 20;

/// **How long completed reads must go on showing nothing pinned before this
/// machine believes it** — before a holder pins its board again (`Telegram`
/// B11, *"re-pinning the board where it is absent"*) or a claimant starts a
/// fresh board (B3). Measured between this machine's own reading moments, the
/// shape of B5.
///
/// **Why.** The second live watch of 2026-09-14 saw the holder pin its own,
/// still-pinned board 33 times, in bursts that began right after it unpinned a
/// machinery message and ended within one to three seconds. The likeliest
/// reading — inferred, not logged — is that the service reports nothing pinned
/// for about a second after an unpin. **One read showing nothing is therefore
/// not evidence the board is absent.** For a claimant it is worse than a
/// wasted pin: a fresh board would drop every accepted instruction on the old
/// one, which B3 exists to prevent. Twice the read cadence: longer than the
/// longest burst seen, and short beside the renewal interval every other
/// absence is measured against.
pub const THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED: Duration = Duration::from_secs(4);

/// **How many reads one turn makes, with no pin between them, while nothing
/// pinned is not yet believed.** The bursts the second live watch saw were
/// about six pin-and-read pairs, over one to three seconds, so ten reads
/// usually outlast the lag. Past it the turn ends unfinished, and the next turn
/// reads again. A read is not a send and pins nothing, so no line is written.
const THE_MOST_UNSETTLED_READS_IN_ONE_TURN: usize = 10;

/// **How far apart those reads are**, on this machine's own clock — `Telegram`
/// B3 and B11 as written 2026-10-18 (the Creator's fourteenth notes, note 2,
/// with the two independent checks of that day folded in): *"spaced about half
/// a second apart, so one turn's reads cover the whole wait before nothing
/// pinned is believed"*. Ten reads with no pause took one to three seconds,
/// short of the four-second settle, so a claimant that had just unpinned a
/// machinery message could never wait out a lag longer than its reads: its
/// claim ended unfinished, and the next turn pinned its announcement again —
/// the repeating loud notice the checks traced. Ten reads half a second apart
/// span five seconds, past the settle.
pub const THE_SPACING_OF_UNSETTLED_READS: Duration = Duration::from_millis(500);

/// What happened, in words that never carry a token or a message's content.
pub type Notes = Box<dyn FnMut(&str) + Send>;

/// **A machine's own clock.** `now` is for intervals on this machine only;
/// `the_moment` is what is written beside a heartbeat or an acceptance.
pub trait ReadsItsOwnClock: Send + Sync {
    fn now(&self) -> Duration;
    fn the_moment(&self) -> String;
    /// **Let `how_long` pass on this clock** — the pause between the reads
    /// that wait out a report of nothing pinned
    /// ([`THE_SPACING_OF_UNSETTLED_READS`]). A clock a test moves by hand moves
    /// itself on here instead of sleeping.
    fn pause(&self, how_long: Duration) {
        std::thread::sleep(how_long);
    }
    /// **The seconds since 1970 on this machine's clock**, or nothing where
    /// it cannot be read — what an update position's age is counted from
    /// (`Telegram` F3b). A clock a test moves by hand gives its own.
    fn the_seconds_since_1970(&self) -> Option<u64> {
        SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok().map(|since| since.as_secs())
    }
}

/// **`Telegram` F3b — how old a kept update position may be and still be
/// asked from.** Telegram numbers the next update afresh *"if there are no
/// new updates for at least a week"* (`Sources` entry 93, read 2026-11-12),
/// and an ask from a position above the new numbers confirms them unread. Six
/// days: a day short of that week, for the time between an update's arrival
/// and its work being done.
pub const HOW_OLD_AN_UPDATE_POSITION_MAY_BE: Duration = Duration::from_secs(6 * 24 * 60 * 60);

/// This computer's clock.
pub struct OnThisComputer {
    origin: Instant,
}

impl OnThisComputer {
    pub fn new() -> OnThisComputer {
        OnThisComputer { origin: Instant::now() }
    }
}

impl Default for OnThisComputer {
    fn default() -> Self {
        OnThisComputer::new()
    }
}

impl ReadsItsOwnClock for OnThisComputer {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }
    fn the_moment(&self) -> String {
        the_moment_in_utc(SystemTime::now())
    }
}

/// **`Telegram` B9 — acting on an instruction addressed here.** On a machine
/// both halves are the supervisor's command path (`Server protocol and
/// transfers` C4; `Rented-server runtime` U10), which is step 10c's; a desk process hands in its own.
pub trait ActsOnAnInstruction: Send {
    /// **B9 and `Server protocol and transfers` C4 — act on an instruction
    /// once, with its outcome, success or failure, recorded beside its
    /// identity.** Gives back `Ok` once an outcome is recorded; a repeated
    /// delivery finds the recorded outcome and acts on nothing, and a recorded
    /// failure has been told to the user in plain words. **`Err` means nothing
    /// was recorded**, so the instruction stays unacknowledged and is tried
    /// again at the next read. Until the round-1 code audit of the bot and the
    /// chat (U6, fix-here item 2) the identity alone was recorded before acting,
    /// so an act that failed once was acknowledged at the next read and never
    /// done, with nobody told.
    fn act_once(&mut self, entry: &AnEntry) -> Result<(), String>;
}

/// **What the listener hands on to the pieces that route and answer.**
/// Piece 3's routing and gather, and piece 4's conversation rule (`Telegram`
/// P2), meet the listener here.
pub trait HandsOn: Send {
    /// An update from the proved conversation that is not a pin. **Its work is
    /// done when this gives back `Ok`**, and only then is it confirmed (F3).
    fn an_update_from_the_conversation(&mut self, update: &Value) -> Result<(), String>;
    /// A state-request or context-resolution entry addressed to this machine.
    /// **Gives back this machine's reply to a state-request (R10), where it
    /// has one**, so the reply is said in the same turn the request was read,
    /// and the holder takes its own in, and completes its own entry, in the
    /// same board write that boarded the request (B12). Added by the round-1
    /// code audit of the bot and the chat, with fix-here item 17: routed a turn
    /// later, the holder's own reply cost a board write of its own, which on a
    /// slow line pushed another server's reply past R12's deadline.
    fn an_entry_addressed_here(&mut self, _entry: &AnEntry) -> Option<Value> {
        None
    }
    /// A state-request or context-resolution entry this holder removed at its
    /// deadline (B12); answering the user is R1, R1a and R12's.
    fn an_entry_ended_at_its_deadline(&mut self, _entry: &AnEntry) {}
    /// A gather's reply, taken in by the janitor (B11, R11).
    fn a_reply_to_a_gather(&mut self, _from: &str, _reply: &Value) {}
    /// **`Telegram` B10 as changed 2026-11-13 (Sol's second check, point 4)
    /// — for a reply in numbered parts, the parts taken in and how many there
    /// are**; nothing for a reply sent whole. The request is completed once
    /// every part is in.
    fn the_parts_taken_in(&mut self, _reply: &Value) -> Option<(Vec<u32>, u32)> {
        None
    }
    /// **B12 and R10 — a state-request this holder removed because its reply
    /// was taken in**: completed, not expired. Added by the round-1 code audit
    /// of the bot and the chat, fix-here item 17.
    fn an_entry_was_completed(&mut self, _entry: &AnEntry) {}
    /// **B2 and F3 — an entry this machine proposed that the board could not
    /// admit.** The truthful refusal has been sent, so the work of the update
    /// behind it is done. Added by the same round, fix-here item 1.
    fn an_entry_was_not_admitted(&mut self, _entry: &AnEntry) {}
}

/// Who this role worker is: the machine identity from its role configuration,
/// and the display material it announces (B14).
#[derive(Debug, Clone)]
pub struct WhoThisMachineIs {
    pub machine: String,
    pub display: AServerLabel,
}

/// **The listener's numbers.** Every default is the plan's, or a choice
/// recorded at `Audits/Build/Telegram/Decisions record.md`.
#[derive(Debug, Clone)]
pub struct TheSettings {
    /// The proved conversation (`Telegram` P1). Updates from any other are
    /// dismissed (P2, P3).
    pub conversation: i64,
    /// **B2's stated renewal interval**, default 60 seconds.
    pub renewal: Duration,
    /// **How long a claimant's ask stays open.** Long enough that claimants
    /// asking within a few seconds of each other are settled by Telegram — the
    /// newest wins and the rest are refused — before any of them sends a board.
    pub the_claims_wait_seconds: u32,
    /// How long a holder's ask stays open. The observed ground carries a full
    /// 25-second poll undisturbed by reads.
    pub the_holders_wait_seconds: u32,
    /// B12's reporting deadline for an action instruction this machine proposes.
    pub the_reporting_deadline: Duration,
    /// **B15 and B19** — how long an unchanged utterance waits before it is
    /// pinned again **to the same holder**. A pin reaches a live holder through
    /// its update, which F3 brings back until the holder's work on it is done,
    /// so a re-pin to that holder is owed only where the holder could not write
    /// what it took in — and a holder that cannot write its board is replaced
    /// within one renewal interval and a read (B7), when this machine pins again
    /// for the new holder (B14). **So the default is the stated renewal
    /// interval.** Ten seconds until 2026-09-13's second sitting; the reasons
    /// are in `Audits/Build/Telegram/Decisions record.md`. **Since 2026-10-18
    /// every such repeat also waits for proof that the holder is alive** (B14,
    /// B15): a re-pin to a dead holder was never read and cost a loud notice.
    pub say_again_after: Duration,
}

impl TheSettings {
    pub fn for_the_conversation(conversation: i64) -> TheSettings {
        TheSettings {
            conversation,
            renewal: THE_DEFAULT_RENEWAL_INTERVAL,
            the_claims_wait_seconds: 5,
            the_holders_wait_seconds: 25,
            the_reporting_deadline: THE_DEFAULT_REPORTING_DEADLINE,
            say_again_after: THE_DEFAULT_RENEWAL_INTERVAL,
        }
    }
}

/// Everything a listener is handed.
pub struct WhatTheListenerIsHanded {
    pub client: TheClient,
    pub queue: Arc<TheSendQueue>,
    pub clock: Arc<dyn ReadsItsOwnClock>,
    pub me: WhoThisMachineIs,
    pub settings: TheSettings,
    pub store: Box<dyn TheTelegramWorkersState>,
    pub actor: Box<dyn ActsOnAnInstruction>,
    pub hands_on: Box<dyn HandsOn>,
    /// What happened, in words that never carry a token or a message's content.
    pub notes: Box<dyn FnMut(&str) + Send>,
}

struct Holding {
    /// Which win of the slot this is, so an ask made under an earlier win is
    /// not read as this one's.
    win: u64,
    board_id: i64,
    /// The board as last confirmed by read-back.
    board: TheBoard,
    /// An edit accepted by the service and not yet read back.
    pending: Option<TheBoard>,
    last_renewal: Duration,
    /// B12 and R1: when each entry entered this holder's board, on its clock.
    entered: HashMap<String, Duration>,
    told_unconfirmed: HashSet<String>,
    /// **`Telegram` R17 — whether this holding has its command list in
    /// place**: compared, and set where it differed. Tried once the board is
    /// confirmed, and again at each renewal until a try completes.
    commands_in_place: bool,
    /// **`Telegram` B3 as changed 2026-11-12 — old boards whose unpin reached
    /// nothing**, tried again at each of this holder's turns until Telegram
    /// answers. Added by the Fable review's sitting 6 follow-up.
    unpins_owed: Vec<i64>,
    /// **`Telegram` B14's roll call, 2026-11-13 — when this holding began**,
    /// on this machine's clock, **and every machine heard from in it after its
    /// first renewal**: an utterance of its taken in, whatever it carried. A
    /// machine still alive announces to a new holder only once it has seen
    /// that renewal (B14), while a gone machine's last message, still pinned,
    /// is taken in at the claim and proves nothing; so only the later count.
    began: Duration,
    heard: HashSet<String>,
    /// **`Telegram` B14 as changed 2026-11-13 (Sol's look at the Telegram
    /// fixes, point 4) — this holding's own identity**, random, so a roll
    /// call named by its holder and its holding repeats on no other computer
    /// and in no other holding.
    identity: String,
    /// **`Telegram` R10 as changed 2026-11-13 (Sol's second check, point 1)
    /// — when the read that last showed this holder's own board on top
    /// began**, on this machine's clock: the claim's read-back, then each
    /// turn's that ended confirmed.
    read_back_at: Duration,
    /// **`Telegram` R10 as changed 2026-11-13 (Sol's third check) — whether
    /// the heartbeat on this holder's confirmed board counts** towards how
    /// long no other machine can hold: true for the claim's own board, and
    /// for a renewal whose read-back began before the heartbeat it replaced
    /// had run out (see [`TheListener::its_board_was_read_back_lately`]).
    the_heartbeat_counts: bool,
    /// **`Telegram` B14 as changed 2026-11-13 (Sol's second check, point 5)
    /// — roll-call second asks the board could not hold**, offered again at
    /// each later edit of this holding.
    second_asks_owed: Vec<AnEntry>,
    /// **`Telegram` R10 as changed 2026-11-13 (Sol's second check, point 3)
    /// — commands whose carrying instruction may leave the board**: taken
    /// off as answered, or whose record did not fit.
    commands_settled: HashSet<String>,
}

/// **`Telegram` R10 as changed 2026-11-13 (Sol's second check, point 1) —
/// how long after a read that showed the holder's board began no other
/// machine can hold**: the stated interval less the holder's own renewal
/// interval and one read (B4, B5, B13), eight seconds at the defaults.
fn the_read_back_bound(stated: Duration) -> Duration {
    stated.saturating_sub(how_often_the_holder_renews(stated)).saturating_sub(THE_READ_CADENCE)
}

/// **`Telegram` R10 as changed 2026-11-13 (Sol's third check) — the moment
/// until which no other machine can hold**, on this machine's clock: the
/// read-back bound from the last read that showed this board, or, where its
/// heartbeat counts, the stated interval less one read from the turn that
/// wrote that heartbeat, whichever is later.
fn the_bound_of(h: &Holding) -> Duration {
    let stated = Duration::from_secs(h.board.renewal_seconds);
    let by_the_read = h.read_back_at.saturating_add(the_read_back_bound(stated));
    if h.the_heartbeat_counts {
        by_the_read.max(h.last_renewal.saturating_add(stated.saturating_sub(THE_READ_CADENCE)))
    } else {
        by_the_read
    }
}

/// **`Telegram` B14's roll call — what a holding is, for the routing**: when
/// it began on this machine's clock, the machines heard from in it since its
/// first renewal, and its own identity.
#[derive(Debug, Clone)]
pub struct TheHoldingSoFar {
    pub began: Duration,
    pub heard: HashSet<String>,
    pub identity: String,
}

enum Standing {
    StoodDown,
    Holding(Box<Holding>),
}

/// One ask a holder makes, and which win it was made under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TheAsk {
    win: u64,
    pub offset: Option<i64>,
    pub wait_seconds: u32,
}

/// **One role worker's slot and board.**
pub struct TheListener {
    client: TheClient,
    queue: Arc<TheSendQueue>,
    clock: Arc<dyn ReadsItsOwnClock>,
    me: WhoThisMachineIs,
    settings: TheSettings,
    store: Box<dyn TheTelegramWorkersState>,
    actor: Box<dyn ActsOnAnInstruction>,
    hands_on: Box<dyn HandsOn>,
    notes: Mutex<Notes>,
    standing: Standing,
    wins: u64,
    watch: TheStalenessWatch,
    /// **`Telegram` B14 — whether another holder has been seen alive**, kept
    /// apart from `watch`'s count, which a lost claim restarts.
    alive: TheProofOfLife,
    utterance: TheUtterance,
    /// The utterance last pinned, when, and for which holder.
    last_said: Option<(String, Duration, String)>,
    last_announced_to: Option<String>,
    told: HashSet<String>,
    /// The board the last completed read showed, while not holding. Added at
    /// piece 3, for the routing to read what is on the board.
    last_read: Option<TheBoard>,
    /// **When completed reads began to show nothing pinned**, on this
    /// machine's own clock, and `None` once a read shows anything. See
    /// [`THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED`].
    nothing_pinned_since: Option<Duration>,
    /// The pin update whose machinery message this holder has already
    /// unpinned, so a retry of that same update does not unpin it again.
    unpinned_for_update: Option<i64>,
    /// **`Telegram` R16 — this process's tap answerer**, holding every tap it
    /// has answered by the tap's identifier, so an update F3 brings back is not
    /// answered twice. Shared with [`run_until_stopped`]'s asker, which answers
    /// before it takes the turn's lock.
    taps: TheTapAnswerer,
    /// **`Telegram` B3 — what completed reads have shown of an unreadable
    /// board**, for its stale-board rule.
    unreadable: TheUnreadableBoardWatch,
    /// **The entries this holder's confirmed boards newly carried**, newest
    /// last, at most [`THE_ACCEPTED_KEPT`]: accepted by read-back (B8). D2's
    /// *Stop sent* and the routing's F3 read them.
    accepted: VecDeque<AnEntry>,
    /// **`Telegram` F3c — this machine's machinery message, accepted by
    /// Telegram, whose identity the store could not write.** Edited and
    /// pinned as the recorded one would be; the write is tried again at each
    /// saying. Added 2026-11-12, the Fable review, sitting 6.
    machinery_not_yet_written: Option<i64>,
    /// **`Telegram` F3c — the updates whose work is done and whose position
    /// the store could not write**, by identifier: their work is not done
    /// again in this run. At most [`THE_MOST_UPDATES_REMEMBERED`].
    done_not_yet_written: HashSet<i64>,
    /// The first time each still-unconfirmed update in the current page arrived.
    received_updates_at: HashMap<i64, u64>,
    /// `Telegram` F3d — one visible notice across all pages of a backlog.
    expired_commands_notice: Option<AnExpiredCommandsNotice>,
    expired_commands_dismissed: HashSet<i64>,
    /// **`Telegram` B6 as changed 2026-11-12 — whether a read has completed
    /// since this worker started**, so a first read showing this machine's
    /// own recorded board asks at once (B1, the runner's ruling 1).
    a_read_completed_since_start: bool,
    /// **`Telegram` B3 as changed 2026-11-12 — the entries this machine's
    /// store holds as those its last confirmed board held**, as last written
    /// or read; `None` until known. Added by the Fable review's sitting 6
    /// follow-up, its left item 3.
    entries_last_held: Option<Vec<AnEntry>>,
    /// When that record was written, in seconds since 1970 on this clock.
    entries_recorded_at: Option<u64>,
    /// **`Telegram` R10 as added 2026-11-13 — the commands the routing asked
    /// to be written on the board**, and those it asked to be taken off once
    /// answered. Written by the holder's next board edit.
    commands_to_record: Vec<ACommandUnderWay>,
    commands_done: HashSet<String>,
    /// **`Telegram` B10 as changed 2026-11-13 (Sol's look at the Telegram
    /// fixes, point 6) — the words last written to this machine's machinery
    /// message**, by its identity: a pin is made only once they are.
    written: Option<(i64, String)>,
    /// When the last read of the pin began, on this machine's clock: what
    /// [`Holding::read_back_at`] takes where that read confirmed the board.
    last_read_began: Duration,
    /// **`Telegram` R10 as changed 2026-11-13 (Sol's third check) — the next
    /// turn renews, whatever the time**: asked by the routing where a command
    /// waits and this holder cannot yet be sure it alone holds.
    renew_at_the_next_turn: bool,
    /// **The same — the next turn ends this holding**, once its edit has had
    /// the chance to take off the commands that could not be answered.
    step_down_after_the_next_turn: bool,
}

/// How many updates whose position could not be written are remembered
/// (`Telegram` F3c). Past it the memory starts again: an update forgotten is
/// done once more, F3's at-least-once.
const THE_MOST_UPDATES_REMEMBERED: usize = 1024;

const THE_MAXIMUM_AGE_OF_A_TYPED_COMMAND: Duration = Duration::from_secs(60);
const EXPIRED_COMMANDS_HEADING: &str = "Skipped commands older than one minute:";
const RESEND_EXPIRED_COMMANDS: &str = "\nSend them again if you still need them.";

fn the_notice_was_refused(refusal: &ARefusal) -> bool {
    refusal.retry_after.is_none() && matches!(refusal.error_code, Some(400 | 401 | 403 | 404))
}

#[derive(Clone)]
struct AnExpiredCommandsNotice {
    message: Option<i64>,
    listed: AMarkedText,
    omitted: usize,
}

impl AnExpiredCommandsNotice {
    fn add(&mut self, command: &str) {
        // Leave room for the count line even if the next poll brings more.
        let room_for_count = "\nand  more.".len() + usize::MAX.ilog10() as usize + 1;
        let units = how_long_it_counts(&self.listed.text) + how_long_it_counts(command) + 3;
        if units + RESEND_EXPIRED_COMMANDS.len() + room_for_count > THE_BOUND_ON_A_MESSAGE {
            self.omitted = self.omitted.saturating_add(1);
        } else {
            self.listed.text.push_str("\n- ");
            self.listed.text.push_str(command);
        }
    }

    fn text(&self) -> AMarkedText {
        let mut text = self.listed.clone();
        if self.omitted != 0 {
            text.text.push_str(&format!("\nand {} more.", self.omitted));
        }
        text.text.push_str(RESEND_EXPIRED_COMMANDS);
        text
    }
}

/// How many newly accepted entries the listener keeps for its readers.
const THE_ACCEPTED_KEPT: usize = 256;

impl TheListener {
    pub fn new(handed: WhatTheListenerIsHanded) -> TheListener {
        let taps = TheTapAnswerer::new(handed.client.clone(), handed.settings.conversation);
        let utterance = TheUtterance {
            machine: handed.me.machine.clone(),
            display: handed.me.display.to_string(),
            colour: handed.me.display.colour().map(str::to_string),
            ..TheUtterance::default()
        };
        TheListener {
            client: handed.client,
            queue: handed.queue,
            clock: handed.clock,
            me: handed.me,
            settings: handed.settings,
            store: handed.store,
            actor: handed.actor,
            hands_on: handed.hands_on,
            notes: Mutex::new(handed.notes),
            standing: Standing::StoodDown,
            wins: 0,
            watch: TheStalenessWatch::new(),
            alive: TheProofOfLife::new(),
            utterance,
            last_said: None,
            last_announced_to: None,
            told: HashSet::new(),
            last_read: None,
            nothing_pinned_since: None,
            unpinned_for_update: None,
            taps,
            unreadable: TheUnreadableBoardWatch::default(),
            accepted: VecDeque::new(),
            machinery_not_yet_written: None,
            done_not_yet_written: HashSet::new(),
            received_updates_at: HashMap::new(),
            expired_commands_notice: None,
            expired_commands_dismissed: HashSet::new(),
            a_read_completed_since_start: false,
            entries_last_held: None,
            entries_recorded_at: None,
            commands_to_record: Vec::new(),
            commands_done: HashSet::new(),
            written: None,
            last_read_began: Duration::ZERO,
            renew_at_the_next_turn: false,
            step_down_after_the_next_turn: false,
        }
    }

    pub fn is_holding(&self) -> bool {
        matches!(self.standing, Standing::Holding(_))
    }

    pub fn client(&self) -> TheClient {
        self.client.clone()
    }

    /// **`Telegram` B15 — propose an instruction.** A holder appends it to its
    /// own board at its next turn; any other machine pins it in its machinery
    /// message until it observes the identity on the board.
    pub fn propose(&mut self, entry: AnEntry) {
        self.utterance.proposed.push(entry);
    }

    /// **`Telegram` B8 and B15 — propose the full instruction that replaces a
    /// context-resolution entry under the same operation identity.**
    pub fn propose_a_replacement(&mut self, entry: AnEntry) {
        self.utterance.replacing.push(entry);
    }

    /// **`Telegram` R10, B10 and B11 — answer a gather** through this machine's
    /// machinery message. The reply names the state-request it answers under
    /// `operation`, and is kept while that entry is on the board; a holder takes
    /// its own reply in at its next turn. Added at step 10 piece 3: the
    /// machinery message already carried replies and nothing could put one in.
    pub fn reply_to_a_gather(&mut self, reply: Value) {
        if !self.utterance.replies.contains(&reply) {
            self.utterance.replies.push(reply);
        }
    }

    /// **The board as this machine last knew it**: its own confirmed board
    /// while holding, and otherwise the board its last completed read showed.
    /// Added at step 10 piece 3, so the routing can see what the board holds.
    pub fn the_board_as_last_read(&self) -> Option<TheBoard> {
        match &self.standing {
            Standing::Holding(h) => Some(h.board.clone()),
            Standing::StoodDown => self.last_read.clone(),
        }
    }

    /// **`Telegram` B14's roll call, 2026-11-13 — when this holding began**,
    /// on this machine's clock, and the machines heard from in it since its
    /// first renewal. Nothing where this machine does not hold.
    pub fn the_holding_so_far(&self) -> Option<TheHoldingSoFar> {
        match &self.standing {
            Standing::Holding(h) => Some(TheHoldingSoFar { began: h.began, heard: h.heard.clone(), identity: h.identity.clone() }),
            Standing::StoodDown => None,
        }
    }

    /// **`Telegram` R10 as changed 2026-11-13 (Sol's second check of the
    /// Telegram fixes, point 1) — whether this machine holds and its own
    /// board was read back lately**: within the stated renewal interval less
    /// the holder's own renewal interval and one read (B4, B5, B13), eight
    /// seconds at the defaults. A claimant asks only after seeing the
    /// heartbeat unchanged for the whole stated interval, and this holder
    /// renews at least that much sooner, so no other machine can hold yet.
    /// The routing carries on with a command, and sends its answer, only
    /// while this holds; otherwise the next turn reads the board first.
    ///
    /// **As changed 2026-11-13 (Sol's third check): or within the stated
    /// interval less one read of the turn that wrote the heartbeat on its
    /// confirmed board**, where that heartbeat counts — 58 seconds at the
    /// defaults. A claimant must see that very heartbeat unchanged for the
    /// whole stated interval, and it did not exist before that turn began.
    /// Until then the bound counted from the start of the read, so reads of
    /// nine seconds, which succeed, left it never holding and no command was
    /// ever answered.
    pub fn its_board_was_read_back_lately(&self) -> bool {
        let Standing::Holding(h) = &self.standing else { return false };
        self.clock.now() < the_bound_of(h)
    }

    /// **`Telegram` R10 as changed 2026-11-13 (Sol's third check) — the next
    /// turn renews**, so its heartbeat starts the count again.
    pub fn renew_at_the_next_turn(&mut self) {
        if self.is_holding() {
            self.renew_at_the_next_turn = true;
        }
    }

    /// **`Telegram` R10 as changed 2026-11-13 (Sol's third check) — this
    /// machine gives up listening after its next turn**, whose edit takes off
    /// the commands it could not answer.
    pub fn step_down_after_the_next_turn(&mut self) {
        if self.is_holding() {
            self.step_down_after_the_next_turn = true;
        }
    }

    /// **When the read that last showed this holder's own board began**, on
    /// this machine's clock. Nothing where it does not hold.
    pub fn the_last_read_back(&self) -> Option<Duration> {
        match &self.standing {
            Standing::Holding(h) => Some(h.read_back_at),
            Standing::StoodDown => None,
        }
    }

    /// **The stated renewal interval of this holder's board** (B2). Nothing
    /// where it does not hold.
    pub fn the_stated_interval(&self) -> Option<Duration> {
        match &self.standing {
            Standing::Holding(h) => Some(Duration::from_secs(h.board.renewal_seconds)),
            Standing::StoodDown => None,
        }
    }

    /// **`Telegram` R10 as added 2026-11-13 — write a command under way on the
    /// board**, at the holder's next edit, where it fits. Nothing where this
    /// machine does not hold: only the holder runs a command.
    pub fn record_a_command(&mut self, command: ACommandUnderWay) {
        if self.is_holding() && !self.commands_to_record.iter().any(|c| c.gather == command.gather) {
            self.commands_to_record.push(command);
        }
    }

    /// **`Telegram` R10 as added 2026-11-13 — take an answered command off the
    /// board**, at the holder's next edit.
    pub fn a_command_is_done(&mut self, gather: &str) {
        self.commands_to_record.retain(|c| c.gather != gather);
        self.commands_done.insert(gather.to_string());
        if let Standing::Holding(h) = &mut self.standing {
            h.commands_settled.insert(gather.to_string());
        }
    }

    /// **`Telegram` R10 as added 2026-11-13 — a proposal this machine no
    /// longer makes**: a command's request, where the command was dropped
    /// because this machine stopped holding.
    pub fn withdraw_a_proposal(&mut self, operation: &str) {
        self.utterance.proposed.retain(|p| p.operation != operation);
    }

    /// **`Telegram` B14 as added 2026-11-13 — a machine whose role is switched
    /// off leaves the roster**: where it does not hold, it pins one last
    /// machinery message asking to be taken off, best effort and never read
    /// back. Gives back whether it was sent. A holder takes itself off by its
    /// own last edit (`Telegram` section 19), so this does nothing there.
    pub fn say_it_is_leaving(&mut self) -> bool {
        if self.is_holding() {
            return false;
        }
        self.utterance = TheUtterance {
            machine: self.me.machine.clone(),
            display: self.me.display.to_string(),
            colour: self.me.display.colour().map(str::to_string),
            leaving: true,
            ..TheUtterance::default()
        };
        self.last_said = None;
        let now = self.clock.now();
        self.say(now, "", false);
        self.last_said.is_some()
    }

    /// **The entries this holder's confirmed boards newly carried, lately** —
    /// each accepted by exact read-back (B8), newest last. **`Telegram` D2's
    /// *Stop sent* is said from these**, the moment the full stop instruction is
    /// accepted, whichever machine owns the job; and the routing counts a
    /// proposal's work done from these as well as from the board (F3). Added by
    /// the round-1 code audit of the bot and the chat, fix-here items 1 and 3.
    pub fn the_instructions_accepted_lately(&self) -> Vec<AnEntry> {
        self.accepted.iter().cloned().collect()
    }

    fn accepted_one(&mut self, entry: AnEntry) {
        if self.accepted.len() == THE_ACCEPTED_KEPT {
            self.accepted.pop_front();
        }
        self.accepted.push_back(entry);
    }

    /// **`Telegram` R16 — this process's tap answerer**, to be used on the
    /// thread that asks, before the turn's lock is taken, so a tap is never
    /// left spinning behind a turn (fix-here item 4).
    pub fn the_tap_answerer(&self) -> TheTapAnswerer {
        self.taps.clone()
    }

    fn note(&self, what: &str) {
        let mut noted = lock(&self.notes);
        (*noted)(what);
    }

    // ------------------------------------------------------------ the turn

    /// **One turn, every [`THE_READ_CADENCE`] (B13).**
    pub fn a_turn(&mut self) {
        let now = self.clock.now();
        if self.is_holding() {
            let renew = std::mem::take(&mut self.renew_at_the_next_turn);
            self.a_holders_turn(now, None, renew);
            // R10 as changed 2026-11-13 (Sol's third check).
            if std::mem::take(&mut self.step_down_after_the_next_turn) && self.is_holding() {
                self.stand_down("this machine could not be sure it alone listens, so a command was answered as too slow (R10)");
            }
        } else {
            self.a_stood_down_turn(now);
        }
    }

    /// `Telegram` C6a: make room for a whole retry through the ordinary holder path.
    pub fn renew_before_a_flood_retry(&mut self) -> bool {
        if !self.is_holding() { return true; }
        self.a_holders_turn(self.clock.now(), None, true)
    }

    /// **B13 — the read is a `getChat`**, the only published route to the
    /// current pin. A read that did not complete gives back nothing.
    fn read_the_pin(&mut self) -> Option<WhatIsPinned> {
        self.last_read_began = self.clock.now();
        let read = match self.client.get_chat(self.settings.conversation) {
            Ok(chat) => what_is_pinned(&chat),
            Err(_) => return None,
        };
        // B3's stale-board test, on B5's terms: completed reads only.
        self.unreadable.a_read_completed(self.clock.now(), &read);
        if matches!(read, WhatIsPinned::Nothing) {
            self.nothing_pinned_since.get_or_insert(self.clock.now());
        } else {
            self.nothing_pinned_since = None;
        }
        Some(read)
    }

    /// **Whether completed reads have shown nothing pinned for the whole
    /// [`THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED`].** A read that did not
    /// complete moves this neither way (B5's rule).
    fn nothing_pinned_is_believed(&self) -> bool {
        self.nothing_pinned_since
            .is_some_and(|since| self.clock.now().saturating_sub(since) >= THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED)
    }

    // ------------------------------------------------------------ not holding

    fn a_stood_down_turn(&mut self, now: Duration) {
        let Some(top) = self.read_the_pin() else {
            // B5: a read that did not complete counts for nothing either way.
            self.watch.a_read_did_not_complete();
            return;
        };
        let mut renewal = self.settings.renewal;
        let the_first_read = !std::mem::replace(&mut self.a_read_completed_since_start, true);
        let under_its_own_board = matches!(&top, WhatIsPinned::ABoard { id, board }
            if board.holder == self.me.machine && self.store.the_board().ok().flatten() == Some(*id));
        if the_first_read && !under_its_own_board {
            self.the_entries_last_held_are_proposed_again();
        }
        match &top {
            WhatIsPinned::ABoard { id, board } => {
                // **B1 and B6 as changed 2026-11-12 (the runner's ruling 1 on
                // the Fable review's sitting 6): a worker that starts under
                // its own recorded board asks at once** and carries on with
                // that board. Until then it waited a whole interval, not
                // listening, and then sent a second board.
                if the_first_read && under_its_own_board {
                    self.note(&format!("started under this machine's own board {id}; asking at once (B1, B6)"));
                    self.claim(now);
                    return;
                }
                self.watch
                    .a_read_completed(now, WhatACompletedReadSaw::AHeartbeat(board.heartbeat.clone()));
                // B14: only another machine's board is ever proof of life.
                if board.holder != self.me.machine {
                    self.alive.another_holders_board_was_read(now, *id, &board.heartbeat);
                }
                renewal = Duration::from_secs(board.renewal_seconds);
                let (id, board) = (*id, board.clone());
                self.last_read = Some(board.clone());
                self.what_the_board_asks_of_this_machine(now, id, &board);
            }
            _ => {
                self.last_read = None;
                self.watch.a_read_completed(now, WhatACompletedReadSaw::NoReadableBoard)
            }
        }
        self.the_record_of_entries_held_is_emptied_once_proposed();
        if self.watch.may_ask(now, renewal) {
            self.claim(now);
        }
    }

    /// **`Telegram` B3 as changed 2026-11-12 (the Fable review's sitting 6
    /// follow-up, its left item 3) — what a confirmed board holds of action
    /// instructions and context-resolution entries is written into the store
    /// whenever that list changes**, with the moment on this machine's clock.
    /// A write that fails is tried again at the next confirmed board.
    fn the_entries_held_are_recorded(&mut self, board: &TheBoard) {
        let entries: Vec<AnEntry> =
            board.instructions.iter().filter(|e| e.kind != AKindOfEntry::StateRequest).cloned().collect();
        if self.entries_last_held.as_ref() == Some(&entries) {
            return;
        }
        let at = self.clock.the_seconds_since_1970();
        let written = if entries.is_empty() {
            None
        } else {
            let Some(at) = at else { return };
            Some(serde_json::json!({ "at": at, "entries": entries }).to_string())
        };
        match self.store.record_the_entries_last_held(written) {
            Ok(()) => {
                self.entries_last_held = Some(entries);
                self.entries_recorded_at = at;
            }
            Err(why) => self.note(&format!("the entries the board holds were not recorded: {}", why.0)),
        }
    }

    /// **`Telegram` B3 as changed 2026-11-12 — at a worker's start under
    /// anything but its own recorded board, the entries its last confirmed
    /// board held are proposed again**, those whose deadline (B12), counted
    /// from the recorded moment on this same clock, has not passed. A holder
    /// that died in a hand-over's gap so sends what its last board took in.
    fn the_entries_last_held_are_proposed_again(&mut self) {
        let Ok(Some(written)) = self.store.the_entries_last_held() else {
            self.entries_last_held = Some(Vec::new());
            return;
        };
        let Ok(record) = serde_json::from_str::<Value>(&written) else { return };
        let Some(at) = record.get("at").and_then(Value::as_u64) else { return };
        let Ok(entries) = serde_json::from_value::<Vec<AnEntry>>(record["entries"].clone()) else { return };
        let now = self.clock.the_seconds_since_1970();
        for entry in &entries {
            let in_time = now.is_some_and(|now| now >= at && now - at < entry.deadline_seconds);
            if in_time && !self.utterance.proposed.iter().any(|p| p.operation == entry.operation) {
                self.note(&format!("proposing again {} from the last board this machine held (B3)", entry.operation));
                self.utterance.proposed.push(entry.clone());
            }
        }
        self.entries_last_held = Some(entries);
        self.entries_recorded_at = Some(at);
    }

    /// **`Telegram` B3 as changed 2026-11-12 — the record is emptied once this
    /// machine, not holding, proposes none of its entries any more**: each
    /// has been seen on a board or refused, or its deadline has passed.
    fn the_record_of_entries_held_is_emptied_once_proposed(&mut self) {
        let Some(entries) = &self.entries_last_held else { return };
        if entries.is_empty() {
            return;
        }
        let now = self.clock.the_seconds_since_1970();
        let at = self.entries_recorded_at;
        let still = entries.iter().any(|e| {
            let in_time = matches!((now, at), (Some(now), Some(at)) if now >= at && now - at < e.deadline_seconds);
            in_time
                && self.utterance.proposed.iter().chain(self.utterance.replacing.iter()).any(|p| p.operation == e.operation)
        });
        if still {
            return;
        }
        match self.store.record_the_entries_last_held(None) {
            Ok(()) => self.entries_last_held = Some(Vec::new()),
            Err(why) => self.note(&format!("the record of the entries last held was not emptied: {}", why.0)),
        }
    }

    /// **B9, B12, B14 and B15, for a machine that is not holding.**
    ///
    /// **B14 as written 2026-10-18** (the Creator's fourteenth notes, note 2,
    /// with the two independent checks of that day folded in): **a board naming
    /// this machine as its holder is never proof of life, and nothing is pinned
    /// to it** — no announcement, acknowledgement, reply or proposal. Its
    /// entries for this machine are acted on once this machine holds again, on
    /// the holder's path (`keep_the_board`), and B9 makes acting twice
    /// harmless. That is a restarted holder's own old board, or one whose
    /// read-back failed (B3). **Otherwise only the announcement waits for proof
    /// that the holder is alive**: acknowledgements, replies, proposals and
    /// replacements are said as before, and only their re-pins wait (B15).
    fn what_the_board_asks_of_this_machine(&mut self, now: Duration, board_id: i64, board: &TheBoard) {
        if board.holder == self.me.machine {
            return;
        }
        let alive = self.alive.the_holder_is_alive(board_id, now, Duration::from_secs(board.renewal_seconds));
        for entry in self.the_entries_addressed_here(board) {
            match entry.kind {
                AKindOfEntry::Action => {
                    if !self.act_once(&entry) {
                        continue;
                    }
                    // B12: an instruction already acted on and still on the
                    // board is acknowledged again, harmlessly.
                    if !self.utterance.acknowledged.contains(&entry.operation) {
                        self.utterance.acknowledged.push(entry.operation.clone());
                    }
                }
                _ => {
                    // R10: the reply is said this turn, below; B10 as
                    // changed 2026-11-13: each of its parts, where several.
                    if let Some(reply) = self.hands_on.an_entry_addressed_here(&entry) {
                        for part in crate::routing::gather::the_parts_of(&reply) {
                            self.reply_to_a_gather(part);
                        }
                    }
                }
            }
        }
        self.the_proposals_that_are_replacements_on(board);
        let on_the_board = |operation: &str| board.instructions.iter().find(|e| e.operation == operation);
        self.utterance.acknowledged.retain(|op| on_the_board(op).is_some());
        // B15: the proposer observes its identity on the board as the relay
        // acknowledgement, and from then on the board owns it.
        self.utterance.proposed.retain(|p| on_the_board(&p.operation).is_none());
        // B15: a replacement is done once the full instruction stands, and
        // abandoned when neither it nor its resolution entry does.
        self.utterance.replacing.retain(|r| {
            matches!(on_the_board(&r.operation), Some(e) if e.kind == AKindOfEntry::ContextResolution)
        });
        // R10 and B12: a reply is kept while the state-request it answers
        // stands (piece 3); **B10 as changed 2026-11-13 (Sol's second check,
        // point 4): a part the request lists as taken in is not said again.**
        self.utterance.replies.retain(|reply| {
            let Some(request) = reply.get("operation").and_then(Value::as_str).and_then(on_the_board) else { return false };
            let taken_in = request.payload.get("parts_in").and_then(Value::as_array);
            !reply.get("part").is_some_and(|part| taken_in.is_some_and(|parts| parts.contains(part)))
        });
        // B14: an announcement, and a re-announcement, only to a holder seen
        // alive. Before 2026-10-18 a machine announced to whatever board it
        // read, and a fresh server under a dead server's board pinned an
        // announcement nobody would read: a loud notice on the phone.
        self.utterance.announce =
            alive && must_announce(board, &self.me.machine, self.last_announced_to.as_deref());
        self.say(now, &board.holder, alive);
    }

    /// **`Telegram` B3 as changed 2026-11-12 — a full instruction this
    /// machine proposes, whose context-resolution entry `board` still
    /// carries, is said as the replacement it is** (B8, B15). The two share
    /// one operation identity, so as a proposal it would be dropped as
    /// already on the board. It comes to be proposed where this machine's
    /// last board took the replacement in after a claimant had copied the
    /// entry (Sol's look at sitting 6).
    fn the_proposals_that_are_replacements_on(&mut self, board: &TheBoard) {
        let stands_unresolved = |p: &AnEntry| {
            p.kind == AKindOfEntry::Action
                && board.instructions.iter().any(|e| e.operation == p.operation && e.kind == AKindOfEntry::ContextResolution)
        };
        let (replacements, proposed): (Vec<AnEntry>, Vec<AnEntry>) =
            std::mem::take(&mut self.utterance.proposed).into_iter().partition(stands_unresolved);
        self.utterance.proposed = proposed;
        for replacement in replacements {
            if !self.utterance.replacing.iter().any(|r| r.operation == replacement.operation) {
                self.utterance.replacing.push(replacement);
            }
        }
    }

    fn the_entries_addressed_here(&self, board: &TheBoard) -> Vec<AnEntry> {
        let Ok(routing_key) = self.store.the_routing_key() else {
            return Vec::new();
        };
        let me = WhoIAm { machine: &self.me.machine, routing_key: &routing_key };
        board
            .instructions
            .iter()
            // **R1a, widened, and R1b**: a message this machine registered as
            // about a job, or its own status message, is its to claim too.
            .filter(|e| e.is_addressed_to(me, |m| self.store.speaks_for_the_message(m)))
            .cloned()
            .collect()
    }

    /// **B9 — act once, and acknowledge only an instruction whose outcome,
    /// success or failure, is recorded beside its identity** (`Server protocol
    /// and transfers` C4's shape; [`ActsOnAnInstruction::act_once`]). Where
    /// acting failed and nothing was recorded, the instruction is not
    /// acknowledged, so it is tried again at the next read. Gives back whether
    /// the instruction may be acknowledged.
    fn act_once(&mut self, entry: &AnEntry) -> bool {
        match self.actor.act_once(entry) {
            Ok(()) => {
                self.note(&format!("instruction {} has its outcome recorded", entry.operation));
                true
            }
            Err(why) => {
                self.note(&format!("instruction {} has no outcome recorded and will be tried again: {why}", entry.operation));
                false
            }
        }
    }

    /// **B10 — say what this machine must, through its one machinery message**:
    /// edit it (`Rented-server runtime` T10: its own), and pin it. The first time, it is sent and its
    /// identity recorded. **B19**: an unchanged utterance is pinned again only
    /// after [`TheSettings::say_again_after`].
    ///
    /// **B15 as written 2026-10-18: a repeat waits for proof that the holder
    /// is alive** (`holder_is_alive`, B14). An utterance already pinned — to
    /// this holder after the interval, or to a new holder — is pinned again
    /// only where that holder has been seen alive; the first pin of each
    /// utterance does not wait. A holder not seen alive is about to be
    /// replaced, and its successor takes the popped message in (B3).
    fn say(&mut self, now: Duration, holder: &str, holder_is_alive: bool) {
        if self.utterance.has_nothing_to_say() {
            return;
        }
        // **B10 as changed 2026-11-13 (Sol's look at the Telegram fixes,
        // point 3): replies that do not fit are said in turn** — as many
        // whole replies as fit, oldest first, beside everything else; the
        // rest once those requests have left the board and their replies
        // with them. Until then two large replies together passed the bound
        // and nothing at all was said.
        let mut said = self.utterance.clone();
        let text = loop {
            match said.compose() {
                Ok(text) => break text,
                Err(_) if !said.replies.is_empty() => {
                    said.replies.pop();
                }
                Err(_) => {
                    self.note("this machine's machinery message would be over the bound and was not sent");
                    return;
                }
            }
        };
        if said.replies.len() < self.utterance.replies.len() {
            self.note(&format!(
                "{} of {} replies fit this machinery message; the rest are said in turn (B10)",
                said.replies.len(),
                self.utterance.replies.len()
            ));
        }
        if let Some((said, at, to)) = &self.last_said {
            if *said == text
                && (!holder_is_alive || (to == holder && now.saturating_sub(*at) < self.settings.say_again_after))
            {
                return;
            }
        }
        let chat = self.settings.conversation;
        // F3c: an identity the store could not write is written now where it
        // can be, and is this machine's machinery message meanwhile.
        if let Some(id) = self.machinery_not_yet_written {
            if self.store.record_the_machinery_message(id).is_ok() {
                self.machinery_not_yet_written = None;
            }
        }
        let known = match self.machinery_not_yet_written {
            Some(id) => Ok(Some(id)),
            None => self.store.the_machinery_message(),
        };
        let pinned = match known {
            Ok(Some(id)) => {
                // **B10 as changed 2026-11-13 (Sol's look at the Telegram
                // fixes, point 6): pinned only once the words are written.**
                // Until then the pin was tried whatever the edit's answer, so
                // a failed edit pinned the old words — for a machine asking
                // to leave, an older announcement that listed it again.
                let landed = self.written.as_ref() == Some(&(id, text.clone())) || {
                    let edited = text.clone();
                    match self.send(
                        AClassOfSend::RoutedAnswersAndAcknowledgements,
                        // B25: the spoiler is sent again with the edit.
                        Box::new(move |c: &TheClient| c.edit_a_machinery_message(chat, id, &edited)),
                    ) {
                        HowASendEnded::Accepted(_) => true,
                        // The words already there: written. The same reading
                        // as the status message's (`crate::status`).
                        HowASendEnded::HandedBack(WhyTheCallFailed::Refused(refusal))
                            if refusal.description.as_deref().is_some_and(|d| d.contains("message is not modified")) =>
                        {
                            true
                        }
                        HowASendEnded::HandedBack(WhyTheCallFailed::Refused(_)) | HowASendEnded::DroppedAsSuperseded => {
                            self.note(&format!("the edit of machinery message {id} was refused; a fresh one is sent (B10)"));
                            false
                        }
                        HowASendEnded::HandedBack(_) => {
                            self.note(&format!("the edit of machinery message {id} reached nothing; nothing is pinned, and it is tried again next turn (B10)"));
                            return;
                        }
                    }
                };
                if !landed {
                    self.written = None;
                    false
                } else {
                self.written = Some((id, text.clone()));
                // B19: a pin of a message still pinned produces no update, and
                // the holder takes an utterance in from its pin update's copy.
                // Unpinned first, so this pin always makes an update carrying
                // the text just written; unpinning a message not pinned is
                // harmless.
                self.unpin(id);
                match self.pin_answered(id) {
                    Some(pinned) => pinned,
                    // **B10 as written 2026-11-12: a pin that reached nothing
                    // keeps this message.** Nothing is recorded as said, so the
                    // next turn edits and pins it again; only a pin the service
                    // refused sends a fresh one below.
                    None => {
                        self.note(&format!("the pin of machinery message {id} reached nothing; it is kept and pinned again next turn"));
                        return;
                    }
                }
                }
            }
            Ok(None) => false,
            Err(_) => return,
        };
        if !pinned {
            let first = text.clone();
            let HowASendEnded::Accepted(sent) = self.send(
                AClassOfSend::RoutedAnswersAndAcknowledgements,
                // Silent: what one machine tells another (B10, B21).
                Box::new(move |c: &TheClient| c.send_a_machinery_message(chat, &first)),
            ) else {
                return;
            };
            let Some(id) = sent.get("message_id").and_then(Value::as_i64) else {
                return;
            };
            self.written = Some((id, text.clone()));
            // F3c: the message stands whether or not its identity could be
            // written. Until 2026-11-12 a failed write ended the saying here,
            // unpinned, and the next turn sent another.
            if self.store.record_the_machinery_message(id).is_err() {
                self.machinery_not_yet_written = Some(id);
                self.note(&format!("machinery message {id} was sent and its identity could not be written; kept in memory (F3c)"));
            }
            if !self.pin(id) {
                return;
            }
            self.note(&format!("sent machinery message {id}"));
        }
        self.last_said = Some((text, now, holder.to_string()));
        if self.utterance.announce {
            self.last_announced_to = Some(holder.to_string());
        }
    }

    // ------------------------------------------------------------ the claim

    /// **`Rented-server runtime` T4, and `Telegram` B6 and J3 — ask, and take the slot where the ask is won.**
    fn claim(&mut self, now: Duration) {
        let Ok(offset) = self.the_position_to_ask_from() else {
            return;
        };
        match self.client.get_updates(offset, self.settings.the_claims_wait_seconds) {
            Ok(updates) => {
                let received_at = self.clock.the_seconds_since_1970();
                // R16: before the claim's reads, unpins and board.
                self.answer_the_taps(&updates);
                self.take_the_slot(now, updates, received_at)
            }
            Err(WhyTheCallFailed::Refused(refusal))
                if refusal.error_code == Some(409)
                    && refusal.description.as_deref().is_some_and(|d| d.contains("webhook")) =>
            {
                self.remove_a_stale_registration(now, offset)
            }
            Err(WhyTheCallFailed::Refused(_)) => {
                self.watch.stand_down();
                self.note("the ask for the slot was refused; standing down (`Rented-server runtime` T4)");
            }
            Err(_) => self.note("the ask for the slot reached nothing"),
        }
    }

    /// **`Telegram` F3b — the position an ask carries: the kept one while it
    /// is less than [`HOW_OLD_AN_UPDATE_POSITION_MAY_BE`] old, and otherwise
    /// none**, so Telegram returns from the earliest unconfirmed update. No
    /// moment kept, a moment later than the clock's reading, or a clock that
    /// cannot be read: none. Until 2026-11-12 the kept position was always
    /// carried, and one standing above Telegram's fresh numbers confirmed
    /// every update unread.
    fn the_position_to_ask_from(&self) -> Result<Option<i64>, crate::worker_state::WhyTheStoreFailed> {
        let Some(position) = self.store.the_update_position()? else {
            return Ok(None);
        };
        let written = self.store.the_update_positions_moment()?;
        let young = match (written, self.clock.the_seconds_since_1970()) {
            (Some(written), Some(now)) => now >= written && now - written < HOW_OLD_AN_UPDATE_POSITION_MAY_BE.as_secs(),
            _ => false,
        };
        Ok(young.then_some(position))
    }

    /// **`Telegram` F3 and F3b — the position written past `update`, with
    /// the moment of writing in the same write.**
    fn the_position_moves_past(&mut self, update: i64) -> Result<(), crate::worker_state::WhyTheStoreFailed> {
        match self.clock.the_seconds_since_1970() {
            Some(now) => self.store.record_the_update_position_at(update + 1, now),
            None => self.store.record_the_update_position(update + 1),
        }
    }

    /// **`Telegram` J3 — the stale-registration removal.** Reached only where
    /// B5's staleness held and the ask was refused in the webhook form. **The
    /// pair of readings around the removal decides, never the removal's own
    /// description**: a registration read before it, and an ask succeeding
    /// after. `deleteWebhook` never passes `drop_pending_updates` (J2).
    fn remove_a_stale_registration(&mut self, now: Duration, offset: Option<i64>) {
        let registered = self
            .client
            .get_webhook_info()
            .ok()
            .and_then(|info| info.get("url").and_then(Value::as_str).map(|url| !url.is_empty()))
            .unwrap_or(false);
        if !registered {
            self.watch.stand_down();
            return;
        }
        if let Err(WhyTheCallFailed::NotReached(_)) = self.client.delete_webhook() {
            return;
        }
        match self.client.get_updates(offset, self.settings.the_claims_wait_seconds) {
            Ok(updates) => {
                let received_at = self.clock.the_seconds_since_1970();
                self.answer_the_taps(&updates);
                self.note("a stale webhook registration was removed (J3)");
                self.take_the_slot(now, updates, received_at);
            }
            Err(_) => self.watch.stand_down(),
        }
    }

    /// **`Telegram` B3 — take the slot, preserving every accepted instruction
    /// before the pin moves, and unpin the old board by its identity only after
    /// the new one is read back.**
    fn take_the_slot(&mut self, now: Duration, updates: Value, received_at: Option<u64>) {
        let mut lifted = Vec::new();
        self.take_the_slot_lifting(now, updates, received_at, &mut lifted);
        // **B3 as changed 2026-11-11 (the four questions, batch 4, Sol's S1):
        // the user's pins lifted on the way down are pinned again, whether or
        // not the claim was confirmed**, oldest first. A confirmed fresh board
        // is newer than every one of them, so it stays the reported pin.
        for id in lifted.into_iter().rev() {
            if self.pin(id) {
                self.note(&format!("pinned the user's message {id} again (B3)"));
            }
        }
    }

    /// [`Self::take_the_slot`]'s body; `lifted` gathers the user's pins it
    /// unpinned to read beneath them.
    fn take_the_slot_lifting(&mut self, now: Duration, updates: Value, received_at: Option<u64>, lifted: &mut Vec<i64>) {
        let mut taken_in = Vec::new();
        let mut previous: Option<(i64, TheBoard)> = None;
        let mut reached_a_board = false;
        // B3's stale-board rule: the stale unreadable board, where one is met.
        let mut stale: Option<i64> = None;
        let mut unsettled = 0;
        for _ in 0..THE_MOST_POPS_IN_ONE_TURN {
            let Some(top) = self.read_the_pin() else {
                self.watch.stand_down();
                return;
            };
            let the_unreadable_board_is_stale = self.unreadable.is_stale(&top, self.clock.now(), self.settings.renewal);
            match what_the_claimant_does(&top, the_unreadable_board_is_stale) {
                WhatTheClaimantDoes::TakeInAndUnpin { id, utterance } => {
                    if !self.unpin(id) {
                        self.watch.stand_down();
                        return;
                    }
                    taken_in.push(utterance);
                }
                WhatTheClaimantDoes::Unpin { id } => {
                    if !self.unpin(id) {
                        self.watch.stand_down();
                        return;
                    }
                }
                WhatTheClaimantDoes::LiftTheUsersPin { id } => {
                    if !self.unpin(id) {
                        self.watch.stand_down();
                        return;
                    }
                    lifted.push(id);
                }
                WhatTheClaimantDoes::CopyIt { id, board } => {
                    previous = Some((id, board));
                    reached_a_board = true;
                    break;
                }
                WhatTheClaimantDoes::StartAFreshBoard => {
                    // B3: a fresh board is started only on a slot believed
                    // empty. A read showing nothing straight after an unpin
                    // may be the service's lag with the old board still
                    // pinned, and a fresh board would drop its accepted
                    // instructions. So it reads again. **It does not give the
                    // claim up**: its ask has already won, the old holder's
                    // is refused (`Rented-server runtime` T4), and a claim given up here leaves the
                    // slot with nobody — which the stand-in showed as a fleet
                    // that never settled. Past the bound it ends as any other
                    // unfinished claim does.
                    if !self.nothing_pinned_is_believed() {
                        unsettled += 1;
                        if unsettled > THE_MOST_UNSETTLED_READS_IN_ONE_TURN {
                            self.note("nothing was reported pinned, too briefly to believe; the claim did not finish (B3)");
                            self.watch.stand_down();
                            return;
                        }
                        // B3 as written 2026-10-18: the reads are spaced, so
                        // this turn's reads cover the whole settle.
                        self.clock.pause(THE_SPACING_OF_UNSETTLED_READS);
                        continue;
                    }
                    reached_a_board = true;
                    break;
                }
                WhatTheClaimantDoes::StartAFreshBoardOverAStaleOne { id } => {
                    // **B3: an unreadable board unchanged across a whole
                    // interval is stale.** Nothing on it can be copied, and a
                    // live holder of any version would have changed it.
                    stale = Some(id);
                    reached_a_board = true;
                    break;
                }
                WhatTheClaimantDoes::StandDownAndSayTheBoardIsUnreadable => {
                    self.board_unreadable(top.the_identity().unwrap_or_default());
                    return;
                }
            }
        }
        if !reached_a_board {
            self.watch.stand_down();
            return;
        }

        let Some(heartbeat) = a_fresh_heartbeat() else {
            self.watch.stand_down();
            return;
        };
        let moment = self.clock.the_moment();
        let claimant = TheClaimant {
            machine: &self.me.machine,
            display: &self.me.display,
            colour: self.me.display.colour(),
            heartbeat: &heartbeat,
            moment: &moment,
            renewal_seconds: self.settings.renewal.as_secs(),
        };
        let Ok((board, not_admitted)) = the_successor(previous.as_ref().map(|(_, b)| b), &claimant, &taken_in)
        else {
            self.board_unreadable(previous.as_ref().map(|(id, _)| *id).unwrap_or_default());
            return;
        };
        let Ok(text) = board.compose() else {
            self.watch.stand_down();
            return;
        };

        let chat = self.settings.conversation;
        let my_older_board = self.store.the_board().ok().flatten();
        // **B1 as changed 2026-11-12 (the runner's ruling 1 on the Fable
        // review's sitting 6): the board reached is this machine's own, by the
        // identity it recorded, so it is edited into the successor** and no
        // new board is sent. Not where a pin of the user's was lifted above
        // it: that pin, pinned again, would stand above the old board, and B11
        // would send the board again. An edit not accepted falls back to a
        // new board, as B3 says.
        let its_own = previous
            .as_ref()
            .filter(|(id, old)| lifted.is_empty() && old.holder == self.me.machine && my_older_board == Some(*id))
            .map(|(id, _)| *id);
        let carried_on = its_own.filter(|&id| {
            let edited = text.clone();
            let accepted = matches!(
                self.send(
                    AClassOfSend::RoutedAnswersAndAcknowledgements,
                    Box::new(move |c: &TheClient| c.edit_a_machinery_message(chat, id, &edited)),
                ),
                HowASendEnded::Accepted(_)
            );
            if !accepted {
                self.note(&format!("this machine's own board {id} could not be edited; sending a new one (B1, B3)"));
            }
            accepted
        });
        let board_id = match carried_on {
            Some(id) => {
                self.note(&format!("carried on with this machine's own board {id} (B1)"));
                id
            }
            None => {
                let HowASendEnded::Accepted(sent) = self.send(
                    AClassOfSend::RoutedAnswersAndAcknowledgements,
                    // Silent: the board is what one machine tells another (B1, B21).
                    Box::new(move |c: &TheClient| c.send_a_machinery_message(chat, &text)),
                ) else {
                    self.watch.stand_down();
                    return;
                };
                let Some(board_id) = sent.get("message_id").and_then(Value::as_i64) else {
                    self.watch.stand_down();
                    return;
                };
                self.note(&format!("sent board {board_id}"));
                // F3c: a board whose identity could not be written is still pinned
                // and held. Until 2026-11-12 the claim ended here, the board sent and
                // never pinned, and the next claim sent another.
                if self.store.record_the_board(board_id).is_err() {
                    self.note(&format!("board {board_id} was sent and its identity could not be written (F3c)"));
                }
                if !self.pin(board_id) {
                    self.watch.stand_down();
                    return;
                }
                board_id
            }
        };
        match self.read_the_pin() {
            Some(WhatIsPinned::ABoard { id, board: read }) if id == board_id && read == board => {}
            _ => {
                // Not confirmed: the old board stays authoritative, untouched.
                self.watch.stand_down();
                self.note("the new board could not be read back; standing down (B3)");
                return;
            }
        }
        self.note(&format!("pinned board {board_id}"));
        self.the_entries_held_are_recorded(&board);
        // B3: only now, and only by identity. **An unpin that reaches
        // nothing is owed** and tried again at each holder's turn (B3 as
        // changed 2026-11-12); until then it was tried once.
        let previous_id = previous.as_ref().map(|(id, _)| *id);
        let mut unpins_owed = Vec::new();
        if let Some(id) = previous_id.filter(|id| *id != board_id) {
            if !self.unpin(id) {
                unpins_owed.push(id);
            }
        }
        if let Some(id) = my_older_board.filter(|id| *id != board_id && Some(*id) != previous_id) {
            if !self.unpin(id) {
                unpins_owed.push(id);
            }
        }
        // B3: the stale unreadable board, unpinned by its identity only now
        // that the fresh board is confirmed.
        if let Some(id) = stale.filter(|id| *id != board_id) {
            if !self.unpin(id) {
                unpins_owed.push(id);
            }
        }
        // B8: what the popped machinery messages proposed is accepted now.
        let copied = |entry: &AnEntry| {
            previous.as_ref().is_some_and(|(_, old)| old.instructions.iter().any(|e| e.operation == entry.operation && e.kind == entry.kind))
        };
        let newly: Vec<AnEntry> = board.instructions.iter().filter(|e| !copied(e)).cloned().collect();
        for entry in newly {
            self.accepted_one(entry);
        }

        self.wins += 1;
        let entered = board.instructions.iter().map(|e| (e.operation.clone(), now)).collect();
        let the_first_renewal = now + how_often_the_holder_renews(Duration::from_secs(board.renewal_seconds));
        self.standing = Standing::Holding(Box::new(Holding {
            win: self.wins,
            board_id,
            board,
            pending: None,
            last_renewal: now,
            entered,
            told_unconfirmed: HashSet::new(),
            commands_in_place: false,
            unpins_owed,
            began: now,
            heard: HashSet::new(),
            identity: a_fresh_heartbeat().unwrap_or_else(|| format!("{}", self.wins)),
            read_back_at: self.last_read_began,
            // R10 as changed 2026-11-13 (Sol's third check): the claim's ask
            // has won (`Rented-server runtime` T4) and its read-back showed
            // this fresh board, made in this turn, on top.
            the_heartbeat_counts: true,
            second_asks_owed: Vec::new(),
            commands_settled: HashSet::new(),
        }));
        // C6: no send in flight may run past the moment the heartbeat falls due.
        self.queue.the_heartbeat_falls_due(Some((the_first_renewal, self.clock.clone())));
        self.utterance.acknowledged.clear();
        self.utterance.announce = false;
        self.note(&format!("holding the slot with board {board_id}"));
        self.put_the_command_list_in_place();
        self.tell_what_was_not_admitted(not_admitted);
        if let Some(id) = stale {
            // B3: the user is told plainly the instructions could not be carried over.
            self.tell_once(
                format!("stale {id}"),
                a_user_message(&self.me.display, "", "", &format!(
                    "The pinned message was replaced. Requests sent in the last {} seconds were lost.",
                    self.settings.renewal.as_secs()
                )),
            );
        }
        self.take_in_updates(&updates, received_at);
    }

    /// **`Telegram` R17 — the holder's command list, put in place**: read
    /// with `getMyCommands` (the default scope, no language code), and set
    /// with `setMyCommands` only where it differs. Nothing is said to the
    /// user either way: nothing routes by the list, and every request in it is
    /// still read when typed (R15). Only the holder calls this.
    fn put_the_command_list_in_place(&mut self) {
        let Standing::Holding(_) = &self.standing else { return };
        let in_place = match self.client.get_my_commands() {
            Ok(standing) if !crate::routing::typed::the_command_list_differs(&standing) => true,
            Ok(_) => self.client.set_my_commands(crate::routing::typed::the_command_list()).is_ok(),
            Err(_) => false,
        };
        self.note(&format!("the command list: in place = {in_place}"));
        if let Standing::Holding(h) = &mut self.standing {
            h.commands_in_place = in_place;
        }
    }

    fn board_unreadable(&mut self, id: i64) {
        self.watch.stand_down();
        self.note("the board could not be read; standing down (B3)");
        self.tell_once(
            format!("unreadable {id}"),
            a_user_message(&self.me.display, "", "", "Could not read the pinned message. No server is answering the bot."),
        );
    }

    fn stand_down(&mut self, why: &str) {
        // **`Telegram` B3 as changed 2026-11-12 (the Fable review, sitting
        // 6): a holder that stands down proposes again what its last
        // confirmed board held** — every action instruction and every
        // context-resolution entry. A claimant's board copied before this
        // holder's last edit is pinned without it; what the new board does
        // carry is dropped at the first read of it, by identity (B15).
        if let Standing::Holding(h) = &self.standing {
            let held: Vec<AnEntry> =
                h.board.instructions.iter().filter(|e| e.kind != AKindOfEntry::StateRequest).cloned().collect();
            for entry in held {
                if !self.utterance.proposed.iter().any(|p| p.operation == entry.operation) {
                    self.utterance.proposed.push(entry);
                }
            }
        }
        self.standing = Standing::StoodDown;
        // R16 and Sol's look at the Telegram fixes: listening given up, a
        // button whose first tap this machine never handed on leaves hand.
        self.taps.let_go_of_what_was_not_handed_on();
        // R10 as added 2026-11-13: commands are the holder's alone.
        self.commands_to_record.clear();
        self.commands_done.clear();
        // C6: a machine not holding owes no heartbeat.
        self.queue.the_heartbeat_falls_due(None);
        self.watch.stand_down();
        self.note(&format!("standing down: {why}"));
    }

    // ------------------------------------------------------------ holding

    /// **B4 and B11 — the holder's turn.** Gives back whether the turn ended
    /// with the holder's own board on top and every change confirmed.
    ///
    /// **`carried` is a machinery message taken from a pin update's own copy**
    /// (B11: *on any pin update the holder processes what was pinned*; B19: the
    /// update carries the pinned message whole). It is unpinned by its identity
    /// and taken in before the reported pin is read, **because the reported pin
    /// is the most recent pinned message by sending date** (B13, quoting
    /// `ChatFullInfo.pinned_message`): a machinery message sent before this
    /// holder's board never shows on top, so a janitor that only popped the
    /// reported pin never heard it. That is why the first live run of
    /// 2026-09-13 gathered only the holder's own reply.
    ///
    /// **`carried` names its pin update**, so a retry of the same update — its
    /// board write not confirmed, F3 bringing it back — does not unpin the
    /// message again. An unpin may leave reads reporting nothing pinned for a
    /// while ([`THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED`]), and a retry
    /// that unpinned again could keep that going.
    fn a_holders_turn(&mut self, now: Duration, carried: Option<(i64, i64, TheUtterance)>, renew_early: bool) -> bool {
        self.the_unpins_owed_tried_again();
        // R16 as changed 2026-11-13: a button whose first tap has left the
        // last confirmed board is no longer in hand.
        if let Standing::Holding(h) = &self.standing {
            self.taps.let_go_of_what_left(&h.board);
        }
        let mut taken_in = Vec::new();
        if let Some((update, id, utterance)) = carried {
            if self.unpinned_for_update != Some(update) {
                if !self.unpin(id) {
                    return false;
                }
                self.unpinned_for_update = Some(update);
            }
            self.note(&format!("took in machinery message {id} from its pin update"));
            taken_in.push(utterance);
        }
        let Some(mut top) = self.read_the_pin() else {
            return false;
        };
        let mut pinned_the_board_again = false;
        let mut sent_the_board_again = false;
        let mut unsettled = 0;
        for _ in 0..THE_MOST_POPS_IN_ONE_TURN {
            let (board_id, board) = match &mut self.standing {
                Standing::StoodDown => return false,
                Standing::Holding(h) => {
                    if let WhatIsPinned::ABoard { id, board } = &top {
                        if *id == h.board_id && h.pending.as_ref() == Some(board) {
                            h.board = board.clone();
                            h.pending = None;
                        }
                    }
                    (h.board_id, h.board.clone())
                }
            };
            match what_the_janitor_does(&top, board_id, &board) {
                WhatTheJanitorDoes::Nothing => return self.keep_the_board(now, taken_in, renew_early),
                WhatTheJanitorDoes::StandDown => {
                    self.stand_down("another board is pinned over this machine's own (B4)");
                    return false;
                }
                WhatTheJanitorDoes::PinTheBoardAgain => {
                    // B11 re-pins the board *where it is absent*. Absent is
                    // believed only after reads have shown nothing pinned for
                    // the settle; until then the holder reads again, with no
                    // pin, up to the bound, and past it the turn ends
                    // unfinished and its update comes back (F3). Once believed,
                    // the board is pinned at most once a turn. Without this the
                    // holder pinned its own still-pinned board in bursts after
                    // each unpin — 33 times in the second live watch of
                    // 2026-09-14.
                    if !self.nothing_pinned_is_believed() {
                        unsettled += 1;
                        if unsettled > THE_MOST_UNSETTLED_READS_IN_ONE_TURN {
                            return false;
                        }
                        // B11 waits the same way as B3's claimant (2026-10-18).
                        self.clock.pause(THE_SPACING_OF_UNSETTLED_READS);
                    } else {
                        if pinned_the_board_again {
                            return false;
                        }
                        match self.pin_answered(board_id) {
                            Some(true) => pinned_the_board_again = true,
                            // **B11 as changed 2026-11-13 (Telegram when
                            // things aren't ideal, problem 1): the re-pin is
                            // refused, so the board is gone — the user deleted
                            // it — and it is sent again**, as over a user's
                            // pin. Before, the refusal came back at every turn
                            // for ever, and on a one-server bot nothing was
                            // accepted again.
                            Some(false) => {
                                if sent_the_board_again || !self.send_the_board_again(None) {
                                    return false;
                                }
                                sent_the_board_again = true;
                            }
                            None => return false,
                        }
                    }
                }
                WhatTheJanitorDoes::Unpin { id } => {
                    if !self.unpin(id) {
                        return false;
                    }
                }
                WhatTheJanitorDoes::SendTheBoardAgain { over } => {
                    // **B11 as changed 2026-11-11: the user's pin stays**;
                    // at most once a turn, as the re-pin above.
                    if sent_the_board_again || !self.send_the_board_again(Some(over)) {
                        return false;
                    }
                    sent_the_board_again = true;
                }
                WhatTheJanitorDoes::TakeInAndUnpin { id, utterance } => {
                    // Popped first, so the board's read-back can find the board
                    // on top. A death before the edit loses nothing: the
                    // proposer pins again until it sees its identity (B15), and
                    // an addressee acknowledges again (B12).
                    if !self.unpin(id) {
                        return false;
                    }
                    taken_in.push(utterance);
                }
            }
            top = match self.read_the_pin() {
                Some(read) => read,
                None => return false,
            };
        }
        false
    }

    /// **`Telegram` B3 as changed 2026-11-12 (the Fable review's sitting 6
    /// follow-up, its left item 2) — each old board whose unpin reached
    /// nothing is unpinned again**, and kept owed only while it still reaches
    /// nothing. A refusal ends it: an unpin can do nothing more.
    fn the_unpins_owed_tried_again(&mut self) {
        let Standing::Holding(h) = &mut self.standing else { return };
        if h.unpins_owed.is_empty() {
            return;
        }
        let owed = std::mem::take(&mut h.unpins_owed);
        let still: Vec<i64> = owed.into_iter().filter(|id| !self.unpin(*id)).collect();
        if let Standing::Holding(h) = &mut self.standing {
            h.unpins_owed.extend(still);
        }
    }

    /// **`Telegram` B11 as changed 2026-11-11 (the four questions, batch 4,
    /// Sol's S1) — a pin of the user's is the reported pin, so the board is
    /// sent again**: the last confirmed board as a fresh message, pinned, read
    /// back, and only then the old board unpinned by its identity, as B3 does.
    /// The reported pin is the newest by sending date (B13), so the fresh
    /// board is reported again and `over`, the user's, stays pinned. An edit
    /// not yet confirmed is dropped with the old board: what it carried is
    /// proposed again (B15). A fresh board not read back is B3's: this machine
    /// stands down and the board stands for the next claimant.
    ///
    /// **`over` is nothing where the board was deleted** (B11 as changed
    /// 2026-11-13): the old identity's unpin then reaches nothing pinned.
    fn send_the_board_again(&mut self, over: Option<i64>) -> bool {
        let Standing::Holding(h) = &self.standing else {
            return false;
        };
        let (old, board) = (h.board_id, h.board.clone());
        let Ok(text) = board.compose() else {
            return false;
        };
        let chat = self.settings.conversation;
        let HowASendEnded::Accepted(sent) = self.send(
            AClassOfSend::RoutedAnswersAndAcknowledgements,
            // Silent, as every board is (B1, B21).
            Box::new(move |c: &TheClient| c.send_a_machinery_message(chat, &text)),
        ) else {
            return false;
        };
        let Some(fresh) = sent.get("message_id").and_then(Value::as_i64) else {
            return false;
        };
        // F3c, as in the claim.
        if self.store.record_the_board(fresh).is_err() {
            self.note(&format!("board {fresh} was sent and its identity could not be written (F3c)"));
        }
        if !self.pin(fresh) {
            return false;
        }
        match self.read_the_pin() {
            Some(WhatIsPinned::ABoard { id, board: read }) if id == fresh && read == board => {}
            _ => {
                self.stand_down("the board sent again over the user's pin could not be read back (B3, B11)");
                return false;
            }
        }
        if let Standing::Holding(h) = &mut self.standing {
            h.board_id = fresh;
            h.pending = None;
        }
        // B3 as changed 2026-11-12: owed where it reaches nothing.
        if !self.unpin(old) {
            if let Standing::Holding(h) = &mut self.standing {
                h.unpins_owed.push(old);
            }
        }
        match over {
            Some(over) => self.note(&format!("sent the board again as {fresh} over the user's pin {over}; unpinned board {old} (B11)")),
            None => self.note(&format!("sent the board again as {fresh}: board {old} was gone (B11)")),
        }
        true
    }

    /// **B8, B9, B11, B12 and B4 — everything the board owes this turn, as one
    /// candidate, written once and confirmed by read-back.**
    fn keep_the_board(&mut self, now: Duration, mut taken_in: Vec<TheUtterance>, renew_early: bool) -> bool {
        let moment = self.clock.the_moment();
        let Standing::Holding(h) = &self.standing else {
            return false;
        };
        let last_confirmed = h.board.clone();
        // B3 as changed 2026-11-12: this machine holding again, over a board
        // that still carries the entry its old board had replaced.
        self.the_proposals_that_are_replacements_on(&last_confirmed);
        let Standing::Holding(h) = &self.standing else {
            return false;
        };
        let mut candidate = h.board.clone();
        if let Standing::Holding(h) = &mut self.standing {
            if now.saturating_sub(h.began) >= how_often_the_holder_renews(Duration::from_secs(candidate.renewal_seconds)) {
                h.heard.extend(taken_in.iter().map(|u| u.machine.clone()));
            }
        }
        // **R10 as changed 2026-11-13 (Sol's second check, point 3): an
        // instruction that carries a command is not ended by its addressee's
        // acknowledgement**; it leaves once the command is taken up, below.
        // Until then the acknowledgement took it off at once, often before
        // the command's record was written.
        for utterance in taken_in.iter_mut() {
            utterance.acknowledged.retain(|op| !candidate.instructions.iter().any(|e| e.operation == *op && carries_a_command(e)));
        }
        let mut not_admitted = Vec::new();
        let mut not_admitted_of_mine: Vec<AnEntry> = Vec::new();
        let mut completed: Vec<AnEntry> = Vec::new();
        let mut progressed: Vec<String> = Vec::new();
        let own = TheUtterance {
            machine: self.me.machine.clone(),
            display: self.me.display.to_string(),
            colour: self.me.display.colour().map(str::to_string),
            proposed: self.utterance.proposed.clone(),
            replacing: self.utterance.replacing.clone(),
            replies: self.utterance.replies.clone(),
            ..TheUtterance::default()
        };
        for (mine, utterance) in taken_in.iter().map(|u| (false, u)).chain(std::iter::once((true, &own))) {
            let asks = what_an_utterance_asks(&candidate, utterance, &moment);
            if let Some(changed) = asks.candidate {
                candidate = changed;
            }
            for (from, reply) in &asks.replies {
                self.hands_on.a_reply_to_a_gather(from, reply);
                // **B12 and R10 — a state-request is completed by its reply**,
                // so it leaves the board now, and the gather is answered as
                // soon as every server asked has replied. Until the round-1
                // code audit of the bot and the chat (fix-here item 17) it stood
                // until its deadline, and every gather waited ten seconds.
                let answers = reply.get("operation").and_then(Value::as_str);
                let the_request = candidate
                    .instructions
                    .iter()
                    .find(|e| {
                        Some(e.operation.as_str()) == answers
                            && e.kind == AKindOfEntry::StateRequest
                            && e.addressee == TheAddressee::Machine(from.clone())
                    })
                    .cloned();
                if let Some(entry) = the_request {
                    // **B10 as changed 2026-11-13 (Sol's second check, point
                    // 4): a reply in parts completes its request once every
                    // part is in**; until then the request lists the parts in,
                    // so the machine says the rest, and its deadline counts
                    // again from this part.
                    match self.hands_on.the_parts_taken_in(reply) {
                        Some((held, of)) if (held.len() as u32) < of => {
                            let mut listed = candidate.clone();
                            if let Some(request) = listed.instructions.iter_mut().find(|e| e.operation == entry.operation) {
                                request.payload["parts_in"] = serde_json::json!(held);
                            }
                            if listed.fits() {
                                candidate = listed;
                            }
                            progressed.push(entry.operation.clone());
                        }
                        _ => {
                            candidate = without(&candidate, &entry.operation);
                            completed.push(entry);
                        }
                    }
                }
            }
            for refused in asks.not_admitted {
                // **R10 as changed 2026-11-13 (Sol's look at the Telegram
                // fixes, point 2): no state-request's refusal is said, whoever
                // proposed it**; until then only the holder's own were quiet.
                if let (false, NotAdmitted::AnInstruction(entry)) = (mine, &refused) {
                    if entry.kind == AKindOfEntry::StateRequest {
                        continue;
                    }
                }
                if let (true, NotAdmitted::AnInstruction(entry)) = (mine, &refused) {
                    not_admitted_of_mine.push((**entry).clone());
                    // **R10 as added 2026-11-13: this machine's own gather
                    // request the board cannot hold is asked again in a later
                    // group**, and its routing says once per command what was
                    // not checked. Until then each drew a refusal of its own:
                    // ten from one `/status` (the Creator's notes on the test
                    // copy, note 8).
                    if entry.kind == AKindOfEntry::StateRequest {
                        continue;
                    }
                }
                not_admitted.push(refused);
            }
        }
        // The holder's own replies are taken in above, and need no pin (piece 3).
        self.utterance.replies.clear();

        for entry in self.the_entries_addressed_here(&candidate) {
            match entry.kind {
                // **B8 — the holder is its own addressee, and acts only on an
                // instruction a read-back has accepted**: one on the board it
                // last confirmed. One taken in this turn is written first and
                // acted on at a later turn. Until the round-1 code audit (fix-here
                // item 3) the holder acted before writing, so no confirmed board
                // carried its own stop, and D2's *Stop sent* was never said on a
                // one-server fleet.
                AKindOfEntry::Action => {
                    let accepted = last_confirmed
                        .instructions
                        .iter()
                        .any(|e| e.operation == entry.operation && e.kind == AKindOfEntry::Action);
                    // R10 as changed 2026-11-13: one that carries a command
                    // leaves once the command is taken up, below.
                    if accepted && self.act_once(&entry) && !carries_a_command(&entry) {
                        candidate = without(&candidate, &entry.operation);
                    }
                }
                _ => {
                    // **B12 and R10 — the holder's own reply is taken in now**,
                    // and its own state-request completed in this same write.
                    if let Some(reply) = self.hands_on.an_entry_addressed_here(&entry) {
                        let me = self.me.machine.clone();
                        // B10 as changed 2026-11-13: every part at once.
                        for part in crate::routing::gather::the_parts_of(&reply) {
                            self.hands_on.a_reply_to_a_gather(&me, &part);
                        }
                        if entry.kind == AKindOfEntry::StateRequest && entry.addressee == TheAddressee::Machine(me) {
                            candidate = without(&candidate, &entry.operation);
                            completed.push(entry.clone());
                        }
                    }
                }
            }
        }

        // **R10 as added 2026-11-13 (Sol's look at the Telegram fixes,
        // points 1 and 2) — the commands under way**: an answered one taken
        // off, a new one written where it fits. One that does not fit is not
        // written, and its command is confirmed at its answer instead.
        candidate.commands.retain(|c| !self.commands_done.contains(&c.gather));
        for command in &self.commands_to_record {
            if self.commands_done.contains(&command.gather) || candidate.commands.iter().any(|c| c.gather == command.gather) {
                continue;
            }
            let mut with = candidate.clone();
            with.commands.push(command.clone());
            if with.fits() {
                candidate = with;
            } else {
                self.note(&format!("{} could not be written on the board: it is full (R10)", command.gather));
                if let Standing::Holding(h) = &mut self.standing {
                    h.commands_settled.insert(command.gather.clone());
                }
            }
        }
        // **R10 as changed 2026-11-13 (Sol's second check, point 3) — an
        // instruction that carries a command leaves once the command is taken
        // up**: its record is in this same candidate, or the command is
        // answered, or its record did not fit; or R12's ten seconds have
        // passed since it entered this board, so none stands for ever.
        if let Standing::Holding(h) = &self.standing {
            let settled: Vec<String> = candidate
                .instructions
                .iter()
                .filter(|e| carries_a_command(e))
                .filter(|e| {
                    let gather = crate::routing::gather::the_gather_for(e.source_update.unwrap_or_default());
                    let stood = h.entered.get(&e.operation).is_some_and(|at| now.saturating_sub(*at) >= THE_DEFAULT_RESOLUTION_DEADLINE);
                    candidate.commands.iter().any(|c| c.gather == gather) || h.commands_settled.contains(&gather) || self.commands_done.contains(&gather) || stood
                })
                .map(|e| e.operation.clone())
                .collect();
            for operation in settled {
                candidate = without(&candidate, &operation);
            }
        }

        let Standing::Holding(h) = &mut self.standing else {
            return false;
        };
        let mut ended = Vec::new();
        let mut unconfirmed = Vec::new();
        // B10 as changed 2026-11-13: a request whose parts are arriving
        // counts its deadline again from the latest part.
        for operation in &progressed {
            h.entered.insert(operation.clone(), now);
        }
        // **B14 as changed 2026-11-13 (Sol's second check, point 5): a
        // roll-call second ask the board could not hold is offered again**,
        // until the board admits it; dropped where its machine has been heard
        // from in this holding or is off the roster.
        let owed = std::mem::take(&mut h.second_asks_owed);
        for again in owed {
            let TheAddressee::Machine(machine) = &again.addressee else { continue };
            if h.heard.contains(machine) || !candidate.roster.iter().any(|r| r.machine == *machine) {
                continue;
            }
            match crate::board::instructions::admit(&candidate, &again, &moment) {
                crate::board::instructions::AnAdmission::Accepted(with) => candidate = with,
                crate::board::instructions::AnAdmission::AlreadyOnTheBoard => {}
                crate::board::instructions::AnAdmission::DoesNotFit => h.second_asks_owed.push(again),
            }
        }
        for entry in &candidate.instructions {
            let entered = *h.entered.entry(entry.operation.clone()).or_insert(now);
            match what_the_deadline_owes(entry, entered, now) {
                Some(WhatADeadlineOwes::TellTheUserItIsUnconfirmed) => {
                    if h.told_unconfirmed.insert(entry.operation.clone()) {
                        unconfirmed.push(entry.clone());
                    }
                }
                Some(WhatADeadlineOwes::RemoveIt) => ended.push(entry.clone()),
                None => {}
            }
        }
        for entry in &ended {
            candidate = without(&candidate, &entry.operation);
            // **B14, 2026-10-31 — a roster machine that did not answer a
            // gather by its deadline is taken off in this same edit**, so the
            // gather that named it as not answering is the last that does; a
            // machine still alive re-announces, since the board no longer
            // lists it. The twenty-sixth notes, note 2.
            if let (AKindOfEntry::StateRequest, TheAddressee::Machine(machine)) = (&entry.kind, &entry.addressee) {
                if *machine == self.me.machine {
                    continue;
                }
                // **B14 as changed 2026-11-13 (Sol's look at the Telegram
                // fixes, point 5): a missed roll-call answer is not yet a
                // removal.** A machine heard from in this holding stays; one
                // not heard from is asked once more, and taken off only when
                // that ask goes unanswered too. Until then a live machine that
                // was merely slow was taken off at the first miss.
                let a_roll_call = matches!(crate::routing::gather::the_gather_of(entry), Some((_, crate::routing::gather::WhatAGatherIsFor::TheRollCall)));
                if a_roll_call && h.heard.contains(machine) {
                    continue;
                }
                if a_roll_call && entry.payload.get("again") != Some(&Value::Bool(true)) {
                    let mut again = entry.clone();
                    again.operation = format!("{}-again", entry.operation);
                    again.payload["again"] = Value::Bool(true);
                    match crate::board::instructions::admit(&candidate, &again, &moment) {
                        crate::board::instructions::AnAdmission::Accepted(with) => candidate = with,
                        crate::board::instructions::AnAdmission::AlreadyOnTheBoard => {}
                        // **B14 as changed 2026-11-13 (Sol's second check,
                        // point 5): one the board cannot hold waits**, and is
                        // offered again at each later edit. Until then it was
                        // dropped, and a gone server stayed listed for as long
                        // as the holding lasted.
                        crate::board::instructions::AnAdmission::DoesNotFit => {
                            if !h.second_asks_owed.iter().any(|o| o.operation == again.operation) {
                                h.second_asks_owed.push(again);
                            }
                        }
                    }
                    continue;
                }
                candidate = without_the_silent(&candidate, machine);
            }
        }
        let renew = renew_early || now.saturating_sub(h.last_renewal)
            >= how_often_the_holder_renews(Duration::from_secs(candidate.renewal_seconds));
        if renew {
            if let Some(heartbeat) = a_fresh_heartbeat() {
                candidate.heartbeat = heartbeat;
                candidate.heartbeat_moment = moment;
            }
        }
        let changed = candidate != h.board;

        for entry in &unconfirmed {
            let TheAddressee::Machine(machine) = &entry.addressee else { continue };
            let server = the_display_of(&candidate, machine).unwrap_or("A server").to_string();
            // R7 and Rule 9: the button or request and the job, never *an
            // action* (fix-here item 13).
            self.tell(a_notice_about(entry, &AServerLabel::with_colour(&server, candidate.roster.iter().find(|r| r.machine == *machine).and_then(|r| r.colour.as_deref())), "was not confirmed. It may not have been done."));
        }
        self.tell_what_was_not_admitted(not_admitted);
        // **F3's third kind**: the truthful refusal is sent, so the work of the
        // update behind each refused proposal of this machine's own is done.
        // Until fix-here item 1 the routing never heard, and every later update
        // waited behind that one for good.
        for entry in &not_admitted_of_mine {
            self.hands_on.an_entry_was_not_admitted(entry);
        }
        let refused = |p: &AnEntry| not_admitted_of_mine.iter().any(|e| e.operation == p.operation);
        self.utterance.proposed.retain(|p| !refused(p));
        self.utterance.replacing.retain(|p| !refused(p));

        let confirmed = !changed
            || self.write_the_board(
                candidate.clone(),
                if renew { AClassOfSend::TheHoldersHeartbeat } else { AClassOfSend::RoutedAnswersAndAcknowledgements },
            );
        if confirmed {
            self.the_entries_held_are_recorded(&candidate);
            self.utterance.proposed.clear();
            self.utterance.replacing.clear();
            // R10 as added 2026-11-13: written, or not written for room.
            self.commands_to_record.clear();
            self.commands_done.retain(|gather| candidate.commands.iter().any(|c| &c.gather == gather));
            let mut try_the_commands = false;
            if let Standing::Holding(h) = &mut self.standing {
                // **R10 as changed 2026-11-13 (Sol's third check): a renewed
                // heartbeat counts where the read that confirmed it began
                // before the heartbeat it replaced had run out** — that one's
                // own bound, or the read-back bound, whichever is later — so
                // no claimant had yet seen the old one unchanged for the whole
                // stated interval. Counted before either moment moves.
                if renew {
                    let stated = Duration::from_secs(h.board.renewal_seconds);
                    let the_old_one_ran_out = h.last_renewal.saturating_add(stated.saturating_sub(THE_READ_CADENCE))
                        .max(h.read_back_at.saturating_add(the_read_back_bound(stated)));
                    h.the_heartbeat_counts = self.last_read_began < the_old_one_ran_out;
                }
                // R10 as changed 2026-11-13: the read that confirmed this
                // board — the turn's own, or the write's read-back.
                h.read_back_at = self.last_read_began;
                if renew {
                    h.last_renewal = now;
                    // C6: the next renewal is when a send in flight must end.
                    let next = now + how_often_the_holder_renews(Duration::from_secs(candidate.renewal_seconds));
                    self.queue.the_heartbeat_falls_due(Some((next, self.clock.clone())));
                    try_the_commands = !h.commands_in_place;
                }
                h.entered.retain(|op, _| candidate.instructions.iter().any(|e| &e.operation == op));
                h.commands_settled.retain(|gather| {
                    candidate.instructions.iter().any(|e| carries_a_command(e) && crate::routing::gather::the_gather_for(e.source_update.unwrap_or_default()) == *gather)
                });
            }
            if try_the_commands {
                // R17: a refused or unanswered try is tried again at a renewal.
                self.put_the_command_list_in_place();
            }
            // B8: what this read-back newly accepted.
            let newly: Vec<AnEntry> = candidate
                .instructions
                .iter()
                .filter(|e| !last_confirmed.instructions.iter().any(|o| o.operation == e.operation && o.kind == e.kind))
                .cloned()
                .collect();
            for entry in newly {
                self.accepted_one(entry);
            }
            for entry in &ended {
                self.hands_on.an_entry_ended_at_its_deadline(entry);
            }
            for entry in &completed {
                self.hands_on.an_entry_was_completed(entry);
            }
        }
        confirmed
    }

    /// **`Rented-server runtime` T12 — one complete edit of the board, accepted only after exact
    /// read-back.** A read-back showing another board is displacement (B4).
    fn write_the_board(&mut self, candidate: TheBoard, class: AClassOfSend) -> bool {
        let Standing::Holding(h) = &self.standing else {
            return false;
        };
        let board_id = h.board_id;
        let Ok(text) = candidate.compose() else {
            return false;
        };
        let chat = self.settings.conversation;
        // B25: the spoiler is sent again with every edit of the board. The
        // read-back below compares the text alone, never the marking.
        let edited = self.send(class, Box::new(move |c: &TheClient| c.edit_a_machinery_message(chat, board_id, &text)));
        if !matches!(edited, HowASendEnded::Accepted(_)) {
            self.note("a board edit was not accepted");
            return false;
        }
        if let Standing::Holding(h) = &mut self.standing {
            h.pending = Some(candidate.clone());
        }
        match self.read_the_pin() {
            Some(WhatIsPinned::ABoard { id, board }) if id == board_id && board == candidate => {
                if let Standing::Holding(h) = &mut self.standing {
                    h.board = candidate;
                    h.pending = None;
                }
                true
            }
            Some(WhatIsPinned::ABoard { id, .. }) if id != board_id => {
                self.stand_down("another board was read back (B4)");
                false
            }
            _ => false,
        }
    }

    // ------------------------------------------------------------ asking

    /// **`Rented-server runtime` T4 — a holder's ask, to be made off the turn**, or nothing where this
    /// machine is not holding.
    pub fn the_ask_to_make(&self) -> Option<TheAsk> {
        let Standing::Holding(h) = &self.standing else {
            return None;
        };
        let offset = self.the_position_to_ask_from().ok()?;
        Some(TheAsk { win: h.win, offset, wait_seconds: self.settings.the_holders_wait_seconds })
    }

    /// **What a holder's ask brought.** A refusal for conflict is `Rented-server runtime` T4's: stand
    /// down rather than retry.
    pub fn what_the_ask_brought(&mut self, ask: TheAsk, got: WhatTheServiceGaveBack) {
        let received_at = self.clock.the_seconds_since_1970();
        self.take_the_asks_reply(ask, got, received_at);
    }

    fn take_the_asks_reply(&mut self, ask: TheAsk, got: WhatTheServiceGaveBack, received_at: Option<u64>) {
        // R16: this process received these taps, whether or not it still holds.
        if let Ok(updates) = &got {
            self.answer_the_taps(updates);
        }
        match &self.standing {
            Standing::Holding(h) if h.win == ask.win => {}
            _ => {
                // R16 and Sol's look at the Telegram fixes: a reply thrown
                // away hands nothing on here, so its taps leave hand. Another
                // server handles them; kept, they would answer every later
                // press on their buttons *Already sent.* for good.
                if let Ok(updates) = &got {
                    self.taps.forget_the_taps_in(updates);
                }
                return;
            }
        }
        match got {
            Ok(updates) => self.take_in_updates(&updates, received_at),
            Err(WhyTheCallFailed::Refused(refusal)) if refusal.error_code == Some(409) => {
                self.stand_down("the ask was refused for conflict (`Rented-server runtime` T4)")
            }
            Err(_) => self.note("a holder's ask came back without updates"),
        }
    }

    /// **F3 — each update is confirmed only after its work is done.** A pin's
    /// work is the janitor's pass (B11); an update from the proved
    /// conversation's is whatever it is handed on to; one from any other
    /// conversation, or whose conversation cannot be established, is dismissed,
    /// and the decision is the work (P2, P3).
    fn take_in_updates(&mut self, updates: &Value, received_at: Option<u64>) {
        let Some(updates) = updates.as_array() else { return };
        if updates.is_empty() {
            self.expired_commands_notice = None;
            self.expired_commands_dismissed.clear();
            self.received_updates_at.clear();
        }
        if let Some(received_at) = received_at {
            for id in updates.iter().filter_map(|update| update.get("update_id")?.as_i64()) {
                self.received_updates_at.entry(id).or_insert(received_at);
            }
        }
        let proved = TheConversation(self.settings.conversation);
        if !self.report_expired_commands(updates, proved) {
            return;
        }
        for update in updates {
            let Some(update_id) = update.get("update_id").and_then(Value::as_i64) else {
                continue;
            };
            let message = update.get("message");
            // P2 and P3 are piece 4's rule, wired in here at piece 3.
            // F3c: work done in this run whose position could not be written
            // is not done again.
            let done = if self.done_not_yet_written.contains(&update_id) {
                true
            } else if what_an_update_gets(update, proved) == WhatAnUpdateGets::Ignored {
                self.note(&format!("dismissed update {update_id}: not from the proved conversation"));
                true
            } else if self.expired_commands_dismissed.contains(&update_id) {
                true
            } else if let Some((message, pinned)) = message.and_then(|m| Some((m, m.get("pinned_message")?))) {
                let now = self.clock.now();
                let carried = match what_is_pinned(&serde_json::json!({ "pinned_message": pinned })) {
                    WhatIsPinned::AMachineryMessage { id, utterance } => Some((update_id, id, utterance)),
                    _ => None,
                };
                // B18: the pin's line goes only once the pin is processed, and
                // a line not reached comes back with its update (F3).
                self.a_holders_turn(now, carried, false) && self.the_pins_line_is_dealt_with(update_id, message)
            } else if self.taps.is_a_repeat(update) {
                // R16 as changed 2026-11-13: a repeat is answered and not
                // handed on.
                self.taps.a_repeat_is_done(update);
                self.note(&format!("update {update_id} repeats a tap in hand; not handed on (R16)"));
                true
            } else {
                match self.hands_on.an_update_from_the_conversation(update) {
                    Ok(()) => {
                        self.taps.handed_on(update);
                        true
                    }
                    Err(why) => {
                        self.note(&format!("update {update_id} was not handled: {why}"));
                        false
                    }
                }
            };
            if !done {
                return;
            }
            if self.the_position_moves_past(update_id).is_err() {
                if self.done_not_yet_written.len() >= THE_MOST_UPDATES_REMEMBERED {
                    self.done_not_yet_written.clear();
                }
                if self.done_not_yet_written.insert(update_id) {
                    self.note(&format!("update {update_id} is done and its position could not be written; remembered (F3c)"));
                }
                return;
            }
            self.done_not_yet_written.remove(&update_id);
            self.received_updates_at.remove(&update_id);
            self.expired_commands_dismissed.remove(&update_id);
            self.note(&format!("confirmed update {update_id}"));
        }
    }

    /// `Telegram` F3d — report expired typed commands before moving the
    /// position past them. Extend the same message on later pages until the
    /// first empty poll. An unreachable notice is retried. If Telegram
    /// refuses it for good, discard the commands and log only the refusal.
    fn report_expired_commands(&mut self, updates: &[Value], proved: TheConversation) -> bool {
        let expired: Vec<_> = updates.iter().filter_map(|update| {
            let id = update.get("update_id")?.as_i64()?;
            if self.expired_commands_dismissed.contains(&id)
                || self.done_not_yet_written.contains(&id)
                || what_an_update_gets(update, proved) != WhatAnUpdateGets::Answered
            {
                return None;
            }
            // Only a typed command has a sent time. A tap carries the bot's
            // original message, whose date says nothing about the tap's age.
            let date = update.pointer("/message/date")?.as_u64()?;
            let received_at = self.received_updates_at.get(&id)?;
            if date == 0 || received_at.saturating_sub(date) <= THE_MAXIMUM_AGE_OF_A_TYPED_COMMAND.as_secs() {
                return None;
            }
            if !matches!(what_an_update_asks(update), Some(WhatAnUpdateAsks::ARequest { .. } | WhatAnUpdateAsks::Start { .. })) {
                return None;
            }
            let command = update.pointer("/message/text")?.as_str()?;
            Some((id, command.split_whitespace().collect::<Vec<_>>().join(" ")))
        }).collect();
        if expired.is_empty() {
            return true;
        }

        let mut notice = self.expired_commands_notice.clone().unwrap_or_else(|| AnExpiredCommandsNotice {
            message: None,
            listed: a_user_message(&self.me.display, "", "", EXPIRED_COMMANDS_HEADING),
            omitted: 0,
        });
        for (_, command) in &expired {
            notice.add(command);
        }
        let chat = proved.0;
        let mut refused = false;
        if let Some(message) = notice.message {
            let text = notice.text();
            match self.send(
                AClassOfSend::RoutedAnswersAndAcknowledgements,
                Box::new(move |c| c.edit_marked_message(chat, message, &text, None)),
            ) {
                HowASendEnded::Accepted(_) => {}
                HowASendEnded::HandedBack(WhyTheCallFailed::Refused(refusal)) => {
                    if refusal.description.as_deref().is_some_and(|why| why.contains("message is not modified")) {
                        // An earlier edit reached Telegram but its reply was lost.
                    } else if the_notice_was_refused(&refusal) && refusal.error_code == Some(400) {
                        // The original can have been deleted in the meantime.
                        notice.message = None;
                    } else {
                        refused = the_notice_was_refused(&refusal);
                        if !refused {
                            return false;
                        }
                    }
                }
                _ => return false,
            }
        }
        if notice.message.is_none() {
            let text = notice.text();
            match self.send(
                AClassOfSend::RoutedAnswersAndAcknowledgements,
                Box::new(move |c| c.send_marked_message(chat, &text, None)),
            ) {
                HowASendEnded::Accepted(sent) => {
                    notice.message = sent.get("message_id").and_then(Value::as_i64);
                    if notice.message.is_none() {
                        return false;
                    }
                }
                HowASendEnded::HandedBack(WhyTheCallFailed::Refused(refusal)) if the_notice_was_refused(&refusal) => {
                    refused = true;
                }
                _ => return false,
            }
        }
        if refused {
            self.note("Telegram refused the skipped-commands notice; the expired commands were discarded (F3d)");
        } else {
            self.expired_commands_notice = Some(notice);
        }
        self.expired_commands_dismissed.extend(expired.into_iter().map(|(id, _)| id));
        true
    }

    // ------------------------------------------------------------ taps

    /// **`Telegram` R16 — every tap from the proved conversation is answered at
    /// once, with no text, by this process, which received it.** Called the
    /// moment an ask comes back, before anything else is done with what it
    /// brought: before routing, before the claim's reads and board, and whether
    /// or not this machine still holds. The answer's result is ignored. **Never
    /// the owner's to do**: the owner may be another process, slow, or dead.
    ///
    /// **Once per tap in this process**, so an update F3 brings back is not
    /// answered again; Telegram's pages do not say a repeated answer works.
    /// **Not through the send queue**: an answer puts nothing in the
    /// conversation, and the queue's one slot may be held by an upload (C6b) or a
    /// flood wait (C6a), which would make *at once* untrue. **A tap from any
    /// other conversation, or whose conversation cannot be established, is not
    /// answered** (P2, P3): answering would tell a stranger the bot is alive.
    fn answer_the_taps(&mut self, updates: &Value) {
        for update_id in self.taps.answer_the_taps(updates) {
            self.note(&format!("answered the tap in update {update_id} (R16)"));
        }
    }

    // ------------------------------------------------------------ sends

    /// **Every send goes through the one queue** (`Telegram` C6). This waits for
    /// its own send to end, sending in its place where no other thread is.
    fn send(&self, class: AClassOfSend, send: ASend) -> HowASendEnded {
        let told = self.queue.offer(class, send);
        loop {
            match told.try_recv() {
                Ok(ended) => return ended,
                Err(TryRecvError::Disconnected) => break,
                Err(TryRecvError::Empty) => {
                    if self.queue.send_the_next().is_none() {
                        return told.recv().unwrap_or_else(|_| the_queue_ended());
                    }
                }
            }
        }
        the_queue_ended()
    }

    fn pin(&self, id: i64) -> bool {
        self.pin_answered(id).unwrap_or(false)
    }

    /// **A pin, saying whether the service answered**: whether it pinned, or
    /// nothing where no answer came back that could be read (B10's keep).
    fn pin_answered(&self, id: i64) -> Option<bool> {
        let chat = self.settings.conversation;
        let pinned = match self.send(
            AClassOfSend::RoutedAnswersAndAcknowledgements,
            Box::new(move |c: &TheClient| c.pin_chat_message(chat, id)),
        ) {
            HowASendEnded::Accepted(_) => true,
            HowASendEnded::HandedBack(WhyTheCallFailed::Refused(_)) | HowASendEnded::DroppedAsSuperseded => false,
            HowASendEnded::HandedBack(WhyTheCallFailed::NotReached(_))
            | HowASendEnded::HandedBack(WhyTheCallFailed::TheAnswerCouldNotBeRead(_)) => return None,
        };
        if pinned {
            self.note(&format!("pinned message {id}"));
        }
        Some(pinned)
    }

    /// **Always by identity** (B3, B11). A refusal — a message no longer pinned
    /// — still leaves it not pinned; only a send that reached nothing fails.
    fn unpin(&self, id: i64) -> bool {
        let chat = self.settings.conversation;
        !matches!(
            self.send(
                AClassOfSend::RoutedAnswersAndAcknowledgements,
                Box::new(move |c: &TheClient| c.unpin_chat_message(chat, id))
            ),
            HowASendEnded::HandedBack(WhyTheCallFailed::NotReached(_))
        )
    }

    /// **`Telegram` B18 — the line a processed pin wrote, deleted where the pin
    /// was Smoozy's own.** Gives back whether the update's work is done: a line
    /// that is not Smoozy's is left and done; a deleted line is done; **a
    /// refusal is done too, and the line stays** — Telegram refuses a line sent
    /// 48 hours or more before (`Sources` entry 87), and that is expected, not
    /// a fault. Only a call that came back with no answer leaves the work
    /// undone, so F3 brings the update back and the deletion is tried again.
    fn the_pins_line_is_dealt_with(&self, update_id: i64, message: &Value) -> bool {
        let Some(line) = the_line_a_pin_of_smoozys_wrote(message) else {
            return true;
        };
        let chat = self.settings.conversation;
        match self.send(
            AClassOfSend::RoutedAnswersAndAcknowledgements,
            Box::new(move |c: &TheClient| c.delete_a_pins_line(chat, line)),
        ) {
            HowASendEnded::Accepted(_) => {
                self.note(&format!("deleted pin line {line}, of update {update_id}"));
                true
            }
            HowASendEnded::HandedBack(WhyTheCallFailed::Refused(_)) => {
                self.note(&format!("pin line {line}, of update {update_id}, was refused deletion and stays (B18)"));
                true
            }
            _ => {
                self.note(&format!("pin line {line}, of update {update_id}, was not reached; the update comes back (F3)"));
                false
            }
        }
    }

    fn tell(&self, text: AMarkedText) {
        self.note("sent a message to the user");
        let chat = self.settings.conversation;
        self.send(
            AClassOfSend::RoutedAnswersAndAcknowledgements,
            Box::new(move |c: &TheClient| c.send_marked_message(chat, &text, None)),
        );
    }

    fn tell_once(&mut self, key: String, text: AMarkedText) {
        if self.told.insert(key) {
            self.tell(text);
        }
    }

    /// **B2 and B14 — one truthful message for what was not admitted.**
    fn tell_what_was_not_admitted(&mut self, not_admitted: Vec<NotAdmitted>) {
        for refused in not_admitted {
            match refused {
                // R7 and Rule 9: the button or request and the job, never an
                // internal action name (fix-here item 13).
                NotAdmitted::AnInstruction(entry) => self.tell_once(
                    format!("full {}", entry.operation),
                    a_notice_about(&entry, &self.me.display, "not accepted: the pinned message is full. Try again in a minute."),
                ),
                NotAdmitted::AMachine { machine, display } => self.tell_once(
                    format!("full machine {machine}"),
                    a_user_message(&display, "", "", "Not added: the pinned message is full. This server won't answer /status until there is room."),
                ),
            }
        }
    }
}

fn the_queue_ended() -> HowASendEnded {
    HowASendEnded::HandedBack(WhyTheCallFailed::NotReached("the send queue ended".into()))
}

/// **`Telegram` B18 — the identity of the line a pin update's service message
/// is, where that pin was Smoozy's own**, and nothing otherwise. `message` is
/// the update's `message`, the service message itself (`Sources` entries 43
/// and 49: it carries its own identity, and the pinned message inside it).
///
/// **Smoozy's own pin** is told by three things, each of which alone keeps a
/// line:
/// - **the pinned message is the bot's own** — B18's own words;
/// - **it opens with the head**, which every message Smoozy pins does (B23)
///   and nothing else Smoozy sends does, since only the board and machinery
///   messages are pinned (B16) — so a bot's message the user pinned is not
///   taken for one of Smoozy's pins;
/// - **the service message is not a person's**: where it says who it is from
///   and that is not a bot, the user made the pin, and its line is never
///   touched.
///
/// **The identity given back is never the pinned message's**: a service
/// message naming itself as what was pinned gives back nothing.
pub fn the_line_a_pin_of_smoozys_wrote(message: &Value) -> Option<i64> {
    let pinned = message.get("pinned_message")?;
    let line = message.get("message_id").and_then(Value::as_i64)?;
    let the_bots_own = pinned.pointer("/from/is_bot").and_then(Value::as_bool) == Some(true);
    let opens_with_the_head = pinned
        .get("text")
        .and_then(Value::as_str)
        .is_some_and(|text| {
            text.starts_with(crate::board::text::THE_HEAD)
                || text.starts_with(crate::board::text::THE_HEAD_BEFORE_2026_10_28)
        });
    let a_persons_pin = message.pointer("/from/is_bot").and_then(Value::as_bool) == Some(false);
    // **B18 as changed 2026-11-11 (the four questions, batch 4): the bot made
    // this pin** — B3 pinning a user's message again — so its line goes too.
    let the_bot_made_it = message.pointer("/from/is_bot").and_then(Value::as_bool) == Some(true);
    let names_itself = pinned.get("message_id").and_then(Value::as_i64) == Some(line);
    (((the_bots_own && opens_with_the_head && !a_persons_pin) || the_bot_made_it) && !names_itself).then_some(line)
}

/// **B2 — a fresh opaque heartbeat value**: random bytes, compared for
/// equality only.
fn a_fresh_heartbeat() -> Option<String> {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// **`Telegram` B8 — a full action instruction to one machine**, with a fresh
/// operation identity (`State, identity and recovery` §2.2, Operation) and
/// B12's default reporting deadline.
pub fn an_action_for(machine: &str, action: &str, payload: Value) -> Option<AnEntry> {
    Some(AnEntry {
        version: THE_PROTOCOL_VERSION,
        operation: Identity::issue(IdentityKind::Operation).ok()?.as_text(),
        addressee: TheAddressee::Machine(machine.to_string()),
        kind: AKindOfEntry::Action,
        subjects: Vec::new(),
        action: action.to_string(),
        payload,
        source_update: None,
        accepted_at: String::new(),
        deadline_seconds: THE_DEFAULT_REPORTING_DEADLINE.as_secs(),
    })
}

/// **R7 and Rule 9 — what an entry was, in the user's own words**: the button
/// they tapped or the request they typed, and the job it was for, where the
/// entry carries them; never an internal action name. Added by the round-1
/// code audit of the bot and the chat, fix-here item 13. **The board's
/// *Pending* row uses it too** (`crate::board::text`), from step 13's words
/// sweep, where it had printed the internal action name.
fn a_notice_about(entry: &AnEntry, fallback: &AServerLabel, result: &str) -> AMarkedText {
    let labels = entry.payload.get("labels");
    let server = labels.and_then(|l| l.get("server")).cloned()
        .and_then(|s| serde_json::from_value::<AServerLabel>(s).ok()).unwrap_or_else(|| fallback.clone());
    let job = labels.and_then(|l| l.get("label")).and_then(Value::as_str).unwrap_or("");
    let mut no_job = entry.clone();
    if let Some(labels) = no_job.payload.get_mut("labels").and_then(Value::as_object_mut) { labels.remove("label"); }
    // **The word sweep of 2026-11-13**: the notice starts its sentence with
    // the act, so a stand-in (*an action*) takes a capital here.
    let said = in_the_users_words(&no_job);
    let said = match said.chars().next() {
        Some(first) if first.is_lowercase() => format!("{}{}", first.to_uppercase(), &said[first.len_utf8()..]),
        _ => said,
    };
    a_user_message(&server, job, "", &format!("{said} {result}"))
}

pub(crate) fn in_the_users_words(entry: &AnEntry) -> String {
    let labels = entry.payload.get("labels");
    let job = labels.and_then(|l| l.get("label")).and_then(Value::as_str).filter(|l| !l.is_empty());
    let frame = entry.payload.get("frame").and_then(Value::as_u64);
    let asked = match entry.kind {
        // **Each request's own command** (R13 as added 2026-11-13, note 9):
        // a `frame` with no number read as `/status` until then.
        AKindOfEntry::StateRequest => Some(match (frame, entry.action.as_str()) {
            (Some(f), _) => format!("/frame {f}"),
            (None, "send the newest frame") => "/frame".to_string(),
            (None, "stop a job") => "/stop".to_string(),
            (None, "the phone's choice") => "/reporting".to_string(),
            _ => "/status".to_string(),
        }),
        AKindOfEntry::ContextResolution => entry
            .payload
            .get("label")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| frame.map(|f| format!("/frame {f}")))
            // **A reply's own command** (2026-11-13, the Creator's notes on
            // the test copy, note 10): a refused reply read *an action*.
            .or_else(|| match entry.payload.get("request").and_then(Value::as_str) {
                Some("Stop") => Some("/stop".to_string()),
                Some("Frame") => Some("/frame".to_string()),
                _ if entry.payload.get("request").and_then(|r| r.get("Reporting")).is_some() => Some("/reporting".to_string()),
                _ => None,
            }),
        AKindOfEntry::Action => labels
            .and_then(|l| l.get("button"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| frame.filter(|_| entry.action == SENDING_A_FRAME).map(|f| format!("/frame {f}"))),
    };
    let what = asked.map_or("an action".to_string(), |asked| format!("\u{201c}{asked}\u{201d}"));
    match job {
        Some(job) => format!("{what} for {job}"),
        None => what,
    }
}

/// **`Telegram` R16 — the answerer of one process's taps**: every tap from the
/// proved conversation answered once by the process that received it, the
/// answer's result ignored. **It needs no turn's lock**, so
/// [`run_until_stopped`]'s asker answers the moment its ask comes back, before
/// it waits for the turn (fix-here item 4); the listener's own calls land on
/// the same record of what was answered.
///
/// **R16 as changed 2026-11-13 (Telegram when things aren't ideal, problem
/// 2): *Sent.*, or *Already sent.* for a repeat** — a tap on the same button
/// of the same message while an earlier tap of it is in hand — and a repeat
/// is never handed on.
#[derive(Clone)]
pub struct TheTapAnswerer {
    client: TheClient,
    conversation: i64,
    answered: Arc<Mutex<HashSet<String>>>,
    /// **The buttons in hand**, by their data and message: the first tap's
    /// identifier, and whether its update has been handed on.
    in_hand: Arc<Mutex<HashMap<(String, i64), ATapInHand>>>,
    /// The taps answered as repeats and not yet confirmed.
    repeats: Arc<Mutex<HashSet<String>>>,
}

/// One button's first tap, while it is in hand.
#[derive(Debug, Clone)]
struct ATapInHand {
    callback: String,
    handed_on: bool,
}

/// **`Telegram` R16 as changed 2026-11-13 — the words a first tap is
/// answered with.**
pub const A_TAP_WAS_SENT: &str = "Sent.";
/// **The same — a repeat's**, while the first is in hand.
pub const A_TAP_WAS_ALREADY_SENT: &str = "Already sent.";

/// A tap's button, by its data and its message.
fn the_button_tapped(update: &Value) -> Option<(String, i64)> {
    let tap = update.get("callback_query")?;
    let data = tap.get("data").and_then(Value::as_str).unwrap_or_default().to_string();
    let message = tap.pointer("/message/message_id").and_then(Value::as_i64)?;
    Some((data, message))
}

impl TheTapAnswerer {
    fn new(client: TheClient, conversation: i64) -> TheTapAnswerer {
        TheTapAnswerer { client, conversation, answered: Arc::default(), in_hand: Arc::default(), repeats: Arc::default() }
    }

    /// Answers every tap in `updates` not answered before, and gives back the
    /// updates it answered. A tap from any other conversation, or one whose
    /// conversation cannot be established, is not answered (P2, P3).
    pub fn answer_the_taps(&self, updates: &Value) -> Vec<i64> {
        let Some(updates) = updates.as_array() else { return Vec::new() };
        let proved = TheConversation(self.conversation);
        let mut answered = Vec::new();
        for update in updates {
            let Some(id) = update.pointer("/callback_query/id").and_then(Value::as_str) else {
                continue;
            };
            if what_an_update_gets(update, proved) == WhatAnUpdateGets::Ignored || !lock(&self.answered).insert(id.to_string()) {
                continue;
            }
            let mut words = A_TAP_WAS_SENT;
            if let Some(button) = the_button_tapped(update) {
                let mut in_hand = lock(&self.in_hand);
                match in_hand.get(&button) {
                    Some(first) if first.callback != id => {
                        words = A_TAP_WAS_ALREADY_SENT;
                        lock(&self.repeats).insert(id.to_string());
                    }
                    Some(_) => {}
                    None => {
                        in_hand.insert(button, ATapInHand { callback: id.to_string(), handed_on: false });
                    }
                }
            }
            let _ = self.client.answer_callback_query(id, words);
            answered.push(update.get("update_id").and_then(Value::as_i64).unwrap_or_default());
        }
        answered
    }

    /// **Whether this tap was answered as a repeat**, so it is not handed on.
    fn is_a_repeat(&self, update: &Value) -> bool {
        update.pointer("/callback_query/id").and_then(Value::as_str).is_some_and(|id| lock(&self.repeats).contains(id))
    }

    /// A repeat's update is done.
    fn a_repeat_is_done(&self, update: &Value) {
        if let Some(id) = update.pointer("/callback_query/id").and_then(Value::as_str) {
            lock(&self.repeats).remove(id);
        }
    }

    /// A first tap's update was handed on.
    fn handed_on(&self, update: &Value) {
        let (Some(button), Some(id)) = (the_button_tapped(update), update.pointer("/callback_query/id").and_then(Value::as_str)) else {
            return;
        };
        if let Some(first) = lock(&self.in_hand).get_mut(&button).filter(|first| first.callback == id) {
            first.handed_on = true;
        }
    }

    /// **R16 and Sol's look at the Telegram fixes: the taps in a reply this
    /// machine throws away leave hand**, with any repeat among them, unless
    /// the tap was already handed on here.
    fn forget_the_taps_in(&self, updates: &Value) {
        let Some(updates) = updates.as_array() else { return };
        let ids: HashSet<&str> =
            updates.iter().filter_map(|u| u.pointer("/callback_query/id").and_then(Value::as_str)).collect();
        lock(&self.in_hand).retain(|_, first| first.handed_on || !ids.contains(first.callback.as_str()));
        lock(&self.repeats).retain(|id| !ids.contains(id.as_str()));
    }

    /// **The same, when this machine stops listening**: every button whose
    /// first tap it never handed on leaves hand, and every repeat with it.
    fn let_go_of_what_was_not_handed_on(&self) {
        lock(&self.in_hand).retain(|_, first| first.handed_on);
        lock(&self.repeats).clear();
    }

    /// **A button leaves hand** once its first tap was handed on and its
    /// operation is not on `board` (R4: `tap-` and the callback identifier).
    fn let_go_of_what_left(&self, board: &TheBoard) {
        lock(&self.in_hand).retain(|_, first| {
            let operation = format!("tap-{}", first.callback);
            !first.handed_on || board.instructions.iter().any(|e| e.operation == operation)
        });
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// **Run a listener until `stop` is set** — the process a desk stands in for a
/// machine with. Four threads: the turn every [`THE_READ_CADENCE`], the
/// holder's ask, the send queue's one serial sender, and its one uploader
/// (`Telegram` C6b), so an upload never holds a serial send. `each_turn` runs
/// before every
/// turn. **The asker may be inside an open ask when this returns**; it ends when
/// that ask comes back or the process ends, and nothing it does then is
/// confirmed under a win that is over.
pub fn run_until_stopped(
    listener: Arc<Mutex<TheListener>>,
    queue: Arc<TheSendQueue>,
    stop: Arc<AtomicBool>,
    mut each_turn: impl FnMut(&mut TheListener),
) {
    let sender = {
        let (queue, stop) = (queue.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                if queue.send_the_next().is_none() {
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        })
    };
    let uploader = {
        let (queue, stop) = (queue.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                if !queue.send_the_next_upload() {
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        })
    };
    {
        let (listener, stop) = (listener.clone(), stop.clone());
        let (answerer, clock) = {
            let held = lock(&listener);
            (held.the_tap_answerer(), held.clock.clone())
        };
        std::thread::spawn(move || {
            while !stop.load(Ordering::SeqCst) {
                let ask = lock(&listener).the_ask_to_make();
                match ask {
                    None => std::thread::sleep(Duration::from_millis(500)),
                    Some(ask) => {
                        let client = lock(&listener).client();
                        let got = client.get_updates(ask.offset, ask.wait_seconds);
                        let received_at = clock.the_seconds_since_1970();
                        // **R16 — the taps are answered before the turn's lock
                        // is taken**, so a tap never spins behind a turn
                        // (fix-here item 4).
                        if let Ok(updates) = &got {
                            answerer.answer_the_taps(updates);
                        }
                        let failed = got.is_err();
                        let brought = matches!(&got, Ok(updates) if updates.as_array().is_some_and(|u| !u.is_empty()));
                        let mut held = lock(&listener);
                        held.take_the_asks_reply(ask, got, received_at);
                        let confirmed_nothing = held.the_ask_to_make().is_some_and(|next| next.offset == ask.offset);
                        drop(held);
                        // An update whose work is not yet done stays unconfirmed
                        // and would come back at once; it is asked for again
                        // after one read, when its work may be done (F3, piece 3).
                        // `Telegram` C6c: failed polls must not spin.
                        if failed || (brought && confirmed_nothing) {
                            std::thread::sleep(THE_READ_CADENCE);
                        }
                    }
                }
            }
        });
    }
    while !stop.load(Ordering::SeqCst) {
        let started = Instant::now();
        {
            let mut held = lock(&listener);
            each_turn(&mut held);
            held.a_turn();
        }
        std::thread::sleep(THE_READ_CADENCE.saturating_sub(started.elapsed()));
    }
    let _ = sender.join();
    let _ = uploader.join();
}

#[cfg(test)]
mod tests {
    //! **A fleet on a simulated conversation.** The simulation keeps the
    //! observed ground of `Telegram` §3: the newest ask wins and an older open
    //! ask is refused for conflict; a pin is a stack and produces an update
    //! carrying the pinned message; a re-pin of a pinned message produces
    //! nothing (B19); `getChat` reports the most recent pinned message **by
    //! sending date** (B13), not the one pinned last.
    use super::*;
    use crate::board::instructions::THE_DEFAULT_RESOLUTION_DEADLINE;
    use crate::pacing::Waits;
    use crate::transport::{ReachesTelegram, WhatACallCarries};
    use crate::worker_state::InMemory;
    use serde_json::json;

    const CHAT: i64 = 4242;

    #[derive(Default)]
    struct TheConversation {
        next_message: i64,
        next_update: i64,
        texts: HashMap<i64, String>,
        pins: Vec<i64>,
        updates: Vec<Value>,
        confirmed_below: i64,
        open_ask: Option<String>,
        refused_next: HashSet<String>,
        webhook: String,
        cut: HashSet<String>,
        heard: Vec<(String, String, Value)>,
        next_expired_commands_notice_error: Option<i64>,
        /// How many reads after an unpin that took a pin away report nothing
        /// pinned — what the second live watch of 2026-09-14 most likely met.
        /// Zero is the old stand-in.
        blind_reads_after_an_unpin: usize,
        blind_for: usize,
        /// **The same lag measured on the machines' clock**: for this long
        /// after an unpin that took a pin away, every read reports nothing
        /// pinned. Added 2026-10-18 for the spaced reads (B3, B11): reads
        /// made back to back, with the clock standing still, never outlast
        /// it; reads spaced on the clock do.
        blind_seconds_after_an_unpin: Duration,
        blind_until: Duration,
        /// **How many reads after the next pin miss it**, reporting the pin
        /// beneath — Sources entry 86's older reading, as a claimant's
        /// read-back would meet it (B3). Taken by the next pin.
        the_next_pin_is_missed_by: usize,
        missed: Option<(i64, usize)>,
        /// Each message's spoiler as last sent or edited (B25).
        entities: HashMap<i64, Value>,
        /// **B25: where set, a pin update and `getChat` hand back the pinned
        /// message's text with no entity list**, which Telegram's pages do not
        /// promise either way. Unset, they carry it.
        reads_drop_the_marking: bool,
        /// **R16**: the taps each caller was handed and has not yet answered,
        /// and every answer made, by caller and tap.
        taps_owed: HashMap<String, Vec<String>>,
        answered: Vec<(String, String)>,
        /// **R16 as changed 2026-11-13**: the words each tap was answered with.
        answer_words: HashMap<String, String>,
        /// **How long a file upload takes on the machines' clock.** Zero is
        /// instant. A call whose bound runs out first ends at its bound, not
        /// reached, as the real client does. **The upload waits for the clock
        /// to move rather than moving it**, so it can run on its own thread
        /// beside the rounds (C6b).
        an_upload_takes: Duration,
        uploads_cut: usize,
        uploads_arrived: usize,
        /// **`Telegram` B19 and B18 — every pin's line still in the
        /// conversation**, by the line's own identity: when it was written on
        /// the machines' clock, whether a person made the pin, what was
        /// pinned, and how many calls had been heard when it was written.
        lines: HashMap<i64, ALine>,
        /// Every pin's line ever written, deleted or not.
        written: HashMap<i64, ALine>,
        /// The lines a `deleteMessage` took away, in order.
        deleted: Vec<i64>,
        /// The lines a `deleteMessage` was refused for, in order.
        refused_deletions: Vec<i64>,
        /// The messages the user typed, whose sender is not a bot.
        from_the_user: HashSet<i64>,
        /// How many of the next `deleteMessage` calls reach nothing.
        the_next_deletions_reach_nothing: usize,
        /// **The updates confirmed, each by its own identity**: *"An update
        /// is considered confirmed as soon as getUpdates is called with an
        /// offset higher than its update_id"* (`https://core.telegram.org/bots/api`,
        /// getUpdates, read 2026-11-12). Kept one by one, since identifiers
        /// may start again lower after a week with no update (the same page,
        /// `Update.update_id`).
        confirmed: HashSet<i64>,
        /// **Sitting 6: this caller's next pin of a board waits** until
        /// `the_held_pin_goes`, so a test can let another machine take a turn
        /// between a claimant's copy of the board and its pin (B3).
        hold_the_pin_of_a_board_by: Option<String>,
        a_pin_is_held: bool,
        the_held_pin_goes: bool,
        /// **The sitting 6 follow-up: how many more unpins of a message reach
        /// nothing**, by the message's identity (B3's unpin of an old board).
        unpins_reach_nothing: HashMap<i64, usize>,
        /// **How many of a caller's next pins of a message that is not a
        /// board reach nothing** — its machinery message's (B10).
        machinery_pins_reach_nothing: HashMap<String, usize>,
    }

    /// One pin's line.
    #[derive(Debug, Clone, Copy)]
    struct ALine {
        at: Duration,
        by_a_person: bool,
        pinned: i64,
        heard_at: usize,
    }

    /// **`Sources` entry 87: a message can be deleted only if it was sent less
    /// than 48 hours ago.** The stand-in refuses a line this old or older.
    const TWO_DAYS: Duration = Duration::from_secs(48 * 60 * 60);

    impl TheConversation {
        /// **A pin, as Telegram makes one**: a message going from unpinned to
        /// pinned writes a line and an update whose service message carries
        /// the line's own identity, who pinned, when, and the pinned message
        /// (B19; `Sources` entries 43 and 49). A pin of a message already
        /// pinned writes nothing.
        fn a_pin(&mut self, id: i64, now: Duration, by_a_person: bool) {
            if self.pins.contains(&id) {
                return;
            }
            let pinned = self.the_pinned_message(id);
            self.pins.push(id);
            self.next_update += 1;
            let update = self.next_update;
            let line = 50_000 + update;
            let written = ALine { at: now, by_a_person, pinned: id, heard_at: self.heard.len() };
            self.lines.insert(line, written);
            self.written.insert(line, written);
            self.updates.push(json!({ "update_id": update, "message": { "message_id": line, "chat": { "id": CHAT },
                "from": { "is_bot": !by_a_person }, "date": now.as_secs(), "pinned_message": pinned } }));
        }
        /// The lines still standing that a pin of the bot's own wrote.
        fn the_bots_lines_standing(&self) -> Vec<i64> {
            let mut standing: Vec<i64> = self.lines.iter().filter(|(_, l)| !l.by_a_person).map(|(id, _)| *id).collect();
            standing.sort();
            standing
        }
        /// How many calls of this method were heard.
        fn how_many(&self, method: &str) -> usize {
            self.heard.iter().filter(|(_, m, _)| m == method).count()
        }
        /// **`Telegram` R16, enforced by the stand-in: fails the test where a
        /// caller handed a tap from the proved conversation makes any other
        /// call before answering it, where an answer carries anything but the
        /// tap's identifier, or where a caller answers a tap it was not handed
        /// or answers one twice.** So a tap routed before it is answered, or
        /// answered by its owner rather than its receiver, fails.
        fn the_taps_are_answered_first(&mut self, caller: &str, method: &str, fields: &Value) {
            let owed = self.taps_owed.entry(caller.to_string()).or_default();
            if method != "answerCallbackQuery" {
                assert!(owed.is_empty(), "R16: {caller} made a {method} call before answering the taps it was handed: {owed:?}");
                return;
            }
            // **R16 as changed 2026-11-13: the tap's identifier and a few
            // words**, within Telegram's 0-200 characters, and nothing else.
            let carried = fields.as_object().map_or(0, |f| f.len());
            let text = fields.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            assert!(
                carried == 2 && fields.get("callback_query_id").is_some() && !text.is_empty() && text.chars().count() <= 200,
                "R16: an answer carried other than the tap's identifier and its words: {fields}"
            );
            let id = fields["callback_query_id"].as_str().unwrap_or_default().to_string();
            let Some(at) = owed.iter().position(|o| *o == id) else {
                panic!("R16: {caller} answered tap {id}, which it was not handed or had already answered");
            };
            owed.remove(at);
            self.answer_words.insert(id.clone(), text);
            self.answered.push((caller.to_string(), id));
        }
        /// The taps from the proved conversation an ask hands a caller, which
        /// it has not already answered.
        fn owe_the_taps(&mut self, caller: &str, handed: &[Value]) {
            for update in handed {
                if update.pointer("/callback_query/message/chat/id").and_then(Value::as_i64) != Some(CHAT) {
                    continue;
                }
                let Some(id) = update.pointer("/callback_query/id").and_then(Value::as_str) else { continue };
                if self.answered.iter().any(|(c, i)| c == caller && i == id) {
                    continue;
                }
                let owed = self.taps_owed.entry(caller.to_string()).or_default();
                if !owed.iter().any(|o| o == id) {
                    owed.push(id.to_string());
                }
            }
        }
        /// **R16: nothing handed to this caller is left unanswered.**
        fn nothing_is_owed_by(&self, caller: &str) {
            let owed = self.taps_owed.get(caller);
            assert!(owed.is_none_or(Vec::is_empty), "R16: {caller} left taps unanswered: {owed:?}");
        }
        fn keep_the_marking(&mut self, id: i64, fields: &Value) {
            match fields.get("entities") {
                Some(entities) => self.entities.insert(id, entities.clone()),
                None => self.entities.remove(&id),
            };
        }
        /// The pinned message as a read hands it back.
        fn the_pinned_message(&self, id: i64) -> Value {
            let from_a_bot = !self.from_the_user.contains(&id);
            let mut pinned = json!({ "message_id": id, "from": { "is_bot": from_a_bot }, "text": self.texts[&id] });
            if let Some(entities) = self.entities.get(&id).filter(|_| !self.reads_drop_the_marking) {
                pinned["entities"] = entities.clone();
            }
            pinned
        }
    }

    #[derive(Default)]
    struct Sim(Mutex<TheConversation>);

    impl Sim {
        fn state(&self) -> MutexGuard<'_, TheConversation> {
            lock(&self.0)
        }
        fn a_message_from_the_bot(&self, text: &str) -> i64 {
            let mut s = self.state();
            s.next_message += 1;
            let id = s.next_message;
            s.texts.insert(id, text.to_string());
            id
        }
        /// A message the user typed in the conversation, which is not handed
        /// to anyone as an update (only its pin is, in these tests).
        fn a_message_from_the_user(&self, text: &str) -> i64 {
            let mut s = self.state();
            s.next_message += 1;
            let id = s.next_message;
            s.texts.insert(id, text.to_string());
            s.from_the_user.insert(id);
            id
        }
        /// **The user pins a message** — theirs or the bot's — at `now`.
        fn the_user_pins(&self, id: i64, now: Duration) {
            self.state().a_pin(id, now, true);
        }
        /// **A pin of the bot's own**, made at `now` by no machine of the
        /// test's — as one made by a machine that has since gone.
        fn the_bot_pins(&self, id: i64, now: Duration) {
            self.state().a_pin(id, now, false);
        }
        /// **The user deletes a message** — the board, say. Telegram reads
        /// the slot as absent after a pinned message is deleted (`Telegram`
        /// §3's observed ground), and a pin or edit of it is refused.
        fn the_user_deletes(&self, id: i64) {
            let mut s = self.state();
            s.texts.remove(&id);
            s.entities.remove(&id);
            s.pins.retain(|p| *p != id);
        }
        fn an_update(&self, chat: i64, text: &str) {
            self.a_message_at(chat, text, None);
        }
        fn a_message_at(&self, chat: i64, text: &str, date: Option<u64>) -> i64 {
            let mut s = self.state();
            s.next_update += 1;
            let id = s.next_update;
            let mut update = json!({ "update_id": id, "message": { "message_id": 9000 + id, "chat": { "id": chat }, "text": text } });
            if let Some(date) = date {
                update["message"]["date"] = json!(date);
            }
            s.updates.push(update);
            id
        }
        /// A tap on a button of message 1, in `chat`; gives back its update.
        fn the_user_taps(&self, chat: i64, callback: &str) -> i64 {
            let mut s = self.state();
            s.next_update += 1;
            let id = s.next_update;
            s.updates.push(json!({ "update_id": id, "callback_query": { "id": callback, "data": "d",
                "message": { "message_id": 1, "chat": { "id": chat } } } }));
            id
        }
        fn the_board_on_top(&self) -> Option<TheBoard> {
            let s = self.state();
            let top = s.pins.iter().max()?;
            match what_is_pinned(&json!({ "pinned_message": { "message_id": top, "from": { "is_bot": true }, "text": s.texts[top] } })) {
                WhatIsPinned::ABoard { board, .. } => Some(board),
                _ => None,
            }
        }
    }

    struct ACaller {
        name: String,
        sim: Arc<Sim>,
        clock: Arc<ItsClock>,
    }

    fn refused(code: i64, description: &str) -> Result<String, String> {
        Ok(json!({ "ok": false, "error_code": code, "description": description }).to_string())
    }
    fn accepted(result: Value) -> Result<String, String> {
        Ok(json!({ "ok": true, "result": result }).to_string())
    }

    impl ReachesTelegram for ACaller {
        fn call(&self, method: &str, carries: &WhatACallCarries, bound: Duration) -> Result<String, String> {
            let fields = match carries {
                WhatACallCarries::Fields(f) => Value::Object(f.clone()),
                _ => json!({}),
            };
            let mut s = self.sim.state();
            let pins_a_board = method == "pinChatMessage"
                && fields
                    .get("message_id")
                    .and_then(Value::as_i64)
                    .and_then(|id| s.texts.get(&id))
                    .is_some_and(|text| {
                        matches!(
                            what_is_pinned(&json!({ "pinned_message": { "message_id": 1, "from": { "is_bot": true }, "text": text } })),
                            WhatIsPinned::ABoard { .. }
                        )
                    });
            if pins_a_board && s.hold_the_pin_of_a_board_by.as_deref() == Some(self.name.as_str()) {
                s.hold_the_pin_of_a_board_by = None;
                s.a_pin_is_held = true;
                drop(s);
                let given = Instant::now();
                while !self.sim.state().the_held_pin_goes {
                    assert!(given.elapsed() < Duration::from_secs(30), "the held pin was never let go");
                    std::thread::sleep(Duration::from_millis(1));
                }
                s = self.sim.state();
            }
            s.heard.push((self.name.clone(), method.to_string(), fields.clone()));
            s.the_taps_are_answered_first(&self.name, method, &fields);
            if method == "sendDocument" {
                let takes = s.an_upload_takes;
                drop(s);
                let ends = *lock(&self.clock.0) + takes.min(bound);
                let given = Instant::now();
                while *lock(&self.clock.0) < ends {
                    assert!(given.elapsed() < Duration::from_secs(30), "the machines' clock never reached the upload's end");
                    std::thread::sleep(Duration::from_millis(1));
                }
                let mut s = self.sim.state();
                if takes > bound {
                    s.uploads_cut += 1;
                    return Err("the call's bound passed".into());
                }
                s.uploads_arrived += 1;
                s.next_message += 1;
                return accepted(json!({ "message_id": s.next_message }));
            }
            if s.cut.contains(&self.name) {
                return Err("the line is cut".into());
            }
            let id = fields.get("message_id").and_then(Value::as_i64).unwrap_or(0);
            if method == "unpinChatMessage" {
                if let Some(left) = s.unpins_reach_nothing.get_mut(&id).filter(|left| **left > 0) {
                    *left -= 1;
                    return Err("the unpin reached nothing".into());
                }
            }
            if method == "pinChatMessage" && !pins_a_board {
                if let Some(left) = s.machinery_pins_reach_nothing.get_mut(&self.name).filter(|left| **left > 0) {
                    *left -= 1;
                    return Err("the pin reached nothing".into());
                }
            }
            // `Telegram` B24: every pin and every board or machinery message is
            // silent; a message composed for the user is not.
            let silent = fields.get("disable_notification") == Some(&json!(true));
            match method {
                "pinChatMessage" => assert!(silent, "a pin was sent without disable_notification"),
                "sendMessage" if fields["text"].as_str().is_some_and(|t| t.starts_with(crate::board::text::THE_HEAD)) => {
                    assert!(silent, "a machinery message was sent with its notification")
                }
                "sendMessage" => assert!(fields.get("disable_notification").is_none(), "a message for the user was sent silently"),
                _ => {}
            }
            // `Telegram` B25: every board and machinery send or edit carries its
            // spoiler after the head, and nothing for the user carries one.
            crate::board::text::tests::the_spoiler_is_right(method, &fields);
            if matches!(method, "sendMessage" | "editMessageText")
                && fields["text"].as_str().is_some_and(|text| text.contains(EXPIRED_COMMANDS_HEADING))
            {
                match s.next_expired_commands_notice_error.take() {
                    Some(0) => return Err("the line is down".into()),
                    Some(code) => return refused(code, "the notice was refused"),
                    None => {}
                }
            }
            match method {
                "sendMessage" => {
                    s.next_message += 1;
                    let id = s.next_message;
                    let text = fields["text"].as_str().unwrap().to_string();
                    s.texts.insert(id, text);
                    s.keep_the_marking(id, &fields);
                    accepted(json!({ "message_id": id }))
                }
                "editMessageText" => {
                    if !s.texts.contains_key(&id) {
                        return refused(400, "Bad Request: message to edit not found");
                    }
                    s.texts.insert(id, fields["text"].as_str().unwrap().to_string());
                    s.keep_the_marking(id, &fields);
                    accepted(json!({ "message_id": id }))
                }
                "pinChatMessage" => {
                    if !s.texts.contains_key(&id) {
                        return refused(400, "Bad Request: message to pin not found");
                    }
                    let now = *lock(&self.clock.0);
                    if !s.pins.contains(&id) && s.the_next_pin_is_missed_by > 0 {
                        let reads = std::mem::take(&mut s.the_next_pin_is_missed_by);
                        s.missed = Some((id, reads));
                    }
                    s.a_pin(id, now, false);
                    accepted(json!(true))
                }
                // **`Telegram` B18, enforced by the stand-in**: the test fails
                // where a pinned message, any message that is not a pin's line,
                // or a line from a pin the user made is asked to be deleted. A
                // line written 48 hours or more before is refused and stays
                // (`Sources` entry 87).
                "deleteMessage" if s.the_next_deletions_reach_nothing > 0 => {
                    s.the_next_deletions_reach_nothing -= 1;
                    Err("the line is down".into())
                }
                "deleteMessage" => {
                    assert!(!s.pins.contains(&id), "B18: pinned message {id} was asked to be deleted");
                    assert!(!s.texts.contains_key(&id), "B18: message {id}, which is not a pin's line, was asked to be deleted");
                    let Some(line) = s.lines.get(&id).copied() else {
                        return refused(400, "Bad Request: message to delete not found");
                    };
                    assert!(!line.by_a_person, "B18: line {id}, of a pin the user made, was asked to be deleted");
                    if lock(&self.clock.0).saturating_sub(line.at) >= TWO_DAYS {
                        s.refused_deletions.push(id);
                        return refused(400, "Bad Request: message can't be deleted");
                    }
                    s.lines.remove(&id);
                    s.deleted.push(id);
                    accepted(json!(true))
                }
                "unpinChatMessage" => {
                    if s.pins.contains(&id) {
                        s.blind_for = s.blind_reads_after_an_unpin;
                        s.blind_until = *lock(&self.clock.0) + s.blind_seconds_after_an_unpin;
                    }
                    s.pins.retain(|p| *p != id);
                    accepted(json!(true))
                }
                "getChat" if s.blind_for > 0 => {
                    s.blind_for -= 1;
                    accepted(json!({ "id": CHAT }))
                }
                "getChat" if *lock(&self.clock.0) < s.blind_until => accepted(json!({ "id": CHAT })),
                "getChat" if s.missed.is_some_and(|(_, reads)| reads > 0) => {
                    let (hidden, reads) = s.missed.take().unwrap();
                    s.missed = Some((hidden, reads - 1));
                    match s.pins.iter().filter(|p| **p != hidden).max() {
                        Some(top) => accepted(json!({ "id": CHAT, "pinned_message": s.the_pinned_message(*top) })),
                        None => accepted(json!({ "id": CHAT })),
                    }
                }
                "getChat" => match s.pins.iter().max() {
                    Some(top) => accepted(json!({ "id": CHAT, "pinned_message": s.the_pinned_message(*top) })),
                    None => accepted(json!({ "id": CHAT })),
                },
                "getUpdates" => {
                    if !s.webhook.is_empty() {
                        return refused(409, "Conflict: can't use getUpdates method while webhook is active; use deleteWebhook to delete the webhook first");
                    }
                    if s.refused_next.remove(&self.name) {
                        return refused(409, "Conflict: terminated by other getUpdates request; make sure that only one bot instance is running");
                    }
                    if let Some(open) = s.open_ask.clone().filter(|o| *o != self.name) {
                        s.refused_next.insert(open);
                    }
                    s.open_ask = Some(self.name.clone());
                    let offset = fields.get("offset").and_then(Value::as_i64);
                    if let Some(offset) = offset {
                        s.confirmed_below = s.confirmed_below.max(offset);
                        let now_confirmed: Vec<i64> =
                            s.updates.iter().map(|u| u["update_id"].as_i64().unwrap()).filter(|id| *id < offset).collect();
                        s.confirmed.extend(now_confirmed);
                    }
                    let waiting: Vec<Value> = s
                        .updates
                        .iter()
                        .filter(|u| {
                            let id = u["update_id"].as_i64().unwrap();
                            !s.confirmed.contains(&id) && offset.is_none_or(|offset| id >= offset)
                        })
                        .take(100)
                        .cloned()
                        .collect();
                    s.owe_the_taps(&self.name, &waiting);
                    accepted(Value::Array(waiting))
                }
                "getWebhookInfo" => accepted(json!({ "url": s.webhook })),
                "deleteWebhook" => {
                    s.webhook.clear();
                    accepted(json!(true))
                }
                _ => accepted(json!(true)),
            }
        }
    }

    struct ItsClock(Mutex<Duration>);
    impl ReadsItsOwnClock for ItsClock {
        fn now(&self) -> Duration {
            *lock(&self.0)
        }
        fn the_moment(&self) -> String {
            format!("t+{}", lock(&self.0).as_secs())
        }
        /// The machines' clock moves on by the pause, as it would.
        fn pause(&self, how_long: Duration) {
            *lock(&self.0) += how_long;
        }
        /// The same clock, as a date.
        fn the_seconds_since_1970(&self) -> Option<u64> {
            Some(1_800_000_000 + lock(&self.0).as_secs())
        }
    }

    struct NoWaits;
    impl Waits for NoWaits {
        fn wait(&self, _: Duration) {}
    }

    type Acted = Arc<Mutex<Vec<(String, String)>>>;

    /// **B9 as `ActsOnAnInstruction::act_once` states it**: the outcome recorded
    /// beside the identity, and a repeat acting on nothing. **An operation in
    /// `fails_once` fails its first try with nothing recorded**, as a command
    /// path that reached nothing would.
    struct RecordsActs {
        machine: String,
        recorded: HashSet<String>,
        acted: Acted,
        fails_once: Arc<Mutex<HashSet<String>>>,
        tries: Arc<Mutex<Vec<String>>>,
    }
    impl ActsOnAnInstruction for RecordsActs {
        fn act_once(&mut self, entry: &AnEntry) -> Result<(), String> {
            if self.recorded.contains(&entry.operation) {
                return Ok(());
            }
            lock(&self.tries).push(entry.operation.clone());
            if lock(&self.fails_once).remove(&entry.operation) {
                return Err("the act reached nothing, and nothing was recorded".into());
            }
            lock(&self.acted).push((self.machine.clone(), entry.operation.clone()));
            self.recorded.insert(entry.operation.clone());
            Ok(())
        }
    }

    /// Records what is handed on. **A tap is refused the first time**, so F3
    /// brings its update back, **and fails the test where the process handing
    /// it on has not already answered it** (R16).
    struct RecordsHandedOn {
        handed_on: Arc<Mutex<Vec<i64>>>,
        name: String,
        sim: Arc<Sim>,
        taps_refused_once: HashSet<i64>,
    }
    impl HandsOn for RecordsHandedOn {
        fn an_update_from_the_conversation(&mut self, update: &Value) -> Result<(), String> {
            let update_id = update["update_id"].as_i64().unwrap();
            if let Some(tap) = update.pointer("/callback_query/id").and_then(Value::as_str) {
                assert!(
                    self.sim.state().answered.iter().any(|(c, t)| *c == self.name && t == tap),
                    "R16: {} routed tap {tap} before answering it",
                    self.name
                );
                if self.taps_refused_once.insert(update_id) {
                    return Err("not yet".into());
                }
            }
            lock(&self.handed_on).push(update_id);
            Ok(())
        }
    }

    struct AMember {
        name: String,
        listener: TheListener,
        queue: Arc<TheSendQueue>,
        alive: bool,
    }

    struct AFleet {
        sim: Arc<Sim>,
        clock: Arc<ItsClock>,
        members: Vec<AMember>,
        acted: Acted,
        handed_on: Arc<Mutex<Vec<i64>>>,
        fails_once: Arc<Mutex<HashSet<String>>>,
        tries: Arc<Mutex<Vec<String>>>,
    }

    impl AFleet {
        fn new() -> AFleet {
            AFleet {
                sim: Arc::new(Sim::default()),
                clock: Arc::new(ItsClock(Mutex::new(Duration::ZERO))),
                members: Vec::new(),
                acted: Arc::default(),
                handed_on: Arc::default(),
                fails_once: Arc::default(),
                tries: Arc::default(),
            }
        }

        fn start(&mut self, name: &str) {
            self.start_keeping_its_state_in(name, Box::new(InMemory::with_routing_key(&format!("key-{name}"))));
        }

        /// The same, with the store handed in.
        fn start_keeping_its_state_in(&mut self, name: &str, store: Box<dyn TheTelegramWorkersState>) {
            let client = TheClient::over(Arc::new(ACaller { name: name.into(), sim: self.sim.clone(), clock: self.clock.clone() }));
            let queue = Arc::new(TheSendQueue::new(client.clone(), Arc::new(NoWaits)));
            let listener = TheListener::new(WhatTheListenerIsHanded {
                client,
                queue: queue.clone(),
                clock: self.clock.clone(),
                me: WhoThisMachineIs { machine: name.into(), display: format!("Server {name}").into() },
                settings: TheSettings::for_the_conversation(CHAT),
                store,
                actor: Box::new(RecordsActs {
                    machine: name.into(),
                    recorded: HashSet::new(),
                    acted: self.acted.clone(),
                    fails_once: self.fails_once.clone(),
                    tries: self.tries.clone(),
                }),
                hands_on: Box::new(RecordsHandedOn {
                    handed_on: self.handed_on.clone(),
                    name: name.into(),
                    sim: self.sim.clone(),
                    taps_refused_once: HashSet::new(),
                }),
                notes: Box::new(|_| {}),
            });
            self.members.push(AMember { name: name.into(), listener, queue, alive: true });
        }

        fn member(&mut self, name: &str) -> &mut AMember {
            self.members.iter_mut().find(|m| m.name == name).unwrap()
        }

        /// One member's turn, then its ask, **with nothing it was handed left
        /// unanswered** (R16).
        fn a_turn_of(&mut self, name: &str) {
            let member = self.members.iter_mut().find(|m| m.name == name).unwrap();
            member.listener.a_turn();
            if let Some(ask) = member.listener.the_ask_to_make() {
                let got = member.listener.client().get_updates(ask.offset, ask.wait_seconds);
                member.listener.what_the_ask_brought(ask, got);
            }
            self.sim.state().nothing_is_owed_by(name);
        }

        /// One read cadence: every live member's turn, then its ask.
        fn a_round(&mut self) {
            let alive: Vec<String> = self.members.iter().filter(|m| m.alive).map(|m| m.name.clone()).collect();
            for name in alive {
                self.a_turn_of(&name);
            }
            *lock(&self.clock.0) += THE_READ_CADENCE;
        }

        fn rounds_until(&mut self, most: usize, done: impl Fn(&AFleet) -> bool) -> Option<usize> {
            for round in 0..most {
                if done(self) {
                    return Some(round);
                }
                self.a_round();
            }
            done(self).then_some(most)
        }

        fn holders(&self) -> Vec<String> {
            self.members.iter().filter(|m| m.alive && m.listener.is_holding()).map(|m| m.name.clone()).collect()
        }
    }

    fn a_fleet_with_one_holder(names: &[&str]) -> (AFleet, String) {
        a_fleet_with_one_holder_reading(names, false)
    }

    /// The same, on a conversation whose reads drop the spoiler (B25) where
    /// `reads_drop_the_marking` is set, from before the first machine starts.
    fn a_fleet_with_one_holder_reading(names: &[&str], reads_drop_the_marking: bool) -> (AFleet, String) {
        let mut fleet = AFleet::new();
        fleet.sim.state().reads_drop_the_marking = reads_drop_the_marking;
        for name in names {
            fleet.start(name);
        }
        // **Since 2026-10-18 the machines that do not hold announce only once
        // they have seen the holder's first renewal** (B14), about fifty
        // seconds after it claims: the bound was 60 rounds.
        fleet
            .rounds_until(100, |f| {
                f.holders().len() == 1
                    && f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == f.members.len())
            })
            .expect("one machine holds and every machine is on the roster");
        let holder = fleet.holders().remove(0);
        (fleet, holder)
    }

    /// **The milestone's second half, first watch: one holds, the rest stand
    /// down, and the heartbeat moves inside every stated interval.**
    #[test]
    fn one_machine_holds_and_the_rest_stand_down() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b", "c"]);
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.holder, holder);
        for _ in 0..30 {
            fleet.a_round();
            assert_eq!(fleet.holders(), vec![holder.clone()]);
        }
        assert_ne!(fleet.sim.the_board_on_top().unwrap().heartbeat, board.heartbeat);
        // B11 and B20: the machinery pins were popped and the board is the one pin.
        assert_eq!(fleet.sim.state().pins.len(), 1);
    }

    /// **`Telegram` R16 and P2: a tap is answered by the process that received
    /// it, with nothing but its identifier, before it is handed on, and once**
    /// — though its update comes back (F3). A tap from another conversation is
    /// neither answered nor handed on. The stand-in fails the test on any call
    /// made before the answer; the hand-on fails it where the tap is routed
    /// first.
    #[test]
    fn a_tap_is_answered_by_the_process_that_received_it_before_it_is_handed_on() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b", "c"]);
        let here = fleet.sim.the_user_taps(CHAT, "tap-here");
        let elsewhere = fleet.sim.the_user_taps(999, "tap-elsewhere");
        fleet
            .rounds_until(10, |f| lock(&f.handed_on).contains(&here))
            .expect("the tap was handed on");
        for _ in 0..5 {
            fleet.a_round();
        }
        assert_eq!(fleet.sim.state().answered, [(holder, "tap-here".to_string())]);
        assert_eq!(lock(&fleet.handed_on).iter().filter(|u| **u == here).count(), 1);
        assert!(!lock(&fleet.handed_on).contains(&elsewhere), "P2: another conversation's tap was handed on");
        let answers = fleet.sim.state().heard.iter().filter(|(_, m, _)| m == "answerCallbackQuery").count();
        assert_eq!(answers, 1, "R16: a tap is answered once, and another conversation's never");
    }

    /// **`Telegram` C6 and C6b: a long upload runs whole in its own lane, and
    /// the holder's heartbeat is never deferred past the renewal interval.**
    /// Piece 7's finding, watched on the fleet: the holder uploads back to back,
    /// each upload taking 120 seconds on the machines' clock — past two of the
    /// holder's renewals — on its own thread, while every machine takes its
    /// turns and the others read the board (B13) and ask when its heartbeat has
    /// not changed for a full interval (B5). **Before the upload lane the slot
    /// moved in the first round**, and once the send queue cut the upload at the
    /// renewal the slot stayed but no upload ever arrived. Now the slot stays
    /// and every upload arrives, none cut.
    #[test]
    fn a_long_upload_runs_whole_beside_the_heartbeat_and_the_slot_stays_with_its_holder() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b", "c"]);
        fleet.sim.state().an_upload_takes = Duration::from_secs(120);
        let the_others: Vec<String> = fleet.members.iter().map(|m| m.name.clone()).filter(|n| *n != holder).collect();
        let queue = fleet.member(&holder).queue.clone();
        let mut uploading: Option<std::thread::JoinHandle<bool>> = None;
        let mut offered = 0;
        // **The machines' clock is moved by hand here, so none of it may be
        // spent on an upload that has not started.** The upload waits for the
        // clock rather than moving it, and its 120 seconds are counted from the
        // moment the send reaches the line — so every round taken between the
        // spawn and that moment is a round the upload does not get. A thread
        // just spawned can wait a long while for a core, and on a loaded
        // four-core runner that wait ran to most of the 150 rounds: one upload
        // was offered where three were meant to be, and the clause below — two
        // at least, one behind the other — read as broken when nothing was.
        // So the rounds do not begin until the send is in the stand-in's hands,
        // which makes the count below a count of the upload's own seconds
        // rather than a hope about real ones.
        let sends_begun = |f: &AFleet| f.sim.state().heard.iter().filter(|(_, m, _)| m == "sendDocument").count();
        // 150 reads: 300 seconds on the machines' clock, and an upload takes 60
        // of them, so three are offered and the first two run whole.
        for round in 0..150 {
            if uploading.as_ref().is_none_or(|u| u.is_finished()) {
                if let Some(ended) = uploading.take() {
                    assert!(ended.join().unwrap());
                }
                queue.offer_an_upload(Box::new(|c: &TheClient| {
                    c.send_document(CHAT, "what the render printed.txt", vec![0; 64], None, None)
                }));
                offered += 1;
                let queue = queue.clone();
                uploading = Some(std::thread::spawn(move || queue.send_the_next_upload()));
                let waited = Instant::now();
                while sends_begun(&fleet) < offered {
                    assert!(waited.elapsed() < Duration::from_secs(30), "the upload never reached the line");
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            for name in &the_others {
                fleet.a_turn_of(name);
            }
            fleet.a_turn_of(&holder);
            *lock(&fleet.clock.0) += THE_READ_CADENCE;
            assert_eq!(fleet.holders(), vec![holder.clone()], "C6: the slot moved from a live holder in round {round}");
        }
        let last = uploading.take().unwrap();
        while !last.is_finished() {
            *lock(&fleet.clock.0) += THE_READ_CADENCE;
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(last.join().unwrap());
        let s = fleet.sim.state();
        assert!(offered >= 2, "two uploads at least, one behind the other");
        assert_eq!(s.uploads_cut, 0, "C6b: an upload is never cut for the heartbeat");
        assert_eq!(s.uploads_arrived, offered, "C6b: every upload runs to its end");
    }

    /// **The rest of the milestone's second half**: the holder killed and the
    /// slot moving within one interval and a read; an instruction surviving the
    /// killing of its sender and of the holder, acknowledged once by its
    /// addressee; the pins popped back to the board; and the old board unpinned
    /// by its identity only after the new board was pinned.
    #[test]
    fn an_instruction_survives_its_sender_and_its_holder_and_is_acknowledged() {
        an_instruction_survives_its_sender_and_its_holder(false);
    }

    /// **`Telegram` B25: no reader relies on the spoiler.** The same watch —
    /// a hand-over, a proposal taken in from its pin update, the janitor's pops
    /// and every read-back — on a conversation whose pin updates and `getChat`
    /// hand back the text with no entity list.
    #[test]
    fn the_same_holds_when_reads_hand_back_no_spoiler() {
        an_instruction_survives_its_sender_and_its_holder(true);
    }

    fn an_instruction_survives_its_sender_and_its_holder(reads_drop_the_marking: bool) {
        let (mut fleet, holder) = a_fleet_with_one_holder_reading(&["a", "b", "c"], reads_drop_the_marking);
        let sender = ["a", "b", "c"].into_iter().find(|n| *n != holder).unwrap().to_string();
        let survivor = ["a", "b", "c"].into_iter().find(|n| *n != holder && *n != sender).unwrap().to_string();
        let entry = an_action_for("d", "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member(&sender).listener.propose(entry);
        fleet
            .rounds_until(20, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == operation)))
            .expect("the proposal was accepted onto the board");
        let old_board_id = *fleet.sim.state().pins.iter().max().unwrap();

        fleet.member(&sender).alive = false;
        fleet.member(&holder).alive = false;
        let rounds = fleet
            .rounds_until(60, |f| f.holders() == vec![survivor.clone()])
            .expect("the survivor took the slot");
        assert!(rounds as u64 * 2 <= 60 + 2 * 4, "the slot moved after {} seconds", rounds * 2);
        let board = fleet.sim.the_board_on_top().unwrap();
        assert!(board.instructions.iter().any(|e| e.operation == operation), "the instruction survived");

        fleet.start("d");
        fleet
            .rounds_until(30, |f| {
                f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()) && f.sim.state().pins.len() == 1
            })
            .expect("acknowledged, trimmed, and the pins popped back to the board");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(*lock(&fleet.acted), vec![("d".to_string(), operation)], "acted on once");

        let s = fleet.sim.state();
        let unpins: Vec<usize> = s.heard.iter().enumerate()
            .filter(|(_, (_, m, f))| m == "unpinChatMessage" && f["message_id"] == json!(old_board_id))
            .map(|(at, _)| at).collect();
        let new_board_id = *s.pins.iter().max().unwrap();
        let pinned_new = s.heard.iter().position(|(_, m, f)| m == "pinChatMessage" && f["message_id"] == json!(new_board_id)).unwrap();
        assert!(!unpins.is_empty() && unpins.iter().all(|at| *at > pinned_new));
        assert!(s.heard.iter().all(|(_, m, f)| m != "unpinChatMessage" || f.get("message_id").is_some()));
        // B18: nothing deleted but pins' lines (the stand-in fails any other
        // deletion), and every line a pin of Smoozy's wrote is gone. B16 and
        // B23: everything pinned opens with the head.
        assert!(s.heard.iter().all(|(_, m, _)| !m.starts_with("delete") || m == "deleteMessage"));
        assert!(!s.deleted.is_empty());
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new(), "B18: every line Smoozy's pins wrote is deleted");
        for (_, m, f) in &s.heard {
            if m == "pinChatMessage" {
                let id = f["message_id"].as_i64().unwrap();
                assert!(s.texts[&id].starts_with("Smoozy \u{2014} server coordination"));
            }
        }
        // B25: the pin updates carried the spoiler exactly where the stand-in
        // was set to keep it, so the dropped run really read without it.
        let carried = s.updates.iter().filter(|u| u.pointer("/message/pinned_message/entities").is_some()).count();
        assert_eq!(carried > 0, !reads_drop_the_marking, "{carried} pin updates carried the spoiler");
    }

    /// **The brief's first thing, in a fleet: a machine whose reads do not
    /// complete never takes the slot from a live holder**, and never asks.
    #[test]
    fn a_machine_that_cannot_read_never_takes_the_slot() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b" } else { "a" };
        fleet.sim.state().cut.insert(other.to_string());
        for _ in 0..120 {
            fleet.a_round();
        }
        fleet.sim.state().cut.clear();
        let asked_before = fleet.sim.state().heard.iter().filter(|(n, m, _)| n == other && m == "getUpdates").count();
        for _ in 0..40 {
            fleet.a_round();
        }
        let asked_after = fleet.sim.state().heard.iter().filter(|(n, m, _)| n == other && m == "getUpdates").count();
        assert_eq!(fleet.holders(), vec![holder]);
        assert_eq!(asked_before, asked_after, "it never asked while the holder lived");
    }

    /// **B3, on a stand-in where reads lag after an unpin: a claimant that has
    /// just popped a machinery message and reads nothing pinned does not start
    /// a fresh board**, which would drop the accepted instruction still on the
    /// old one. Written 2026-09-14 from the second live watch's bursts.
    #[test]
    fn a_claimant_never_drops_the_board_on_a_read_that_lags_after_an_unpin() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b" } else { "a" }.to_string();
        let entry = an_action_for("gone", "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member(&holder).listener.propose(entry);
        fleet
            .rounds_until(10, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == operation)))
            .expect("the proposal was accepted onto the board");
        fleet.member(&holder).alive = false;
        // A machinery message sent after the board and still pinned over it,
        // as one in flight is when its holder dies.
        let text = TheUtterance { machine: "late".into(), display: "Server late".into(), announce: true, ..TheUtterance::default() }
            .compose()
            .unwrap();
        let late = fleet.sim.a_message_from_the_bot(&text);
        {
            let mut s = fleet.sim.state();
            s.pins.push(late);
            s.blind_reads_after_an_unpin = 3;
        }
        fleet.rounds_until(150, |f| f.holders() == vec![other.clone()]).expect("the other machine took the slot");
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.holder, other);
        assert!(
            board.instructions.iter().any(|e| e.operation == operation),
            "B3: the accepted instruction was carried to the new board"
        );
    }

    /// **B3: a malformed old board that is still changing — as a live holder's
    /// board of a later version would — is not replaced.** Its text changes
    /// every 40 seconds, inside the stated interval, so it is never stale.
    #[test]
    fn a_malformed_board_that_is_still_changing_is_not_replaced() {
        let mut fleet = AFleet::new();
        let broken = fleet.sim.a_message_from_the_bot("Smoozy \u{2014} server coordination\n\nsmoozy-board 1\n{broken");
        fleet.sim.state().pins.push(broken);
        fleet.start("a");
        for round in 0..100 {
            if round % 20 == 0 {
                fleet.sim.state().texts.insert(broken, format!("Smoozy \u{2014} server coordination\n\nsmoozy-board 1\n{{broken {round}"));
            }
            fleet.a_round();
        }
        assert!(fleet.holders().is_empty());
        let s = fleet.sim.state();
        assert_eq!(s.pins, vec![broken]);
        let told: Vec<&String> = s.heard.iter().filter(|(_, m, _)| m == "sendMessage")
            .map(|(_, _, f)| f["text"].as_str().unwrap()).map(|t| s.texts.values().find(|v| *v == t).unwrap()).collect();
        assert_eq!(told.len(), 1, "told once, and no board sent");
        assert!(told[0].contains("Could not read the pinned message."));
    }

    /// **B3's stale-board rule and fix-here item 9: a board from a later
    /// version whose holder is gone — its text unchanged for a whole interval —
    /// is replaced**: a fresh board, the old one unpinned by its identity after
    /// the fresh one is confirmed, and the user told once. Before the rule this
    /// machine stood down for good.
    #[test]
    fn a_board_from_a_later_version_that_stops_changing_is_replaced_and_the_user_told() {
        let mut fleet = AFleet::new();
        let later = fleet.sim.a_message_from_the_bot("Smoozy \u{2014} server coordination\n\nsmoozy-board 2\n{\"from a later version\":true}");
        fleet.sim.state().pins.push(later);
        fleet.start("a");
        fleet.rounds_until(80, |f| f.holders().len() == 1).expect("the stale board was replaced");
        for _ in 0..5 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        assert!(!s.pins.contains(&later), "B3: the stale board is no longer pinned");
        let pinned_new = s.heard.iter().position(|(_, m, _)| m == "pinChatMessage").unwrap();
        let unpinned_old = s.heard.iter().position(|(_, m, f)| m == "unpinChatMessage" && f["message_id"] == json!(later)).unwrap();
        assert!(unpinned_old > pinned_new, "unpinned by its identity only after the fresh board");
        assert_eq!(s.texts.values().filter(|t| t.contains("Requests sent in the last 60 seconds were lost.")).count(), 1);
        assert!(s.texts.values().all(|t| !t.contains("No server took over")));
    }

    /// **R16 and fix-here item 4: a tap is answered without the listener's
    /// turn lock**, which a turn doing slow work holds. The listener's own later
    /// look at the same updates answers nothing twice (the stand-in fails a
    /// second answer).
    #[test]
    fn a_tap_is_answered_without_waiting_for_the_listeners_turn() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let answerer = fleet.member(&holder).listener.the_tap_answerer();
        let member = fleet.members.remove(0);
        let shared = Arc::new(Mutex::new(member.listener));
        let held = lock(&shared);
        let tap = fleet.sim.the_user_taps(CHAT, "tap-during-a-turn");
        let ask = held.the_ask_to_make().expect("still holding");
        let got = held.client().get_updates(ask.offset, 0);
        assert_eq!(answerer.answer_the_taps(got.as_ref().unwrap()), vec![tap], "answered while the turn's lock is held");
        assert!(fleet.sim.state().answered.contains(&(holder.clone(), "tap-during-a-turn".to_string())));
        drop(held);
        lock(&shared).what_the_ask_brought(ask, got);
        assert_eq!(fleet.sim.state().answered.len(), 1);
    }

    /// **R16 and Sol's look at the Telegram fixes: a tap in a reply this
    /// machine throws away is not kept in hand.** Listening moves to another
    /// server; this machine's open ask comes back late with a tap, which it
    /// answers and then discards, since it no longer holds. The other server
    /// handles that tap. A later fresh press on the same button must be
    /// answered *Sent.*, never *Already sent.* — in both orders: the reply
    /// answered after this machine stood down, and answered just before.
    #[test]
    fn a_tap_in_a_reply_thrown_away_after_listening_moves_does_not_block_the_button() {
        for answered_before_standing_down in [false, true] {
            let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
            let sim = fleet.sim.clone();
            let listener = &mut fleet.member(&holder).listener;
            let answerer = listener.the_tap_answerer();
            sim.the_user_taps(CHAT, "tap-handed-over");
            let ask = listener.the_ask_to_make().expect("holding");
            let got = listener.client().get_updates(ask.offset, 0);
            if answered_before_standing_down {
                answerer.answer_the_taps(got.as_ref().unwrap());
            }
            listener.stand_down("a test: another server took over");
            if !answered_before_standing_down {
                answerer.answer_the_taps(got.as_ref().unwrap());
            }
            listener.what_the_ask_brought(ask, got);
            let fresh = sim.the_user_taps(CHAT, "tap-fresh");
            let again = listener.client().get_updates(ask.offset, 0);
            assert!(answerer.answer_the_taps(again.as_ref().unwrap()).contains(&fresh));
            assert_eq!(
                sim.state().answer_words.get("tap-fresh").map(String::as_str),
                Some(A_TAP_WAS_SENT),
                "R16: a fresh press after the hand-over is answered as a first tap (answered before standing down: {answered_before_standing_down})"
            );
        }
    }

    /// **B9, U6 and fix-here item 2: an act that fails before its outcome is
    /// recorded is tried again, and the instruction is acknowledged only once
    /// an outcome is recorded.** Before, the identity alone was recorded, so
    /// the next read acknowledged it with nothing done.
    #[test]
    fn an_act_that_fails_before_its_outcome_is_recorded_is_tried_again_and_only_then_acknowledged() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b" } else { "a" }.to_string();
        let entry = an_action_for(&other, "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        lock(&fleet.fails_once).insert(operation.clone());
        fleet.member(&holder).listener.propose(entry);
        fleet
            .rounds_until(40, |f| !lock(&f.acted).is_empty() && f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("done, then acknowledged and trimmed");
        for _ in 0..5 {
            fleet.a_round();
        }
        assert_eq!(*lock(&fleet.tries), vec![operation.clone(), operation.clone()], "tried again after the failure");
        assert_eq!(*lock(&fleet.acted), vec![(other, operation)], "done once");
        assert!(fleet.sim.state().texts.values().all(|t| !t.contains("was not confirmed")));
    }

    /// **J3: a stale registration is removed, without dropping queued
    /// updates, and the slot is taken.**
    #[test]
    fn a_stale_registration_is_removed_and_the_slot_taken() {
        let mut fleet = AFleet::new();
        fleet.sim.state().webhook = "https://example.invalid/hook".into();
        fleet.start("a");
        fleet.rounds_until(40, |f| f.holders().len() == 1).expect("the slot was taken");
        let s = fleet.sim.state();
        let removal = s.heard.iter().find(|(_, m, _)| m == "deleteWebhook").unwrap();
        assert_eq!(removal.2, json!({}));
    }

    /// **B2: an instruction that does not fit is not accepted, nothing is
    /// evicted, and the user is told once.**
    #[test]
    fn an_instruction_that_does_not_fit_evicts_nothing() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let small = an_action_for("gone", "stop", json!({})).unwrap();
        let operation = small.operation.clone();
        fleet.member(&holder).listener.propose(small);
        fleet.a_round();
        let big = an_action_for("gone", "a large one", json!("x".repeat(5000))).unwrap();
        fleet.member(&holder).listener.propose(big);
        for _ in 0..3 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.instructions.len(), 1);
        assert_eq!(board.instructions[0].operation, operation);
        let s = fleet.sim.state();
        assert_eq!(s.texts.values().filter(|t| t.contains("pinned message is full")).count(), 1);
    }

    /// **B12: an accepted action never expires and is reported once; a
    /// context-resolution entry leaves at its deadline; and a replacement that
    /// arrives after that is refused (B15).**
    #[test]
    fn deadlines_report_actions_and_remove_resolutions() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let action = an_action_for("gone", "stop", json!({})).unwrap();
        let mut resolution = an_action_for("gone", "resolve", json!({})).unwrap();
        resolution.kind = AKindOfEntry::ContextResolution;
        resolution.addressee = TheAddressee::RoutingKey("key-of-a-machine-that-is-gone".into());
        resolution.deadline_seconds = THE_DEFAULT_RESOLUTION_DEADLINE.as_secs();
        let late = AnEntry { kind: AKindOfEntry::Action, addressee: TheAddressee::Machine("gone".into()), ..resolution.clone() };
        fleet.member(&holder).listener.propose(action.clone());
        fleet.member(&holder).listener.propose(resolution.clone());
        for _ in 0..60 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.instructions.iter().map(|e| e.operation.clone()).collect::<Vec<_>>(), vec![action.operation.clone()]);
        assert_eq!(fleet.sim.state().texts.values().filter(|t| t.contains("was not confirmed")).count(), 1);

        fleet.member(&holder).listener.propose_a_replacement(late);
        for _ in 0..3 {
            fleet.a_round();
        }
        assert_eq!(fleet.sim.the_board_on_top().unwrap().instructions.len(), 1, "the late replacement was refused");
    }

    /// **F3, P2 and P3: an update from another conversation is dismissed; one
    /// from the proved conversation is handed on; both are confirmed only
    /// after.**
    #[test]
    fn updates_are_handed_on_or_dismissed_and_then_confirmed() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
        fleet.sim.an_update(CHAT, "status");
        fleet.sim.an_update(999, "someone else");
        for _ in 0..3 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        let ours = s.updates.iter().find(|u| u["message"]["chat"]["id"] == json!(CHAT) && u["message"].get("text").is_some()).unwrap();
        assert_eq!(*lock(&fleet.handed_on), vec![ours["update_id"].as_i64().unwrap()]);
        assert_eq!(s.confirmed_below, s.next_update + 1);
    }

    #[test]
    fn a_command_over_a_minute_old_is_skipped_but_a_fresh_command_and_tap_are_handed_on() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let now = fleet.clock.the_seconds_since_1970().unwrap();
        let expired = fleet.sim.a_message_at(CHAT, "/stop", Some(now - 61));
        let elsewhere = fleet.sim.a_message_at(999, "/frame 988", Some(now - 61));
        let fresh = fleet.sim.a_message_at(CHAT, "/status", Some(now - 60));
        let tap = fleet.sim.the_user_taps(CHAT, "a-new-tap");
        fleet.sim.state().updates.iter_mut().find(|u| u["update_id"] == tap).unwrap()["callback_query"]["message"]["date"] = json!(now - 86_400);
        fleet.a_turn_of(&holder);
        fleet.a_turn_of(&holder);

        assert_eq!(*lock(&fleet.handed_on), vec![fresh, tap]);
        let state = fleet.sim.state();
        assert!(state.confirmed.contains(&expired) && state.confirmed.contains(&elsewhere));
        let notices: Vec<_> = state.texts.values().filter(|text| text.contains(EXPIRED_COMMANDS_HEADING)).collect();
        assert_eq!(notices, vec![&format!("Server a\n{EXPIRED_COMMANDS_HEADING}\n- /stop{RESEND_EXPIRED_COMMANDS}")]);
    }

    #[test]
    fn waking_to_several_pages_updates_one_notice_with_a_bounded_list() {
        let mut fleet = AFleet::new();
        let now = fleet.clock.the_seconds_since_1970().unwrap();
        let first = fleet.sim.a_message_at(CHAT, "/stop", Some(now - 300));
        for number in 0..499 {
            let command = format!("/frame {number}");
            fleet.sim.a_message_at(CHAT, &command, Some(now - 300));
        }
        let last = fleet.sim.a_message_at(CHAT, "/status", Some(now - 300));
        fleet.start("a");
        fleet.rounds_until(100, |f| f.sim.state().confirmed.contains(&last)).expect("the whole backlog was confirmed");
        assert!(lock(&fleet.handed_on).is_empty());

        let state = fleet.sim.state();
        assert!(state.confirmed.contains(&first));
        let notices: Vec<_> = state.texts.values().filter(|text| text.contains(EXPIRED_COMMANDS_HEADING)).collect();
        assert_eq!(notices.len(), 1);
        let notice = notices[0];
        assert!(notice.contains("\n- /stop\n- /frame 0\n"));
        assert!(notice.encode_utf16().count() <= THE_BOUND_ON_A_MESSAGE);
        let listed = notice.lines().filter(|line| line.starts_with("- ")).count();
        assert!(notice.ends_with(&format!("\nand {} more.{RESEND_EXPIRED_COMMANDS}", 501 - listed)));
    }

    #[test]
    fn a_failed_notice_retries_without_reclassifying_a_command_fresh_at_first_receipt() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let now = fleet.clock.the_seconds_since_1970().unwrap();
        let expired = fleet.sim.a_message_at(CHAT, "/stop", Some(now - 61));
        let fresh = fleet.sim.a_message_at(CHAT, "/frame", Some(now - 60));
        fleet.sim.state().next_expired_commands_notice_error = Some(0);
        fleet.a_turn_of(&holder);
        assert!(lock(&fleet.handed_on).is_empty());
        assert!(!fleet.sim.state().confirmed.contains(&expired));

        fleet.clock.pause(Duration::from_secs(2));
        fleet.a_turn_of(&holder);
        fleet.a_turn_of(&holder);
        assert_eq!(*lock(&fleet.handed_on), vec![fresh]);
        let state = fleet.sim.state();
        assert!(state.confirmed.contains(&expired));
        assert_eq!(state.texts.values().filter(|text| text.contains(EXPIRED_COMMANDS_HEADING)).count(), 1);
    }

    #[test]
    fn a_permanently_refused_notice_drops_the_expired_command_and_unblocks_later_updates() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let now = fleet.clock.the_seconds_since_1970().unwrap();
        let expired = fleet.sim.a_message_at(CHAT, "/stop", Some(now - 300));
        let fresh = fleet.sim.a_message_at(CHAT, "/status", Some(now));
        let tap = fleet.sim.the_user_taps(CHAT, "a-new-tap");
        fleet.sim.state().next_expired_commands_notice_error = Some(403);
        fleet.a_turn_of(&holder);
        fleet.a_turn_of(&holder);
        fleet.a_turn_of(&holder);
        assert_eq!(*lock(&fleet.handed_on), vec![fresh, tap]);
        let state = fleet.sim.state();
        assert!(state.confirmed.contains(&expired) && state.confirmed.contains(&fresh) && state.confirmed.contains(&tap));
        assert!(state.texts.values().all(|text| !text.contains(EXPIRED_COMMANDS_HEADING)));
    }

    /// **`Telegram` B18 — every line a pin of Smoozy's wrote is deleted once
    /// the pin is processed, by the line's identity, and nothing pinned is
    /// deleted.** Three machines settle, one proposes an instruction, it is
    /// accepted, and a fourth starts, acts and acknowledges — boards and
    /// machinery messages pinned again and again. **Every line goes**, the
    /// board's own (B21) among them. **Each machinery message's line goes only
    /// after the deleting machine unpinned that message** (B11's taking in),
    /// and each line is deleted once. The stand-in fails the test on any
    /// deletion of a pinned message or of anything that is not a pin's line.
    #[test]
    fn every_line_a_pin_of_smoozys_wrote_is_deleted_once_processed_and_nothing_pinned_is() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b", "c"]);
        let sender = ["a", "b", "c"].into_iter().find(|n| *n != holder).unwrap().to_string();
        let entry = an_action_for("d", "a test instruction", json!({ "n": 1 })).unwrap();
        fleet.member(&sender).listener.propose(entry);
        fleet.start("d");
        fleet
            .rounds_until(60, |f| {
                !lock(&f.acted).is_empty() && f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty())
            })
            .expect("accepted, acted on and acknowledged");
        // **Since 2026-10-18 `d` announces only once it has seen the holder
        // renew** (B14), so its announcement's line is waited for too.
        fleet
            .rounds_until(40, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.iter().any(|r| r.machine == "d")))
            .expect("d announced and was listed");
        for _ in 0..10 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new(), "B18: a line of Smoozy's pin still stands");
        let mut written: Vec<i64> = s.written.iter().filter(|(_, l)| !l.by_a_person).map(|(id, _)| *id).collect();
        written.sort();
        let mut deleted = s.deleted.clone();
        deleted.sort();
        assert_eq!(deleted, written, "B18: each line Smoozy's pins wrote is deleted, once");
        assert!(written.len() >= 6, "the watch wrote {} lines", written.len());
        assert!(s.refused_deletions.is_empty());
        for (at, (who, _, fields)) in s.heard.iter().enumerate().filter(|(_, (_, m, _))| m == "deleteMessage") {
            let id = fields["message_id"].as_i64().unwrap();
            let line = s.written[&id];
            assert!(!s.pins.contains(&id) && id != line.pinned, "B18: the line, never the pinned message");
            if let WhatIsPinned::AMachineryMessage { .. } = what_is_pinned(&json!({ "pinned_message": s.the_pinned_message(line.pinned) })) {
                let unpinned = s.heard[line.heard_at..at]
                    .iter()
                    .any(|(w, m, f)| w == who && m == "unpinChatMessage" && f["message_id"] == json!(line.pinned));
                assert!(unpinned, "B11 before B18: {who} deleted line {id} before it unpinned machinery message {}", line.pinned);
            }
        }
        assert_eq!(s.pins.len(), 1, "the board alone is pinned");
    }

    /// **Sol's S1 (the four questions, batch 4, 2026-11-11): a pin the user
    /// made stays** (`Telegram` B11 as changed that day). The user pins a
    /// message newer than the board, so it is the reported pin; the holder
    /// sends its board again rather than unpinning it, and the board is the
    /// reported pin once more, the user's pin still in place, the old board
    /// unpinned and the machines still on the roster. Before, the janitor
    /// unpinned the user's message.
    #[test]
    fn four_questions_s1_a_pin_the_user_made_stays_and_the_board_is_sent_again() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let old_board = *fleet.sim.state().pins.iter().max().unwrap();
        let theirs = fleet.sim.a_message_from_the_user("delivery notes for the client");
        let now = fleet.clock.now();
        fleet.sim.the_user_pins(theirs, now);
        let last = fleet.sim.state().next_update;
        fleet.rounds_until(20, |f| f.sim.state().confirmed_below > last).expect("the pin was processed");
        for _ in 0..30 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().expect("the board is the reported pin again");
        assert_eq!(board.roster.len(), 2, "both machines are still on the roster");
        assert_eq!(fleet.holders(), vec![holder]);
        let s = fleet.sim.state();
        assert!(s.pins.contains(&theirs), "S1: the user's pin stands");
        assert!(!s.heard.iter().any(|(_, m, f)| m == "unpinChatMessage" && f["message_id"] == json!(theirs)), "never unpinned");
        assert!(!s.pins.contains(&old_board), "the old board is unpinned by its identity");
        assert_eq!(s.pins.len(), 2, "the user's pin and the board");
    }

    /// **Sol's S1, at a hand-over (`Telegram` B3 as changed 2026-11-11)**: the
    /// holder is gone and the user has pinned a message newer than its board.
    /// The machine taking the slot unpins it to read the board beneath, carries
    /// the board's instruction over, and pins the user's message again; the
    /// line that re-pin writes is deleted (B18), and the user's own line stays.
    #[test]
    fn four_questions_s1_a_hand_over_puts_the_users_pin_back() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let survivor = ["a", "b"].into_iter().find(|n| *n != holder).unwrap().to_string();
        let entry = an_action_for("d", "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member(&survivor).listener.propose(entry);
        fleet
            .rounds_until(20, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == operation)))
            .expect("the proposal was accepted onto the board");
        fleet.member(&holder).alive = false;
        let theirs = fleet.sim.a_message_from_the_user("delivery notes for the client");
        let now = fleet.clock.now();
        fleet.sim.the_user_pins(theirs, now);
        fleet.rounds_until(80, |f| f.holders() == vec![survivor.clone()]).expect("the survivor took the slot");
        for _ in 0..10 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().expect("the fresh board is the reported pin");
        assert!(board.instructions.iter().any(|e| e.operation == operation), "the instruction was carried over");
        let s = fleet.sim.state();
        assert!(s.pins.contains(&theirs), "S1: the user's pin was put back");
        assert_eq!(s.lines.values().filter(|l| l.by_a_person).count(), 1, "the user's own line stands");
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new(), "the re-pin's line is deleted");
    }

    /// **`Telegram` B18 — a line from a pin the user made is never touched**,
    /// whether they pinned their own message or one of the bot's that opens
    /// with Smoozy's head. Both pins are processed and confirmed (F3), and
    /// Smoozy's own lines from the same stretch are deleted. The stand-in fails
    /// the test on any deletion of a line the user's pin wrote.
    #[test]
    fn a_line_from_a_pin_the_user_made_is_left() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
        let theirs = fleet.sim.a_message_from_the_user("remember the lights");
        let headed = TheUtterance { machine: "gone".into(), display: "Server gone".into(), announce: true, ..TheUtterance::default() }
            .compose()
            .unwrap();
        let the_bots = fleet.sim.a_message_from_the_bot(&headed);
        let now = fleet.clock.now();
        fleet.sim.the_user_pins(theirs, now);
        fleet.sim.the_user_pins(the_bots, now);
        let last = fleet.sim.state().next_update;
        fleet.rounds_until(20, |f| f.sim.state().confirmed_below > last).expect("both pins processed and confirmed");
        for _ in 0..5 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        let mut the_users: Vec<i64> = s.lines.iter().filter(|(_, l)| l.by_a_person).map(|(id, _)| *id).collect();
        the_users.sort();
        assert_eq!(the_users, vec![50_000 + last - 1, 50_000 + last], "B18: the lines of the user's pins stand");
        assert!(!s.deleted.is_empty());
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new(), "and Smoozy's own are gone");
    }

    /// **`Telegram` B18 and `Sources` entry 87 — a line the holder reaches 48
    /// hours or more after it was written is refused, stays, and is not asked
    /// for again**, and its update is done all the same (F3). A line reached
    /// at 47 hours is deleted. The stand-in is what refuses past two days.
    #[test]
    fn a_line_reached_past_two_days_is_refused_and_stays_and_its_update_is_done() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
        for _ in 0..5 {
            fleet.a_round();
        }
        let utterance = |machine: &str| {
            TheUtterance { machine: machine.into(), display: format!("Server {machine}"), announce: true, ..TheUtterance::default() }
                .compose()
                .unwrap()
        };
        let older = fleet.sim.a_message_from_the_bot(&utterance("older"));
        let newer = fleet.sim.a_message_from_the_bot(&utterance("newer"));
        let start = fleet.clock.now();
        fleet.sim.the_bot_pins(older, start);
        fleet.sim.the_bot_pins(newer, start + Duration::from_secs(2 * 60 * 60));
        let last = fleet.sim.state().next_update;
        let (older_line, newer_line) = (50_000 + last - 1, 50_000 + last);
        *lock(&fleet.clock.0) = start + Duration::from_secs(49 * 60 * 60);
        fleet.rounds_until(20, |f| f.sim.state().confirmed_below > last).expect("both pins processed and confirmed");
        for _ in 0..30 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        assert_eq!(s.refused_deletions, vec![older_line], "asked once, refused, and not asked again");
        assert!(s.deleted.contains(&newer_line), "a line 47 hours old is deleted");
        assert_eq!(s.the_bots_lines_standing(), vec![older_line], "the refused line stays");
    }

    /// **`Telegram` B18 and F3 — a deletion that reaches nothing leaves the
    /// pin's update undone**, so it comes back and the line is deleted at the
    /// next try. Taken as done, the line would stand for good.
    #[test]
    fn a_deletion_that_reaches_nothing_is_tried_again_with_its_update() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
        for _ in 0..5 {
            fleet.a_round();
        }
        let text = TheUtterance { machine: "late".into(), display: "Server late".into(), announce: true, ..TheUtterance::default() }
            .compose()
            .unwrap();
        let late = fleet.sim.a_message_from_the_bot(&text);
        let now = fleet.clock.now();
        {
            let mut s = fleet.sim.state();
            s.the_next_deletions_reach_nothing = 1;
            s.a_pin(late, now, false);
        }
        let line = 50_000 + fleet.sim.state().next_update;
        fleet.rounds_until(20, |f| f.sim.state().deleted.contains(&line)).expect("deleted at the next try");
        let s = fleet.sim.state();
        let asked = s.heard.iter().filter(|(_, m, f)| m == "deleteMessage" && f["message_id"] == json!(line)).count();
        assert_eq!(asked, 2, "once not reached, once deleted");
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new());
    }

    /// **`Telegram` B20 and B18 — at rest no pin happens and no line stands**,
    /// across two hours of idle reads by three machines: the heartbeat is an
    /// edit and the reads are reads, so nothing is written, and every line
    /// written while they settled is already gone.
    #[test]
    fn at_rest_no_pin_happens_and_no_line_stands_across_a_long_idle_stretch() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a", "b", "c"]);
        for _ in 0..10 {
            fleet.a_round();
        }
        let (pins, deletions) = {
            let s = fleet.sim.state();
            assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new(), "settled, and no line of Smoozy's stands");
            (s.how_many("pinChatMessage"), s.how_many("deleteMessage"))
        };
        for _ in 0..3600 {
            fleet.a_round();
        }
        let s = fleet.sim.state();
        assert_eq!(s.how_many("pinChatMessage"), pins, "B20: no pin at rest");
        assert_eq!(s.how_many("deleteMessage"), deletions, "nothing to delete at rest");
        assert_eq!(s.the_bots_lines_standing(), Vec::<i64>::new());
        assert_eq!(s.pins.len(), 1, "the board alone is pinned");
    }

    // ------------------------------------------------ one pin per server

    /// **A board left pinned by a holder that has gone** — its heartbeat never
    /// changes again, as the Creator's deleted test server left one
    /// (the fourteenth notes, note 2). Pinned straight onto the stack, as a
    /// board settled long ago is, with its line long gone.
    fn a_dead_board(fleet: &AFleet, holder: &str, roster: &[&str]) -> i64 {
        let mut board = crate::board::text::tests::a_board(holder);
        board.roster = roster
            .iter()
            .map(|m| crate::board::roster::ARosterEntry { colour: None, machine: m.to_string(), display: format!("Server {m}") })
            .collect();
        let id = fleet.sim.a_message_from_the_bot(&board.compose().unwrap());
        fleet.sim.state().pins.push(id);
        id
    }

    /// The messages one caller pinned, in order, from the call numbered
    /// `since` on.
    fn pinned_by(fleet: &AFleet, name: &str, since: usize) -> Vec<i64> {
        fleet.sim.state().heard[since..]
            .iter()
            .filter(|(n, m, _)| n == name && m == "pinChatMessage")
            .map(|(_, _, f)| f["message_id"].as_i64().unwrap())
            .collect()
    }

    /// The machinery messages one caller sent — its announcements and every
    /// other utterance, never a board — from the call numbered `since` on.
    fn machinery_sent_by(fleet: &AFleet, name: &str, since: usize) -> Vec<String> {
        fleet.sim.state().heard[since..]
            .iter()
            .filter(|(n, m, f)| {
                n == name && m == "sendMessage" && f["text"].as_str().is_some_and(|t| t.contains("smoozy-machinery"))
            })
            .map(|(_, _, f)| f["text"].as_str().unwrap().to_string())
            .collect()
    }

    fn heard_so_far(fleet: &AFleet) -> usize {
        fleet.sim.state().heard.len()
    }

    fn listed(board: &TheBoard, machine: &str) -> bool {
        board.roster.iter().any(|r| r.machine == machine)
    }

    /// **D1, the Creator's case (the fourteenth notes, note 2): a lone server
    /// under a dead server's board makes exactly one `pinChatMessage`, its own
    /// board's, and never announces.** It holds, its own board lists it (B3,
    /// the claimant lists itself), and nothing more is pinned across three
    /// renewal intervals. Before, it announced to the dead board first: two
    /// loud notices at setup, and the repeating path besides.
    #[test]
    fn a_lone_server_under_a_dead_board_pins_once_its_own_board_and_never_announces() {
        let mut fleet = AFleet::new();
        let dead = a_dead_board(&fleet, "gone", &["gone"]);
        fleet.start("a");
        fleet.rounds_until(60, |f| f.holders() == ["a"]).expect("it takes the slot under B5");
        for _ in 0..90 {
            fleet.a_round();
        }
        let board_id = *fleet.sim.state().pins.iter().max().unwrap();
        assert_eq!(pinned_by(&fleet, "a", 0), vec![board_id], "one pin, its own board's");
        assert!(machinery_sent_by(&fleet, "a", 0).is_empty(), "B14: no announcement to a holder never seen alive");
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.holder, "a");
        assert!(listed(&board, "a"), "B3: the claimant lists itself");
        assert!(!fleet.sim.state().pins.contains(&dead), "the dead board unpinned by its identity");
    }

    /// **Telegram when things aren't ideal, problem 1 (`Telegram` B11 as
    /// changed 2026-11-13): on a one-server bot, the user deletes the board.**
    /// The holder sends its board again, pinned, and an instruction proposed
    /// after it is still accepted and acted on. Before, the re-pin of the
    /// deleted board was refused at every turn for ever, and nothing was
    /// accepted again.
    #[test]
    fn not_ideal_1_a_deleted_board_on_a_one_server_bot_is_sent_again_and_instructions_still_reach_it() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let old = *fleet.sim.state().pins.iter().max().unwrap();
        fleet.sim.the_user_deletes(old);
        for _ in 0..10 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().expect("a fresh board is pinned");
        assert_eq!(board.holder, holder);
        let fresh = *fleet.sim.state().pins.iter().max().unwrap();
        assert_ne!(fresh, old, "a fresh message, not the deleted one");
        assert_eq!(fleet.sim.state().pins.len(), 1, "the fresh board alone is pinned");
        let entry = an_action_for(&holder, "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member(&holder).listener.propose(entry);
        fleet
            .rounds_until(30, |f| lock(&f.acted).iter().any(|(_, op)| *op == operation))
            .expect("an instruction after the deletion is accepted and acted on");
        assert_eq!(fleet.holders(), vec![holder]);
    }

    /// **The Fable review's sitting 6 follow-up, its left item 2 — `Telegram`
    /// B3 as changed 2026-11-12: an old board's unpin that reaches nothing is
    /// tried again** at the holder's turns until Telegram answers. Until this
    /// date it was tried once, and the old board stayed pinned beneath the new
    /// one for good.
    #[test]
    fn follow_up_an_old_boards_unpin_that_reaches_nothing_is_tried_again() {
        let mut fleet = AFleet::new();
        let dead = a_dead_board(&fleet, "gone", &["gone"]);
        fleet.sim.state().unpins_reach_nothing.insert(dead, 2);
        fleet.start("a");
        fleet.rounds_until(60, |f| f.holders() == ["a"]).expect("it takes the slot under B5");
        fleet
            .rounds_until(10, |f| !f.sim.state().pins.contains(&dead))
            .expect("the old board's unpin was tried again until it landed");
        let unpins = fleet.sim.state().heard.iter().filter(|(n, m, f)| n == "a" && m == "unpinChatMessage" && f["message_id"] == dead).count();
        assert_eq!(unpins, 3, "tried until answered, and no more");
        for _ in 0..30 {
            fleet.a_round();
        }
        let unpins_after = fleet.sim.state().heard.iter().filter(|(n, m, f)| n == "a" && m == "unpinChatMessage" && f["message_id"] == dead).count();
        assert_eq!(unpins_after, 3, "not tried again once answered");
        assert_eq!(fleet.holders(), ["a"]);
    }

    /// **D2: the same with the claim's read-back missing the new board once**
    /// (Sources entry 86's older reading). The claimant stands down with its
    /// own board pinned and nobody holding; **that board names it, so it is
    /// never proof of life and nothing is pinned to it** (B14, Opus's case 1).
    /// It ends up holding, with no announcement to itself.
    #[test]
    fn a_read_back_that_misses_its_board_draws_no_announcement_to_itself() {
        let mut fleet = AFleet::new();
        a_dead_board(&fleet, "gone", &["gone"]);
        fleet.sim.state().the_next_pin_is_missed_by = 1;
        fleet.start("a");
        fleet.rounds_until(120, |f| f.holders() == ["a"]).expect("it holds in the end");
        for _ in 0..90 {
            fleet.a_round();
        }
        assert!(machinery_sent_by(&fleet, "a", 0).is_empty(), "nothing pinned to its own board");
        let pins = pinned_by(&fleet, "a", 0);
        // **B1 as changed 2026-11-12 (the runner's ruling 1 on the Fable
        // review's sitting 6): its second claim reaches its own recorded
        // board and carries on with it.** Until then this was two boards.
        assert_eq!(pins.len(), 1, "its one board, and nothing else: {pins:?}");
        let s = fleet.sim.state();
        assert!(pins.iter().all(|id| s.texts[id].contains("smoozy-board")));
        drop(s);
        assert!(listed(&fleet.sim.the_board_on_top().unwrap(), "a"));
    }

    /// **D3: the holder renews once, a new server sees it and announces, and
    /// the holder dies before taking the announcement in.** The newcomer pins
    /// its announcement once, **never again after the interval** (B15: a
    /// repeat waits for proof of life, which has expired), and its claim pops
    /// it and succeeds despite the lag after the unpin (B3's spaced reads). Two
    /// pins in all. Run with a lag of three reads, which the old back-to-back
    /// reads already outlasted, and with a lag of three seconds, which they
    /// never could — the repeating path the checks traced. **And once with the
    /// dying holder unpinning the announcement before it could write it in**
    /// (B11: popped first; *"a death before the edit loses nothing"*), so the
    /// dead board is on top again when the interval ends: that is where the old
    /// rule pinned the same announcement a second time.
    #[test]
    fn a_holder_that_dies_after_a_newcomer_saw_it_alive_costs_one_announcement_and_no_repeat() {
        for (reads, seconds, popped) in [(3, 0, false), (0, 3, false), (0, 0, true)] {
            let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
            assert_eq!(holder, "a");
            {
                let mut s = fleet.sim.state();
                s.blind_reads_after_an_unpin = reads;
                s.blind_seconds_after_an_unpin = Duration::from_secs(seconds);
            }
            let since = heard_so_far(&fleet);
            fleet.start("b");
            fleet
                .rounds_until(40, |f| !pinned_by(f, "b", since).is_empty())
                .expect("b saw a renewal and announced");
            fleet.member("a").alive = false;
            let board = fleet.sim.the_board_on_top();
            assert!(board.is_none(), "b's announcement is on top, not taken in");
            if popped {
                let announcement = *pinned_by(&fleet, "b", since).last().unwrap();
                fleet.sim.state().pins.retain(|p| *p != announcement);
                assert!(fleet.sim.the_board_on_top().is_some_and(|b| b.holder == "a"));
            }
            fleet.rounds_until(60, |f| f.holders() == ["b"]).expect("b took the slot");
            for _ in 0..90 {
                fleet.a_round();
            }
            let pins = pinned_by(&fleet, "b", since);
            assert_eq!(
                pins.len(),
                2,
                "lag {reads} reads, {seconds} s, popped {popped}: the announcement once and its board once: {pins:?}"
            );
            assert_eq!(machinery_sent_by(&fleet, "b", since).len(), 1);
            let board = fleet.sim.the_board_on_top().unwrap();
            assert_eq!(board.holder, "b");
            assert!(listed(&board, "b"));
        }
    }

    /// **B15 as written 2026-10-18 — a repeat of any utterance waits for proof
    /// that the holder is alive, not only an announcement's.** The holder
    /// renews and boards an instruction for `b` in one edit; `b` sees both in
    /// one read, acts, and pins its acknowledgement. The holder unpins it to
    /// take it in and dies before writing, so the dead board, the instruction
    /// still on it, is on top again. A full interval after that renewal the
    /// proof has expired: `b` does not pin the same acknowledgement again, and
    /// takes the slot instead — its acknowledgement once and its board once.
    /// The old rule pinned it a second time at that moment, to a holder that
    /// was gone.
    #[test]
    fn a_repeated_acknowledgement_waits_for_proof_that_the_holder_is_alive() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        assert_eq!(holder, "a", "the first to claim holds");
        let heartbeat = |f: &AFleet| f.sim.the_board_on_top().map(|b| b.heartbeat);
        let before = heartbeat(&fleet);
        fleet.rounds_until(30, |f| heartbeat(f).is_some_and(|h| Some(h) != before)).expect("a renewed");
        for _ in 0..24 {
            fleet.a_round();
        }
        let renewed = heartbeat(&fleet);
        let entry = an_action_for("b", "a test instruction", json!({ "n": 3 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member("a").listener.propose(entry);
        let since = heard_so_far(&fleet);
        fleet.a_round();
        let acknowledgement = *pinned_by(&fleet, "b", since).last().expect("b acknowledged in the same round");
        assert_eq!(*lock(&fleet.acted), vec![("b".to_string(), operation.clone())]);
        fleet.member("a").alive = false;
        fleet.sim.state().pins.retain(|p| *p != acknowledgement);
        let board = fleet.sim.the_board_on_top().expect("the dead board is on top again");
        assert_ne!(Some(board.heartbeat), renewed, "the instruction came with a renewal");
        assert!(board.instructions.iter().any(|e| e.operation == operation));
        fleet.rounds_until(40, |f| f.holders() == ["b"]).expect("b took the slot");
        for _ in 0..60 {
            fleet.a_round();
        }
        let pins = pinned_by(&fleet, "b", since);
        assert_eq!(pins.len(), 2, "its acknowledgement once and its board once: {pins:?}");
        assert_eq!(*lock(&fleet.acted), vec![("b".to_string(), operation)], "acted on once");
        assert!(fleet.sim.the_board_on_top().unwrap().instructions.is_empty());
    }

    /// **D4: three servers start together under a dead board.** One holds,
    /// none announces before the winner's first renewal (a new board is no
    /// change, B14), and all three are listed after it.
    #[test]
    fn three_servers_under_a_dead_board_settle_on_one_holder_and_all_are_listed() {
        let mut fleet = AFleet::new();
        a_dead_board(&fleet, "gone", &["gone"]);
        for name in ["a", "b", "c"] {
            fleet.start(name);
        }
        fleet.rounds_until(60, |f| f.holders().len() == 1).expect("one holds");
        for name in ["a", "b", "c"] {
            assert!(machinery_sent_by(&fleet, name, 0).is_empty(), "{name} announced in the claim's own round");
        }
        let holder = fleet.holders().remove(0);
        let board_id = *fleet.sim.state().pins.iter().max().unwrap();
        // The holder's board as last edited, whatever is pinned over it.
        let its_board = |f: &AFleet| {
            let s = f.sim.state();
            match what_is_pinned(&json!({ "pinned_message": s.the_pinned_message(board_id) })) {
                WhatIsPinned::ABoard { board, .. } => board,
                _ => unreachable!("the holder's board reads"),
            }
        };
        let first = its_board(&fleet).heartbeat;
        let since = heard_so_far(&fleet);
        let mut renewed = false;
        for _ in 0..60 {
            fleet.a_round();
            if its_board(&fleet).heartbeat != first {
                renewed = true;
            }
            if !renewed {
                for name in ["a", "b", "c"] {
                    assert!(machinery_sent_by(&fleet, name, since).is_empty(), "{name} announced before the first renewal");
                }
            }
        }
        assert!(renewed);
        assert_eq!(fleet.holders(), vec![holder]);
        let board = fleet.sim.the_board_on_top().unwrap();
        for name in ["a", "b", "c"] {
            assert!(listed(&board, name), "{name} is listed: {:?}", board.roster);
        }
    }

    /// **D5: a holder restarted alone pins once** — after the polite stop,
    /// which took it off its board's roster, and after a crash, which did not;
    /// and with an entry addressed to itself left on its board, which is acted
    /// on once, on the holder's path, after it holds again (B14, B9). Before,
    /// the restarted process announced to its own old board, and acknowledged
    /// the entry onto it.
    #[test]
    fn a_lone_holder_restarted_pins_once_and_acts_on_its_own_entry_once() {
        for (polite, with_an_entry) in [(true, false), (false, false), (false, true), (true, true)] {
            let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
            let mut operation = None;
            if with_an_entry {
                let entry = an_action_for("a", "a test instruction", json!({ "n": 1 })).unwrap();
                operation = Some(entry.operation.clone());
                fleet.member("a").listener.propose(entry);
                fleet.member("a").listener.a_turn();
                let board = fleet.sim.the_board_on_top().unwrap();
                assert!(board.instructions.iter().any(|e| Some(&e.operation) == operation.as_ref()));
                assert!(lock(&fleet.acted).is_empty(), "written, not yet acted on");
            }
            fleet.members.clear();
            let old = *fleet.sim.state().pins.iter().max().unwrap();
            let mut board = fleet.sim.the_board_on_top().expect("its board is on top");
            if polite {
                board.roster.retain(|r| r.machine != "a");
                fleet.sim.state().texts.insert(old, board.compose().unwrap());
            }
            let since = heard_so_far(&fleet);
            fleet.start("a");
            fleet.rounds_until(80, |f| f.holders() == ["a"]).expect("it holds again");
            for _ in 0..90 {
                fleet.a_round();
            }
            let pins = pinned_by(&fleet, "a", since);
            assert_eq!(pins.len(), 1, "polite {polite}, entry {with_an_entry}: one pin, its new board: {pins:?}");
            assert!(machinery_sent_by(&fleet, "a", since).is_empty(), "nothing pinned to its own old board");
            let board = fleet.sim.the_board_on_top().unwrap();
            assert!(listed(&board, "a"));
            assert!(board.instructions.is_empty());
            if let Some(operation) = operation {
                assert_eq!(*lock(&fleet.acted), vec![("a".to_string(), operation)], "acted on once");
            }
        }
    }

    /// **The runner's ruling 1 on the Fable review's sitting 6, `Telegram`
    /// B1 and B6 as changed 2026-11-12 — a restarted holder whose record of
    /// its board survives carries on with that board**: it edits it, sends no
    /// new board, pins nothing, and listens again at once rather than after a
    /// renewal interval. An entry addressed to itself on the board is acted on
    /// once. Until this date a restart sent a second board, unpinned the old
    /// one, and did not listen for about a minute (the night pass's new fault
    /// 9). Where the record is gone, the case above still posts a new board.
    #[test]
    fn ruling_1_a_restarted_holder_with_its_record_carries_on_with_its_own_board() {
        let mut fleet = AFleet::new();
        let (store, _) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("ruling-1");
        fleet.start_keeping_its_state_in("a", Box::new(store.clone()));
        fleet.rounds_until(100, |f| f.holders() == ["a"]).expect("a holds");
        let entry = an_action_for("a", "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member("a").listener.propose(entry);
        fleet.member("a").listener.a_turn();
        assert!(fleet.sim.the_board_on_top().unwrap().instructions.iter().any(|e| e.operation == operation));
        let board_id = *fleet.sim.state().pins.iter().max().unwrap();
        assert_eq!(store.the_board().unwrap(), Some(board_id));
        // The worker dies and starts again on the same store.
        fleet.members.clear();
        let since = heard_so_far(&fleet);
        fleet.start_keeping_its_state_in("a", Box::new(store.clone()));
        let rounds = fleet.rounds_until(80, |f| f.holders() == ["a"]).expect("it holds again");
        assert!(rounds <= 3, "it listens again at once, not after a renewal interval: {rounds} rounds");
        for _ in 0..90 {
            fleet.a_round();
        }
        let sent_by_a = fleet.sim.state().heard[since..].iter().filter(|(n, m, _)| n == "a" && m == "sendMessage").count();
        assert_eq!(sent_by_a, 0, "no new board");
        assert!(pinned_by(&fleet, "a", since).is_empty(), "nothing pinned");
        assert_eq!(fleet.sim.state().pins, vec![board_id], "one board in the chat, the same one");
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.holder, "a");
        assert!(listed(&board, "a"));
        assert!(board.instructions.is_empty(), "its entry was acted on and taken off");
        assert_eq!(*lock(&fleet.acted), vec![("a".to_string(), operation)], "acted on once");
        let _ = std::fs::remove_dir_all(store.path_for_tests().parent().expect("its scratch folder"));
    }

    /// **D6: a new server joining a live holder announces only after the
    /// first renewal it sees** — and an instruction addressed to it before
    /// then reaches it, is acted on and is acknowledged, with no announcement
    /// (B14: only the announcement waits; nothing is routed by the roster).
    #[test]
    fn a_newcomer_to_a_live_holder_acts_before_it_announces_and_announces_after_a_renewal() {
        let (mut fleet, _) = a_fleet_with_one_holder(&["a"]);
        // Start it just after a renewal, so its wait is the whole interval.
        let before = fleet.sim.the_board_on_top().unwrap().heartbeat;
        fleet
            .rounds_until(40, |f| f.sim.the_board_on_top().is_some_and(|b| b.heartbeat != before))
            .expect("the holder renewed");
        let renewed = fleet.sim.the_board_on_top().unwrap().heartbeat;
        let since = heard_so_far(&fleet);
        fleet.start("b");
        let entry = an_action_for("b", "a test instruction", json!({ "n": 2 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member("a").listener.propose(entry);
        fleet
            .rounds_until(15, |f| !lock(&f.acted).is_empty() && f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("acted on and acknowledged before any renewal");
        assert_eq!(*lock(&fleet.acted), vec![("b".to_string(), operation)]);
        let board = fleet.sim.the_board_on_top().unwrap();
        assert_eq!(board.heartbeat, renewed, "no renewal yet");
        assert!(!listed(&board, "b"), "not announced yet");
        assert!(machinery_sent_by(&fleet, "b", since).iter().all(|t| !t.contains("\"announce\":true")));
        fleet
            .rounds_until(40, |f| f.sim.the_board_on_top().is_some_and(|b| listed(&b, "b")))
            .expect("announced and listed after the renewal");
        assert_ne!(fleet.sim.the_board_on_top().unwrap().heartbeat, renewed);
    }

    /// **D8, GPT's change 4: a takeover with work outstanding** — an accepted
    /// instruction on the dead holder's board and a machinery message pinned
    /// above it — **ends in takeover with the instruction kept, inside B7's
    /// interval and a read**, on a lag after the unpin of three seconds, which
    /// the old back-to-back reads never outlasted: their claim ended unfinished
    /// and waited out a whole interval more.
    #[test]
    fn a_takeover_with_work_outstanding_finishes_inside_the_interval_despite_a_long_lag() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b" } else { "a" }.to_string();
        let entry = an_action_for("gone", "a test instruction", json!({ "n": 1 })).unwrap();
        let operation = entry.operation.clone();
        fleet.member(&holder).listener.propose(entry);
        fleet
            .rounds_until(10, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == operation)))
            .expect("the proposal was accepted onto the board");
        fleet.member(&holder).alive = false;
        let text = TheUtterance { machine: "late".into(), display: "Server late".into(), announce: true, ..TheUtterance::default() }
            .compose()
            .unwrap();
        let late = fleet.sim.a_message_from_the_bot(&text);
        let since = heard_so_far(&fleet);
        {
            let mut s = fleet.sim.state();
            s.pins.push(late);
            s.blind_seconds_after_an_unpin = Duration::from_secs(3);
        }
        let rounds = fleet.rounds_until(60, |f| f.holders() == vec![other.clone()]).expect("the other took the slot");
        assert!(rounds as u64 * 2 <= 60 + 2 * 4, "took the slot after {} seconds", rounds * 2);
        for _ in 0..60 {
            fleet.a_round();
        }
        let board = fleet.sim.the_board_on_top().unwrap();
        assert!(board.instructions.iter().any(|e| e.operation == operation), "B3: the instruction was kept");
        assert_eq!(pinned_by(&fleet, &other, since).len(), 1, "its board, once, and no repeating cycle");
    }

    /// **B3 and B11 as written 2026-10-18: ten unsettled reads, spaced, span
    /// the whole settle.**
    #[test]
    fn the_spaced_reads_cover_the_settle() {
        assert!(THE_SPACING_OF_UNSETTLED_READS * (THE_MOST_UNSETTLED_READS_IN_ONE_TURN as u32 - 1) >= THE_SETTLE_BEFORE_NOTHING_PINNED_IS_BELIEVED);
    }

    /// **`Telegram` B18 — which pin's line is Smoozy's to delete**, each guard
    /// on its own: the bot's own message, opening with the head, pinned by no
    /// person; the line's identity, never the pinned message's.
    #[test]
    fn a_line_is_smoozys_to_delete_only_where_all_three_hold() {
        let head = format!("{} \u{00b7} Server a\n\nsmoozy-machinery 1\n{{}}", crate::board::text::THE_HEAD);
        let a_pin = |from: Option<bool>, is_bot: bool, text: &str| {
            let mut message = json!({ "message_id": 50_007, "chat": { "id": CHAT },
                "pinned_message": { "message_id": 12, "from": { "is_bot": is_bot }, "text": text } });
            if let Some(from) = from {
                message["from"] = json!({ "is_bot": from });
            }
            message
        };
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(Some(true), true, &head)), Some(50_007));
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(None, true, &head)), Some(50_007), "no sender stated");
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(Some(false), true, &head)), None, "the user pinned it");
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(None, false, &head)), None, "not the bot's own");
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(None, true, "Frame 12 done")), None, "no head");
        // **B18 as changed 2026-11-11 (the four questions, batch 4): a pin the
        // bot made is Smoozy's**, B3 pinning a user's message again, whatever
        // it pinned.
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(Some(true), false, &head)), Some(50_007), "the user's own message, pinned again");
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(Some(true), true, "Frame 12 done")), Some(50_007), "a job's message, pinned again");
        // A pin an older server made, under the head before step 13's words
        // sweep, is still Smoozy's own.
        let the_older_head = format!("{} \u{00b7} Server a\n\nsmoozy-machinery 1\n{{}}", crate::board::text::THE_HEAD_BEFORE_2026_10_28);
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&a_pin(Some(true), true, &the_older_head)), Some(50_007), "the older head");
        let mut naming_itself = a_pin(Some(true), true, &head);
        naming_itself["pinned_message"]["message_id"] = json!(50_007);
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&naming_itself), None, "never the pinned message");
        assert_eq!(the_line_a_pin_of_smoozys_wrote(&json!({ "message_id": 50_007, "text": "hello" })), None, "not a pin");
    }

    /// **Sitting 6 of the Fable review, F3 as changed 2026-11-12 — updates
    /// numbered afresh after a week with none are still read.** Telegram's
    /// page: *"If there are no new updates for at least a week, then identifier
    /// of the next update will be chosen randomly instead of sequentially"*,
    /// and *"An update is considered confirmed as soon as getUpdates is called
    /// with an offset higher than its update_id"*
    /// (`https://core.telegram.org/bots/api`, `Update` and `getUpdates`, read
    /// 2026-11-12). Until this date the holder went on asking from its kept
    /// position, so an update numbered below it was confirmed unread, and
    /// every one after it: the bot never answered again.
    #[test]
    fn sitting_6_updates_numbered_afresh_after_a_week_of_silence_are_still_read() {
        let mut fleet = AFleet::new();
        fleet.sim.state().next_update = 5_000;
        fleet.start("a");
        fleet.rounds_until(100, |f| f.holders() == vec!["a".to_string()]).expect("a holds");
        fleet.sim.an_update(CHAT, "hello");
        fleet.rounds_until(10, |f| !lock(&f.handed_on).is_empty()).expect("the first update was handed on");
        for _ in 0..3 {
            fleet.a_round();
        }
        let asked_from = |fleet: &AFleet| {
            let s = fleet.sim.state();
            s.heard.iter().rev().find(|(_, method, _)| method == "getUpdates").map(|(_, _, fields)| fields.get("offset").cloned())
        };
        assert!(matches!(asked_from(&fleet), Some(Some(_))), "inside the week the ask carries the kept position");
        // Eight days with no update, and Telegram numbers the next one afresh.
        *lock(&fleet.clock.0) += Duration::from_secs(8 * 24 * 60 * 60);
        fleet.sim.state().next_update = 40;
        fleet.sim.an_update(CHAT, "/status");
        fleet
            .rounds_until(20, |f| lock(&f.handed_on).contains(&41))
            .expect("the update numbered afresh is handed on");
        // And the one after it, asked for from the new position.
        fleet.sim.an_update(CHAT, "/status");
        fleet.rounds_until(20, |f| lock(&f.handed_on).contains(&42)).expect("the next one too");
        assert_eq!(lock(&fleet.handed_on).iter().filter(|id| **id == 41).count(), 1, "handed on once");
    }

    /// **Sitting 6 of the Fable review, B3 as changed 2026-11-12 — an
    /// instruction the old holder's board accepted while a claimant was
    /// between copying that board and pinning its own is not lost.** The old
    /// holder's line comes back in that gap; its edit of the old board is read
    /// back, since the old board is still the reported pin; the claimant's
    /// board, copied before the edit, is then pinned without it. Until this
    /// date no board carried the instruction after that, and nothing said so.
    #[test]
    fn sitting_6_an_instruction_accepted_while_the_board_is_copied_reaches_the_new_board() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b".to_string() } else { "a".to_string() };
        // The holder's line stalls, and the other machine's pin of its fresh
        // board will wait.
        {
            let mut s = fleet.sim.state();
            s.cut.insert(holder.clone());
            s.hold_the_pin_of_a_board_by = Some(other.clone());
        }
        let at = fleet.members.iter().position(|m| m.name == other).unwrap();
        let mut claimant = fleet.members.remove(at);
        let clock = fleet.clock.clone();
        let claiming = std::thread::spawn(move || {
            for _ in 0..200 {
                if claimant.listener.is_holding() {
                    break;
                }
                claimant.listener.a_turn();
                if let Some(ask) = claimant.listener.the_ask_to_make() {
                    let got = claimant.listener.client().get_updates(ask.offset, ask.wait_seconds);
                    claimant.listener.what_the_ask_brought(ask, got);
                }
                *lock(&clock.0) += THE_READ_CADENCE;
            }
            claimant
        });
        let given = Instant::now();
        while !fleet.sim.state().a_pin_is_held {
            assert!(given.elapsed() < Duration::from_secs(30), "the other machine never came to pin its board");
            std::thread::sleep(Duration::from_millis(1));
        }
        // The claimant has copied the old board and sent its own, not pinned
        // yet. The old holder's line comes back and its turn runs: it accepts
        // a stop for the other machine's job on the old board.
        fleet.sim.state().cut.remove(&holder);
        let stop = an_action_for(&other, "stop", json!({})).unwrap();
        fleet.member(&holder).listener.propose(stop.clone());
        fleet.member(&holder).listener.a_turn();
        assert!(
            fleet.member(&holder).listener.the_instructions_accepted_lately().iter().any(|e| e.operation == stop.operation),
            "the old board's read-back accepted the stop, so the phone is told it was sent"
        );
        fleet.sim.state().the_held_pin_goes = true;
        let claimant = claiming.join().expect("the claimant's turns ended");
        assert!(claimant.listener.is_holding(), "the other machine took the slot");
        fleet.members.push(claimant);
        assert!(
            !fleet.sim.the_board_on_top().unwrap().instructions.iter().any(|e| e.operation == stop.operation),
            "the new board was copied before the stop"
        );
        fleet
            .rounds_until(40, |f| lock(&f.acted).contains(&(other.clone(), stop.operation.clone())))
            .expect("the stop reached the new board and was acted on");
        assert_eq!(fleet.holders(), vec![other.clone()]);
        assert_eq!(lock(&fleet.acted).iter().filter(|(_, op)| *op == stop.operation).count(), 1, "acted on once");
    }

    /// **The Fable review's sitting 6 follow-up, its left item 3 — `Telegram`
    /// B3 as changed 2026-11-12: an old holder that dies after confirming a
    /// Stop in the hand-over's gap, and starts again, proposes it again**, so
    /// it reaches the new board and is acted on. Until this date it was lost
    /// with the process, after the phone was told *Stop sent*.
    #[test]
    fn follow_up_a_holder_that_dies_in_the_gap_and_starts_again_proposes_the_stop_again() {
        let mut fleet = AFleet::new();
        let (store_a, _) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("gap-a");
        let (store_b, _) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("gap-b");
        fleet.start_keeping_its_state_in("a", Box::new(store_a.clone()));
        fleet.start_keeping_its_state_in("b", Box::new(store_b.clone()));
        fleet
            .rounds_until(100, |f| f.holders().len() == 1 && f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("one machine holds and both are on the roster");
        let holder = fleet.holders().remove(0);
        let other = if holder == "a" { "b".to_string() } else { "a".to_string() };
        let holders_store = if holder == "a" { store_a.clone() } else { store_b.clone() };
        {
            let mut s = fleet.sim.state();
            s.cut.insert(holder.clone());
            s.hold_the_pin_of_a_board_by = Some(other.clone());
        }
        let at = fleet.members.iter().position(|m| m.name == other).unwrap();
        let mut claimant = fleet.members.remove(at);
        let clock = fleet.clock.clone();
        let claiming = std::thread::spawn(move || {
            for _ in 0..200 {
                if claimant.listener.is_holding() {
                    break;
                }
                claimant.listener.a_turn();
                if let Some(ask) = claimant.listener.the_ask_to_make() {
                    let got = claimant.listener.client().get_updates(ask.offset, ask.wait_seconds);
                    claimant.listener.what_the_ask_brought(ask, got);
                }
                *lock(&clock.0) += THE_READ_CADENCE;
            }
            claimant
        });
        let given = Instant::now();
        while !fleet.sim.state().a_pin_is_held {
            assert!(given.elapsed() < Duration::from_secs(30), "the other machine never came to pin its board");
            std::thread::sleep(Duration::from_millis(1));
        }
        fleet.sim.state().cut.remove(&holder);
        let stop = an_action_for(&other, "stop", json!({})).unwrap();
        fleet.member(&holder).listener.propose(stop.clone());
        fleet.member(&holder).listener.a_turn();
        assert!(
            fleet.member(&holder).listener.the_instructions_accepted_lately().iter().any(|e| e.operation == stop.operation),
            "the old board's read-back accepted the stop"
        );
        // **The old holder dies here**, before it reads the new board.
        let at = fleet.members.iter().position(|m| m.name == holder).unwrap();
        fleet.members.remove(at);
        fleet.sim.state().the_held_pin_goes = true;
        let claimant = claiming.join().expect("the claimant's turns ended");
        assert!(claimant.listener.is_holding(), "the other machine took the slot");
        fleet.members.push(claimant);
        assert!(
            !fleet.sim.the_board_on_top().unwrap().instructions.iter().any(|e| e.operation == stop.operation),
            "the new board was copied before the stop"
        );
        // **It starts again on its own store.**
        fleet.start_keeping_its_state_in(&holder, Box::new(holders_store.clone()));
        fleet
            .rounds_until(40, |f| lock(&f.acted).contains(&(other.clone(), stop.operation.clone())))
            .expect("the stop reached the new board and was acted on");
        assert_eq!(lock(&fleet.acted).iter().filter(|(_, op)| *op == stop.operation).count(), 1, "acted on once");
        fleet.rounds_until(40, |_| false);
        assert_eq!(holders_store.the_entries_last_held().unwrap(), None, "the record is emptied once the stop is on a board");
        for store in [store_a, store_b] {
            let _ = std::fs::remove_dir_all(store.path_for_tests().parent().expect("its scratch folder"));
        }
    }

    /// **Sitting 6 of the Fable review, F3c — an update whose work is done
    /// and whose position could not be written is not handled again in this
    /// run.** Until 2026-11-12 it came back at the next ask and its work was
    /// done again, every two seconds, for as long as the store could not be
    /// written: a typed request answered over and over.
    #[test]
    fn sitting_6_an_update_whose_position_cannot_be_written_is_handed_on_once() {
        let mut fleet = AFleet::new();
        let (store, stops_writes) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("position");
        fleet.start_keeping_its_state_in("a", Box::new(store));
        fleet.rounds_until(100, |f| f.holders() == vec!["a".to_string()]).expect("a holds");
        for _ in 0..3 {
            fleet.a_round();
        }
        std::fs::create_dir(&stops_writes).expect("writes stopped");
        fleet.sim.an_update(CHAT, "/status");
        let update = fleet.sim.state().next_update;
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(lock(&fleet.handed_on).iter().filter(|id| **id == update).count(), 1, "its work is done once");
        assert_eq!(fleet.holders(), vec!["a".to_string()]);
        // The store can be written again: the position is written and asked from.
        std::fs::remove_dir(&stops_writes).expect("writes let through");
        fleet.rounds_until(10, |f| f.sim.state().confirmed.contains(&update)).expect("the update is confirmed");
        assert_eq!(lock(&fleet.handed_on).iter().filter(|id| **id == update).count(), 1);
        let _ = std::fs::remove_dir_all(stops_writes.parent().expect("its scratch folder"));
    }

    /// **Sitting 6 of the Fable review, F3c — a machinery message whose
    /// identity could not be written is not sent again, and a board whose
    /// identity could not be written is still pinned and held.** Until
    /// 2026-11-12 a machine whose store could not be written sent a new
    /// machinery message at every turn it had something to say, and one alone
    /// on the bot sent a new board at every claim and never held the slot.
    #[test]
    fn sitting_6_a_machinery_message_and_a_board_whose_identity_cannot_be_written_are_sent_once() {
        let sent_by = |fleet: &AFleet, name: &str| {
            fleet.sim.state().heard.iter().filter(|(caller, method, _)| caller == name && method == "sendMessage").count()
        };
        // A machine that does not hold, with something to say.
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a"]);
        let (store, stops_writes) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("machinery");
        std::fs::create_dir(&stops_writes).expect("writes stopped");
        fleet.start_keeping_its_state_in("b", Box::new(store));
        fleet
            .rounds_until(100, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("the second machine announced itself and was listed");
        for _ in 0..20 {
            fleet.a_round();
        }
        assert_eq!(sent_by(&fleet, "b"), 1, "one machinery message");
        assert_eq!(fleet.holders(), vec![holder]);
        let _ = std::fs::remove_dir_all(stops_writes.parent().expect("its scratch folder"));

        // A machine alone on the bot, taking the slot.
        let mut alone = AFleet::new();
        let (store, stops_writes) = crate::worker_state::a_file_store_whose_writes_can_be_stopped("board");
        std::fs::create_dir(&stops_writes).expect("writes stopped");
        alone.start_keeping_its_state_in("c", Box::new(store));
        alone.rounds_until(150, |f| f.holders() == vec!["c".to_string()]).expect("it holds the slot with a board it could not record");
        for _ in 0..90 {
            alone.a_round();
        }
        assert_eq!(sent_by(&alone, "c"), 1, "one board");
        assert_eq!(alone.sim.state().pins.len(), 1);
        let _ = std::fs::remove_dir_all(stops_writes.parent().expect("its scratch folder"));
    }

    /// **B10, as written 2026-11-12: a pin of a machine's own machinery
    /// message that reaches nothing keeps that message.** The live pass of that
    /// date (new fault 11) saw a new coordination message after a stalled
    /// server came back; Codex's read found that any failed pin sent a fresh
    /// machinery message and recorded it over the first. A stalled server's
    /// calls reach nothing when it comes back, so one machine ended with two.
    #[test]
    fn a_machinery_message_whose_pin_reached_nothing_is_pinned_again_and_not_sent_again() {
        let sent_by = |fleet: &AFleet, name: &str| {
            fleet.sim.state().heard.iter().filter(|(caller, method, _)| caller == name && method == "sendMessage").count()
        };
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b".to_string() } else { "a".to_string() };
        fleet
            .rounds_until(100, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("the other machine announced itself and was listed");
        let before = sent_by(&fleet, &other);
        assert_eq!(before, 1, "one machinery message, its announcement");
        // Its next pins reach nothing, and it has something new to say.
        fleet.sim.state().machinery_pins_reach_nothing.insert(other.clone(), 3);
        let stop = an_action_for(&holder, "stop", json!({})).unwrap();
        fleet.member(&other).listener.propose(stop.clone());
        fleet
            .rounds_until(60, |f| lock(&f.acted).contains(&(holder.clone(), stop.operation.clone())))
            .unwrap_or_else(|| panic!("the proposal was never acted on; {} machinery messages sent", sent_by(&fleet, &other)));
        assert_eq!(sent_by(&fleet, &other), before, "a second machinery message was sent for the same machine");
    }

    /// **Sitting 6 of the Fable review, Sol's point on B3's change — a full
    /// instruction that replaced its context-resolution entry on the old
    /// board, after the claimant copied that entry, still reaches the new
    /// board.** The new board carries the resolution entry under the same
    /// operation identity, so the old holder says the full instruction as the
    /// replacement it is (B8, B15). Proposed as a new instruction it was
    /// dropped as already on the board, and the tap was lost.
    #[test]
    fn sitting_6_a_replacement_accepted_while_the_board_is_copied_reaches_the_new_board() {
        let (mut fleet, holder) = a_fleet_with_one_holder(&["a", "b"]);
        let other = if holder == "a" { "b".to_string() } else { "a".to_string() };
        let full = an_action_for(&other, "stop", json!({})).unwrap();
        let resolution = AnEntry {
            kind: AKindOfEntry::ContextResolution,
            addressee: TheAddressee::RoutingKey(format!("key-{other}")),
            deadline_seconds: THE_DEFAULT_RESOLUTION_DEADLINE.as_secs(),
            ..full.clone()
        };
        fleet.member(&holder).listener.propose(resolution.clone());
        fleet
            .rounds_until(10, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == full.operation)))
            .expect("the resolution entry is on the board");
        {
            let mut s = fleet.sim.state();
            s.cut.insert(holder.clone());
            s.hold_the_pin_of_a_board_by = Some(other.clone());
        }
        let at = fleet.members.iter().position(|m| m.name == other).unwrap();
        let mut claimant = fleet.members.remove(at);
        let clock = fleet.clock.clone();
        let claiming = std::thread::spawn(move || {
            for _ in 0..200 {
                if claimant.listener.is_holding() {
                    break;
                }
                claimant.listener.a_turn();
                if let Some(ask) = claimant.listener.the_ask_to_make() {
                    let got = claimant.listener.client().get_updates(ask.offset, ask.wait_seconds);
                    claimant.listener.what_the_ask_brought(ask, got);
                }
                *lock(&clock.0) += THE_READ_CADENCE;
            }
            claimant
        });
        let given = Instant::now();
        while !fleet.sim.state().a_pin_is_held {
            assert!(given.elapsed() < Duration::from_secs(30), "the other machine never came to pin its board");
            std::thread::sleep(Duration::from_millis(1));
        }
        // The old holder's line comes back: the full instruction replaces the
        // resolution entry on the old board, and is read back.
        fleet.sim.state().cut.remove(&holder);
        fleet.member(&holder).listener.propose_a_replacement(full.clone());
        fleet.member(&holder).listener.a_turn();
        assert!(
            fleet.member(&holder).listener.the_instructions_accepted_lately().iter().any(|e| e.operation == full.operation && e.kind == AKindOfEntry::Action),
            "the old board's read-back accepted the full instruction"
        );
        fleet.sim.state().the_held_pin_goes = true;
        let claimant = claiming.join().expect("the claimant's turns ended");
        assert!(claimant.listener.is_holding(), "the other machine took the slot");
        fleet.members.push(claimant);
        assert!(
            fleet.sim.the_board_on_top().unwrap().instructions.iter().any(|e| e.operation == full.operation && e.kind == AKindOfEntry::ContextResolution),
            "the new board was copied with the resolution entry"
        );
        fleet
            .rounds_until(40, |f| lock(&f.acted).contains(&(other.clone(), full.operation.clone())))
            .expect("the full instruction replaced the entry on the new board and was acted on");
    }
}
