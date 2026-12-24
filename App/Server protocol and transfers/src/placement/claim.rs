//! **`Rented-server runtime` G1b's claim, performed: the exclusive create of the
//! claim file, through the subsystem's own open.**
//!
//! # Why this is a different instrument from the machine's
//!
//! `Rented-server runtime` G1a's kernel-held lock *"belongs to a machine-side
//! holder and to no other"*. Before hand-over there is no Smoozy program on the
//! machine at all, the command channel's invocations are per-invocation
//! processes whose exit releases any lock they took, and **the file-transfer
//! subsystem's observed request set carries no lock operation of any kind**. So
//! what claims the transaction here is **one operation rather than a
//! mechanism**: the exclusive create of the claim file itself.
//!
//! **The operation is revision 3's own.** `SSH_FXF_EXCL`,
//! `draft-ietf-secsh-filexfer-02` §6.3, read 2026-08-22: *"Causes the request to
//! fail if the named file already exists. SSH_FXF_CREAT MUST also be specified
//! if this flag is used."*
//!
//! **It is observed refused on rented machines and not only at the caller's own
//! end.** The multi-provider batch of 2026-08-22 posed it on three machines
//! across three sellers, two operating-system families, two machine kinds and
//! three versions of the server software — *"Exclusive create over an existing
//! path | refused (`Failure`)"* — with the control on the same row, a plain
//! create over the same path succeeding.
//!
//! # It is written first and named second, so it never stands empty
//!
//! **`Rented-server runtime` G1b's paragraph of 2026-12-22.** The exclusive
//! create above is of a file of this claimant's own, beside the claim; the
//! owner's fields go into it; **and the plain rename gives it the claim's
//! name.** That rename refuses a name already taken (S16), so it is the claim.
//! *(Until that date the claim file itself was created and then filled, and a
//! line dropped between the two left it empty for good: no later setup or
//! update on that server could begin.)* **A claimant that did not win removes
//! its own file.** A line dropped before the rename leaves it behind, and
//! nothing reads it.
//!
//! # What this claim is worth, and it is one degree weaker than the other
//!
//! **`Rented-server runtime` G18 reads *live* one degree weaker here and that
//! document says so**: an unacquirable claim naming another installation may be
//! live or abandoned, because there is no process whose exit releases it. **No
//! claim that names an owner is judged by its age**, which is that document's
//! own Section 16 item 23 and is the price of refusing a deadline.
//!
//! # The one claim that is judged by its age
//!
//! **An empty claim file names nobody**, and one left by an earlier copy of
//! Smoozy blocks a server for good. [`an_empty_claim_is_taken_over`] takes one
//! that is ten minutes old by the server's own clock, and one claimant alone
//! can. Until then the caller is told a claim stands whose owner could not be
//! read, **and it changes no phase, no pointer, no staging path and no health
//! result** — which is what `Rented-server runtime` G1a says a failed
//! acquisition does.
//!
//! **Markers used in this file that belong to another document, each with the
//! document it belongs to.** `Rented-server runtime` G1a, G1b, G10, G18.

use smoozy_runtime::package::phase::{
    claim, Claim, ClaimOutcome, Phase, TransactionOwner,
};
use smoozy_runtime::the_program::records;
use smoozy_runtime::written_form;
use smoozy_state::identities::{Identity, IdentityKind};
use tokio::io::{AsyncRead, AsyncWrite};

use crate::placement::records::{the_record_at, WhetherTheDurabilityOrderingApplied};
use crate::subsystem::client::Subsystem;
use crate::subsystem::{StatusCode, SubsystemFailure};

/// **The claim's own path, and it is the same one `Rented-server runtime` G1a
/// names.**
///
/// *"The lock is at one fixed path in the package area — the same path G1b
/// claims."* The name is
/// [`smoozy_runtime::the_program::records::THE_PACKAGE_TRANSACTION_CLAIM`],
/// which is where that name lives; **this function composes the path and invents
/// no second name for it**.
pub fn the_claims_own_path(package_area: &str) -> String {
    the_record_at(package_area, records::THE_PACKAGE_TRANSACTION_CLAIM)
}

/// The claim's path, as a value a caller can hold on to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheClaimsOwnPath(pub String);

impl TheClaimsOwnPath {
    /// In a package area.
    pub fn in_the_package_area(package_area: &str) -> TheClaimsOwnPath {
        TheClaimsOwnPath(the_claims_own_path(package_area))
    }
}

