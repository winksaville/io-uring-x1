//! xtask's own version, `[package] version` in `xtask/Cargo.toml`, is
//! how a copy tells a newer xtask from an older one and from a local
//! change, so it is raised whenever `xtask/` changes. The check compares
//! `xtask/` in the working copy with the landed one, jj's `trunk()`.
//!
//! - It runs where xtask is developed, the workspace setting
//!   `[workspace.metadata.xtask] version-check = true`. A copy's local
//!   edit keeps its version, so the next `xtask copy` refuses it rather
//!   than replacing it with a higher upstream one.
//! - Once per Land is enough: a cycle raises the version on its first
//!   change to `xtask/`, and its later changes keep it, since copies
//!   are taken from what landed.
//! - With no jj repo, or no `xtask/Cargo.toml` on `trunk()`, there is
//!   nothing landed to compare with, and it passes.

use std::path::Path;
use std::process::Command;

use toml_edit::DocumentMut;

use crate::util::command;

/// The landed revision the working copy is compared with.
const BASE: &str = "trunk()";

/// Check that `xtask/`, at `rel` under `root`, raised its version if it
/// changed since [`BASE`], returning the line to print.
pub fn check(root: &Path, rel: &str) -> Result<String, String> {
    if !root.join(".jj").is_dir() {
        return Ok(format!("{rel}/ has no jj repo to compare with, unchecked"));
    }
    let manifest = format!("{rel}/Cargo.toml");
    let landed = jj(root, &["file", "list", "-r", BASE, &manifest])?;
    if landed.trim().is_empty() {
        return Ok(format!("{rel}/ is new since {BASE}"));
    }
    let changed = jj(
        root,
        &["diff", "--from", BASE, "--to", "@", "--name-only", rel],
    )?;
    let changed = changed.lines().filter(|l| !l.is_empty()).count();
    if changed == 0 {
        return Ok(format!("{rel}/ is unchanged since {BASE}"));
    }
    let old = version(&jj(root, &["file", "show", "-r", BASE, &manifest])?)
        .ok_or_else(|| format!("{manifest} on {BASE} names no [package] version"))?;
    let path = root.join(&manifest);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("reading '{}': {e}", path.display()))?;
    let new = version(&text).ok_or_else(|| format!("{manifest} names no [package] version"))?;
    judge(rel, changed, &old, &new)
}

/// The verdict on `changed` files under `rel` and the version going
/// from `old` to `new`: raised passes, and kept or lowered is refused,
/// naming the version to raise.
fn judge(rel: &str, changed: usize, old: &str, new: &str) -> Result<String, String> {
    if higher(new, old) {
        return Ok(format!(
            "{rel}/ changed in {changed} file(s) since {BASE}, its version raised {old} -> {new}"
        ));
    }
    let how = match new == old {
        true => format!("its version is still {old}"),
        false => format!("its version went from {old} down to {new}"),
    };
    Err(format!(
        "{rel}/ changed in {changed} file(s) since {BASE} and {how}: raise [package] version in \
         {rel}/Cargo.toml above {old}, the patch for a fix and the minor for a feature"
    ))
}

/// The `[package] version` in a manifest's text.
fn version(text: &str) -> Option<String> {
    let doc = text.parse::<DocumentMut>().ok()?;
    doc.get("package")?
        .get("version")?
        .as_str()
        .map(str::to_string)
}

/// Whether version `a` is higher than `b`: the numbers of `X.Y.Z`
/// compared in turn, then a release above its pre-release, two
/// pre-releases by their text.
fn higher(a: &str, b: &str) -> bool {
    let parse = |v: &str| {
        let (core, pre) = match v.split_once('-') {
            Some((core, pre)) => (core, Some(pre.to_string())),
            None => (v, None),
        };
        let nums: Vec<u64> = core.split('.').map(|n| n.parse().unwrap_or(0)).collect(); // OK: a part that is no number counts as 0
        (nums, pre)
    };
    let (an, ap) = parse(a);
    let (bn, bp) = parse(b);
    match an.cmp(&bn) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match (ap, bp) {
            (None, Some(_)) => true,
            (Some(a), Some(b)) => a > b,
            _ => false,
        },
    }
}

/// Run `jj <args>` at `root`, its stdout, refused naming jj's stderr.
fn jj(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd: Command = command("jj");
    cmd.current_dir(root)
        .args(["--color", "never", "--no-pager"])
        .args(args);
    let out = cmd.output().map_err(|e| format!("jj did not run: {e}"))?;
    match out.status.success() {
        true => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        false => Err(format!(
            "`jj {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A version is higher by its numbers in turn, then a release
    /// above its pre-release.
    #[test]
    fn a_version_is_higher_by_its_numbers() {
        assert!(higher("0.2.0", "0.1.0"));
        assert!(higher("0.1.1", "0.1.0"));
        assert!(higher("1.0.0", "0.9.9"));
        assert!(higher("0.10.0", "0.9.0"), "by number, not text");
        assert!(higher("0.2.0", "0.2.0-1"));
        assert!(higher("0.2.0-2", "0.2.0-1"));
        assert!(!higher("0.1.0", "0.1.0"));
        assert!(!higher("0.1.0", "0.2.0"));
        assert!(!higher("0.2.0-1", "0.2.0"));
    }

    /// A change with the version raised passes, and kept or lowered is
    /// refused naming the version to raise.
    #[test]
    fn a_change_must_raise_the_version() {
        let ok = judge("xtask", 3, "0.1.0", "0.2.0").unwrap();
        assert!(ok.contains("raised 0.1.0 -> 0.2.0"), "{ok}");
        let kept = judge("xtask", 2, "0.1.0", "0.1.0").unwrap_err();
        assert!(
            kept.contains("still 0.1.0") && kept.contains("above 0.1.0"),
            "{kept}"
        );
        let lowered = judge("xtask", 1, "0.2.0", "0.1.9").unwrap_err();
        assert!(lowered.contains("from 0.2.0 down to 0.1.9"), "{lowered}");
    }

    /// The version is the manifest's `[package] version`.
    #[test]
    fn the_version_is_the_packages() {
        let text = "[package]\nname = \"xtask\"\nversion = \"0.2.0\"\n\n[dependencies]\n";
        assert_eq!(version(text), Some("0.2.0".to_string()));
        assert_eq!(version("[workspace]\nmembers = []\n"), None);
    }
}
