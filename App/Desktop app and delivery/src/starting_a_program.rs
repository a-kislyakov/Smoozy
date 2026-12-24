//! **The one place a program is started on the user's computer** —
//! `Desktop app and delivery` P12.
//!
//! *Added 2026-11-16, the Creator's first test of 0.4.0 on Windows: "Basically
//! any action fires up a million temporary command prompt windows that appear
//! and disappear instantly."* Every `ssh-keygen` reading, every helper and every
//! other program Smoozy starts had opened a console window of its own.
//!
//! **What it does, and only that.** [`without_a_window`] is
//! `std::process::Command::new` with, on Windows, the creation flag
//! `CREATE_NO_WINDOW` set. Microsoft's *Process Creation Flags*, read
//! 2026-11-16: *"The process is a console application that is being run
//! without a console window"*, and the flag *"is ignored if the application is
//! not a console application"* — so a windowed program, Smoozy itself among
//! them, starts as it always did. Standard input, output and error are left to
//! the caller, exactly as before. On macOS and Linux nothing is set.
//!
//! **The guard** is [`tests::every_program_started_on_the_users_computer_goes_through_this_place`]:
//! it fails where code that runs on the user's computer starts a program
//! anywhere else, or sets creation flags of its own (which would replace this
//! one).

use std::ffi::OsStr;
#[cfg(any(windows, test))]
use std::path::{Path, PathBuf};
use std::process::Command;

/// **A program to start, with no console window on Windows.** Use it wherever
/// `Command::new` would be written.
pub fn without_a_window(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    }
    command
}

/// **`Keys` G6: the SSH key tool, ready to run.** On macOS and Linux it is the
/// bare name, looked for on `PATH`. **On Windows it is a full path**
/// ([`where_the_key_tool_is`]), because a bare name is looked for in the
/// program's own folder first there. *Not found* where there is none, which is
/// what a bare name answers.
pub fn the_key_tool() -> std::io::Result<Command> {
    #[cfg(windows)]
    {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let own = std::env::current_exe().ok().and_then(|at| at.parent().map(PathBuf::from));
        let never: Vec<PathBuf> = own.into_iter().chain(std::env::current_dir().ok()).collect();
        where_the_key_tool_is(
            the_system_folder().as_deref(),
            &std::env::split_paths(&path).collect::<Vec<_>>(),
            &never,
        )
        .map(without_a_window)
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
    }
    #[cfg(not(windows))]
    Ok(without_a_window(smoozy_keys::generation::THE_TOOL))
}

/// **Where Windows' key tool is**: the system folder's OpenSSH first, then the
/// folders on `PATH` in their order — **never one of `never`**, the program's
/// own folder and the current one, and never a folder not written in full,
/// which would be read from the current one.
#[cfg(any(windows, test))]
fn where_the_key_tool_is(
    the_system_folder: Option<&Path>,
    on_the_path: &[PathBuf],
    never: &[PathBuf],
) -> Option<PathBuf> {
    // Two spellings of one folder are one folder.
    let as_the_disk_has_it = |folder: &Path| folder.canonicalize().unwrap_or_else(|_| folder.into());
    let never: Vec<PathBuf> = never.iter().map(|folder| as_the_disk_has_it(folder)).collect();
    the_system_folder
        .map(|folder| folder.join("OpenSSH"))
        .into_iter()
        .chain(on_the_path.iter().cloned())
        .filter(|folder| folder.is_absolute() && !never.contains(&as_the_disk_has_it(folder)))
        .map(|folder| folder.join("ssh-keygen.exe"))
        .find(|tool| tool.is_file())
}

