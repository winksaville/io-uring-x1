//! The binaries a validation passed on, kept in `xtask/` under cargo's
//! target directory, so they go with the builds they came from.
//!
//! - Each is kept as a copy of the file the tests ran, in
//!   `validated/<profile>/<bin>`, so a later build of the target
//!   directory leaves it, and `install` copies it and builds nothing.
//!   A copy, never a hard link: a link shares its bytes with cargo's
//!   output, so an edit in place of either changes both, cargo's
//!   fingerprint, of the inputs, not seeing it, and the next
//!   validation, rebuilding nothing, would record the edited bytes as
//!   passed. std's copy clones the file where the filesystem can, so a
//!   copy-on-write one pays little for it.
//! - `validated.json` records each: a table of binaries, each a table
//!   of profiles, each the hash of the kept file's bytes, the phase
//!   whose validation passed, the commit it was built from, whether `@`
//!   held edits then, `dirty`, and `@`'s own commit id when it did,
//!   `edits`, which jj changes with every edit, so a build is matched to
//!   the edits it was made with. A later pass of the same binary and profile replaces the entry and
//!   the file.
//! - `install` hashes the kept file again and refuses a mismatch, so
//!   an edit to it after the validation is seen.
//! - The hash is std's `DefaultHasher`, which a debug-built xtask runs
//!   optimized, std being, a second where an unoptimized SHA-256 took
//!   eight on a 300MB debug binary. Its algorithm may change with the
//!   toolchain, and a new toolchain rebuilds the binary anyway, so a
//!   record the change makes stale only asks for a validation again.

use std::hash::Hasher;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::provenance::Provenance;

/// The record's path under cargo's target directory.
pub fn path(target_dir: &Path) -> PathBuf {
    target_dir.join("xtask").join("validated.json")
}

/// The hash of the file at `path`, as sixteen hex digits.
pub fn hash(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("reading '{}': {e}", path.display()))?;
    let mut h = std::hash::DefaultHasher::new();
    h.write(&bytes);
    Ok(format!("{:016x}", h.finish()))
}

/// Where `bin`'s validated build of `profile` is kept.
pub fn kept(target_dir: &Path, bin: &str, profile: &str) -> PathBuf {
    target_dir
        .join("xtask")
        .join("validated")
        .join(profile)
        .join(format!("{bin}{}", std::env::consts::EXE_SUFFIX))
}

/// Keep `binary`, `bin`'s build of `profile` that `phase`'s validation
/// passed on, built from `provenance`, and record it, returning its
/// hash.
pub fn record(
    target_dir: &Path,
    bin: &str,
    binary: &Path,
    profile: &str,
    phase: &str,
    provenance: Option<&Provenance>,
) -> Result<String, String> {
    let kept = kept(target_dir, bin, profile);
    keep(binary, &kept)?;
    let hash = hash(&kept)?;
    let path = path(target_dir);
    let mut all = read(&path);
    let entry = json!({
        "hash": hash,
        "phase": phase,
        "commit": provenance.map(|p| p.commit.as_str()),
        "dirty": provenance.is_some_and(Provenance::dirty),
        "edits": provenance.and_then(|p| p.edits.as_deref()),
    });
    let profiles = all.entry(bin).or_insert_with(|| Value::Object(Map::new()));
    match profiles.as_object_mut() {
        Some(profiles) => {
            profiles.insert(profile.to_string(), entry);
        }
        None => *profiles = json!({ profile: entry }),
    }
    write(&path, &Value::Object(all))?;
    Ok(hash)
}

/// Put a copy of `from` at `to`, replacing what is there, never a hard
/// link, which would share its bytes with `from`.
fn keep(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("making '{}': {e}", dir.display()))?;
    }
    match std::fs::remove_file(to) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("removing '{}': {e}", to.display()));
        }
        _ => {}
    }
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| format!("copying '{}' to '{}': {e}", from.display(), to.display()))
}

/// What a passing validation recorded for a binary's profile.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// The hash of the kept file's bytes.
    pub hash: String,
    /// The commit id it was built from, `None` with no jj repo.
    pub commit: Option<String>,
    /// Whether `@` held edits compiled with it, so it is not exactly
    /// `commit`'s tree.
    pub dirty: bool,
    /// The commit id of `@` when it held them, `None` for a clean build
    /// and for a record from before the id was kept.
    pub edits: Option<String>,
}

