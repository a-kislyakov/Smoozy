#!/usr/bin/env python3
"""Build the Release Runner's source export and check it before publishing."""

import argparse
from collections import Counter
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "App"
RUNNER = "Preparation/Groundwork/Templates/Release Runner.md"
DRAFTS = "Audits/Build/Free and open source/Drafts for the public repository"
EXPORT = (
    "App", "Preparation", "COPYING", ".gitattributes", ".gitignore",
    ".github/workflows/desktop-build.yml", ".github/workflows/shell-measurement.yml",
    ".github/copilot-instructions.md", "CLAUDE.md", "AGENTS.md", "GEMINI.md", ".rules",
)
METHOD = "Preparation/Build/Method.md"
METHOD_PATCH = (
    "**Stop cleanly, Creator-stated 2026-10-30.** Stop at a work boundary rather than mid-way, "
    "and file the handover before the sitting ends. Stop delegated work too and keep its partial "
    "work, what was learned, unfinished checks and exact next action on disk. Commit and push the "
    "saved state where authorised; leave no process or rental without an owner."
)
LATEST = "https://github.com/a-kislyakov/Smoozy/releases/latest/download/release"
SERVER_TRUST = "App/Server protocol and transfers/src/release/trust.rs"
UPDATE_TRUST = "App/Desktop app and delivery/src/updating/trust.rs"
FLOOR = "THE_GREATEST_{}_PUBLISHED_WHEN_THIS_BUILD_WAS_MADE"
STATUS = re.compile(r"^\s*(key-set generation|release sequence|version):\s*(\S+)\s*$", re.M)
IPV4 = re.compile(r"(?<![.\d])(?:\d{1,3}\.){3}\d{1,3}(?![.\d])")
PRIVATE_ARMOR = re.compile(r"-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----")
KEY_BODY_LINE = re.compile(r"^\s*[A-Za-z0-9+/]{48,}=*\s*$")
TOKENS = re.compile(
    r"\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{50,}|"
    r"AKIA[A-Z0-9]{16}|sk-(?:proj-)?[A-Za-z0-9_-]{24,}|"
    r"\d{8,13}:[A-Za-z0-9_-]{30,})\b"
)
PATH_MARKERS = ("/" + "Users/", "/" + "private/", "~/" + ".ssh/")
PRIVATE_PATHS = re.compile(
    r"/" + r"Users/+(?:<[^>\s]+>|\[[^\]\s]+\]|[^\s\"'`),;:\\/<>|]*)"
    r"|/" + r"private/+[^\s\"'`),;:\\<>|]*"
    r"|~/" + r"\.ssh/*(?:id_<algorithm>(?:\.pub)?|<name>|[^\s\"'`),;:\\<>|]*)"
)
VOLUMES_MARKER = "/" + "Volumes/"
VOLUMES_PATHS = re.compile(r"/" + r"Volumes/(?:<name>|[^/\"'`\r\n)\\,;:<>|]{0,30})")
EMAIL = re.compile(r"\b[\w.%+-]+@(?:protonmail\.com|proton\.me|pm\.me)\b", re.I)
AUDIT_LINK = re.compile(r"\]\(\s*<?([^\n)>]+)|^\s*\[[^\]]+\]:\s*<?(\S+)|(?:href|src)=[\"']([^\"']+)", re.M | re.I)
FENCE = re.compile(r"^\s*(?:>\s*)?(`{3,}|~{3,})")
EXCEPTIONS = ROOT / "App/Release/records public exceptions.json"


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args])


def read(path):
    return path.read_bytes().decode()


def replace_once(text, pattern, transform, label):
    matches = list(re.finditer(pattern, text, re.M))
    if len(matches) != 1:
        raise ValueError(f"{label}: expected one replacement site, found {len(matches)}")
    match = matches[0]
    replacement = transform(match)
    patched = text[:match.start()] + replacement + text[match.end():]
    restored = patched[:match.start()] + match[0] + patched[match.start() + len(replacement):]
    if restored != text or replacement == match[0]:
        raise ValueError(f"{label}: replacement did not change exactly the named span")
    return patched


def signature_patches(specification):
    # The numbered instructions are the home of the prefixes and replacement text.
    lines = re.findall(r'^    ([1-9])\. `([^`]+\.signatures\.md)`, line \d+, starting \*"(.+?)"\*:\s*(.+)$',
                       specification, re.M)
    if [number for number, *_ in lines] != list("123456789"):
        raise ValueError("Release Runner step 5a: expected nine ordered signature patches")
    for number, filename, prefix, detail in lines:
        if number == "1":
            transform = lambda old: replace_once(old, r"(?<=\(note 5\); )`[^`]+`",
                                                  lambda _: "`~/" + ".ssh/id_ed25519`", filename)
        elif number == "2":
            transform = lambda old: replace_once(
                old, r"\[[^\]]+\]\([^\n)]*Audits/Design/Progress\.md\)",
                lambda _: "the board, `Audits/Design/Progress.md`,", filename
            )
        else:
            replacement, = re.findall(r'\*"(.*)"\*$', detail)
            transform = lambda old: replacement
        yield filename, prefix, transform, number


