//! **E19's trust set: from the recovery keys a build carries to the online
//! keys a manifest may be signed by.**
//!
//! **The chain, in one paragraph.** A build carries two recovery public keys
//! (E19, from 2026-10-24) and nothing else it trusts on its own. Every online
//! key a manifest may be signed by is named by a **trust statement**: the whole
//! set of accepted online keys, with every revocation so far, at a trust
//! sequence that only goes up, signed by **either** recovery key. A copy holds
//! the newest statement it has accepted and moves to a newer one only where a
//! recovery key still in force signed it. **The manifest never names a key of
//! its own** — it names identifiers, and an identifier means a key only where
//! the statement in force says so.
//!
//! **E19's three statements.**
//!
//! - **Transition.** The next online key is added beside the current one, and
//!   manifests carry both signatures through the overlap. A copy that missed
//!   the overlap moves straight to the newest statement, because each statement
//!   carries the whole set and every one is kept on hosting.
//! - **Loss.** The current key is gone, so there is no overlap: a prepared key
//!   is put in force by the recovery signature alone.
//! - **Compromise.** The compromised identifier is revoked and a replacement put
//!   in force. **A revocation is kept for ever**: every later statement must
//!   carry it, and no later statement may put that identifier back.
//!
//! **Two recovery keys, and what they do here.** Either one alone signs a
//! statement. A statement may revoke a recovery key as well as an online key,
//! and **a statement is never admitted under a recovery key it revokes, or one
//! an accepted statement has revoked** — E19's *"a revoked key cannot
//! authorize its own recovery"*. An online key never signs a statement at all,
//! so for an online key that rule holds by there being no route. **What two
//! keys do not do** is written at E19: one key is still enough to sign, so a
//! copy that meets a thief's statement before the other key's revocation can
//! accept it.
//!
//! **The monotonic trust sequence.** A copy stores the highest it has accepted
//! and **refuses a statement at or below it, however good its signature** — at
//! or below, because two different statements at one sequence would leave the
//! copy choosing.
//!
//! **What is kept, and why it is worth anything.** `State, identity and
//! recovery` J6's desktop-update trust record holds the greatest accepted
//! release sequence, the greatest accepted trust sequence and the statement
//! accepted at it, with its recovery signature. **`State, identity and
//! recovery` J7: before either number refuses anything, the kept statement is
//! verified again against the recovery keys this build carries**, and a record
//! whose statement will not verify, or does not carry the number the record
//! claims, is discarded whole — [`what_the_record_is_worth`].
//!
//! **The Creator's two recovery keys are carried from 2026-11-01**, with the
//! statement naming the first everyday key, and
//! [`THE_RECOVERY_KEYS_THIS_BUILD_CARRIES`] says where their secret halves are.
//!
//! **How a clause marker is written in this crate, and it is a rule rather than
//! a habit.** A marker with no document beside it means a clause of this
//! crate's own plan, `Preparation/Architecture/Desktop app and delivery.md`.
//! Every other document's marker is written with that document at the site.

use smoozy_server_protocol::release::{
    a_signature_verifies, Canonical, PublicKeyBytes, Reading, SignatureBytes,
};

use super::THE_STATEMENT_SIGNING_CONTEXT;

/// The trust statement format this build composes and reads.
pub const THE_STATEMENT_FORMAT: &str = "smoozy-desktop-update-trust-statement-1";

// ------------------------------------------------- what this build carries

/// **One recovery key a build carries: its public half, its name, and one
/// public proof that somebody holds its other half.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ACarriedRecoveryKey {
    pub identifier: &'static str,
    pub public_key: PublicKeyBytes,
    /// **A signature the secret half made once, over
    /// [`THE_RECOVERY_PROOF_MESSAGE`], under
    /// [`super::THE_RECOVERY_PROOF_CONTEXT`].** It gives nothing away about the
    /// key; what it is worth is that thirty-two bytes nobody holds the other
    /// half of, or a mistyped key, fails a test the day it is written here
    /// rather than at the first update months later. The server package's root
    /// carries the same kind of proof (`smoozy_server_protocol::release::trust`).
    pub proof: SignatureBytes,
}

/// The exact bytes each recovery key signs once, when it is made.
pub const THE_RECOVERY_PROOF_MESSAGE: &[u8] =
    b"a Smoozy desktop-update recovery key, proved once when it was made";

/// **The recovery keys this build carries — the Creator's two master keys,
/// from 2026-11-01.**
///
/// **E19 asks for two, from the first build that can update itself, and both
/// are the Creator's.** The pairs were made once, on 2026-11-01, on the
/// Creator's Mac, from the operating system's own randomness
/// (`Audits/Build/Step 11/Making the update keys — what was done.md`). **The
/// secret halves are the Creator's alone**: master key 1 in their password
/// manager, master key 2 in a separate secret note kept apart from it. They are
/// on no build machine, in no keychain, in no hosting and never in this
/// repository; the folder they were handed over in was deleted by the Creator
/// the same day. **What is here is the two public halves and the proof each
/// secret half made once**, which give nothing away.
///
/// **The tests below hold what must be true of them**: exactly two, distinct,
/// each with a proof that verifies, none of them a key any written-down seed
/// in this workspace makes, and neither the server package's root. The
/// precedent is 2026-09-06's, when the server package's root was carried the
/// same way (`Audits/Build/Step 8a/Decisions record.md`).
pub const THE_RECOVERY_KEYS_THIS_BUILD_CARRIES: &[ACarriedRecoveryKey] = &[
    ACarriedRecoveryKey {
        identifier: "master-1",
        public_key: [
            0x3f, 0x17, 0xb5, 0x96, 0xfe, 0x57, 0x0a, 0x52, 0xfa, 0x23, 0xf8, 0x54, 0x87, 0x48, 0x6c, 0xd4,
            0xc0, 0x82, 0xda, 0x96, 0xed, 0x70, 0xa8, 0x71, 0x58, 0xe0, 0xe6, 0x23, 0x18, 0x47, 0x87, 0x39,
        ],
        proof: [
            0x0d, 0xa8, 0xa7, 0xb3, 0xd0, 0xf8, 0x51, 0x05, 0xc4, 0x2c, 0x60, 0xd0, 0x68, 0x3d, 0x84, 0x23,
            0xdf, 0x43, 0xb4, 0x50, 0xd5, 0xdf, 0x64, 0xc5, 0x4f, 0x36, 0xe3, 0xff, 0x88, 0xb7, 0xc2, 0x89,
            0x8d, 0x9b, 0xd9, 0x2b, 0xbb, 0xc6, 0xc8, 0x47, 0xfc, 0x09, 0xcd, 0x25, 0xc0, 0x0f, 0x0a, 0x9a,
            0x70, 0x16, 0x83, 0x66, 0xca, 0x32, 0x64, 0x4f, 0x69, 0x29, 0x55, 0xed, 0x8a, 0xfa, 0xf0, 0x00,
        ],
    },
    ACarriedRecoveryKey {
        identifier: "master-2",
        public_key: [
            0xe1, 0xb0, 0x81, 0xe5, 0xb9, 0xad, 0x38, 0x19, 0x18, 0x63, 0x59, 0xe9, 0x3c, 0x05, 0xd4, 0xaf,
            0x9b, 0xd7, 0x70, 0x52, 0x61, 0x65, 0xa9, 0xd2, 0xcb, 0xb3, 0xaa, 0x83, 0x91, 0x2a, 0x43, 0xc5,
        ],
        proof: [
            0xae, 0x13, 0x36, 0xdb, 0x6c, 0x37, 0xbf, 0xd6, 0xe5, 0x47, 0x58, 0xce, 0x8e, 0x29, 0x43, 0x58,
            0x92, 0xa4, 0xe0, 0xd7, 0x7e, 0xb3, 0x85, 0x06, 0x2b, 0x20, 0x13, 0xd8, 0x6d, 0x4a, 0x58, 0x8e,
            0xfa, 0x57, 0x94, 0x6f, 0x1d, 0xf2, 0x86, 0x4a, 0x02, 0x26, 0x39, 0x03, 0xef, 0xd1, 0x5e, 0x5d,
            0xac, 0xf7, 0x6c, 0x05, 0xe1, 0x78, 0x02, 0xd6, 0xc4, 0x15, 0x7d, 0xe7, 0xeb, 0xf5, 0xce, 0x0f,
        ],
    },
];