/// What a passing validation recorded for `bin`'s build of `profile`,
/// `None` when none did.
pub fn recorded(target_dir: &Path, bin: &str, profile: &str) -> Option<Entry> {
    let all = read(&path(target_dir));
    let entry = all.get(bin)?.get(profile)?;
    let text = |key: &str| entry.get(key).and_then(Value::as_str).map(str::to_string);
    Some(Entry {
        hash: text("hash")?,
        commit: text("commit"),
        edits: text("edits"),
        // OK: an entry without the key is from before it, a clean build's
        dirty: entry.get("dirty").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// The record at `path`, empty when there is none or it is not a
/// table, a record that cannot be read naming nothing as validated.
fn read(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default() // OK: no record, or none readable, names nothing validated
}

/// Write `value` to `path` through a temporary file renamed into place,
/// so a reader never sees half a record.
fn write(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("making '{}': {e}", dir.display()))?;
    }
    let tmp = path.with_extension("json.new");
    let text = format!("{value:#}\n");
    std::fs::write(&tmp, text).map_err(|e| format!("writing '{}': {e}", tmp.display()))?;
    std::fs::rename(&tmp, path)
        .map_err(|e| format!("moving '{}' to '{}': {e}", tmp.display(), path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pass records each binary's profile by its hash, a later pass
    /// replacing the same profile's entry and keeping the others.
    #[test]
    fn a_pass_records_each_profiles_hash() {
        let dir = std::env::temp_dir().join(format!("xtask-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let binary = dir.join("app");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&binary, b"one").unwrap();
        let one = hash(&binary).unwrap();
        std::fs::write(&binary, b"two").unwrap();
        let two = hash(&binary).unwrap();
        assert_ne!(one, two);
        assert_eq!(one.len(), 16);

        let p = Provenance {
            commit: "abc".to_string(),
            edits: None,
        };
        std::fs::write(&binary, b"one").unwrap();
        assert_eq!(
            record(&dir, "app", &binary, "dev", "rung", Some(&p)).unwrap(),
            one
        );
        std::fs::write(dir.join("app.new"), b"two").unwrap();
        std::fs::rename(dir.join("app.new"), &binary).unwrap();
        record(&dir, "app", &binary, "release", "closing", None).unwrap();
        assert_eq!(
            std::fs::read(kept(&dir, "app", "dev")).unwrap(),
            b"one",
            "a build replacing its file leaves the kept one"
        );
        record(&dir, "app", &binary, "dev", "review", Some(&p)).unwrap();
        assert_eq!(std::fs::read(kept(&dir, "app", "dev")).unwrap(), b"two");
        assert_eq!(
            recorded(&dir, "app", "dev"),
            Some(Entry {
                hash: two.clone(),
                commit: Some("abc".to_string()),
                dirty: false,
                edits: None,
            })
        );
        assert_eq!(recorded(&dir, "app", "release").unwrap().commit, None);
        {
            use std::io::Write;
            let mut out = std::fs::OpenOptions::new()
                .append(true)
                .open(&binary)
                .unwrap();
            out.write_all(b"!").unwrap();
        }
        assert_eq!(
            std::fs::read(kept(&dir, "app", "dev")).unwrap(),
            b"two",
            "an edit in place of the build leaves the kept copy"
        );
        assert_eq!(recorded(&dir, "app", "soak"), None);
        assert_eq!(recorded(&dir, "tool", "dev"), None);
        let all = read(&path(&dir));
        assert_eq!(
            all["app"],
            json!({
                "dev": {"hash": two, "phase": "review", "commit": "abc",
                    "dirty": false, "edits": null},
                "release": {"hash": two, "phase": "closing", "commit": null,
                    "dirty": false, "edits": null},
            })
        );
        let dirty = Provenance {
            commit: "abc".to_string(),
            edits: Some("def".to_string()),
        };
        record(&dir, "app", &binary, "dev", "fast", Some(&dirty)).unwrap();
        let entry = recorded(&dir, "app", "dev").unwrap();
        assert_eq!((entry.dirty, entry.edits.as_deref()), (true, Some("def")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
