//! **The files on this computer the dependency check never finds and never
//! sends, and the ones that wait for a press** — `Dependency Upload & Remap`
//! F27's paragraph of 2026-12-22, and `Dependency Upload & Remap` G14b's of the
//! same day.
//!
//! **Two questions, and both are asked of the file's real place**, every link
//! followed. [`it_never_leaves`]: is it inside the user's `.ssh` folder or
//! Smoozy's own data folder, or is it a key `Keys` lists. [`WhatWaitsForAPress`]:
//! is it hidden, does it sit inside a hidden folder, or where the system keeps
//! programs' own data.
//!
//! **A folder is recognised by the identity the filesystem gives it** as well
//! as by its path, since one folder can be reached under two spellings.
//!
//! **Nothing here reads a file's contents.**

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use crate::checking_a_file::TheCheckReachesTheRecord;
use crate::platform::files::{file_identity, FileIdentity};
use crate::platform::locations::{resolve, Location};

/// **The keys `Keys` lists, as this run has read them.** A key taken off the
/// list stays here until Smoozy closes: it is a key still.
static THE_LISTED_KEYS: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// **The key list read afresh** — at each check, each decision that looks, and
/// each press.
pub fn the_listed_keys_are_read(record: &(impl TheCheckReachesTheRecord + ?Sized)) {
    let mut listed = Vec::new();
    record.with_the_record(&mut |connection| {
        listed = crate::record::key_rows::all(connection).unwrap_or_default();
    });
    THE_LISTED_KEYS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(listed.into_iter().map(|row| row.path));
}

/// **The user's home folder and Smoozy's own data folder.**
struct WhereThisUserKeepsThings {
    home: PathBuf,
    smoozys_own: Option<PathBuf>,
}

#[cfg(not(test))]
fn the_users_places() -> Vec<WhereThisUserKeepsThings> {
    resolve(Location::UserHome)
        .ok()
        .map(|home| WhereThisUserKeepsThings {
            home,
            smoozys_own: resolve(Location::PerUserApplicationData).ok(),
        })
        .into_iter()
        .collect()
}

/// **A test never looks at the real two folders**: it stands a home of its own
/// in for them, with [`a_stand_in_home`].
#[cfg(test)]
fn the_users_places() -> Vec<WhereThisUserKeepsThings> {
    let _ = (resolve, Location::UserHome);
    THE_STAND_IN_HOMES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .map(|home| WhereThisUserKeepsThings {
            home: home.clone(),
            smoozys_own: Some(home.join("Smoozy's data")),
        })
        .collect()
}

#[cfg(test)]
static THE_STAND_IN_HOMES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

#[cfg(test)]
pub fn a_stand_in_home(home: &Path) {
    THE_STAND_IN_HOMES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(home.to_path_buf());
}

