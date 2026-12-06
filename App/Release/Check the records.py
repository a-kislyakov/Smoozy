#!/usr/bin/env python3
"""Check the maintained records from any working directory."""

from collections import Counter
from html.parser import HTMLParser
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[2]
ROWS = "Preparation/Architecture/Rows"
COVERAGE = "Preparation/Architecture/Coverage.md"
WORKSPACE = "App/Cargo.toml"
TAURI = "App/Desktop app and delivery/tauri.conf.json"
LOCK = "App/Cargo.lock"
BOARD = "Audits/Build/Progress.md"
BOARD_ROTATION_DATE = "2026-11-29"
BOARD_FIRST_ROTATION_BYTES = 19469
HANDOVER = re.compile(r"^(?:> )?\*\*HANDOVER, (\d{4}-\d{2}-\d{2})", re.M)
HANDOVER_LABELS = ("Next", "Waiting on the Creator", "Checks owed")
ROW_HEADING = re.compile(r"^\*\*(?P<struck>~~)?Row (?P<number>\d+)(?(struck)~~|) — ", re.M)
SUMMARY = re.compile(
    r"^\*\*(\d+) permanent rows: (\d+) live and (\d+) struck\.\*\* "
    r"Of the live rows: \*\*(\d+) answered\. (\d+) not answered at all\. "
    r"(\d+) unresolved with the promise still standing\. "
    r"(\d+) unresolved with the promise not standing\. (\d+) waiting\.\*\*$",
    re.M,
)
BUCKET = re.compile(r"^\*{0,2}`?BUCKET: ([A-Z —]+)", re.M)
CORRECTION = "Corrected 2026-11-29, Creator-stated."
TEMPLATES = "Preparation/Groundwork/Templates"
SEATS = {
    "Preparation/Groundwork/Auditing.md": (
        "The Creator names the seats for each job.",
        "before the round opens",
        "The two auditors in a round must differ",
        "fix what can be seen and try once",
        "stop before the consolidator starts",
        "No other model fills the seat",
        "The consolidator compares the audits in the folder",
        "A mismatch or missing seat record stops the round.",
        "No document names a standing seat.",
    ),
    "Preparation/Build/Method.md": (
        "For every job other than an audit round, the seats are at the top of the brief.",
        "The current limits are in the newest handover on the board.",
    ),
    "Audits/Build/Progress.md": ("Use the tools assigned for the job.", 'agy -p "/usage"'),
    f"{TEMPLATES}/Runner.md": ("Write the Creator’s named seats",),
    f"{TEMPLATES}/Design Mockup Seam Runner.md": ("Use the Creator’s two named auditors.",),
    **{
        f"{TEMPLATES}/{name}Consolidator.md": ("Compare the audits in the round folder",)
        for name in ("", "Code ", "Architecture ")
    },
}
INLINE_CODE = re.compile(r"(`+).*?\1")
LINK = re.compile(r"(?<!!)\[[^\]\n]+\]\(\s*(?:<([^>]+)>|([^\s()]+(?:\([^()]*\)[^\s()]*)*))")
REFERENCE = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*(?:<([^>]+)>|(\S+))")


def read(root, path):
    return (root / path).read_text(encoding="utf-8")


def coverage_failures(root):
    buckets = Counter()
    numbers = Counter()
    for path in sorted((root / ROWS).glob("*.md")):
        source = path.read_text(encoding="utf-8")
        headings = list(ROW_HEADING.finditer(source))
        for index, heading in enumerate(headings):
            numbers[int(heading["number"])] += 1
            if heading["struck"]:
                buckets["struck"] += 1
                continue
            end = headings[index + 1].start() if index + 1 < len(headings) else len(source)
            body = source[heading.end():end]
            markers = BUCKET.findall(body)
            if markers:
                buckets[markers[-1].strip()] += 1
            elif re.search(r"^\*{0,2}Answer: —[.\s*]*$", body, re.M):
                buckets["unanswered"] += 1
            elif re.search(r"^\*{0,2}Answer: \*?not yet", body, re.M) and not re.search(
                r"^\*\*Answered(?:\*\*| )", body, re.M
            ):
                buckets["waiting"] += 1
            else:
                buckets["ANSWERED"] += 1

    total = sum(numbers.values())
    if sorted(numbers.elements()) != list(range(1, total + 1)):
        yield f"{ROWS} row headings: {total} entries, expected one each from 1 to {total}; gaps or duplicates: " + str(
            {n: numbers[n] for n in range(1, max(numbers, default=0) + 1) if numbers[n] != 1}
        )
    struck = buckets.pop("struck", 0)
    labels = ("ANSWERED", "unanswered", "UNRESOLVED — PROMISE STANDING",
              "UNRESOLVED — PROMISE NOT STANDING", "waiting")
    for label in buckets.keys() - set(labels):
        yield f"{ROWS} bucket marker: {label!r}; {COVERAGE} expects one of {labels!r}"
    derived = (total, total - struck, struck, *(buckets[key] for key in labels))
    match = SUMMARY.search(read(root, COVERAGE))
    published = tuple(map(int, match.groups())) if match else "summary missing"
    if published != derived:
        yield f"{COVERAGE} summary: {published}; {ROWS} headings and buckets: {derived}"