def make_export(commit, folder):
    packed = git("archive", "--format=tar", commit, "--", *EXPORT)
    with tarfile.open(fileobj=io.BytesIO(packed)) as archive:
        archive.extractall(folder, filter="data")
    for draft in ("README.md", "CONTRIBUTING.md"):
        (folder / draft).write_bytes(git("show", f"{commit}:{DRAFTS}/{draft}"))

    for filename, prefix, transform, number in signature_patches(read(folder / RUNNER)):
        path = folder / filename
        pattern = "^" + re.escape(prefix)
        if number == "1":
            pattern += r"(?=[^\r\n]*\(note 5\); `[^`]+`)"
        patched = replace_once(read(path), pattern + r"[^\r\n]*", lambda match: transform(match[0]), filename)
        path.write_bytes(patched.encode())

    path = folder / METHOD
    patched = replace_once(
        read(path),
        r"(?:\*\*Corrected 2026-11-29, Creator-stated\.\*\* The current limits are in the newest handover on the board\. The figures in the following paragraph are the ones that applied on 2026-10-30\.\r?\n\r?\n)?"
        r"^\*\*Allowance stop, Creator-stated 2026-10-30\.\*\*[^\r\n]+(?=\r?\n\r?\n\*\*It says when a fresh chat is wanted\*\*)",
        lambda _: METHOD_PATCH,
        METHOD,
    )
    path.write_bytes(patched.encode())


def has_private_key_body(lines, start_index):
    for candidate in lines[start_index:start_index + 6]:
        stripped = candidate.strip()
        if stripped.startswith("-----END "):
            return False
        if KEY_BODY_LINE.match(stripped):
            return True
    return False


