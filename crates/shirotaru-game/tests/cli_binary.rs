//! Runs the real `shirotaru-pack` binary: the process boundary, exit codes
//! and the files it leaves behind.

use std::process::Command;

fn pack(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_shirotaru-pack"))
        .args(args)
        .output()
        .expect("the binary runs")
}

#[test]
fn the_binary_builds_and_verifies_a_synthetic_level() {
    let dir = std::env::temp_dir().join(format!("shirotaru-bin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let fx = dir.join("fx");
    let (fx_s, pack_s) = (fx.to_str().unwrap(), dir.join("level.pack"));
    let pack_s = pack_s.to_str().unwrap();

    assert!(pack(&["synth", "--out", fx_s]).status.success());
    let manifest = fx.join("manifest.json");
    let built = pack(&[
        "build",
        "--manifest",
        manifest.to_str().unwrap(),
        "--out",
        pack_s,
        "--allow-synthetic",
    ]);
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let verified = pack(&["verify", pack_s]);
    assert!(verified.status.success());
    assert!(String::from_utf8_lossy(&verified.stdout).starts_with("ok: 10 rounds"));

    // Without the flag the synthetic fixtures are refused with a failure code.
    let refused = pack(&[
        "build",
        "--manifest",
        manifest.to_str().unwrap(),
        "--out",
        pack_s,
    ]);
    assert_eq!(refused.status.code(), Some(1));
    // A bad command line is a usage error.
    assert_eq!(pack(&["nonsense"]).status.code(), Some(2));
    assert_eq!(pack(&["--version"]).status.code(), Some(0));
    let _ = std::fs::remove_dir_all(&dir);
}
