//! The `shirotaru-pack` command line: build, verify, inventory and synthetic
//! fixtures. The logic is a library function so it can be tested without a
//! process; `main` only forwards the arguments.

use std::collections::HashSet;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use crate::compile::{BuildOptions, DirSource, Manifest, build_pack};
use crate::pack::{hex, load};
use crate::synthetic::{fixture_keys, fixture_manifest};

/// Exit code of a successful run.
pub const EXIT_OK: u8 = 0;
/// Exit code when the work failed (invalid input, failed check).
pub const EXIT_FAILURE: u8 = 1;
/// Exit code for a bad command line.
pub const EXIT_USAGE: u8 = 2;

/// Round-pack compiler for the Shirotaru game.
#[derive(Debug, Parser)]
#[command(name = "shirotaru-pack", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Build the pack from a reviewed manifest and its recorded takes.
    Build {
        /// The manifest; take paths are relative to its folder.
        #[arg(long)]
        manifest: PathBuf,
        /// Where to write the pack.
        #[arg(long)]
        out: PathBuf,
        /// Where to write the build report (provenance, never shipped).
        #[arg(long)]
        report: Option<PathBuf>,
        /// A file with one known asset or text key per line.
        #[arg(long)]
        known_keys: Option<PathBuf>,
        /// Accept synthetic fixture rounds (never for a release).
        #[arg(long)]
        allow_synthetic: bool,
    },
    /// Check a pack: hash, format and the rules of the level.
    Verify {
        /// The pack file.
        pack: PathBuf,
        /// A file with one known asset or text key per line.
        #[arg(long)]
        known_keys: Option<PathBuf>,
    },
    /// Fail when a folder holds raw recordings that must not ship.
    Inventory {
        /// The asset folder to check.
        dir: PathBuf,
    },
    /// Write the synthetic fixture library and its manifest.
    Synth {
        /// Output folder.
        #[arg(long)]
        out: PathBuf,
        /// Seed of the fixtures.
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
}

fn read_keys(path: &Path) -> Result<HashSet<String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect())
}

fn optional_keys(path: &Option<PathBuf>) -> Result<Option<HashSet<String>>, String> {
    path.as_deref().map(read_keys).transpose()
}

fn build(
    manifest: &Path,
    out: &Path,
    report: &Option<PathBuf>,
    known_keys: &Option<PathBuf>,
    allow_synthetic: bool,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<(), String> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|e| format!("cannot read {}: {e}", manifest.display()))?;
    let parsed: Manifest =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let base = manifest.parent().map(Path::to_path_buf).unwrap_or_default();
    let opts = BuildOptions {
        allow_synthetic,
        known_keys: optional_keys(known_keys)?,
    };
    let built = build_pack(&parsed, &DirSource(base), &opts).map_err(|e| e.to_string())?;
    std::fs::write(out, &built.bytes)
        .map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    if let Some(path) = report {
        let json = serde_json::to_string_pretty(&built.report).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    if built.report.contains_synthetic {
        let _ = writeln!(
            stderr,
            "warning: the pack contains synthetic fixtures and must not be shipped"
        );
    }
    let _ = writeln!(
        stdout,
        "wrote {} ({} bytes), body sha256 {}",
        out.display(),
        built.bytes.len(),
        built.report.pack_sha256
    );
    Ok(())
}

fn verify(pack: &Path, known_keys: &Option<PathBuf>, stdout: &mut dyn Write) -> Result<(), String> {
    let bytes = std::fs::read(pack).map_err(|e| format!("cannot read {}: {e}", pack.display()))?;
    let keys = optional_keys(known_keys)?;
    let resolves = |k: &str| keys.as_ref().is_none_or(|set| set.contains(k));
    let loaded = load(&bytes, &resolves).map_err(|e| e.to_string())?;
    let _ = writeln!(
        stdout,
        "ok: {} rounds, content {}, body sha256 {}",
        loaded.pack.rounds.len(),
        loaded.pack.content_id,
        hex(&loaded.hash)
    );
    Ok(())
}

fn raw_recordings(dir: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            raw_recordings(&path, found)?;
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "csv" | "sbo" | "zip") || name.ends_with("_meta.json") {
            found.push(path);
        }
    }
    Ok(())
}

