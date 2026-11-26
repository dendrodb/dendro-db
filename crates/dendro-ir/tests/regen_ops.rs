//! regen-ops conformance: the committed table is current, generation is
//! deterministic, and stale definitions are detected (`--check`).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn regen() -> Command {
    Command::new(env!("CARGO_BIN_EXE_regen-ops"))
}

#[test]
fn committed_table_is_up_to_date() {
    let output = regen()
        .arg("--check")
        .output()
        .expect("run regen-ops --check");
    assert!(
        output.status.success(),
        "ops_gen.rs is stale. stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn generated_output_is_deterministic() {
    let first = regen().arg("--stdout").output().expect("run regen-ops");
    let second = regen().arg("--stdout").output().expect("run regen-ops");
    assert!(first.status.success(), "{:?}", first.status);
    assert!(second.status.success(), "{:?}", second.status);
    assert!(!first.stdout.is_empty());
    assert_eq!(
        first.stdout, second.stdout,
        "same definitions must generate identical bytes"
    );
    assert!(
        String::from_utf8_lossy(&first.stdout).contains("source_hash:"),
        "generated header must carry a source_hash"
    );
}

#[test]
fn check_detects_stale_definitions() {
    let root = std::env::temp_dir().join(format!("dendro-ir-regen-{}", std::process::id()));
    let ops_dir = root.join("ops");
    fs::create_dir_all(&ops_dir).expect("create temp ops dir");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ops/std.td");
    let mut text = fs::read_to_string(&source).expect("read ops/std.td");
    text.push_str(
        "\ndef Std_Extra : Std_Op<\"std.extra\", [Pure]> {\n\
         \x20 let arguments = (ins);\n\
         \x20 let results = (outs Any:$result);\n\
         \x20 let portability = \"internal\";\n\
         \x20 let assemblyFormat = \"attr-dict\";\n\
         }\n",
    );
    fs::write(ops_dir.join("std.td"), text).expect("write temp definition");

    let output = regen()
        .args(["--check", "--ops-dir"])
        .arg(&ops_dir)
        .output()
        .expect("run regen-ops --check");
    fs::remove_dir_all(&root).expect("clean temp dir");

    assert!(
        !output.status.success(),
        "adding an op must make the generated table stale"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("stale"),
        "expected a stale diagnostic, got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