def version_failures(root):
    import tomllib

    workspace = tomllib.loads(read(root, WORKSPACE))["workspace"]
    version = workspace["package"]["version"]
    actual = json.loads(read(root, TAURI)).get("version")
    if actual != version:
        yield f"{TAURI} version: {actual!r}; {WORKSPACE} workspace version: {version!r}"
    local = {entry["name"]: entry["version"]
             for entry in tomllib.loads(read(root, LOCK))["package"] if "source" not in entry}
    for member in workspace["members"]:
        manifest = f"App/{member}/Cargo.toml"
        package = tomllib.loads(read(root, manifest))["package"]
        if package.get("version") == {"workspace": True}:
            actual = local.get(package["name"])
            if actual != version:
                yield f"{LOCK} {package['name']}: {actual!r}; {WORKSPACE} workspace version: {version!r}"


def relative_links(line):
    prose = INLINE_CODE.sub("", line)
    for match in (*LINK.finditer(prose), *REFERENCE.finditer(prose)):
        destination = next(group for group in match.groups() if group is not None)
        parsed = urlsplit(destination)
        if not parsed.scheme and not parsed.netloc and parsed.path and not parsed.path.startswith("/"):
            yield destination, unquote(parsed.path)


def git(root, *arguments):
    return subprocess.check_output(["git", "-C", str(root), *arguments], text=True, encoding="utf-8")


def staged_link_failures(root):
    # Query each staged path separately so filenames never depend on diff quoting.
    files = git(root, "diff", "--cached", "--name-only", "--diff-filter=ACMR", "-z")
    moved_board_lines = None
    for filename in filter(None, files.split("\0")):
        path = Path(filename)
        if path.suffix.lower() not in {".md", ".markdown"} or filename.startswith(ROWS + "/"):
            continue
        diff = git(root, "diff", "--cached", "--no-color", "--no-ext-diff", "-U0", "--", filename)
        is_archive = re.fullmatch(r"Audits/Build/Progress — \d{4}-\d{2}\.md", filename)
        if is_archive and moved_board_lines is None:
            board_diff = git(root, "diff", "--cached", "--no-color", "--no-ext-diff", "-U0", "--", BOARD)
            moved_board_lines = Counter(line[1:] for line in board_diff.splitlines()
                                        if line.startswith("-") and not line.startswith("---"))
        for line in diff.splitlines():
            match = re.match(r"^@@ .*? \+(\d+)(?:,\d+)? @@", line)
            if match:
                number = int(match[1]) - 1
            elif line.startswith("+") and not line.startswith("+++"):
                number += 1
                if line[1:].startswith(">"):
                    continue
                if is_archive and moved_board_lines[line[1:]]:
                    # These bytes already appeared beside the archive, where links resolve the same way.
                    moved_board_lines[line[1:]] -= 1
                    continue
                for destination, relative in relative_links(line[1:]):
                    target = (root / path.parent / relative).resolve()
                    if not target.exists():
                        yield f"{filename}:{number} link: {destination!r}; expected to find {target}"


def seat_failures(root):
    for path, phrases in SEATS.items():
        contents = read(root, path)
        for phrase in (CORRECTION, *phrases):
            if phrase not in contents:
                yield f"{path}: text missing; the records plan Phase 2 expects {phrase!r}"


def board_failures(root):
    source = (root / BOARD).read_bytes()
    if len(source) > 2 * BOARD_FIRST_ROTATION_BYTES:
        yield f"{BOARD}: {len(source)} bytes; twice the first rotation size is {2 * BOARD_FIRST_ROTATION_BYTES} bytes"
    prose = source.decode("utf-8")
    handovers = list(HANDOVER.finditer(prose))
    if len(handovers) > 5:
        yield f"{BOARD}: {len(handovers)} handovers; the records plan allows at most five"
    if handovers and handovers[0][1] >= BOARD_ROTATION_DATE:
        newest = handovers[0]
        lines = prose[newest.end():].splitlines()[1:]
        labels = [line for line in lines if line.strip()][:3]
        for index, label in enumerate(HANDOVER_LABELS):
            expected = f"**{label}:**"
            actual = labels[index].removeprefix("> ") if index < len(labels) else ""
            if not actual.startswith(expected):
                yield f"{BOARD} newest handover label {index+1}: {actual!r}; expected {expected!r}"