/// **A trust statement a build carries, as the bytes that were signed.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ACarriedStatement {
    pub bytes: &'static [u8],
    pub its_recovery_signature: SignatureBytes,
}

/// **The online key set this build carries — one everyday key, `everyday-1`,
/// from 2026-11-01.**
///
/// E19's *"the current accepted online signing-key set"* is carried as the
/// recovery-signed statement that names it, so a build's own set is checked
/// the same way as a fetched one and a record always has a statement to keep.
/// **This is the first statement**: trust sequence 1, a transition, one online
/// key (`everyday-1`, in force from release sequence 0), nothing revoked —
/// signed by master key 1 under [`THE_STATEMENT_SIGNING_CONTEXT`] on the day
/// the keys were made. The everyday key's secret half is in the Creator's
/// password manager and in the Mac's login keychain, where a release reads it
/// (`App/Release/src/secret.rs`).
pub const THE_STATEMENT_THIS_BUILD_CARRIES: Option<ACarriedStatement> = Some(ACarriedStatement {
    bytes: &[
        0x00, 0x00, 0x00, 0x27, 0x73, 0x6d, 0x6f, 0x6f, 0x7a, 0x79, 0x2d, 0x64, 0x65, 0x73, 0x6b, 0x74,
        0x6f, 0x70, 0x2d, 0x75, 0x70, 0x64, 0x61, 0x74, 0x65, 0x2d, 0x74, 0x72, 0x75, 0x73, 0x74, 0x2d,
        0x73, 0x74, 0x61, 0x74, 0x65, 0x6d, 0x65, 0x6e, 0x74, 0x2d, 0x31, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x0a, 0x65,
        0x76, 0x65, 0x72, 0x79, 0x64, 0x61, 0x79, 0x2d, 0x31, 0xd2, 0xc1, 0xba, 0xb9, 0xdf, 0x7a, 0x35,
        0x37, 0x93, 0xac, 0x7a, 0x70, 0x98, 0xd5, 0x10, 0xd3, 0x21, 0x67, 0x1c, 0xd9, 0xdf, 0x70, 0x8a,
        0x39, 0xda, 0x59, 0x0f, 0x49, 0x97, 0x64, 0xd3, 0x9e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    its_recovery_signature: [
        0x40, 0xf8, 0xc7, 0x45, 0xbf, 0x3e, 0x90, 0xeb, 0xc9, 0x02, 0xae, 0x69, 0xf2, 0xdb, 0x9e, 0x20,
        0x19, 0x10, 0xbc, 0x86, 0x3e, 0xa5, 0xc5, 0xae, 0x61, 0x7f, 0x9d, 0x4a, 0x35, 0xff, 0x48, 0x00,
        0xa7, 0x3d, 0x53, 0x71, 0x86, 0x48, 0x59, 0x3e, 0x73, 0x34, 0x95, 0xdc, 0x19, 0xe6, 0x67, 0x4c,
        0x8b, 0xb7, 0x6b, 0xc0, 0x65, 0x4f, 0x0d, 0x7f, 0x07, 0x1b, 0x1d, 0xcc, 0xcb, 0xc7, 0xb2, 0x03,
    ],
});

/// **The greatest update release sequence published when this build was made
/// — ~~zero, because none has been~~ ~~2927, Smoozy 0.3.0's~~ ~~2967, Smoozy
/// 0.3.1's~~ ~~3325, Smoozy 0.4.0's~~ ~~3391, Smoozy 0.4.1's~~ ~~3396, Smoozy
/// 0.4.2's~~ ~~3519, Smoozy 0.4.3's~~ ~~3527, Smoozy 0.4.4's~~ ~~3535, Smoozy
/// 0.1.0's, the first in the one repository~~ ~~3561, Smoozy 0.1.1's~~ 3566,
/// Smoozy 0.1.2's.** *(Struck
/// 2026-11-08: zero held until Smoozy 0.3.0, the first
/// release carrying `desktop-update`, was published at 2927. Struck again
/// 2026-11-15: 2927 held until Smoozy 0.3.1 was published at 2967. Struck again
/// 2026-11-23: 2967 held until Smoozy 0.4.0 was published at 3325. Struck again
/// 2026-11-24: 3325 held until Smoozy 0.4.1 was published at 3391. Struck again
/// 2026-12-01: 3391 held until Smoozy 0.4.2 was published at 3396. Struck again
/// 2026-12-05: 3396 held until Smoozy 0.4.3 was published at 3519. Struck again
/// 2026-12-06: 3519 held until Smoozy 0.4.4 was published at 3527. Struck again
/// 2026-12-20: 3527 held until Smoozy 0.1.0 was published at 3535. Struck again
/// 2026-12-21: 3535 held until Smoozy 0.1.1 was published at 3561. Struck
/// again 2026-12-23: 3561 held until Smoozy 0.1.2 was published at 3566.)*
///
/// It is the floor a copy that remembers nothing is held to, the way the
/// server package's built-in pair is (`Server protocol and transfers` B9):
/// without it, every fresh install and every record `State, identity and
/// recovery` J7 discards would accept any genuine manifest ever signed. **It is
/// raised by hand to the last published release's own sequence**, never to a
/// value derived from the build.
///
/// ~~**It is 2927, raised 2026-11-08, before 0.3.1: the release sequence of
/// Smoozy 0.3.0's published `desktop-update`** (`v0.3.0`, from `3413d32d2`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 2927.~~
/// *(Struck 2026-11-15: 2927 was the last published update file's sequence
/// until Smoozy 0.3.1 was published at 2967.)*
///
/// ~~**It is 2967, raised 2026-11-15, before 0.4.0: the release sequence of
/// Smoozy 0.3.1's published `desktop-update`** (`v0.3.1`, from `61a55174c`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 2967.~~
/// *(Struck 2026-11-23: 2967 was the last published update file's sequence
/// until Smoozy 0.4.0 was published at 3325.)*
///
/// ~~**It is 3325, raised 2026-11-23, before 0.4.1: the release sequence of
/// Smoozy 0.4.0's published `desktop-update`** (`v0.4.0`, from `241c1eb65`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3325.~~
/// *(Struck 2026-11-24: 3325 was the last published update file's sequence
/// until Smoozy 0.4.1 was published at 3391.)*
///
/// ~~**It is 3391, raised 2026-11-24, before 0.4.2: the release sequence of
/// Smoozy 0.4.1's published `desktop-update`** (`v0.4.1`, from `a51008d42`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3391.~~
/// *(Struck 2026-12-01: 3391 was the last published update file's sequence
/// until Smoozy 0.4.2 was published at 3396.)*
///
/// ~~**It is 3396, raised 2026-12-01, before 0.4.3: the release sequence of
/// Smoozy 0.4.2's published `desktop-update`** (`v0.4.2`, from `bf778be8f`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3396.~~
/// *(Struck 2026-12-05: 3396 was the last published update file's sequence
/// until Smoozy 0.4.3 was published at 3519.)*
///
/// ~~**It is 3519, raised 2026-12-05, before 0.4.4: the release sequence of
/// Smoozy 0.4.3's published `desktop-update`** (`v0.4.3`, from `6b61f422f`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3519.~~
/// *(Struck 2026-12-06: 3519 was the last published update file's sequence
/// until Smoozy 0.4.4 was published at 3527.)*
///
/// ~~**It is 3527, raised 2026-12-06, before 0.4.5: the release sequence of
/// Smoozy 0.4.4's published `desktop-update`** (`v0.4.4`, from `b1433ca52`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3527.~~
/// *(Struck 2026-12-20: 3527 was the last published update file's sequence
/// until Smoozy 0.1.0 was published at 3535.)*
///
/// ~~**It is 3535, raised 2026-12-20, before 0.1.1: the release sequence of
/// Smoozy 0.1.0's published `desktop-update`** (`v0.1.0`, from `20a8ac0dd`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3535.~~
/// *(Struck 2026-12-21: 3535 was the last published update file's sequence
/// until Smoozy 0.1.1 was published at 3561.)*
///
/// ~~**It is 3561, raised 2026-12-21, before 0.1.2: the release sequence of
/// Smoozy 0.1.1's published `desktop-update`** (`v0.1.1`, from `7a3d9a611`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3561.~~
/// *(Struck 2026-12-23: 3561 was the last published update file's sequence
/// until Smoozy 0.1.2 was published at 3566.)*
///
/// **It is 3566, raised 2026-12-23, before 0.1.3: the release sequence of
/// Smoozy 0.1.2's published `desktop-update`** (`v0.1.2`, from `9732a588b`),
/// read off that file at the latest address with `smoozy-release check`, which
/// verified it through the desktop's own reading at release sequence 3566.
/// Raised again before the next release's green run, to the last published
/// update file's own sequence.
pub const THE_GREATEST_RELEASE_SEQUENCE_PUBLISHED_WHEN_THIS_BUILD_WAS_MADE: u64 = 3566;

/// One recovery key, as the trust set uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ARecoveryKey {
    pub identifier: String,
    pub public_key: PublicKeyBytes,
}

