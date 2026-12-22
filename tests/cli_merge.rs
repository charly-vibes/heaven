//! `heaven merge` refuses inputs that carry dangling references: the
//! findings are reported, no glued net is written, and the exit is 4.

mod common;

use common::cli::{Fixture, heaven, sandbox, write_net};
use common::nets;

#[test]
fn merge_dangling_input_refused_exit_four_no_output() {
    let sb = sandbox();
    let clean = write_net(
        &sb,
        Fixture {
            name: "clean.toml",
            content: nets::CLEAN,
        },
    );
    let dangling = format!(
        "{}/tests/fixtures/nets/dangling_terminal.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let out_path = sb.path().join("x.toml");
    let out = heaven()
        .arg("--json")
        .args(["merge", &dangling, &clean, "--out"])
        .arg(&out_path)
        .assert()
        .code(4);
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(stdout.contains("dangling-arc"), "{stdout}");
    assert!(stdout.contains("\"outcome\":\"skipped\""), "{stdout}");
    assert!(!out_path.exists(), "a refused merge must not write output");
}