/// A place with every link followed, or as written where the system will not
/// follow it — some volumes answer no such ask.
fn the_real_place(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// One place, by its real path and by its identity.
struct APlace {
    at: PathBuf,
    identity: Option<FileIdentity>,
}

impl APlace {
    fn of(path: &Path) -> APlace {
        let at = the_real_place(path);
        let identity = file_identity(&at);
        APlace { at, identity }
    }

    fn is(&self, path: &Path, identity: Option<FileIdentity>) -> bool {
        self.at == path || (identity.is_some() && self.identity == identity)
    }
}

/// **What never leaves, as it stands now** — taken once for a walk of many
/// files, or for one question.
pub struct WhatStaysHere {
    folders: Vec<APlace>,
    keys: Vec<APlace>,
}

impl WhatStaysHere {
    pub fn now() -> WhatStaysHere {
        let folders = the_users_places()
            .iter()
            .flat_map(|user| [Some(user.home.join(".ssh")), user.smoozys_own.clone()])
            .flatten()
            .map(|folder| APlace::of(&folder))
            .collect();
        let keys = THE_LISTED_KEYS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .map(|key| APlace::of(key))
            .collect();
        WhatStaysHere { folders, keys }
    }

    /// **Whether this file or folder never leaves**: it is one of the listed
    /// keys, or it is one of the two folders or inside one.
    pub fn holds(&self, path: &Path) -> bool {
        let real = the_real_place(path);
        self.is_a_listed_key(&real)
            || real.ancestors().any(|above| {
                let identity = file_identity(above);
                self.folders.iter().any(|folder| folder.is(above, identity))
            })
    }

    /// The keys' half alone, for a file whose folder has already been asked of.
    pub fn is_a_listed_key(&self, path: &Path) -> bool {
        if self.keys.is_empty() {
            return false;
        }
        let identity = file_identity(path);
        self.keys.iter().any(|key| key.is(path, identity))
    }
}

/// **Whether this file or folder never leaves this computer.**
pub fn it_never_leaves(path: &Path) -> bool {
    WhatStaysHere::now().holds(path)
}

/// **What a linked `.blend` needs that waits for a press** rather than joining
/// the send by itself (`Dependency Upload & Remap` G14b), taken once for a row
/// of many files.
pub struct WhatWaitsForAPress(Vec<ProgramsOwnFolders>);

impl WhatWaitsForAPress {
    pub fn now() -> WhatWaitsForAPress {
        WhatWaitsForAPress(the_users_places().iter().map(|user| ProgramsOwnFolders::of(&user.home)).collect())
    }

    /// Whether a file that a row names waits: hidden itself, or [`Self::by_its_folder`].
    pub fn holds(&self, path: &Path) -> bool {
        let real = the_real_place(path);
        let hidden = real.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"."));
        (hidden && !self.0.iter().any(|user| user.its_blenders_own(&real))) || self.by_its_folder(path)
    }

    /// Whether where this file sits makes it wait. **A folder's files are asked
    /// this alone**: systems leave hidden files of their own in ordinary folders.
    pub fn by_its_folder(&self, path: &Path) -> bool {
        let real = the_real_place(path);
        if self.0.iter().any(|user| user.its_blenders_own(&real)) {
            return false;
        }
        let in_a_hidden_folder = real.parent().is_some_and(|folder| {
            folder.components().any(|part| match part {
                Component::Normal(name) => name.as_encoded_bytes().starts_with(b"."),
                _ => false,
            })
        });
        in_a_hidden_folder || self.0.iter().any(|user| user.hold(&real))
    }
}

/// **Where the system keeps programs' own data, for one user** — the plan's
/// list, each folder at its real place.
struct ProgramsOwnFolders {
    folders: Vec<PathBuf>,
    /// The synced folders macOS keeps under `~/Library`, which are the user's
    /// own files.
    but_not: Vec<PathBuf>,
    blenders: Vec<PathBuf>,
}

impl ProgramsOwnFolders {
    fn of(home: &Path) -> ProgramsOwnFolders {
        let named = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
        let (folders, but_not, blenders) = if cfg!(target_os = "macos") {
            let library = home.join("Library");
            (
                vec![library.clone(), PathBuf::from("/Library")],
                vec![library.join("CloudStorage"), library.join("Mobile Documents")],
                vec![
                    library.join("Application Support/Blender"),
                    library.join("Caches/Blender"),
                    PathBuf::from("/Library/Caches/Blender"),
                ],
            )
        } else if cfg!(windows) {
            let mut folders = vec![home.join("AppData")];
            folders.extend(["APPDATA", "LOCALAPPDATA", "ProgramData"].into_iter().filter_map(named));
            let blenders = folders
                .iter()
                .flat_map(|folder| [folder.clone(), folder.join("Roaming"), folder.join("Local")])
                .map(|folder| folder.join("Blender Foundation").join("Blender"))
                .collect();
            (folders, Vec::new(), blenders)
        } else {
            let config = named("XDG_CONFIG_HOME");
            let cache = named("XDG_CACHE_HOME");
            let blenders = vec![
                config.clone().unwrap_or_else(|| home.join(".config")).join("blender"),
                cache.clone().unwrap_or_else(|| home.join(".cache")).join("blender"),
            ];
            let folders = [config, cache, named("XDG_DATA_HOME"), named("XDG_STATE_HOME")]
                .into_iter()
                .flatten()
                .collect();
            (folders, Vec::new(), blenders)
        };
        let real = |places: Vec<PathBuf>| places.iter().map(|place| the_real_place(place)).collect();
        ProgramsOwnFolders { folders: real(folders), but_not: real(but_not), blenders: real(blenders) }
    }