/// **Everything a build brings to the chain, as one value.**
///
/// **The rule is held in the tests through this rather than through the
/// constants**, because a test that states its own carried set goes on meaning
/// the same thing on the day the Creator's keys are written above.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheCarriedSet {
    pub recovery_keys: Vec<ARecoveryKey>,
    /// The statement the build carries, as bytes and recovery signature.
    pub statement: Option<(Vec<u8>, SignatureBytes)>,
    pub greatest_release_sequence_published: u64,
}

impl TheCarriedSet {
    /// What this build carries.
    pub fn this_build() -> TheCarriedSet {
        TheCarriedSet {
            recovery_keys: THE_RECOVERY_KEYS_THIS_BUILD_CARRIES
                .iter()
                .map(|key| ARecoveryKey {
                    identifier: key.identifier.to_string(),
                    public_key: key.public_key,
                })
                .collect(),
            statement: THE_STATEMENT_THIS_BUILD_CARRIES
                .map(|carried| (carried.bytes.to_vec(), carried.its_recovery_signature)),
            greatest_release_sequence_published:
                THE_GREATEST_RELEASE_SEQUENCE_PUBLISHED_WHEN_THIS_BUILD_WAS_MADE,
        }
    }

    /// **Whether a build carrying this set can believe any update file at
    /// all** — E10b's one rule, and the release's (`App/Release`): with no
    /// recovery key carried, no file verifies, so the build never checks and
    /// the release writes no file. **One home for the rule**, so the two
    /// cannot come to disagree.
    pub fn carries_a_recovery_key(&self) -> bool {
        !self.recovery_keys.is_empty()
    }
}

// --------------------------------------------------------- the statement

/// **Which of E19's three statements this is.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhichStatement {
    Transition,
    Loss,
    Compromise,
}

impl WhichStatement {
    fn as_number(self) -> u32 {
        match self {
            WhichStatement::Transition => 1,
            WhichStatement::Loss => 2,
            WhichStatement::Compromise => 3,
        }
    }

    fn from_number(number: u32) -> Option<WhichStatement> {
        match number {
            1 => Some(WhichStatement::Transition),
            2 => Some(WhichStatement::Loss),
            3 => Some(WhichStatement::Compromise),
            _ => None,
        }
    }
}

/// **One online key a statement puts in force.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnOnlineKey {
    pub identifier: String,
    pub public_key: PublicKeyBytes,
    /// **E19's activation sequence: the first release sequence this key may
    /// sign.** A manifest below it is not this key's to sign.
    pub first_release_sequence: u64,
}

/// **A trust statement, every field of it.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustStatement {
    pub statement_format: String,
    /// **E19's monotonically increasing trust sequence.**
    pub trust_sequence: u64,
    pub which: WhichStatement,
    /// **The whole set in force after it**, never a change to the one before.
    pub online_keys: Vec<AnOnlineKey>,
    /// Every online identifier revoked so far, this statement's own included.
    pub revoked_online_keys: Vec<String>,
    /// Every recovery identifier revoked so far, this statement's own included.
    pub revoked_recovery_keys: Vec<String>,
}

impl TrustStatement {
    /// Read a statement from the exact bytes that were signed. **Nothing is
    /// guessed at**: a short read, a trailing byte, an unknown kind, another
    /// format, or one identifier named twice in one list all give nothing.
    pub fn read(bytes: &[u8]) -> Option<TrustStatement> {
        let statement = read_fields(bytes)?;
        if statement.statement_format != THE_STATEMENT_FORMAT {
            return None;
        }
        fn distinct<'a>(names: impl Iterator<Item = &'a String>) -> bool {
            let mut seen = std::collections::HashSet::new();
            names.into_iter().all(|name| seen.insert(name))
        }
        let all_distinct = distinct(statement.online_keys.iter().map(|key| &key.identifier))
            && distinct(statement.revoked_online_keys.iter())
            && distinct(statement.revoked_recovery_keys.iter());
        all_distinct.then_some(statement)
    }

    /// The canonical bytes. **The release side's function** and the tests'.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Canonical::new();
        out.text(&self.statement_format)
            .u64(self.trust_sequence)
            .u32(self.which.as_number())
            .u32(self.online_keys.len() as u32);
        for key in &self.online_keys {
            out.text(&key.identifier)
                .digest(&key.public_key)
                .u64(key.first_release_sequence);
        }
        out.u32(self.revoked_online_keys.len() as u32);
        for identifier in &self.revoked_online_keys {
            out.text(identifier);
        }
        out.u32(self.revoked_recovery_keys.len() as u32);
        for identifier in &self.revoked_recovery_keys {
            out.text(identifier);
        }
        out.finish()
    }

    /// **The key this statement puts in force under that identifier, where it
    /// may sign at this release sequence.** Revoked, not yet active, or not
    /// named: none.
    pub fn the_key_that_may_sign(
        &self,
        identifier: &str,
        release_sequence: u64,
    ) -> Option<&AnOnlineKey> {
        if self
            .revoked_online_keys
            .iter()
            .any(|revoked| revoked == identifier)
        {
            return None;
        }
        self.online_keys.iter().find(|key| {
            key.identifier == identifier && key.first_release_sequence <= release_sequence
        })
    }
}

fn read_fields(bytes: &[u8]) -> Option<TrustStatement> {
    let mut reading = Reading::of(bytes);
    let statement_format = reading.text()?;
    let trust_sequence = reading.u64()?;
    let which = WhichStatement::from_number(reading.u32()?)?;
    let how_many = reading.u32()?;
    let mut online_keys = Vec::new();
    for _ in 0..how_many {
        online_keys.push(AnOnlineKey {
            identifier: reading.text()?,
            public_key: reading.digest()?,
            first_release_sequence: reading.u64()?,
        });
    }
    let how_many = reading.u32()?;
    let mut revoked_online_keys = Vec::new();
    for _ in 0..how_many {
        revoked_online_keys.push(reading.text()?);
    }
    let how_many = reading.u32()?;
    let mut revoked_recovery_keys = Vec::new();
    for _ in 0..how_many {
        revoked_recovery_keys.push(reading.text()?);
    }
    reading.end()?;
    Some(TrustStatement {
        statement_format,
        trust_sequence,
        which,
        online_keys,
        revoked_online_keys,
        revoked_recovery_keys,
    })
}

