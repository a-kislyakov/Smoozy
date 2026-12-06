#[path = "support/prose_literals.rs"]
mod prose_literals;

use std::{fs, path::Path};

fn normalized(text: &str) -> String {
    text.replace('’', "'")
        .replace("\\u{a0}", " ")
        .replace("\\n", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn recorded_phrases() -> Vec<(bool, String, &'static str)> {
    include_str!("../../Release/recorded phrases.tsv")
        .lines()
        .filter(|line| line.starts_with("app\t"))
        .map(|line| {
            let fields: Vec<_> = line.splitn(4, '\t').collect();
            (fields[1] == "exact", normalized(fields[2]), fields[3])
        })
        .collect()
}

fn findings(source: &str, javascript: bool, phrases: &[(bool, String, &str)]) -> Vec<String> {
    let source = if javascript { source } else { prose_literals::without_test_module(source) };
    let offsets: Vec<_> = source.char_indices().map(|(at, _)| at).collect();
    let mut found = Vec::new();
    for (literal, end) in prose_literals::the_literals_in(source, javascript) {
        if !literal.contains(char::is_whitespace) {
            continue;
        }
        let text = normalized(&literal);
        for (exact, phrase, origin) in phrases {
            let matches = if *exact { text == *phrase } else { text.contains(phrase) };
            if matches {
                let at = offsets.get(end).copied().unwrap_or(source.len());
                let line = 1 + source[..at].matches('\n').count();
                found.push(format!("{line}: {phrase:?} ({origin})"));
            }
        }
    }
    found
}

fn applies_to(file: &str, phrase: &str) -> bool {
    match phrase {
        // These changes concern particular labels. The same words can
        // describe a different action or appear in an internal value.
        "it holds" => file.ends_with("/surface/keys.rs"),
        "not known" => file.ends_with("/surface/the_queue.rs") || file.ends_with("/surface/the_history.rs"),
        "the server refused it" => file.starts_with("Server Setup/")
            || file.starts_with("Server protocol and transfers — framing/"),
        // The desk output panel has its own wording. The setup diary stores
        // a stable ending rather than a label.
        "no output was recorded." => !file.ends_with("/presentation/the_machines_own_words.rs"),
        "nothing to prepare" => file != "Server Setup/src/diary.rs",
        _ => true,
    }
}

fn check_folder(root: &Path, folder: &Path, extension: &str, faults: &mut Vec<String>) {
    let phrases = recorded_phrases();
    let mut todo = vec![folder.to_path_buf()];
    while let Some(folder) = todo.pop() {
        for entry in fs::read_dir(&folder).expect("read copy source folder") {
            let path = entry.expect("read copy source entry").path();
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|ext| ext == extension) {
                let text = fs::read_to_string(&path).expect("read copy source file");
                let relative = path.strip_prefix(root).expect("find source inside App");
                let name = relative.to_string_lossy().replace('\\', "/");
                let applicable: Vec<_> = phrases
                    .iter()
                    .filter(|(_, phrase, _)| applies_to(&name, phrase))
                    .cloned()
                    .collect();
                for fault in findings(&text, extension == "js", &applicable) {
                    faults.push(format!("{}:{fault}", relative.display()));
                }
            }
        }
    }
}

#[test]
fn the_app_uses_the_words_settled_by_the_sweeps() {
    let desktop = Path::new(env!("CARGO_MANIFEST_DIR"));
    let app = desktop.parent().expect("workspace");
    let mut faults = Vec::new();
    check_folder(app, &desktop.join("web"), "js", &mut faults);
    // Start with the desktop's typography route, then read the producers of
    // Telegram messages, setup, rendering failures and the saved report.
    for entry in fs::read_dir(app).expect("read app folder") {
        let path = entry.expect("read app entry").path();
        if path.join("Cargo.toml").is_file() && path.join("src").is_dir() {
            check_folder(app, &path.join("src"), "rs", &mut faults);
        }
    }
    faults.sort();
    assert!(faults.is_empty(), "Old wording returned:\n{}", faults.join("\n"));
}

#[test]
fn the_fixture_rejects_old_prose_but_ignores_comments_and_test_code() {
    let phrases = recorded_phrases();
    let fixture = include_str!("../../Release/tests/records fixtures/old wording.rs.txt");
    let faults = findings(fixture, false, &phrases);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("some things may not work as expected"));
}