def privacy_findings(folder):
    for path in sorted(folder.rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(folder).as_posix()
        raw = path.read_bytes()
        if b"\0" in raw:
            continue
        text = raw.decode("utf-8", errors="replace")
        lines = text.splitlines()
        in_fence = None
        for number, line in enumerate(lines, 1):
            fence = FENCE.match(line)
            if fence:
                mark = fence[1]
                if in_fence is None:
                    in_fence = mark
                elif mark[0] == in_fence[0] and len(mark) >= len(in_fence):
                    in_fence = None
            if any(marker in line for marker in PATH_MARKERS):
                patched_example = (
                    relative == "Preparation/Design/Mockup/Signatures/Smoozy.signatures.md"
                    and "(note 5); `~/" + ".ssh/id_ed25519`" in line
                )
                found_paths = PRIVATE_PATHS.findall(line)
                if sum(item.count(marker) for item in found_paths for marker in PATH_MARKERS) < sum(
                    line.count(marker) for marker in PATH_MARKERS
                ):
                    yield relative, number, "private path", line
                for item in found_paths:
                    if patched_example and item == "~/" + ".ssh/id_ed25519":
                        yield relative, number, "patched SSH example", item
                    else:
                        yield relative, number, "private path", item
            for match in PRIVATE_ARMOR.finditer(line):
                if has_private_key_body(lines, number):
                    yield relative, number, "private key body", match[0]
                else:
                    yield relative, number, "private key header", match[0]
            for match in EMAIL.finditer(line):
                yield relative, number, "personal mail address", match[0]
            for match in TOKENS.finditer(line):
                yield relative, number, "token shape", match[0]
            if not in_fence:
                for item in IPV4.findall(line):
                    if all(int(part) < 256 for part in item.split(".")):
                        yield relative, number, "IPv4 outside a fenced example", item
            for match in AUDIT_LINK.finditer(line):
                address = next(group for group in match.groups() if group is not None)
                parts = unquote(urlsplit(address).path).split("/")
                for excluded in ("Audits", "Website", "Blender Sources", ".claude"):
                    if excluded in parts:
                        yield relative, number, f"link into {excluded}", address
            if VOLUMES_MARKER in line:
                found_volumes = [item.rstrip() for item in VOLUMES_PATHS.findall(line)]
                if len(found_volumes) < line.count(VOLUMES_MARKER):
                    yield relative, number, VOLUMES_MARKER, line
                for item in found_volumes:
                    yield relative, number, VOLUMES_MARKER, item
            for term in ("Smoozy-v2-releases", ".smoozy-keys"):
                if term in line:
                    yield relative, number, term, term


def load_exception_rules(exceptions_path=EXCEPTIONS):
    entries = json.loads(read(exceptions_path))
    compiled = []
    for entry in entries:
        reason = entry.get("reason", "").strip()
        if not reason:
            raise ValueError(f"Exception rule for {entry.get('kind')!r} is missing its reason")
        compiled.append((
            entry["kind"],
            tuple(entry["paths"]),
            re.compile(entry["match"]),
        ))
    return compiled


def is_reviewed(relative, kind, value, rules):
    for rule_kind, prefixes, pattern in rules:
        if rule_kind != kind:
            continue
        if any(relative == prefix or relative.startswith(prefix) for prefix in prefixes):
            if pattern.fullmatch(value):
                return True
    return False


def require_private_tree(folder, exceptions_path=EXCEPTIONS):
    rules = load_exception_rules(exceptions_path)
    counts = Counter()
    examples = []
    for file, number, kind, value in privacy_findings(folder):
        if is_reviewed(file, kind, value, rules):
            continue
        counts[kind] += 1
        if len(examples) < 20:
            examples.append(f"{file}:{number}: {kind} ({value})")
    if counts:
        summary = ", ".join(f"{kind}: {count}" for kind, count in sorted(counts.items()))
        raise ValueError(f"The export has unreviewed privacy matches ({summary}):\n" + "\n".join(examples))


def report_advisories(commit):
    # Check the exact lockfile being exported, even when it is an older commit.
    with TemporaryDirectory() as folder:
        lock = Path(folder) / "Cargo.lock"
        lock.write_bytes(git("show", f"{commit}:App/Cargo.lock"))
        try:
            result = subprocess.run(
                ["cargo", "audit", "--file", str(lock)],
                cwd=APP,
                env={**os.environ, "CARGO_TARGET_DIR": "target-b", "CARGO_BUILD_JOBS": "2"},
                text=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                timeout=180,
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            print(f"Cargo audit unavailable. Record this in the receipt. {error}", flush=True)
            return
        print(f"Cargo audit exit {result.returncode}. Record this result in the receipt.", flush=True)
        print(result.stdout, end="", flush=True)


def release_preflight(commit):
    binary = shutil.which("smoozy-release")
    binary_path = Path(binary).resolve() if binary else None
    if binary_path is None or (
        binary_path.is_relative_to(APP) and binary_path.relative_to(APP).parts[0].startswith("target")
    ):
        raise ValueError("Put a current smoozy-release on PATH outside App's build directories.")
    output = subprocess.check_output([binary, "check", "--release", LATEST], text=True, cwd=ROOT)
    server, _, update = output.partition("The published desktop update file verifies")
    server_values = dict(STATUS.findall(server))
    previous = server_values.get("version", "")
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][\w.]+)?", previous):
        raise ValueError("smoozy-release check did not report a verified previous version")
    if not (ROOT / f"Audits/Build/Releases/{previous}.md").is_file():
        raise ValueError(f"Previous release receipt missing: Audits/Build/Releases/{previous}.md")
    values = (
        (SERVER_TRUST, FLOOR.format("KEY_SET_GENERATION"), server_values.get("key-set generation")),
        (SERVER_TRUST, FLOOR.format("RELEASE_SEQUENCE"), server_values.get("release sequence")),
        (UPDATE_TRUST, FLOOR.format("RELEASE_SEQUENCE"), dict(STATUS.findall(update)).get("release sequence")),
    )
    for file, constant, expected in values:
        if expected is None:
            raise ValueError(f"smoozy-release check did not report the verified value for {file} {constant}")
        source = git("show", f"{commit}:{file}").decode()
        match = re.search(rf"^pub const {constant}: u64 = ([\d_]+);$", source, re.M)
        actual = match[1].replace("_", "") if match else None
        if actual != expected:
            raise ValueError(f"{file} {constant}: {actual}; verified previous release {previous}: {expected}")
    print(f"The three floors agree with the published release {previous}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("commit")
    parser.add_argument("folder", type=Path)
    parser.add_argument("--release", action="store_true")
    args = parser.parse_args()
    try:
        commit = git("rev-parse", "--verify", "--end-of-options", f"{args.commit}^{{commit}}").decode().strip()
        destination = args.folder.resolve()
        if not destination.is_dir() or any(destination.iterdir()):
            raise ValueError("The destination must be an existing empty folder.")
        if args.release:
            release_preflight(commit)
            report_advisories(commit)
        with TemporaryDirectory(dir=destination.parent) as temp:
            staging = Path(temp)
            make_export(commit, staging)
            require_private_tree(staging)
            for item in staging.iterdir():
                item.rename(destination / item.name)
    except (OSError, ValueError, subprocess.CalledProcessError, tarfile.TarError) as error:
        sys.exit(f"Public export stopped: {error}")
    print(f"Public tree checked and written from {commit}.")


if __name__ == "__main__":
    main()
