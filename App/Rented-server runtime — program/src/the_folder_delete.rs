//! `File Browser` M2 and `Server protocol and transfers` §1.1: one folder
//! removed in the command adapter, with a durable claim before any effect.
use smoozy_framing::{
    framing::{Answered, Fields, Request, THE_PROTOCOL_VERSION_THIS_BUILD_SPEAKS},
    requests as asked,
};
use std::{
    io::Write,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Component, Path},
};

pub fn answered(request: &Request, package_version: &str, package_area: &str) -> Answered {
    let answer = Answered::to(
        request,
        THE_PROTOCOL_VERSION_THIS_BUILD_SPEAKS,
        package_version,
    );
    if !smoozy_framing::framing::DeclaredVersions::of_this_build().covers(request.protocol_version)
    {
        return answer.saying_it_does_not_speak_that_protocol_version(request.protocol_version);
    }
    let Some(raw) = request.fields.value(asked::THE_DELETED_FOLDER_FIELD) else {
        return answer.saying_it_does_not_answer_that_request(&request.name);
    };
    let path = Path::new(std::ffi::OsStr::from_bytes(raw));
    let result = delete_once(path, Path::new(package_area), &request.identity.as_text());
    answer.carrying(Fields::none().and(asked::THE_DELETES_OUTCOME_FIELD, result))
}