/// **Which recovery key, of those given, signed these bytes**, skipping every
/// identifier in `revoked`. Each candidate is tried; nothing outside the signed
/// bytes says which one to try.
fn the_recovery_key_that_signed<'a>(
    recovery_keys: &'a [ARecoveryKey],
    revoked: &[String],
    bytes: &[u8],
    signature: &SignatureBytes,
) -> Option<&'a ARecoveryKey> {
    recovery_keys
        .iter()
        .filter(|key| !revoked.contains(&key.identifier))
        .find(|key| {
            a_signature_verifies(
                &key.public_key,
                THE_STATEMENT_SIGNING_CONTEXT,
                bytes,
                signature,
            )
        })
}

/// **A statement admitted against the carried recovery keys alone**, as it
/// would be re-verified: signed by a carried key the statement itself does not
/// revoke. Used for the build's own statement and for the kept one.
fn verified_against_the_carried_keys(
    carried: &TheCarriedSet,
    bytes: &[u8],
    signature: &SignatureBytes,
) -> Option<TrustStatement> {
    let statement = TrustStatement::read(bytes)?;
    the_recovery_key_that_signed(
        &carried.recovery_keys,
        &statement.revoked_recovery_keys,
        bytes,
        signature,
    )?;
    Some(statement)
}

// ------------------------------------------------------------ the record

/// **`State, identity and recovery` J6's desktop-update trust record, and its
/// fields are that row's.**
///
/// The statement is kept as the bytes that were signed, with the signature
/// beside it, so verifying it again verifies what was verified the first time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheUpdateTrustRecord {
    pub greatest_accepted_release_sequence: u64,
    pub greatest_accepted_trust_sequence: u64,
    pub the_statement_accepted_at_that_trust_sequence: Vec<u8>,
    pub its_recovery_signature: SignatureBytes,
}

/// **What a kept record turns out to be worth — `State, identity and
/// recovery` J7.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhatTheRecordIsWorth {
    /// The kept statement verified against a carried recovery key, and the
    /// stored trust sequence is its own: both numbers stand.
    ItsNumbersStand {
        greatest_accepted_release_sequence: u64,
        the_statement: TrustStatement,
    },
    /// **Absent, malformed, will not verify, or claims a trust sequence that is
    /// not its statement's own — discarded whole.** The floor the build carries
    /// still stands; the next genuine statement re-establishes the record on its
    /// own merits. **`State, identity and recovery` J8: a correction and not a
    /// weakening**, since raising a number still needs a statement a recovery
    /// key signed.
    ///
    /// **One case is discarded that is not damage, and it is safe.** A kept
    /// statement signed by a recovery key this build no longer carries — a
    /// newer build that dropped a revoked key — will not verify here. Nothing is
    /// lost: the build's own statement is at least as new, and the next update
    /// file carries the rest.
    ItIsDiscarded,
}

/// **`State, identity and recovery` J7, performed.** Called before a stored
/// number refuses anything.
pub fn what_the_record_is_worth(
    carried: &TheCarriedSet,
    remembered: Option<&TheUpdateTrustRecord>,
) -> WhatTheRecordIsWorth {
    let Some(record) = remembered else {
        return WhatTheRecordIsWorth::ItIsDiscarded;
    };
    let Some(statement) = verified_against_the_carried_keys(
        carried,
        &record.the_statement_accepted_at_that_trust_sequence,
        &record.its_recovery_signature,
    ) else {
        return WhatTheRecordIsWorth::ItIsDiscarded;
    };
    // **The recovery signature covers the statement and no field of the
    // record**, so a stored trust sequence that is not the statement's own can
    // only be damage, and it is discarded as damage.
    if record.greatest_accepted_trust_sequence != statement.trust_sequence {
        return WhatTheRecordIsWorth::ItIsDiscarded;
    }
    WhatTheRecordIsWorth::ItsNumbersStand {
        greatest_accepted_release_sequence: record.greatest_accepted_release_sequence,
        the_statement: statement,
    }
}

// --------------------------------------------------------- the chain

/// **The trust in force: where the chain stands before an update file is
/// read, and after each statement in it is admitted.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheTrustInForce {
    /// The recovery keys this build carries. Which of them may still sign is
    /// [`TheTrustInForce::revoked_recovery_keys`]'s to say.
    pub recovery_keys: Vec<ARecoveryKey>,
    /// **The statement in force, with the bytes and signature it arrived as**,
    /// or none where no statement this build can verify has ever been met.
    pub statement: Option<(TrustStatement, Vec<u8>, SignatureBytes)>,
    /// **The floor a manifest's release sequence is held to**: the greater of
    /// what this build carries and what the kept record stands on.
    pub the_release_sequence_floor: u64,
}

impl TheTrustInForce {
    /// The trust sequence in force; zero where no statement is.
    pub fn trust_sequence(&self) -> u64 {
        self.statement
            .as_ref()
            .map_or(0, |(statement, _, _)| statement.trust_sequence)
    }

    /// Every recovery identifier revoked so far.
    pub fn revoked_recovery_keys(&self) -> &[String] {
        self.statement.as_ref().map_or(&[], |(statement, _, _)| {
            statement.revoked_recovery_keys.as_slice()
        })
    }

    fn revoked_online_keys(&self) -> &[String] {
        self.statement.as_ref().map_or(&[], |(statement, _, _)| {
            statement.revoked_online_keys.as_slice()
        })
    }

    /// **Where the chain starts: the newer of the build's own statement and the
    /// kept one, each verified against the carried recovery keys.**
    ///
    /// The kept record is judged by `State, identity and recovery` J7 first; a
    /// discarded one contributes neither its statement nor its release
    /// sequence. **A build whose own statement will not verify contributes no
    /// statement** — a build like that is broken, and the test beside the
    /// constant fails on it.
    pub fn at_the_start(
        carried: &TheCarriedSet,
        remembered: Option<&TheUpdateTrustRecord>,
    ) -> TheTrustInForce {
        let mut statement = carried.statement.as_ref().and_then(|(bytes, signature)| {
            verified_against_the_carried_keys(carried, bytes, signature)
                .map(|statement| (statement, bytes.clone(), *signature))
        });
        let mut floor = carried.greatest_release_sequence_published;
        if let WhatTheRecordIsWorth::ItsNumbersStand {
            greatest_accepted_release_sequence,
            the_statement,
        } = what_the_record_is_worth(carried, remembered)
        {
            floor = floor.max(greatest_accepted_release_sequence);
            let kept_is_newer = statement.as_ref().is_none_or(|(the_builds, _, _)| {
                the_statement.trust_sequence > the_builds.trust_sequence
            });
            if kept_is_newer {
                let record = remembered.expect("a record that stands was remembered");
                statement = Some((
                    the_statement,
                    record.the_statement_accepted_at_that_trust_sequence.clone(),
                    record.its_recovery_signature,
                ));
            }
        }
        TheTrustInForce {
            recovery_keys: carried.recovery_keys.clone(),
            statement,
            the_release_sequence_floor: floor,
        }
    }