/// **How many bytes of a standing claim are read.**
///
/// Bounded rather than open, for the reason
/// [`crate::reconnection::THE_MOST_THE_RECORD_MAY_HOLD`] gives: a length taken
/// off a far end is a number the far end chose. **A claim longer than this is a
/// claim that does not read back**, which is the refusal branch and not a
/// truncation that parses.
pub const THE_MOST_A_CLAIM_MAY_HOLD: usize = 8 * 1024;

/// **What taking the claim reached, and it is the rules half's three answers
/// with one more beside them.**
///
/// **The fourth is this side's own**: a claimant can meet a claim file that
/// exists and holds nothing readable — an empty one an earlier copy of Smoozy
/// left, or one written in a form this copy does not read.
/// `Rented-server runtime` G1a says what happens then — *the claimant is told
/// that a claim stands and that its owner could not be read*, and it changes no
/// phase, no pointer, no staging path and no health result. **That is not the
/// machine's file server failing**, and reporting it as one tells the user a
/// perfectly good rental is broken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhatTakingTheClaimReached {
    /// The rules half's own answer, unchanged.
    TheRulesHalfSays(ClaimOutcome),
    /// **`Rented-server runtime` G1a's window.** A claim stands and its owner
    /// could not be read.
    AClaimStandsWhoseOwnerCouldNotBeRead,
}

/// **`Rented-server runtime` G1b's claim, taken.**
///
/// **The exclusive create is the claim**, and what is done about one that
/// already stands is not decided here: it is
/// [`smoozy_runtime::package::phase::claim`]'s, which is the one place that
/// judgement lives on either performer.
///
/// **One take-over is permitted and it needs no timer: a claim naming the
/// claimant's own installation identity** (`Rented-server runtime` G10's
/// identity). `Desktop app and delivery` admits one ordinary running instance
/// per user, so a claim written by this installation cannot also be held by a
/// live process of it. **A claim naming another installation is never taken
/// over, whatever its age.**
pub async fn take_the_claim<S>(
    subsystem: &mut Subsystem<S>,
    package_area: &str,
    mine: &TransactionOwner,
    the_phase_it_is_claimed_against: Phase,
) -> Result<(WhatTakingTheClaimReached, WhetherTheDurabilityOrderingApplied), SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let at = the_claims_own_path(package_area);
    // **The claim's own create and fill are not a published write**, so the
    // only S20 question this function raises is the take-back's, below. Where
    // no take-back happens the answer is the announcement's own, asked of the
    // one function that scopes S20.
    let announced = crate::placement::records::whether_the_durability_ordering_applies(
        subsystem
            .announcement()
            .announces(crate::subsystem::wire::extension::FSYNC),
    );

    let Some(own) = a_name_of_this_claimants_own(&at) else {
        return Err(SubsystemFailure::TheAnswerCouldNotBeRead);
    };
    if let Err(why) = write_a_whole_claim_at(subsystem, &own, mine, the_phase_it_is_claimed_against).await {
        let _ = subsystem.remove(own.as_bytes()).await;
        return Err(why);
    }
    let reached = the_claim_is_named(subsystem, package_area, &at, &own, mine).await;
    // **A claim that was not taken leaves no file behind.** The rename has
    // already taken this file away where it was.
    if !matches!(reached, Ok((WhatTakingTheClaimReached::TheRulesHalfSays(ClaimOutcome::Acquired), _))) {
        let _ = subsystem.remove(own.as_bytes()).await;
    }
    reached.map(|(reached, ordering)| (reached, ordering.unwrap_or(announced)))
}

