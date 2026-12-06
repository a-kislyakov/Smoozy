"""Exercise the staged-link check against real diffs in an isolated fixture."""

import importlib.util
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

TESTS = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("check_records", TESTS.parent / "Check the records.py")
records = importlib.util.module_from_spec(spec)
spec.loader.exec_module(records)

with TemporaryDirectory() as folder:
    root = Path(folder)
    subprocess.run(["git", "init", "--quiet", str(root)], check=True)
    for name in ("passing", "failing"):
        shutil.copyfile(TESTS / "records fixtures" / f"{name}.txt", root / f"{name}.md")
    records.git(root, "add", "passing.md")
    assert not list(records.staged_link_failures(root))
    records.git(root, "add", "failing.md")
    failures = list(records.staged_link_failures(root))
    assert len(failures) == 1 and failures[0].startswith("failing.md:3 link: 'missing-file.md'"), failures

word_fixture = (TESTS / "records fixtures" / "old wording.html.txt").read_text(encoding="utf-8")
findings = list(records.copy_failures(word_fixture, tuple(records.copy_rules(TESTS.parents[2], "site")), records.SITE_CONTEXT))
assert findings == [(1, "the frames came home", "Website/Rules.md rule 3")], findings

export_spec = importlib.util.spec_from_file_location("public_tree", TESTS.parent / "Make the public tree.py")
public_tree = importlib.util.module_from_spec(export_spec)
export_spec.loader.exec_module(public_tree)

with TemporaryDirectory() as folder:
    export = Path(folder)
    (export / "App/Keys/src").mkdir(parents=True)
    (export / "Preparation").mkdir()
    (export / "App/Keys/src/sample.rs").write_text(
        'const P: &str = "/' + 'Users/artist/scene.blend";\n'
        'const V: &str = "/' + 'Volumes/Work/Renders";\n'
        'const H: &str = "-----BEGIN ' + 'OPENSSH PRIVATE KEY-----";\n',
        encoding="utf-8",
    )
    (export / "Preparation/example.md").write_text(
        "Sample docs:\n```\n" + "93.184." + "216.34\n```\nLoopback 127.0.0.1.\n",
        encoding="utf-8",
    )
    public_tree.require_private_tree(export)

    for rel, leak, expected_kind in (
        ("App/Keys/src/leak.rs", "/" + "Users/unlisted_owner/secret.blend\n", "private path"),
        ("App/Keys/src/leak.rs", "/" + "Volumes/PersonalBackup/file\n", "/" + "Volumes/"),
        (
            "App/Keys/src/leak.rs",
            "-----BEGIN " + "OPENSSH PRIVATE KEY-----\n" + ("A" * 64) + "\n-----END " + "OPENSSH PRIVATE KEY-----\n",
            "private key body",
        ),
        ("Preparation/leak.md", "Contact leaked_owner@" + "proton.me\n", "personal mail address"),
        ("Preparation/leak.md", "Server " + "93.184." + "216.34 outside a fence\n", "IPv4 outside a fenced example"),
        ("Preparation/leak.md", "[trail](../" + "Audits/Build/Progress.md)\n", "link into Audits"),
        ("Preparation/leak.md", "[site](../" + "Website/Rules.md)\n", "link into Website"),
    ):
        target = export / rel
        target.write_text(leak, encoding="utf-8")
        try:
            public_tree.require_private_tree(export)
        except ValueError as error:
            assert expected_kind in str(error), (expected_kind, error)
        else:
            raise AssertionError(f"expected leak failure for {expected_kind}")
        target.unlink()