    /// **Admit one statement, in this order: newer, signed by a recovery key
    /// still in force, readable, not signed by a key it revokes, forgetting no
    /// revocation, putting no revoked key back, and being the statement it says
    /// it is.**
    ///
    /// The trust sequence is read before the signature is checked, and only to
    /// refuse: a statement at or below the one in force is refused without
    /// anything in it being acted on.
    pub fn admit(
        &self,
        bytes: &[u8],
        signature: &SignatureBytes,
    ) -> Result<TheTrustInForce, WhyTheStatementWasRefused> {
        let at = trust_sequence_of(bytes)
            .ok_or(WhyTheStatementWasRefused::ItIsNotAStatementThisBuildKnows)?;
        if self.statement.is_some() && at <= self.trust_sequence() {
            return Err(WhyTheStatementWasRefused::ItIsNotNewerThanTheTrustInForce);
        }
        let signer = the_recovery_key_that_signed(
            &self.recovery_keys,
            self.revoked_recovery_keys(),
            bytes,
            signature,
        )
        .ok_or(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)?;
        let statement = TrustStatement::read(bytes)
            .ok_or(WhyTheStatementWasRefused::ItIsNotAStatementThisBuildKnows)?;
        if statement.revoked_recovery_keys.contains(&signer.identifier) {
            return Err(WhyTheStatementWasRefused::ItIsSignedByAKeyItRevokes);
        }
        let forgets =
            |kept: &[String], offered: &[String]| kept.iter().any(|one| !offered.contains(one));
        if forgets(self.revoked_online_keys(), &statement.revoked_online_keys)
            || forgets(
                self.revoked_recovery_keys(),
                &statement.revoked_recovery_keys,
            )
        {
            return Err(WhyTheStatementWasRefused::ItForgetsARevocation);
        }
        if statement
            .online_keys
            .iter()
            .any(|key| statement.revoked_online_keys.contains(&key.identifier))
        {
            return Err(WhyTheStatementWasRefused::ItPutsARevokedKeyInForce);
        }
        let revokes_something_new = statement.revoked_online_keys.len()
            > self.revoked_online_keys().len()
            || statement.revoked_recovery_keys.len() > self.revoked_recovery_keys().len();
        let as_it_says = match statement.which {
            WhichStatement::Compromise => revokes_something_new,
            WhichStatement::Transition | WhichStatement::Loss => !revokes_something_new,
        };
        if !as_it_says {
            return Err(WhyTheStatementWasRefused::ItIsNotTheStatementItSaysItIs);
        }
        Ok(TheTrustInForce {
            recovery_keys: self.recovery_keys.clone(),
            statement: Some((statement, bytes.to_vec(), *signature)),
            the_release_sequence_floor: self.the_release_sequence_floor,
        })
    }
}

/// A statement's trust sequence, read without trusting anything else in it.
pub(crate) fn trust_sequence_of(bytes: &[u8]) -> Option<u64> {
    let mut reading = Reading::of(bytes);
    (reading.text()? == THE_STATEMENT_FORMAT).then_some(())?;
    reading.u64()
}