/// **The claimant's own file given the claim's name, or what stands there
/// answered.** The ordering is the take-back's own, where one happened.
async fn the_claim_is_named<S>(
    subsystem: &mut Subsystem<S>,
    package_area: &str,
    at: &str,
    own: &str,
    mine: &TransactionOwner,
) -> Result<(WhatTakingTheClaimReached, Option<WhetherTheDurabilityOrderingApplied>), SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    if it_was_given_the_name(subsystem, own, at).await? {
        return Ok((WhatTakingTheClaimReached::TheRulesHalfSays(ClaimOutcome::Acquired), None));
    }
    let mut standing = what_the_claim_file_holds(subsystem, package_area).await?;
    if standing.is_empty() {
        if an_empty_claim_is_taken_over(subsystem, at, own).await? {
            return Ok((WhatTakingTheClaimReached::TheRulesHalfSays(ClaimOutcome::Acquired), None));
        }
        // Another claimant may have come first, and is then the one named.
        standing = what_the_claim_file_holds(subsystem, package_area).await.unwrap_or_default();
    }
    // **A claim that is there and does not read back stands, and its owner
    // could not be read** — it is not the connection or the machine's own
    // file-transfer server failing under the transaction, and reporting it as
    // one tells the user a perfectly good rental is broken.
    let Ok(standing) = written_form::read::<Claim>(&standing) else {
        return Ok((WhatTakingTheClaimReached::AClaimStandsWhoseOwnerCouldNotBeRead, None));
    };
    match claim(Some(&standing), &mine.installation) {
        ClaimOutcome::TakenBackFromThisInstallation => {
            // **The take-back replaces the claim's contents in place.**
            // Removing and re-creating would leave a window in which the
            // transaction had no owner at all, which is the one thing the
            // claim exists to prevent.
            let ordering = write_the_claim_into(subsystem, at, mine, standing.phase).await?;
            Ok((
                WhatTakingTheClaimReached::TheRulesHalfSays(ClaimOutcome::TakenBackFromThisInstallation),
                Some(ordering),
            ))
        }
        // The rules half answers `Acquired` only for an absent claim, which
        // the rename above has already handled.
        _ => Ok((
            WhatTakingTheClaimReached::TheRulesHalfSays(ClaimOutcome::InProgress {
                owner: standing.owner,
                phase: standing.phase,
            }),
            None,
        )),
    }
}

/// **How long an empty claim file is left alone**, in the whole seconds the
/// file-transfer subsystem gives a file's time in: ten minutes.
///
/// It bounds nothing that names an owner. The gap it waits out is one round
/// trip of an earlier copy of Smoozy, between making the file and filling it.
pub const AN_EMPTY_CLAIM_IS_LEFT_FOR: u32 = 10 * 60;

/// **`Rented-server runtime` G1b's paragraph of 2026-12-22: an empty claim
/// file taken over, by one claimant alone.** Whether this one took it.
///
/// **Its age is read by the server's own clock**: this claimant's own file was
/// written a moment ago, so its time is the server's *now*.
///
/// **Two claimants never both win, and the name it is moved to is why.** That
/// name is made from the empty file's own last-changed time, and the plain
/// rename refuses a name already taken, so an empty file is moved away once
/// and never again: a second claimant that read the same empty file is refused
/// even where the claim's name has since been given to the first one's claim.
/// **So the moved file is left there**, empty.
async fn an_empty_claim_is_taken_over<S>(
    subsystem: &mut Subsystem<S>,
    at: &str,
    own: &str,
) -> Result<bool, SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let left = subsystem.lstat(at.as_bytes()).await?;
    let now = subsystem.lstat(own.as_bytes()).await?;
    let (Some(0), Some(last_changed), Some(now)) = (left.size, left.modification_time, now.modification_time) else {
        return Ok(false);
    };
    if now.saturating_sub(last_changed) < AN_EMPTY_CLAIM_IS_LEFT_FOR {
        return Ok(false);
    }
    let aside = format!("{at}-empty-{last_changed}");
    if !it_was_given_the_name(subsystem, at, &aside).await? {
        return Ok(false);
    }
    // **Still empty, or it is put back**: whoever made it filled it as it was
    // moved, and it is theirs.
    if subsystem.lstat(aside.as_bytes()).await?.size != Some(0) {
        it_was_given_the_name(subsystem, &aside, at).await?;
        return Ok(false);
    }
    // **A new claimant may have come in between**, and then it is the owner.
    it_was_given_the_name(subsystem, own, at).await
}

/// **S16's plain rename, which refuses a name already taken**, and whether it
/// gave the file its new name. A file that is no longer there was taken by
/// another claimant first.
async fn it_was_given_the_name<S>(
    subsystem: &mut Subsystem<S>,
    from: &str,
    to: &str,
) -> Result<bool, SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    match subsystem.rename(from.as_bytes(), to.as_bytes()).await {
        Ok(()) => Ok(true),
        Err(SubsystemFailure::TheServerRefused(StatusCode::Failure)) => Ok(false),
        Err(why) if why.is_the_path_not_being_there() => Ok(false),
        Err(why) => Err(why),
    }
}

/// **A name beside the claim that no other claimant composes**: two acts of
/// one copy of Smoozy may reach here at once, so it is drawn afresh each time
/// and never from the installation.
fn a_name_of_this_claimants_own(at: &str) -> Option<String> {
    let drawn = Identity::issue(IdentityKind::Operation).ok()?;
    Some(format!("{at}-{}", drawn.as_text()))
}

