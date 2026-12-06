/// **Every string literal in a piece of source**, with where it ends, and
/// comments stepped over — `//` and `/* */`, and in Rust a character
/// literal holding a quote. Raw strings are read to their own closing.
/// It is a text check, written out, and it reads source rather than
/// running it.
pub(super) fn the_literals_in(source: &str, javascript: bool) -> Vec<(String, usize)> {
    let text: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let here = text[at];
        let next = text.get(at + 1).copied();
        if here == '/' && next == Some('/') {
            while at < text.len() && text[at] != '\n' {
                at += 1;
            }
            continue;
        }
        if here == '/' && next == Some('*') {
            at += 2;
            while at + 1 < text.len() && !(text[at] == '*' && text[at + 1] == '/') {
                at += 1;
            }
            at += 2;
            continue;
        }
        // In Rust a single quote is a character or a lifetime, never a
        // string: '"', '\'' and 'static are stepped over.
        if here == '\'' && !javascript {
            if text.get(at + 2) == Some(&'\'') {
                at += 3;
            } else if next == Some('\\') && text.get(at + 3) == Some(&'\'') {
                at += 4;
            } else {
                at += 1;
            }
            continue;
        }
        // A raw string: r"…", r#"…"#.
        if !javascript
            && here == 'r'
            && (next == Some('"') || next == Some('#'))
            && (at == 0 || !text[at - 1].is_alphanumeric())
        {
            let mut hashes = 0;
            let mut open = at + 1;
            while text.get(open) == Some(&'#') {
                hashes += 1;
                open += 1;
            }
            if text.get(open) == Some(&'"') {
                let from = open + 1;
                let mut end = from;
                loop {
                    if end >= text.len() {
                        break;
                    }
                    if text[end] == '"' && (0..hashes).all(|k| text.get(end + 1 + k) == Some(&'#')) {
                        break;
                    }
                    end += 1;
                }
                out.push((text[from..end.min(text.len())].iter().collect(), end));
                at = end + 1 + hashes;
                continue;
            }
        }
        if here == '"' || (javascript && (here == '`' || here == '\'')) {
            let quote = here;
            let from = at + 1;
            let mut end = from;
            while end < text.len() && text[end] != quote {
                if text[end] == '\\' {
                    end += 1;
                }
                end += 1;
            }
            out.push((text[from..end.min(text.len())].iter().collect(), end));
            at = end + 1;
            continue;
        }
        at += 1;
    }
    out
}

pub(super) fn without_test_module(source: &str) -> &str {
    // Test modules in these source files write examples and assertions.
    ["#[cfg(test)]\nmod ", "#[cfg(test)]\npub(crate) mod ", "#[cfg(test)]\npub mod "]
        .iter()
        .filter_map(|opens| source.find(opens))
        .min()
        .map_or(source, |at| &source[..at])
}