    fn hold(&self, real: &Path) -> bool {
        self.folders.iter().any(|folder| real.starts_with(folder))
            && !self.but_not.iter().any(|folder| real.starts_with(folder))
    }

    fn its_blenders_own(&self, real: &Path) -> bool {
        self.blenders.iter().any(|folder| real.starts_with(folder))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn a_home(named: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!("smoozy-stays-{named}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".ssh")).expect("a home");
        std::fs::create_dir_all(at.join("Smoozy's data")).expect("a data folder");
        std::fs::create_dir_all(at.join("project")).expect("a project");
        let at = std::fs::canonicalize(at).expect("it is there");
        a_stand_in_home(&at);
        at
    }

    fn a_file(at: &Path) -> PathBuf {
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("its folder");
        std::fs::write(at, b"bytes").expect("a file");
        at.to_path_buf()
    }

    #[test]
    fn the_two_folders_and_a_listed_key_stay_however_they_are_reached() {
        let home = a_home("kept");
        let key = a_file(&home.join(".ssh/id_stand_in"));
        let record = a_file(&home.join("Smoozy's data/local-record.sqlite3"));
        let listed = a_file(&home.join("project/keys/listed"));
        let picture = a_file(&home.join("project/a.png"));
        THE_LISTED_KEYS.lock().expect("the keys").insert(listed.clone());

        for kept in [&key, &record, &listed, &home.join(".ssh"), &home.join("project/../.ssh/id_stand_in")] {
            assert!(it_never_leaves(kept), "{} may leave", kept.display());
        }
        let link = home.join("project/a-link.png");
        std::os::unix::fs::symlink(&key, &link).expect("a link");
        assert!(it_never_leaves(&link));
        let folder_link = home.join("project/a-folder");
        std::os::unix::fs::symlink(home.join(".ssh"), &folder_link).expect("a link");
        assert!(it_never_leaves(&folder_link.join("id_stand_in")));

        for free in [&picture, &home, &home.join("project"), &home.join("project/not-there.png")] {
            assert!(!it_never_leaves(free), "{} is kept", free.display());
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_file_in_a_hidden_folder_waits_and_blenders_own_and_ordinary_ones_do_not() {
        let home = a_home("waits");
        let it_waits_for_a_press = |path: &Path| WhatWaitsForAPress::now().holds(path);
        assert!(!it_waits_for_a_press(&a_file(&home.join("project/tex/a.png"))));
        assert!(it_waits_for_a_press(&a_file(&home.join(".config/tool/token.png"))));
        assert!(it_waits_for_a_press(&a_file(&home.join("project/.hidden/deep/a.png"))));
        let hidden = a_file(&home.join("project/.netrc"));
        assert!(it_waits_for_a_press(&hidden));
        assert!(!WhatWaitsForAPress::now().by_its_folder(&hidden));
        #[cfg(target_os = "macos")]
        {
            assert!(it_waits_for_a_press(&a_file(&home.join("Library/Application Support/tool/a.png"))));
            assert!(!it_waits_for_a_press(&a_file(
                &home.join("Library/Application Support/Blender/5.3/extensions/a.png")
            )));
            assert!(!it_waits_for_a_press(&a_file(&home.join("Library/CloudStorage/Drive/project/a.png"))));
        }
        #[cfg(target_os = "linux")]
        if std::env::var_os("XDG_CONFIG_HOME").is_none() {
            assert!(!it_waits_for_a_press(&a_file(&home.join(".config/blender/5.3/extensions/a.png"))));
        }
        let _ = std::fs::remove_dir_all(&home);
    }
}