def map_failures(root):
    path = root / "App/Release/Make the map.py"
    spec = importlib.util.spec_from_file_location("make_map", path)
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    for name, expected in generator.maps(root).items():
        if not (root / name).exists() or (root / name).read_bytes() != expected.encode():
            yield f'{name} differs from App/Release/Make the map.py; run python3 "App/Release/Make the map.py"'

def compiler_failures(root):
    pin = "App/rust-toolchain.toml"
    channel = re.findall(r'^channel = "(\d+\.\d+\.\d+)"$', read(root, pin), re.M)
    if len(channel) != 1:
        yield f"{pin}: {channel!r}; expected one numbered Rust compiler"
        return
    expected = channel[0]
    for name in ("desktop-build", "shell-measurement"):
        path = f".github/workflows/{name}.yml"
        workflow = read(root, path)
        for command in ("toolchain install", "default"):
            actual = re.findall(rf"^\s*rustup {command} (\S+)", workflow, re.M)
            if actual != [expected]:
                yield f"{path}, rustup {command}: {actual!r}; {pin}: {expected!r}"
    readme = "Audits/Build/Free and open source/Drafts for the public repository/README.md"
    actual = re.findall(r"^- \*\*Rust\*\* \(`([^`]+)`\) via", read(root, readme), re.M)
    if actual != [expected]:
        yield f"{readme}: {actual!r}; {pin}: {expected!r}"


PHRASES = "App/Release/recorded phrases.tsv"
HTML_BLOCKS = {"article", "aside", "blockquote", "br", "div", "footer", "h1", "h2", "h3",
               "h4", "header", "hr", "li", "main", "nav", "p", "section", "summary",
               "table", "td", "th", "title"}
HTML_EXCLUDED = {"code", "pre", "script", "style", "template"}
SITE_CONTEXT = {
    "machine": ("machine-learning",),
    "box": ("the box shows frame", "the new key box, with name"),
    "host": ("host not found.", "check the host,", "with the host, port",
             "paste it into host in add a server", "with host, port and username"),
    "desktop": ("documents, desktop or downloads folder",),
    "layers": ("View Layers",),
}


class PageCopy(HTMLParser):
    """Read visible page copy and accessible names, across inline tags."""
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.parts = []
        self.pending = []
        self.line = 1
        self.excluded = []

    def flush(self):
        if self.pending:
            self.parts.append((self.line, "".join(self.pending)))
            self.pending.clear()

    def handle_starttag(self, tag, attrs):
        if tag in HTML_EXCLUDED:
            self.flush()
            self.excluded.append(tag)
            return
        if self.excluded:
            return
        if tag in HTML_BLOCKS:
            self.flush()
        for name, value in attrs:
            if name in {"alt", "aria-label", "placeholder", "title"} and value:
                self.parts.append((self.getpos()[0], value))

    def handle_endtag(self, tag):
        if self.excluded and self.excluded[-1] == tag:
            self.excluded.pop()
        if tag in HTML_BLOCKS:
            self.flush()

    def handle_data(self, data):
        if self.excluded:
            return
        if not self.pending:
            self.line = self.getpos()[0]
        self.pending.append(data)


def copy_rules(root, scope):
    for line in read(root, PHRASES).splitlines():
        if line.startswith(scope + "\t"):
            _, mode, phrase, origin = line.split("\t", 3)
            boundary = r"\b" if mode == "word" else ""
            expression = boundary + re.escape(phrase) + boundary
            if mode == "exact":
                expression = "^" + expression + "$"
            yield phrase, origin, re.compile(expression, re.I)


def copy_failures(source, rules, contexts):
    page = PageCopy()
    page.feed(source)
    page.close()
    page.flush()
    for line, contents in page.parts:
        contents = " ".join(contents.replace("’", "'").split())
        for phrase, origin, pattern in rules:
            candidate = contents
            for context in contexts.get(phrase, ()):
                flags = 0 if phrase == "layers" else re.I
                candidate = re.sub(re.escape(context), "", candidate, flags=flags)
            if pattern.search(candidate):
                yield line, phrase, origin


def html_copy_failures(root):
    for folder, scope, contexts in (
        ("Website/Site", "site", SITE_CONTEXT),
        ("App/Desktop app and delivery/web", "app", {}),
    ):
        rules = tuple(copy_rules(root, scope))
        for path in sorted((root / folder).rglob("*.html")):
            for line, phrase, origin in copy_failures(read(root, path), rules, contexts):
                yield f"{path.relative_to(root)}:{line} copy: {phrase!r}; see {origin}"


def main(root=ROOT):
    failures = []
    for check in (
        coverage_failures, version_failures, staged_link_failures, seat_failures, board_failures,
        map_failures, compiler_failures, html_copy_failures,
    ):
        try:
            failures.extend(check(root))
        except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
            failures.append(f"{check.__name__}: could not check the records: {error}")
    if failures:
        print("\n".join(failures))
        return 1
    print("The records check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