/// **The claim file's own bytes, bounded, and read as content.** One that is
/// there and does not read back is never read as an absent one, and never as
/// an owner either.
async fn what_the_claim_file_holds<S>(
    subsystem: &mut Subsystem<S>,
    package_area: &str,
) -> Result<Vec<u8>, SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let at = the_claims_own_path(package_area);
    let handle = subsystem.open_to_read(at.as_bytes()).await?;
    let read = subsystem.read_at(&handle, 0, THE_MOST_A_CLAIM_MAY_HOLD).await;
    subsystem.close(&handle).await?;
    read
}

/// **Removed at the terminal write, and by nothing else.**
///
/// `Rented-server runtime` G1b: *"It is removed at the terminal write, and by
/// nothing else."* **There is no descriptor to close after it here**, which is
/// the whole difference from the machine's own half: nothing on this side holds
/// a lock whose release could race the removal.
pub async fn release_the_claim_at_the_terminal_write<S>(
    subsystem: &mut Subsystem<S>,
    package_area: &str,
) -> Result<(), SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let at = the_claims_own_path(package_area);
    match subsystem.remove(at.as_bytes()).await {
        Ok(()) => Ok(()),
        // Already gone is removed.
        Err(why) if why.is_the_path_not_being_there() => Ok(()),
        Err(why) => Err(why),
    }
}

/// **A whole claim in a new file**, flushed where the server offers it
/// (S20), so what the rename then names is never empty.
async fn write_a_whole_claim_at<S>(
    subsystem: &mut Subsystem<S>,
    own: &str,
    mine: &TransactionOwner,
    phase: Phase,
) -> Result<(), SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let standing = Claim {
        owner: mine.clone(),
        phase,
    };
    let bytes = written_form::write(&standing)
        .map_err(|_| SubsystemFailure::TheAnswerCouldNotBeRead)?;
    let flushed = subsystem
        .announcement()
        .announces(crate::subsystem::wire::extension::FSYNC);
    let handle = subsystem.create_exclusively(own.as_bytes()).await?;
    subsystem.send_a_write(&handle, 0, &bytes).await?;
    subsystem.settle_the_writes().await?;
    if flushed {
        subsystem.make_durable(&handle).await?;
    }
    subsystem.close(&handle).await
}

/// The claim's contents, replaced in place — the take-back's own write.
async fn write_the_claim_into<S>(
    subsystem: &mut Subsystem<S>,
    at: &str,
    mine: &TransactionOwner,
    phase: Phase,
) -> Result<WhetherTheDurabilityOrderingApplied, SubsystemFailure>
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let standing = Claim {
        owner: mine.clone(),
        phase,
    };
    let bytes = written_form::write(&standing)
        .map_err(|_| SubsystemFailure::TheAnswerCouldNotBeRead)?;
    crate::placement::records::publish_durably(subsystem, at, &bytes).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_claims_path_carries_the_one_name_that_record_has() {
        assert_eq!(
            the_claims_own_path("/opt/smoozy/package"),
            format!("/opt/smoozy/package/{}", records::THE_PACKAGE_TRANSACTION_CLAIM)
        );
    }

    /// **No claim that names an owner is judged by its age**, which is
    /// `Rented-server runtime` G18's own refusal of a deadline. The test is a
    /// reading of this file's own text, because what is being asserted is an
    /// absence: the ten minutes are read in one place, and that place is
    /// reached only where the claim file holds nothing.
    #[test]
    fn only_an_empty_claim_is_judged_by_its_age() {
        let whole = include_str!("claim.rs");
        let working: Vec<&str> = whole
            .split_once("\n#[cfg(test)]")
            .expect("this file has a test module")
            .0
            .lines()
            .map(str::trim_start)
            .filter(|line| !line.starts_with("//"))
            .collect();
        assert!(!working.iter().any(|line| line.contains("Duration") || line.contains("Instant")));
        let reads = |what: &str| working.iter().filter(|line| line.contains(what)).count();
        assert_eq!(reads("AN_EMPTY_CLAIM_IS_LEFT_FOR"), 2, "its one home and its one reader");
        let at = working
            .iter()
            .position(|line| line.starts_with("if an_empty_claim_is_taken_over("))
            .expect("the take-over is reached");
        assert_eq!(working[at - 1], "if standing.is_empty() {");
    }
}