/// **Why an offered statement was not admitted.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyTheStatementWasRefused {
    /// **At or below the trust sequence in force** — E19's *"refuses an older
    /// statement even when its signature is otherwise valid"*.
    ItIsNotNewerThanTheTrustInForce,
    /// No recovery key this build carries and no accepted statement has revoked
    /// signed it: a forged signature, another root, or a revoked key.
    NoRecoveryKeyInForceSignedIt,
    /// It verified and it is not a statement of a format this build knows.
    ItIsNotAStatementThisBuildKnows,
    /// **Its only signer is a recovery key it revokes** — E19's *"a revoked key
    /// cannot authorize its own recovery"*.
    ItIsSignedByAKeyItRevokes,
    /// It leaves out a revocation the statement in force carries.
    ItForgetsARevocation,
    /// It puts in force an online identifier it, or an earlier one, revoked.
    ItPutsARevokedKeyInForce,
    /// **A compromise statement that revokes nothing new, or a transition or
    /// loss statement that does.**
    ItIsNotTheStatementItSaysItIs,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use smoozy_server_protocol::release::a_signature_over;
    use smoozy_server_protocol::release::composing::test_only_keys::{
        a_key_pair_from_a_written_down_seed, AKeyPair,
    };

    // **Throwaway keys, made here from seeds written down here.** A key from a
    // written-down seed is public by construction and cannot be mistaken for
    // one of the Creator's.
    pub(crate) fn recovery_a() -> AKeyPair {
        a_key_pair_from_a_written_down_seed(*b"desktop update recovery A, tests")
    }
    pub(crate) fn recovery_b() -> AKeyPair {
        a_key_pair_from_a_written_down_seed(*b"desktop update recovery B, tests")
    }
    pub(crate) fn online_1() -> AKeyPair {
        a_key_pair_from_a_written_down_seed(*b"desktop update online key 1 test")
    }
    pub(crate) fn online_2() -> AKeyPair {
        a_key_pair_from_a_written_down_seed(*b"desktop update online key 2 test")
    }

    /// A build carrying the two test recovery keys and nothing else.
    pub(crate) fn a_build_with_both_recovery_keys() -> TheCarriedSet {
        TheCarriedSet {
            recovery_keys: vec![
                ARecoveryKey {
                    identifier: "recovery-a".into(),
                    public_key: recovery_a().public,
                },
                ARecoveryKey {
                    identifier: "recovery-b".into(),
                    public_key: recovery_b().public,
                },
            ],
            statement: None,
            greatest_release_sequence_published: 0,
        }
    }

    pub(crate) fn an_online_key(identifier: &str, key: &AKeyPair) -> AnOnlineKey {
        AnOnlineKey {
            identifier: identifier.into(),
            public_key: key.public,
            first_release_sequence: 1,
        }
    }

    pub(crate) fn a_statement(
        trust_sequence: u64,
        which: WhichStatement,
        online_keys: Vec<AnOnlineKey>,
    ) -> TrustStatement {
        TrustStatement {
            statement_format: THE_STATEMENT_FORMAT.into(),
            trust_sequence,
            which,
            online_keys,
            revoked_online_keys: Vec::new(),
            revoked_recovery_keys: Vec::new(),
        }
    }

    pub(crate) fn signed(by: &AKeyPair, statement: &TrustStatement) -> (Vec<u8>, SignatureBytes) {
        let bytes = statement.canonical_bytes();
        let signature = a_signature_over(&by.secret, THE_STATEMENT_SIGNING_CONTEXT, &bytes);
        (bytes, signature)
    }

    fn the_first() -> TrustStatement {
        a_statement(
            1,
            WhichStatement::Transition,
            vec![an_online_key("online-1", &online_1())],
        )
    }

    fn from_nothing() -> TheTrustInForce {
        TheTrustInForce::at_the_start(&a_build_with_both_recovery_keys(), None)
    }

    #[test]
    fn a_statement_reads_back_as_what_was_composed() {
        let statement = TrustStatement {
            revoked_online_keys: vec!["online-0".into()],
            revoked_recovery_keys: vec!["recovery-c".into()],
            ..a_statement(
                9,
                WhichStatement::Compromise,
                vec![an_online_key("online-1", &online_1())],
            )
        };
        assert_eq!(
            TrustStatement::read(&statement.canonical_bytes()).unwrap(),
            statement
        );
        assert_eq!(trust_sequence_of(&statement.canonical_bytes()), Some(9));
        let mut tail = statement.canonical_bytes();
        tail.push(0);
        assert!(TrustStatement::read(&tail).is_none());
    }

    #[test]
    fn either_recovery_key_alone_signs_a_statement_the_chain_admits() {
        for signer in [recovery_a(), recovery_b()] {
            let (bytes, signature) = signed(&signer, &the_first());
            let admitted = from_nothing().admit(&bytes, &signature).unwrap();
            assert_eq!(admitted.trust_sequence(), 1);
            let (statement, _, _) = admitted.statement.as_ref().unwrap();
            assert!(statement.the_key_that_may_sign("online-1", 1).is_some());
        }
    }

    #[test]
    fn a_bad_signature_or_another_root_is_refused() {
        let (bytes, mut signature) = signed(&recovery_a(), &the_first());
        signature[0] ^= 1;
        assert_eq!(
            from_nothing().admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)
        );
        // **A key this build does not carry**, however good the signature.
        let somebody = a_key_pair_from_a_written_down_seed(*b"not a recovery key of this build");
        let (bytes, signature) = signed(&somebody, &the_first());
        assert_eq!(
            from_nothing().admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)
        );
        // **An online key cannot sign a statement**, so a stolen online key
        // cannot vouch for anything.
        let (bytes, signature) = signed(&online_1(), &the_first());
        assert_eq!(
            from_nothing().admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)
        );
    }

    /// **The server package's root, offered for an update, is refused** —
    /// `State, identity and recovery` J10. A server-package key-set statement
    /// signed under its own context by a root this build were to carry as a
    /// recovery key still does not verify here, because the contexts differ;
    /// and a build that carries no update recovery key does not reach for the
    /// server root in their place.
    #[test]
    fn the_server_packages_root_is_refused_for_an_update() {
        use smoozy_server_protocol::release as server_package;
        let server_root = a_key_pair_from_a_written_down_seed(*b"a server-package root, for tests");
        let (bytes, _) = signed(&recovery_a(), &the_first());
        let signed_as_a_server_document = a_signature_over(
            &server_root.secret,
            server_package::THE_KEY_SET_SIGNING_CONTEXT,
            &bytes,
        );
        let carrying_it = TheCarriedSet {
            recovery_keys: vec![ARecoveryKey {
                identifier: "the server root".into(),
                public_key: server_root.public,
            }],
            statement: None,
            greatest_release_sequence_published: 0,
        };
        assert_eq!(
            TheTrustInForce::at_the_start(&carrying_it, None)
                .admit(&bytes, &signed_as_a_server_document),
            Err(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)
        );
        // And the real server-package root this build carries is no recovery
        // key of the update trust set, nor is anything in its place.
        let theirs = server_package::trust::THE_RELEASE_ROOT_THIS_BUILD_CARRIES
            .expect("the server root is carried");
        assert!(TheCarriedSet::this_build()
            .recovery_keys
            .iter()
            .all(|key| key.public_key != theirs));
        assert!(THE_RECOVERY_KEYS_THIS_BUILD_CARRIES
            .iter()
            .all(|key| key.public_key != theirs));
    }

    #[test]
    fn a_statement_at_or_below_the_trust_sequence_in_force_is_refused_however_well_signed() {
        let (bytes, signature) = signed(
            &recovery_a(),
            &a_statement(
                5,
                WhichStatement::Transition,
                vec![an_online_key("online-1", &online_1())],
            ),
        );
        let at_five = from_nothing().admit(&bytes, &signature).unwrap();
        for older in [4, 5] {
            let (bytes, signature) = signed(
                &recovery_b(),
                &a_statement(
                    older,
                    WhichStatement::Transition,
                    vec![an_online_key("online-2", &online_2())],
                ),
            );
            assert_eq!(
                at_five.admit(&bytes, &signature),
                Err(WhyTheStatementWasRefused::ItIsNotNewerThanTheTrustInForce)
            );
        }
        let (bytes, signature) = signed(
            &recovery_b(),
            &a_statement(
                6,
                WhichStatement::Transition,
                vec![an_online_key("online-2", &online_2())],
            ),
        );
        assert_eq!(
            at_five.admit(&bytes, &signature).unwrap().trust_sequence(),
            6
        );
    }

    #[test]
    fn a_transition_carries_both_keys_and_a_loss_moves_with_the_recovery_signature_alone() {
        let (bytes, signature) = signed(&recovery_a(), &the_first());
        let first = from_nothing().admit(&bytes, &signature).unwrap();
        let overlap = a_statement(
            2,
            WhichStatement::Transition,
            vec![
                an_online_key("online-1", &online_1()),
                an_online_key("online-2", &online_2()),
            ],
        );
        let (bytes, signature) = signed(&recovery_a(), &overlap);
        let both = first.admit(&bytes, &signature).unwrap();
        let (statement, _, _) = both.statement.as_ref().unwrap();
        assert!(statement.the_key_that_may_sign("online-1", 9).is_some());
        assert!(statement.the_key_that_may_sign("online-2", 9).is_some());
        // **Loss**: the current key is gone and a prepared one is put in force,
        // from the first statement straight to the third.
        let loss = a_statement(
            3,
            WhichStatement::Loss,
            vec![an_online_key("online-2", &online_2())],
        );
        let (bytes, signature) = signed(&recovery_b(), &loss);
        let after = first.admit(&bytes, &signature).unwrap();
        let (statement, _, _) = after.statement.as_ref().unwrap();
        assert!(statement.the_key_that_may_sign("online-1", 9).is_none());
        assert!(statement.the_key_that_may_sign("online-2", 9).is_some());
        // **The activation sequence**: below it the key may not sign.
        let later = TrustStatement {
            online_keys: vec![AnOnlineKey {
                first_release_sequence: 50,
                ..an_online_key("online-2", &online_2())
            }],
            ..a_statement(4, WhichStatement::Transition, Vec::new())
        };
        assert!(later.the_key_that_may_sign("online-2", 49).is_none());
        assert!(later.the_key_that_may_sign("online-2", 50).is_some());
    }

    #[test]
    fn a_compromised_keys_statement_revokes_it_for_good() {
        let (bytes, signature) = signed(&recovery_a(), &the_first());
        let first = from_nothing().admit(&bytes, &signature).unwrap();
        let compromise = TrustStatement {
            revoked_online_keys: vec!["online-1".into()],
            ..a_statement(
                2,
                WhichStatement::Compromise,
                vec![an_online_key("online-2", &online_2())],
            )
        };
        let (bytes, signature) = signed(&recovery_b(), &compromise);
        let revoked = first.admit(&bytes, &signature).unwrap();
        let (statement, _, _) = revoked.statement.as_ref().unwrap();
        assert!(statement.the_key_that_may_sign("online-1", 1).is_none());

        // **A later statement may not put it back**, by naming it in force…
        let put_back = TrustStatement {
            revoked_online_keys: vec!["online-1".into()],
            ..a_statement(
                3,
                WhichStatement::Transition,
                vec![an_online_key("online-1", &online_1())],
            )
        };
        let (bytes, signature) = signed(&recovery_a(), &put_back);
        assert_eq!(
            revoked.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::ItPutsARevokedKeyInForce)
        );
        // …or by forgetting the revocation.
        let forgets = a_statement(
            3,
            WhichStatement::Transition,
            vec![an_online_key("online-1", &online_1())],
        );
        let (bytes, signature) = signed(&recovery_a(), &forgets);
        assert_eq!(
            revoked.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::ItForgetsARevocation)
        );

        // **A compromise that revokes nothing new is not one, and a transition
        // that revokes something is not one either.**
        let empty_compromise = TrustStatement {
            revoked_online_keys: vec!["online-1".into()],
            ..a_statement(
                3,
                WhichStatement::Compromise,
                vec![an_online_key("online-2", &online_2())],
            )
        };
        let (bytes, signature) = signed(&recovery_a(), &empty_compromise);
        assert_eq!(
            revoked.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::ItIsNotTheStatementItSaysItIs)
        );
        let revoking_transition = TrustStatement {
            revoked_online_keys: vec!["online-1".into()],
            ..a_statement(
                2,
                WhichStatement::Transition,
                vec![an_online_key("online-2", &online_2())],
            )
        };
        let (bytes, signature) = signed(&recovery_a(), &revoking_transition);
        assert_eq!(
            first.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::ItIsNotTheStatementItSaysItIs)
        );
    }

    /// **A stolen recovery key is revoked by the other, and from then on
    /// signs nothing; and no key may revoke itself into a new set.**
    #[test]
    fn a_stolen_recovery_key_is_revoked_by_the_other_and_signs_nothing_after() {
        let (bytes, signature) = signed(&recovery_a(), &the_first());
        let first = from_nothing().admit(&bytes, &signature).unwrap();

        // A cannot sign the statement that revokes A.
        let a_revokes_a = TrustStatement {
            revoked_recovery_keys: vec!["recovery-a".into()],
            ..a_statement(
                2,
                WhichStatement::Compromise,
                vec![an_online_key("online-1", &online_1())],
            )
        };
        let (bytes, signature) = signed(&recovery_a(), &a_revokes_a);
        assert_eq!(
            first.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::ItIsSignedByAKeyItRevokes)
        );

        // B can, and after it A signs nothing.
        let (bytes, signature) = signed(&recovery_b(), &a_revokes_a);
        let without_a = first.admit(&bytes, &signature).unwrap();
        assert_eq!(without_a.revoked_recovery_keys(), ["recovery-a"]);
        let thief = TrustStatement {
            revoked_recovery_keys: vec!["recovery-a".into(), "recovery-b".into()],
            ..a_statement(
                3,
                WhichStatement::Compromise,
                vec![an_online_key("online-2", &online_2())],
            )
        };
        let (bytes, signature) = signed(&recovery_a(), &thief);
        assert_eq!(
            without_a.admit(&bytes, &signature),
            Err(WhyTheStatementWasRefused::NoRecoveryKeyInForceSignedIt)
        );
        // B goes on alone.
        let next = TrustStatement {
            revoked_recovery_keys: vec!["recovery-a".into()],
            ..a_statement(
                3,
                WhichStatement::Transition,
                vec![an_online_key("online-2", &online_2())],
            )
        };
        let (bytes, signature) = signed(&recovery_b(), &next);
        assert_eq!(
            without_a
                .admit(&bytes, &signature)
                .unwrap()
                .trust_sequence(),
            3
        );
    }

    fn a_record(
        by: &AKeyPair,
        statement: &TrustStatement,
        release_sequence: u64,
    ) -> TheUpdateTrustRecord {
        let (bytes, signature) = signed(by, statement);
        TheUpdateTrustRecord {
            greatest_accepted_release_sequence: release_sequence,
            greatest_accepted_trust_sequence: statement.trust_sequence,
            the_statement_accepted_at_that_trust_sequence: bytes,
            its_recovery_signature: signature,
        }
    }

    #[test]
    fn a_kept_record_stands_only_while_its_statement_verifies_and_carries_its_number() {
        let build = a_build_with_both_recovery_keys();
        let sound = a_record(&recovery_b(), &the_first(), 40);
        assert!(matches!(
            what_the_record_is_worth(&build, Some(&sound)),
            WhatTheRecordIsWorth::ItsNumbersStand {
                greatest_accepted_release_sequence: 40,
                ..
            }
        ));
        let mut damaged = sound.clone();
        damaged.its_recovery_signature[3] ^= 1;
        assert_eq!(
            what_the_record_is_worth(&build, Some(&damaged)),
            WhatTheRecordIsWorth::ItIsDiscarded
        );
        let mut raised = sound.clone();
        raised.greatest_accepted_trust_sequence = 9_000;
        assert_eq!(
            what_the_record_is_worth(&build, Some(&raised)),
            WhatTheRecordIsWorth::ItIsDiscarded
        );
        let elsewhere = a_record(
            &a_key_pair_from_a_written_down_seed(*b"a key that signs a forged record"),
            &the_first(),
            40,
        );
        assert_eq!(
            what_the_record_is_worth(&build, Some(&elsewhere)),
            WhatTheRecordIsWorth::ItIsDiscarded
        );
        assert_eq!(
            what_the_record_is_worth(&build, None),
            WhatTheRecordIsWorth::ItIsDiscarded
        );
    }

    #[test]
    fn the_chain_starts_from_the_newer_of_the_builds_statement_and_the_kept_one() {
        let (bytes, signature) = signed(
            &recovery_a(),
            &a_statement(
                3,
                WhichStatement::Transition,
                vec![an_online_key("online-1", &online_1())],
            ),
        );
        let build = TheCarriedSet {
            statement: Some((bytes, signature)),
            greatest_release_sequence_published: 20,
            ..a_build_with_both_recovery_keys()
        };
        // Nothing kept: the build's own, and the build's floor.
        let start = TheTrustInForce::at_the_start(&build, None);
        assert_eq!(
            (start.trust_sequence(), start.the_release_sequence_floor),
            (3, 20)
        );
        // A kept record that is newer: its statement and its floor.
        let newer = a_record(
            &recovery_b(),
            &a_statement(
                5,
                WhichStatement::Transition,
                vec![an_online_key("online-2", &online_2())],
            ),
            30,
        );
        let start = TheTrustInForce::at_the_start(&build, Some(&newer));
        assert_eq!(
            (start.trust_sequence(), start.the_release_sequence_floor),
            (5, 30)
        );
        // A kept record that is older than the build: the build's statement,
        // and still the greater floor.
        let older = a_record(
            &recovery_b(),
            &a_statement(
                2,
                WhichStatement::Transition,
                vec![an_online_key("online-2", &online_2())],
            ),
            25,
        );
        let start = TheTrustInForce::at_the_start(&build, Some(&older));
        assert_eq!(
            (start.trust_sequence(), start.the_release_sequence_floor),
            (3, 25)
        );
        // A discarded record falls back to the build, floor and all.
        let mut damaged = newer.clone();
        damaged.its_recovery_signature[0] ^= 1;
        let start = TheTrustInForce::at_the_start(&build, Some(&damaged));
        assert_eq!(
            (start.trust_sequence(), start.the_release_sequence_floor),
            (3, 20)
        );
    }

    // ---------------------------------------- what this build carries

    /// Every thirty-two-byte literal written down in this workspace's Rust
    /// source — every seed a key in this repository could have been made from.
    /// The same reading `smoozy_server_protocol::release::trust`'s guard makes,
    /// over the same tree.
    fn every_seed_written_down_in_this_workspace() -> Vec<[u8; 32]> {
        fn walk(at: &std::path::Path, out: &mut Vec<[u8; 32]>) {
            let Ok(entries) = std::fs::read_dir(at) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || name.starts_with("target") {
                    continue;
                }
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|it| it == "rs") {
                    let Ok(text) = std::fs::read(&path) else {
                        continue;
                    };
                    let mut at = 0;
                    while at + 2 <= text.len() {
                        if &text[at..at + 2] != b"b\"" {
                            at += 1;
                            continue;
                        }
                        let from = at + 2;
                        let Some(length) = text[from..].iter().position(|byte| *byte == b'"')
                        else {
                            break;
                        };
                        let literal = &text[from..from + length];
                        if !literal.contains(&b'\\') {
                            if let Ok(seed) = <[u8; 32]>::try_from(literal) {
                                out.push(seed);
                            }
                        }
                        at = from + length + 1;
                    }
                }
            }
        }
        let mut out = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
            &mut out,
        );
        out
    }

    /// **What holds on the day the Creator's keys are written in**, and holds
    /// now over an empty list: two or none, distinct, each proved by its own
    /// secret half, none made from a seed written down in this workspace, and
    /// neither the server package's root.
    #[test]
    fn any_recovery_key_this_build_carries_is_one_of_two_proved_keys_this_project_cannot_make() {
        let carried = THE_RECOVERY_KEYS_THIS_BUILD_CARRIES;
        assert!(
            carried.is_empty() || carried.len() == 2,
            "E19 asks for two recovery keys"
        );
        let identifiers: std::collections::HashSet<_> =
            carried.iter().map(|key| key.identifier).collect();
        let public_keys: std::collections::HashSet<_> =
            carried.iter().map(|key| key.public_key).collect();
        assert_eq!(
            (identifiers.len(), public_keys.len()),
            (carried.len(), carried.len())
        );
        let seeds = every_seed_written_down_in_this_workspace();
        assert!(
            seeds.len() >= 9,
            "only {} written-down seeds were read, so the reading has stopped working",
            seeds.len()
        );
        let server_root =
            smoozy_server_protocol::release::trust::THE_RELEASE_ROOT_THIS_BUILD_CARRIES;
        for key in carried {
            assert!(a_signature_verifies(
                &key.public_key,
                super::super::THE_RECOVERY_PROOF_CONTEXT,
                THE_RECOVERY_PROOF_MESSAGE,
                &key.proof
            ));
            assert_ne!(Some(key.public_key), server_root);
            for seed in &seeds {
                assert_ne!(
                    a_key_pair_from_a_written_down_seed(*seed).public,
                    key.public_key
                );
            }
        }
    }

    /// **The statement a build carries verifies under the keys it carries**, or
    /// the build would start every chain from nothing.
    #[test]
    fn the_statement_this_build_carries_verifies_under_the_keys_it_carries() {
        let build = TheCarriedSet::this_build();
        if let Some((bytes, signature)) = &build.statement {
            assert!(verified_against_the_carried_keys(&build, bytes, signature).is_some());
        }
    }

    /// **From 2026-11-01 this build carries the Creator's keys, and exactly
    /// these.** Two master keys under the names `master-1` and `master-2`;
    /// the statement verifies under them, signed by master key 1; it is the
    /// first statement (trust sequence 1, a transition, nothing revoked); and
    /// it puts one everyday key in force, `everyday-1`, from release sequence
    /// 0, so the next release can sign with it.
    #[test]
    fn this_build_carries_the_creators_two_master_keys_and_the_first_statement() {
        assert_eq!(THE_RECOVERY_KEYS_THIS_BUILD_CARRIES.len(), 2);
        assert_eq!(
            THE_RECOVERY_KEYS_THIS_BUILD_CARRIES
                .iter()
                .map(|key| key.identifier)
                .collect::<Vec<_>>(),
            vec!["master-1", "master-2"]
        );
        let build = TheCarriedSet::this_build();
        assert!(build.carries_a_recovery_key());
        let (bytes, signature) = build.statement.clone().expect("a statement is carried");
        let statement = verified_against_the_carried_keys(&build, &bytes, &signature)
            .expect("the carried statement verifies under the carried keys");
        assert_eq!(
            the_recovery_key_that_signed(&build.recovery_keys, &[], &bytes, &signature)
                .map(|key| key.identifier.as_str()),
            Some("master-1")
        );
        assert_eq!(
            (statement.trust_sequence, statement.which),
            (1, WhichStatement::Transition)
        );
        assert!(statement.revoked_online_keys.is_empty());
        assert!(statement.revoked_recovery_keys.is_empty());
        assert_eq!(statement.online_keys.len(), 1);
        assert_eq!(statement.online_keys[0].identifier, "everyday-1");
        assert_eq!(statement.online_keys[0].first_release_sequence, 0);
        // The everyday key is no master key and not the server package's root.
        let everyday = statement.online_keys[0].public_key;
        assert!(build.recovery_keys.iter().all(|key| key.public_key != everyday));
        assert_ne!(
            Some(everyday),
            smoozy_server_protocol::release::trust::THE_RELEASE_ROOT_THIS_BUILD_CARRIES
        );
        // And the chain starts from it on a copy that remembers nothing.
        let start = TheTrustInForce::at_the_start(&build, None);
        assert_eq!(start.trust_sequence(), 1);
        assert!(start
            .statement
            .as_ref()
            .and_then(|(it, _, _)| it.the_key_that_may_sign("everyday-1", 1))
            .is_some());
    }

    /// **The context the everyday key's test line was signed under, the day
    /// the keys were made.** Nothing in Smoozy verifies a document under it.
    const THE_EVERYDAY_TEST_LINE_CONTEXT: &[u8] =
        b"smoozy.update-key-ceremony.everyday-test-line.1\0";

    /// The everyday key's public test line.
    const THE_EVERYDAY_TEST_LINE: &[u8] =
        b"the Smoozy update everyday key, proved once when it was made";

    /// The signature the everyday key's secret half made over that line, once.
    const THE_EVERYDAY_TEST_LINE_SIGNATURE: SignatureBytes = [
        0x77, 0x61, 0x27, 0xd3, 0x42, 0xec, 0xd8, 0xb9, 0x3e, 0xba, 0xf4, 0xc9, 0xf9, 0xf6, 0x3d,
        0x71, 0x33, 0x0b, 0xd9, 0x1a, 0x30, 0x33, 0x7f, 0xee, 0x35, 0x27, 0xeb, 0xd2, 0x44, 0x01,
        0x03, 0xe9, 0xc4, 0xc6, 0xb4, 0x13, 0x6e, 0x63, 0x46, 0xd6, 0x79, 0x47, 0xba, 0xd8, 0x08,
        0x1c, 0x36, 0x42, 0xbd, 0x9e, 0xcb, 0x4f, 0x91, 0x2f, 0x19, 0xa5, 0xc8, 0x57, 0x60, 0xa8,
        0xa2, 0x06, 0x1c, 0x05,
    ];

    /// **Every test line made the day the keys were made verifies, each under
    /// its own key and no other** — each master key's proof, and the everyday
    /// key's line under the public key the carried statement names. So a
    /// mistyped public half, here or in the statement, fails here. **The
    /// everyday line's context is none of the documents' contexts**, so the
    /// line is inert.
    #[test]
    fn the_test_lines_made_with_the_keys_verify_each_under_its_own_key() {
        use super::super::{
            THE_MANIFEST_SIGNING_CONTEXT, THE_RECOVERY_PROOF_CONTEXT,
        };
        let [one, two] = THE_RECOVERY_KEYS_THIS_BUILD_CARRIES else {
            panic!("two master keys are carried");
        };
        for (key, other) in [(one, two), (two, one)] {
            assert!(a_signature_verifies(
                &key.public_key,
                THE_RECOVERY_PROOF_CONTEXT,
                THE_RECOVERY_PROOF_MESSAGE,
                &key.proof
            ));
            assert!(!a_signature_verifies(
                &other.public_key,
                THE_RECOVERY_PROOF_CONTEXT,
                THE_RECOVERY_PROOF_MESSAGE,
                &key.proof
            ));
        }
        let build = TheCarriedSet::this_build();
        let (bytes, _) = build.statement.expect("a statement is carried");
        let statement = TrustStatement::read(&bytes).expect("the statement reads");
        let everyday = statement.online_keys[0].public_key;
        assert!(a_signature_verifies(
            &everyday,
            THE_EVERYDAY_TEST_LINE_CONTEXT,
            THE_EVERYDAY_TEST_LINE,
            &THE_EVERYDAY_TEST_LINE_SIGNATURE
        ));
        for key in [one, two] {
            assert!(!a_signature_verifies(
                &key.public_key,
                THE_EVERYDAY_TEST_LINE_CONTEXT,
                THE_EVERYDAY_TEST_LINE,
                &THE_EVERYDAY_TEST_LINE_SIGNATURE
            ));
        }
        for context in [
            THE_STATEMENT_SIGNING_CONTEXT,
            THE_MANIFEST_SIGNING_CONTEXT,
            THE_RECOVERY_PROOF_CONTEXT,
            smoozy_server_protocol::release::THE_KEY_SET_SIGNING_CONTEXT,
            smoozy_server_protocol::release::THE_MANIFEST_SIGNING_CONTEXT,
            smoozy_server_protocol::release::trust::THE_ROOT_PROOF_CONTEXT,
        ] {
            assert_ne!(context, THE_EVERYDAY_TEST_LINE_CONTEXT);
        }
    }
}