fn inventory(dir: &Path, stdout: &mut dyn Write, stderr: &mut dyn Write) -> Result<bool, String> {
    let mut found = Vec::new();
    raw_recordings(dir, &mut found)?;
    found.sort();
    for p in &found {
        let _ = writeln!(stderr, "raw recording in the asset folder: {}", p.display());
    }
    if found.is_empty() {
        let _ = writeln!(stdout, "ok: no raw recordings in {}", dir.display());
    }
    Ok(found.is_empty())
}

fn synth(out: &Path, seed: u64, stdout: &mut dyn Write) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let (manifest, files) = fixture_manifest(seed);
    for (name, bytes) in &files {
        std::fs::write(out.join(name), bytes).map_err(|e| format!("cannot write {name}: {e}"))?;
    }
    let json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    std::fs::write(out.join("manifest.json"), json).map_err(|e| e.to_string())?;
    std::fs::write(out.join("known-keys.txt"), fixture_keys()).map_err(|e| e.to_string())?;
    let _ = writeln!(
        stdout,
        "wrote {} synthetic takes and manifest.json to {}",
        files.len(),
        out.display()
    );
    Ok(())
}

/// Runs the command line and returns the exit code.
pub fn run<I, T>(args: I, stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            let text = e.render().to_string();
            return if e.use_stderr() {
                let _ = write!(stderr, "{text}");
                EXIT_USAGE
            } else {
                let _ = write!(stdout, "{text}");
                EXIT_OK
            };
        }
    };
    let result = match &cli.command {
        Command::Build {
            manifest,
            out,
            report,
            known_keys,
            allow_synthetic,
        } => build(
            manifest,
            out,
            report,
            known_keys,
            *allow_synthetic,
            stdout,
            stderr,
        )
        .map(|()| true),
        Command::Verify { pack, known_keys } => verify(pack, known_keys, stdout).map(|()| true),
        Command::Inventory { dir } => inventory(dir, stdout, stderr),
        Command::Synth { out, seed } => synth(out, *seed, stdout).map(|()| true),
    };
    match result {
        Ok(true) => EXIT_OK,
        Ok(false) => EXIT_FAILURE,
        Err(message) => {
            let _ = writeln!(stderr, "error: {message}");
            EXIT_FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shirotaru-cli-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cli(args: &[&str]) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(
            std::iter::once("shirotaru-pack").chain(args.iter().copied()),
            &mut out,
            &mut err,
        );
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    fn s(p: &Path) -> &str {
        p.to_str().unwrap()
    }

    #[test]
    fn synth_build_verify_and_inventory_work_end_to_end() {
        let dir = temp("e2e");
        let (code, out, _) = cli(&["synth", "--out", s(&dir.join("fx")), "--seed", "4"]);
        assert_eq!(code, EXIT_OK, "{out}");
        assert!(out.contains("40 synthetic takes"));
        let manifest = dir.join("fx/manifest.json");
        let keys = dir.join("fx/known-keys.txt");
        let pack = dir.join("level.pack");
        let report = dir.join("report.json");

        // Without --allow-synthetic the build is refused.
        let (code, _, err) = cli(&["build", "--manifest", s(&manifest), "--out", s(&pack)]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(
            err.contains("synthetic fixtures are never shipped"),
            "{err}"
        );
        assert!(!pack.exists());

        let args = [
            "build",
            "--manifest",
            s(&manifest),
            "--out",
            s(&pack),
            "--report",
            s(&report),
            "--known-keys",
            s(&keys),
            "--allow-synthetic",
        ];
        let (code, out, err) = cli(&args);
        assert_eq!(code, EXIT_OK, "{err}");
        assert!(out.contains("body sha256"));
        assert!(err.contains("must not be shipped"));
        let report_json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
        assert_eq!(report_json["contains_synthetic"], true);
        let first = std::fs::read(&pack).unwrap();
        cli(&args);
        assert_eq!(
            first,
            std::fs::read(&pack).unwrap(),
            "rebuilding gives the same bytes"
        );

        let (code, out, _) = cli(&["verify", s(&pack), "--known-keys", s(&keys)]);
        assert_eq!(code, EXIT_OK);
        assert!(out.starts_with("ok: 10 rounds"), "{out}");
        let (code, out, _) = cli(&["verify", s(&pack)]);
        assert_eq!((code, out.starts_with("ok:")), (EXIT_OK, true));

        // A damaged pack and an unknown key both fail the verification.
        let mut bad = first.clone();
        *bad.last_mut().unwrap() ^= 1;
        std::fs::write(dir.join("bad.pack"), bad).unwrap();
        let (code, _, err) = cli(&["verify", s(&dir.join("bad.pack"))]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("hash"), "{err}");
        std::fs::write(dir.join("few.txt"), "# comment\n\nink\n").unwrap();
        let (code, _, err) = cli(&["verify", s(&pack), "--known-keys", s(&dir.join("few.txt"))]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("does not resolve"), "{err}");

        // The asset folder: the fixtures are raw recordings, the pack alone is fine.
        let (code, _, err) = cli(&["inventory", s(&dir.join("fx"))]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("opponent_r01.csv") && err.contains("_meta.json"));
        let assets = dir.join("assets");
        std::fs::create_dir_all(assets.join("sub")).unwrap();
        std::fs::copy(&pack, assets.join("level.pack")).unwrap();
        std::fs::write(assets.join("sub/art.glb"), b"x").unwrap();
        let (code, out, _) = cli(&["inventory", s(&assets)]);
        assert_eq!(code, EXIT_OK);
        assert!(out.contains("no raw recordings"));
        std::fs::write(assets.join("sub/take.SBO"), b"x").unwrap();
        std::fs::write(assets.join("sub/export.zip"), b"x").unwrap();
        assert_eq!(cli(&["inventory", s(&assets)]).0, EXIT_FAILURE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn usage_help_and_input_errors_have_distinct_exit_codes() {
        let (code, out, _) = cli(&["--help"]);
        assert_eq!(code, EXIT_OK);
        assert!(out.contains("Build the pack"));
        let (code, out, _) = cli(&["--version"]);
        assert_eq!((code, out.contains("shirotaru-pack")), (EXIT_OK, true));
        let (code, _, err) = cli(&["frobnicate"]);
        assert_eq!(code, EXIT_USAGE);
        assert!(!err.is_empty());
        assert_eq!(cli(&[]).0, EXIT_USAGE);
        assert_eq!(
            cli(&["build", "--manifest", "x"]).0,
            EXIT_USAGE,
            "--out is required"
        );

        let dir = temp("errors");
        let (code, _, err) = cli(&[
            "build",
            "--manifest",
            s(&dir.join("none.json")),
            "--out",
            s(&dir.join("o")),
        ]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.starts_with("error: cannot read"), "{err}");
        std::fs::write(dir.join("bad.json"), "{nope").unwrap();
        let (code, _, err) = cli(&[
            "build",
            "--manifest",
            s(&dir.join("bad.json")),
            "--out",
            s(&dir.join("o")),
        ]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("bad.json"), "{err}");
        let (code, _, _) = cli(&["verify", s(&dir.join("missing.pack"))]);
        assert_eq!(code, EXIT_FAILURE);
        let (code, _, _) = cli(&[
            "verify",
            s(&dir.join("bad.json")),
            "--known-keys",
            s(&dir.join("nokeys.txt")),
        ]);
        assert_eq!(code, EXIT_FAILURE);
        let (code, _, _) = cli(&["inventory", s(&dir.join("not-a-dir"))]);
        assert_eq!(code, EXIT_FAILURE);
        // A file where a folder is needed.
        let under_a_file = dir.join("bad.json").join("inside");
        let (code, _, _) = cli(&["synth", "--out", s(&under_a_file)]);
        assert_eq!(code, EXIT_FAILURE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_failures_are_reported() {
        let dir = temp("writes");
        let (code, _, _) = cli(&["synth", "--out", s(&dir.join("fx")), "--seed", "2"]);
        assert_eq!(code, EXIT_OK);
        let manifest = dir.join("fx/manifest.json");
        // The output path is a directory: the pack cannot be written.
        let (code, _, err) = cli(&[
            "build",
            "--manifest",
            s(&manifest),
            "--out",
            s(&dir),
            "--allow-synthetic",
        ]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("cannot write"), "{err}");
        // The report path is a directory.
        let (code, _, err) = cli(&[
            "build",
            "--manifest",
            s(&manifest),
            "--out",
            s(&dir.join("p")),
            "--report",
            s(&dir),
            "--allow-synthetic",
        ]);
        assert_eq!(code, EXIT_FAILURE);
        assert!(err.contains("cannot write"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