// No paths enter command text. The recursive tool never follows links or
// crosses a filesystem. The preliminary walk protects unowned staging too.
fn eligible(path: &Path) -> std::io::Result<bool> {
    if !path.is_absolute()
        || path
            .components()
            .any(|p| matches!(p, Component::ParentDir | Component::CurDir))
        || path
            .as_os_str()
            .as_bytes()
            .split(|b| *b == b'/')
            .any(|p| p == b"." || p == b"..")
    {
        return Ok(false);
    }
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_dir()
        || metadata.file_type().is_symlink()
        || std::fs::canonicalize(path)? == Path::new("/")
    {
        return Ok(false);
    }
    let device = metadata.dev();
    let mut folders = vec![path.to_path_buf()];
    while let Some(at) = folders.pop() {
        if at.components().any(|p| p.as_os_str() == ".smoozy-staging") {
            return Ok(false);
        }
        for entry in std::fs::read_dir(at)? {
            let entry = entry?;
            if entry.file_name() == ".smoozy-staging" {
                return Ok(false);
            }
            let metadata = std::fs::symlink_metadata(entry.path())?;
            if metadata.dev() != device {
                return Ok(false);
            }
            if metadata.is_dir() && !metadata.file_type().is_symlink() {
                folders.push(entry.path());
            }
        }
    }
    Ok(true)
}
fn delete_once(path: &Path, package: &Path, identity: &str) -> &'static str {
    if let (Ok(target), Ok(area)) = (std::fs::canonicalize(path), std::fs::canonicalize(package)) {
        if target.starts_with(&area) || area.starts_with(&target) {
            return asked::USE_THE_FILE_SERVICE;
        }
    }
    match eligible(path) {
        Ok(false) => return asked::USE_THE_FILE_SERVICE,
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => return asked::THE_DELETE_WAS_REFUSED_PERMISSION,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return asked::USE_THE_FILE_SERVICE,
        Err(_) => return asked::THE_DELETE_FAILED,
        Ok(true) => {}
    }
    let claims = package.join("file-delete-requests");
    if std::fs::create_dir_all(&claims).is_err() {
        return asked::THE_DELETE_FAILED;
    }
    let claim = claims.join(identity);
    let mut file = match std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&claim)
    {
        Ok(file) => file,
        // A repeat can never act again, including after a crash or a dropped reply.
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return asked::THE_DELETE_IS_UNKNOWN,
        Err(_) => return asked::THE_DELETE_FAILED,
    };
    if file
        .write_all(b"asked\n")
        .and_then(|()| file.sync_all())
        .and_then(|()| std::fs::File::open(&claims)?.sync_all())
        .is_err()
    {
        return asked::THE_DELETE_FAILED;
    }
    let mut command = std::process::Command::new("/bin/rm");
    command.env("LC_ALL", "C").args(["-r", "-f"]);
    #[cfg(target_os = "macos")]
    command.arg("-x");
    #[cfg(not(target_os = "macos"))]
    command.arg("--one-file-system");
    let result = match command.arg("--").arg(path).output() {
        Ok(out) if out.status.success() => asked::IT_WAS_DELETED,
        Ok(out)
            if !out.stderr.is_empty()
                && String::from_utf8_lossy(&out.stderr)
                    .lines()
                    .all(|line| line.ends_with(": Permission denied")) =>
        {
            asked::THE_DELETE_WAS_REFUSED_PERMISSION
        }
        _ => asked::THE_DELETE_FAILED,
    };
    let _ = writeln!(file, "{result}");
    let _ = file.sync_all();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scratch(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("smoozy-delete-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }
    #[test]
    fn a_folder_delete_keeps_link_targets_and_never_repeats_an_identity() {
        let root = scratch("links");
        let package = root.join("package");
        std::fs::create_dir(&package).unwrap();
        let folder = root.join("victim");
        std::fs::create_dir(&folder).unwrap();
        let outside = root.join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("keep"), b"keep").unwrap();
        std::os::unix::fs::symlink(&outside, folder.join("link")).unwrap();
        std::fs::write(folder.join(".hidden"), b"x").unwrap();
        assert_eq!(delete_once(&folder, &package, "one"), asked::IT_WAS_DELETED);
        assert!(outside.join("keep").exists());
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("new"), b"new").unwrap();
        assert_eq!(delete_once(&folder, &package, "one"), asked::THE_DELETE_IS_UNKNOWN);
        assert!(folder.join("new").exists());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_protected_tree_and_root_are_refused_before_any_effect() {
        let root = scratch("protected");
        let package = root.join("package");
        std::fs::create_dir(&package).unwrap();
        let folder = root.join("victim");
        std::fs::create_dir_all(folder.join(".smoozy-staging")).unwrap();
        std::fs::write(folder.join("keep"), b"keep").unwrap();
        assert_eq!(delete_once(&folder, &package, "two"), asked::USE_THE_FILE_SERVICE);
        assert!(folder.join("keep").exists());
        assert!(!eligible(Path::new("/")).unwrap());
        assert!(!eligible(Path::new("/tmp/../")).unwrap());
        assert!(!eligible(Path::new("relative")).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }
    /// **What must never go by this road, and is still there afterwards**:
    /// Smoozy's own folder, anything in it and any folder around it; a link to
    /// a folder; a file; a path that climbs; and a folder with staging in it at
    /// any depth. None of them leaves a claim.
    #[test]
    fn what_must_not_be_deleted_whole_is_left_as_it_was() {
        let root = scratch("kept");
        let package = root.join("around/package");
        std::fs::create_dir_all(package.join("inside")).unwrap();
        let folder = root.join("folder");
        std::fs::create_dir_all(folder.join("a/b/.smoozy-staging")).unwrap();
        std::fs::write(folder.join("a/keep"), b"keep").unwrap();
        let plain = root.join("plain");
        std::fs::create_dir(&plain).unwrap();
        std::fs::write(plain.join("keep"), b"keep").unwrap();
        let link = root.join("link");
        std::os::unix::fs::symlink(&plain, &link).unwrap();
        let climbs = root.join("folder/../plain");
        for (n, path) in [
            package.clone(),
            package.join("inside"),
            root.join("around"),
            link.clone(),
            plain.join("keep"),
            climbs,
            std::path::PathBuf::from(format!("{}/./plain", root.display())),
            folder.clone(),
            root.join("not there"),
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(delete_once(path, &package, &n.to_string()), asked::USE_THE_FILE_SERVICE, "{}", path.display());
        }
        assert!(package.join("inside").exists() && folder.join("a/keep").exists());
        assert!(link.exists() && plain.join("keep").exists());
        assert!(!package.join("file-delete-requests").exists(), "a delete that was not taken left a claim");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// **A folder this login may not remove is said to be refused**, and is
    /// still there.
    #[test]
    fn a_folder_this_login_may_not_remove_is_refused_and_not_said_deleted() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("refused");
        let package = root.join("package");
        std::fs::create_dir(&package).unwrap();
        let locked = root.join("locked");
        std::fs::create_dir_all(locked.join("victim")).unwrap();
        let mode = |mode| std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(mode)).unwrap();
        mode(0o555);
        // An administrator may remove it all the same, and then there is
        // nothing here to see.
        let an_administrator = std::fs::write(locked.join("probe"), b"").is_ok();
        let said = delete_once(&locked.join("victim"), &package, "one");
        mode(0o755);
        if !an_administrator {
            assert_eq!(said, asked::THE_DELETE_WAS_REFUSED_PERMISSION);
            assert!(locked.join("victim").exists());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    /// **The request itself: a version this program does not speak and one with
    /// no folder delete nothing**, and a good one is answered with its outcome.
    #[test]
    fn a_request_is_carried_out_only_when_it_is_understood() {
        use smoozy_framing::framing::ProtocolVersion;
        use smoozy_state::identities::{Identity, IdentityKind};
        let root = scratch("asked");
        let package = root.join("package");
        std::fs::create_dir(&package).unwrap();
        let folder = root.join("victim");
        std::fs::create_dir(&folder).unwrap();
        let ask = |version, fields| {
            let request = Request::speaking(version, Identity::issue(IdentityKind::Operation).unwrap(), "a delete").carrying(fields);
            answered(&request, "0.0.0", package.to_str().unwrap())
        };
        let named = || Fields::none().and(asked::THE_DELETED_FOLDER_FIELD, folder.as_os_str().as_bytes());
        let speaks = THE_PROTOCOL_VERSION_THIS_BUILD_SPEAKS;
        let other = ask(ProtocolVersion(speaks.0 + 40), named());
        assert!(other.the_protocol_version_it_says_it_does_not_speak().is_some());
        assert!(ask(speaks, Fields::none()).the_request_name_it_says_it_does_not_answer().is_some());
        assert!(folder.exists(), "a request that was not understood deleted a folder");
        assert_eq!(ask(speaks, named()).fields.text(asked::THE_DELETES_OUTCOME_FIELD), Some(asked::IT_WAS_DELETED));
        assert!(!folder.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sixty_thousand_files_need_one_request_and_one_claim() {
        let root = scratch("many");
        let package = root.join("package");
        std::fs::create_dir(&package).unwrap();
        let folder = root.join("victim");
        std::fs::create_dir(&folder).unwrap();
        for n in 0..60_000 {
            std::fs::write(folder.join(n.to_string()), b"x").unwrap();
        }
        let at = std::time::Instant::now();
        assert_eq!(delete_once(&folder, &package, "many"), asked::IT_WAS_DELETED);
        println!(
            "60,000 files: {:?}, one claim, no per-file answer",
            at.elapsed()
        );
        assert!(!folder.exists());
        assert_eq!(
            std::fs::read_dir(package.join("file-delete-requests"))
                .unwrap()
                .count(),
            1
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
