use std::{path::Path, process::Command};

#[test]
fn the_records_check_accepts_a_valid_link_and_rejects_a_new_broken_one() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/records_check_fixture.py");
    let result = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg(fixture)
        .output()
        .expect("run records check fixtures");
    assert!(result.status.success(), "{result:?}");
}