/// Windows' own system folder, as `GetSystemDirectoryW` names it.
#[cfg(windows)]
fn the_system_folder() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let mut named = [0u16; 1024];
    // SAFETY: the buffer is this function's own, and its length is the one given.
    let length = unsafe {
        windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(
            named.as_mut_ptr(),
            named.len() as u32,
        )
    } as usize;
    // Nought is a failure; more than the buffer is the size it would need.
    (length > 0 && length < named.len())
        .then(|| PathBuf::from(std::ffi::OsString::from_wide(&named[..length])))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// **The rented server's own acts, which never run on the user's
    /// computer.** Each folder holds what the machine's program does on the
    /// server, and every file in it must be compiled for Unix alone — never
    /// for Windows — which the guard checks rather than trusts. A launch there
    /// is out of P12's reach by P12's own words.
    const THE_SERVERS_OWN_ACTS: [&str; 2] = [
        "Rendering — machine/src/acting/",
        "Rented-server runtime/src/acting/",
    ];

    fn the_workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the workspace folder")
            .to_path_buf()
    }

    /// **Every workspace crate the application links, read from the
    /// manifests** — this crate and each `path` dependency beneath it, through
    /// ordinary and per-system dependencies. Development and build
    /// dependencies are left out: they are not in the application.
    fn the_crates_the_application_links() -> BTreeSet<PathBuf> {
        let mut found = BTreeSet::new();
        let mut waiting = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))];
        while let Some(folder) = waiting.pop() {
            let folder = folder.canonicalize().expect("a crate folder");
            if !found.insert(folder.clone()) {
                continue;
            }
            let manifest = fs::read_to_string(folder.join("Cargo.toml")).expect("a manifest");
            let mut in_linked_table = false;
            for line in manifest.lines() {
                let line = line.trim();
                if line.starts_with('[') {
                    in_linked_table = line == "[dependencies]"
                        || (line.starts_with("[target.") && line.ends_with(".dependencies]"));
                    continue;
                }
                if !in_linked_table {
                    continue;
                }
                if let Some(at) = line.find("path = \"") {
                    let rest = &line[at + "path = \"".len()..];
                    let path = &rest[..rest.find('"').expect("the path closes")];
                    waiting.push(folder.join(path));
                }
            }
        }
        found
    }

    fn every_rust_file_under(folder: &Path, into: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(folder) else { return };
        for entry in entries {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                every_rust_file_under(&path, into);
            } else if path.extension().and_then(|one| one.to_str()) == Some("rs") {
                into.push(path);
            }
        }
    }

    /// **Where `mod name;` in `file` finds its file**, as the compiler does for
    /// a module with no `#[path]`.
    fn the_file_a_declaration_names(file: &Path, name: &str) -> Vec<PathBuf> {
        let stem = file.file_stem().and_then(|one| one.to_str()).unwrap_or("");
        let folder = file.parent().expect("a folder");
        let base = if matches!(stem, "lib" | "main" | "mod") {
            folder.to_path_buf()
        } else {
            folder.join(stem)
        };
        vec![base.join(format!("{name}.rs")), base.join(name).join("mod.rs")]
    }

    /// **The attributes written just above a line**, doc comments skipped.
    fn the_attributes_above(lines: &[&str], at: usize) -> Vec<String> {
        let mut said = Vec::new();
        let mut i = at;
        while i > 0 {
            i -= 1;
            let line = lines[i].trim();
            if line.starts_with("///") || line.starts_with("//") || line.is_empty() {
                continue;
            }
            if line.starts_with("#[") {
                said.push(line.to_string());
                continue;
            }
            break;
        }
        said
    }

    /// **Each module file, the file that declares it, and the attributes on
    /// its declaration**, for every `mod name;` in the crate.
    fn the_declarations(files: &[PathBuf]) -> Vec<(PathBuf, PathBuf, Vec<String>)> {
        let mut found = Vec::new();
        for file in files {
            let text = fs::read_to_string(file).expect("a source file");
            let lines: Vec<&str> = text.lines().collect();
            for (at, line) in lines.iter().enumerate() {
                let line = line.trim();
                let rest = line
                    .strip_prefix("pub(crate) mod ")
                    .or_else(|| line.strip_prefix("pub mod "))
                    .or_else(|| line.strip_prefix("mod "));
                let Some(rest) = rest else { continue };
                let Some(name) = rest.strip_suffix(';') else { continue };
                for candidate in the_file_a_declaration_names(file, name.trim()) {
                    found.push((candidate, file.clone(), the_attributes_above(&lines, at)));
                }
            }
        }
        found
    }

    fn is_tests_only(attributes: &[String]) -> bool {
        attributes
            .iter()
            .any(|one| one == "#[cfg(test)]" || one.starts_with("#[cfg(all(test"))
    }

    /// **Built for Unix alone**: `#[cfg(unix)]`, or `#[cfg(all(…))]` whose
    /// every part is a plain name and one of them is `unix` — never an `any`
    /// or a `not`, which could let Windows in.
    fn is_unix_only(attributes: &[String]) -> bool {
        attributes.iter().any(|one| {
            if one == "#[cfg(unix)]" {
                return true;
            }
            let Some(inside) = one.strip_prefix("#[cfg(all(").and_then(|rest| rest.strip_suffix("))]")) else {
                return false;
            };
            let parts: Vec<&str> = inside.split(',').map(str::trim).collect();
            parts.contains(&"unix") && parts.iter().all(|part| !part.contains('('))
        })
    }

    /// **Where the brace that opens at `open` closes**, reading Rust as the
    /// compiler does: braces inside comments, strings, raw strings and
    /// character literals do not count. `None` where it never closes.
    fn the_matching_brace(text: &[char], open: usize) -> Option<usize> {
        let mut depth = 0usize;
        let mut at = open;
        while at < text.len() {
            let here = text[at];
            let next = text.get(at + 1).copied();
            match here {
                '/' if next == Some('/') => {
                    while at < text.len() && text[at] != '\n' {
                        at += 1;
                    }
                }
                '/' if next == Some('*') => {
                    let mut nested = 0usize;
                    while at < text.len() {
                        if text[at] == '/' && text.get(at + 1) == Some(&'*') {
                            nested += 1;
                            at += 2;
                            continue;
                        }
                        if text[at] == '*' && text.get(at + 1) == Some(&'/') {
                            nested -= 1;
                            at += 2;
                            if nested == 0 {
                                break;
                            }
                            continue;
                        }
                        at += 1;
                    }
                    continue;
                }
                'r' if (next == Some('"') || next == Some('#'))
                    && (at == 0 || !(text[at - 1].is_alphanumeric() || text[at - 1] == '_')
                        || (text[at - 1] == 'b'
                            && (at == 1 || !(text[at - 2].is_alphanumeric() || text[at - 2] == '_')))) =>
                {
                    // A raw string: `r`, some hashes, a quote, and the same
                    // hashes after the closing quote.
                    let mut hashes = 0;
                    let mut i = at + 1;
                    while text.get(i) == Some(&'#') {
                        hashes += 1;
                        i += 1;
                    }
                    if text.get(i) != Some(&'"') {
                        at += 1;
                        continue;
                    }
                    i += 1;
                    loop {
                        if i >= text.len() {
                            return None;
                        }
                        if text[i] == '"' && (1..=hashes).all(|k| text.get(i + k) == Some(&'#')) {
                            at = i + hashes;
                            break;
                        }
                        i += 1;
                    }
                }
                '"' => {
                    at += 1;
                    while at < text.len() && text[at] != '"' {
                        if text[at] == '\\' {
                            at += 1;
                        }
                        at += 1;
                    }
                }
                '\'' => {
                    // A character literal, or a lifetime, which has no closing
                    // quote two characters on.
                    if next == Some('\\') {
                        // The quote, the backslash and the escaped character,
                        // then on to the closing quote.
                        at += 3;
                        while at < text.len() && text[at] != '\'' {
                            at += 1;
                        }
                    } else if text.get(at + 2) == Some(&'\'') {
                        at += 2;
                    }
                }
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(at);
                    }
                }
                _ => {}
            }
            at += 1;
        }
        None
    }

    /// **The part of a file that is built into the application**: every line
    /// but those of its test modules — each from its `#[cfg(test)]` to the
    /// brace that closes the module, so working code after a test module is
    /// still read.
    fn the_working_half(text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let chars: Vec<char> = text.chars().collect();
        // Where each line starts, counted in characters.
        let mut starts = Vec::with_capacity(lines.len());
        let mut at = 0;
        for line in &lines {
            starts.push(at);
            at += line.chars().count() + 1;
        }
        let mut kept = Vec::new();
        let mut line = 0;
        while line < lines.len() {
            let opens_a_test_module = is_tests_only(&[lines[line].trim().to_string()])
                && lines[line + 1..]
                    .iter()
                    .map(|one| one.trim())
                    .find(|one| !one.is_empty() && !one.starts_with("//") && !one.starts_with("#["))
                    .map(|one| {
                        (one.starts_with("mod ") || one.starts_with("pub mod ") || one.starts_with("pub(crate) mod "))
                            && one.contains('{')
                    })
                    .unwrap_or(false);
            if !opens_a_test_module {
                kept.push(lines[line]);
                line += 1;
                continue;
            }
            let Some(open) = (starts[line]..chars.len()).find(|at| chars[*at] == '{') else {
                break;
            };
            let Some(close) = the_matching_brace(&chars, open) else {
                // A module that never closes runs to the end of the file.
                break;
            };
            line = starts.iter().position(|start| *start > close).unwrap_or(lines.len());
        }
        kept.join("\n")
    }

    /// **Does a declaration of this file, or of a module above it, say so?**
    fn the_chain_says(
        file: &Path,
        declarations: &[(PathBuf, PathBuf, Vec<String>)],
        says: fn(&[String]) -> bool,
    ) -> bool {
        let mut here = file.to_path_buf();
        for _ in 0..32 {
            let Some((_, above, attributes)) = declarations.iter().find(|(one, _, _)| one == &here) else {
                return false;
            };
            if says(attributes) {
                return true;
            }
            here = above.clone();
        }
        false
    }

    /// **`Keys` G6 as added 2026-12-22, over stand-in folders**: the system's
    /// own tool first, then `PATH`, and one lying beside the program or in the
    /// current folder is never taken, however `PATH` names that folder.
    #[test]
    fn the_key_tool_is_never_the_one_beside_the_program() {
        let root = crate::scratch_folders::a_folder(format!("smoozy-key-tool-{}", std::process::id()));
        let folder = |name: &str| {
            let at = root.join(name);
            fs::create_dir_all(&at).expect("a folder");
            at
        };
        let holding = |name: &str| {
            let at = folder(name);
            fs::write(at.join("ssh-keygen.exe"), b"a stand-in").expect("a tool");
            at
        };
        let (system, bare_system) = (folder("System32"), folder("a system with none"));
        let the_systems = holding("System32/OpenSSH").join("ssh-keygen.exe");
        let (beside, current, gits) = (holding("Downloads"), holding("current"), holding("Git"));
        let never = [beside.clone(), current.clone()];
        let path = [
            PathBuf::from(""),
            PathBuf::from("."),
            PathBuf::from("Downloads"),
            beside.clone(),
            root.join("Git/../Downloads"),
            current,
            folder("nothing here"),
            gits.clone(),
        ];

        let taken = |system: Option<&Path>, path: &[PathBuf]| super::where_the_key_tool_is(system, path, &never);
        assert_eq!(taken(Some(&system), &path), Some(the_systems));
        assert_eq!(taken(Some(&bare_system), &path), Some(gits.join("ssh-keygen.exe")));
        assert_eq!(taken(None, &path), Some(gits.join("ssh-keygen.exe")));
        assert_eq!(taken(Some(&bare_system), &path[..7]), None, "none at all");
        fs::remove_dir_all(&root).ok();
    }

    /// **No code that is built into the application starts the tool by its bare
    /// name** but [`super::the_key_tool`].
    #[test]
    fn the_key_tool_is_started_in_one_place() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        every_rust_file_under(&source, &mut files);
        let by_its_name: Vec<_> = files
            .iter()
            .filter(|file| !file.ends_with("starting_a_program.rs"))
            .filter(|file| {
                let working = the_working_half(&fs::read_to_string(file).expect("a source file"));
                working.contains("without_a_window(THE_TOOL)") || working.contains("without_a_window(\"ssh-keygen\")")
            })
            .collect();
        assert!(by_its_name.is_empty(), "{by_its_name:?}");
    }

    /// **The working half skips each test module and only that**, with braces
    /// in strings, raw strings, characters and comments not counted.
    #[test]
    fn the_working_half_skips_only_the_test_modules() {
        let text = r##"fn before() {}
#[cfg(test)]
mod tests {
    // a brace in a comment {
    const A: &str = "}}}";
    const B: &str = r#"{ "}" "#;
    const C: char = '}';
    const D: char = '\'';
    fn e<'a>(f: &'a str) -> &'a str { f }
    /* a { block } comment { */
}
fn after() {}
#[cfg(all(test, unix))]
mod more { fn g() { let _ = b"{"; } }
fn last() {}
"##;
        let working = the_working_half(text);
        assert_eq!(working, "fn before() {}\nfn after() {}\nfn last() {}");
        assert!(is_unix_only(&["#[cfg(all(test, unix))]".to_string()]));
        assert!(!is_unix_only(&["#[cfg(all(any(unix, windows)))]".to_string()]));
        assert!(!is_unix_only(&["#[cfg(all(not(windows), unix))]".to_string()]));
    }

    /// **P12's guard.** Every `Command::new` and every `creation_flags` in code
    /// the application builds, in this crate and in every workspace crate it
    /// links, must be this file's — except the rented server's own acts, which
    /// are checked to be built for Unix alone. Test modules, test-only files,
    /// `tests/` folders and build scripts are not in the application and are
    /// not read.
    #[test]
    fn every_program_started_on_the_users_computer_goes_through_this_place() {
        let workspace = the_workspace().canonicalize().expect("the workspace");
        let this_file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/starting_a_program.rs")
            .canonicalize()
            .expect("this file");
        let crates = the_crates_the_application_links();
        assert!(crates.len() > 20, "the walk found too few crates: {crates:?}");

        let mut outside = Vec::new();
        let mut read = 0;
        for folder in &crates {
            let source = folder.join("src");
            let mut files = Vec::new();
            every_rust_file_under(&source, &mut files);
            let declarations = the_declarations(&files);
            for file in &files {
                if file == &this_file {
                    continue;
                }
                if the_chain_says(file, &declarations, is_tests_only) {
                    continue;
                }
                let text = fs::read_to_string(file).expect("a source file");
                let working = the_working_half(&text);
                read += 1;
                // A test module the reading above did not close properly
                // would leave a test behind in the working half.
                assert!(
                    !working.lines().any(|line| line.trim() == "#[test]"),
                    "{} kept a test in its working half: the test modules were not read right",
                    file.display()
                );
                // Written with `/` on every system, so the exemptions above
                // match on Windows too.
                let named = file
                    .strip_prefix(&workspace)
                    .unwrap_or(file)
                    .to_string_lossy()
                    .replace('\\', "/");
                for (number, line) in working.lines().enumerate() {
                    if !(line.contains("Command::new(") || line.contains("creation_flags(")) {
                        continue;
                    }
                    let the_servers = THE_SERVERS_OWN_ACTS.iter().any(|one| named.starts_with(one));
                    if the_servers {
                        assert!(
                            the_chain_says(file, &declarations, is_unix_only),
                            "{named} is in the rented server's own acts but is not built for Unix \
                             alone, so it could reach a Windows build"
                        );
                        continue;
                    }
                    outside.push(format!("{named}:{}: {}", number + 1, line.trim()));
                }
            }
        }
        assert!(read > 200, "the walk read too few files: {read}");
        assert!(
            outside.is_empty(),
            "these start a program on the user's computer without \
             `crate::starting_a_program::without_a_window` (Desktop app and delivery P12), \
             so on Windows each would open a console window:\n{}",
            outside.join("\n")
        );
    }
}
