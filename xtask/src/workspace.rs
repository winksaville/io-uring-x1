//! The workspace the tasks run in, as `cargo metadata` describes it:
//! its target directory, its binaries, which one is the default, and
//! the settings it gives xtask. Nothing here names a project, so
//! `xtask/` copies verbatim between workspaces.
//!
//! - The settings are `[workspace.metadata.xtask]` in the root
//!   `Cargo.toml`, every key optional:
//!   - `default-bin`: the binary a task takes when `--bin` names none.
//!   - `validate-smoke`, `validate-fast`, and `validate-full`: each
//!     [`Level`]'s commands, each an array of words, `"cargo"` the cargo
//!     running the task, in place of the defaults, [`DEFAULTS`],
//!     `xtask/defaults.toml` in the same table, the smoke's used when
//!     there is a test target [`SMOKE_TEST`]. The fast level runs the
//!     smoke's list before its own, and the profile is the command's,
//!     `dev` by default.
//!   - The keys read before the levels, `validate` and the `profiles`
//!     table, are refused naming what replaced them.
//!   - `install-names`: a table of the name `install` gives each
//!     profile's binary, `{bin}` standing for the binary's name, in
//!     place of `{bin}` for `release` and `{bin}-<profile>` for any
//!     other.
//!   - `version-check`: `true` where xtask is developed, so the full
//!     validation checks that a change to `xtask/`
//!     raised xtask's own version ([`crate::own_version`]).
//!   - `tasks`: the workspace's own tasks, each a name and its list of
//!     commands in the same form, run as `cargo xtask <name>`, so a
//!     project adds a task without changing `xtask/`.
//! - The default binary is `--bin`, else `default-bin`, else the root
//!   package's `default-run`, a `[package]` key a virtual workspace has
//!   no place for, else the one bin target, xtask's own left out, else
//!   none, refused naming them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::util::{cargo, command, profile_dir};

/// The workspace's default validation lists, `xtask/defaults.toml`, compiled
/// in: a `[workspace.metadata.xtask]` table in a `Cargo.toml`'s syntax,
/// one list per level, so a workspace copies a level from it into its
/// own `Cargo.toml` to change it.
pub const DEFAULTS: &str = include_str!("../defaults.toml");

/// The test target whose presence uses the default smoke list,
/// `tests/smoke.rs` by cargo's convention, the few quick tests that
/// start the binary. A workspace with none has no smoke commands, the
/// pass's build alone.
pub const SMOKE_TEST: &str = "smoke";

/// The level's list in [`DEFAULTS`], parsed once.
pub fn default_validation(level: Level) -> Vec<Vec<String>> {
    static PARSED: OnceLock<BTreeMap<String, Vec<Vec<String>>>> = OnceLock::new();
    let parsed = PARSED.get_or_init(|| {
        // OK: defaults.toml is compiled in, and a test parses it, so a
        // malformed one fails the validation before it ships.
        parse_defaults(DEFAULTS).expect("xtask/defaults.toml parses")
    });
    parsed.get(&level.list_key()).cloned().unwrap_or_default()
}

/// The lists of a defaults file's `[workspace.metadata.xtask]`, each
/// level's key required and checked as a workspace's list is.
fn parse_defaults(text: &str) -> Result<BTreeMap<String, Vec<Vec<String>>>, String> {
    let doc: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e| format!("xtask/defaults.toml: {e}"))?;
    let table = doc["workspace"]["metadata"]["xtask"].clone();
    let json = to_json(&table);
    LEVELS
        .iter()
        .map(|level| {
            let key = level.list_key();
            match commands(&json[&key], &key)? {
                Some(lists) => Ok((key, lists)),
                None => Err(format!("xtask/defaults.toml gives no {key}")),
            }
        })
        .collect()
}

/// A TOML item as JSON, the form the settings are read in: strings,
/// numbers, booleans, arrays, and tables, anything else null.
fn to_json(item: &toml_edit::Item) -> serde_json::Value {
    use serde_json::Value as J;
    fn value(v: &toml_edit::Value) -> J {
        match v {
            toml_edit::Value::String(s) => J::String(s.value().clone()),
            toml_edit::Value::Integer(i) => J::from(*i.value()),
            toml_edit::Value::Boolean(b) => J::Bool(*b.value()),
            toml_edit::Value::Array(a) => J::Array(a.iter().map(value).collect()),
            toml_edit::Value::InlineTable(t) => {
                J::Object(t.iter().map(|(k, v)| (k.to_string(), value(v))).collect())
            }
            _ => J::Null,
        }
    }
    match item {
        toml_edit::Item::Value(v) => value(v),
        toml_edit::Item::Table(t) => {
            J::Object(t.iter().map(|(k, i)| (k.to_string(), to_json(i))).collect())
        }
        _ => J::Null,
    }
}

/// Every level, in the order `validate list` prints them, quickest
/// first.
pub const LEVELS: [Level; 3] = [Level::Smoke, Level::Fast, Level::Full];

/// A level of the validation, `cargo xtask validate <level>`, saying
/// which commands run, in the profile the command names, `dev` by
/// default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The quickest, at the end of a run of edits: the few tests that
    /// start the binary.
    Smoke,
    /// Before a diff is read: the smoke, then the unit tests.
    Fast,
    /// After a commit, and with `--release` before a release: fmt,
    /// clippy, and every test.
    Full,
}

impl Level {
    /// The level's name, its subcommand.
    pub fn name(self) -> &'static str {
        match self {
            Level::Smoke => "smoke",
            Level::Fast => "fast",
            Level::Full => "full",
        }
    }

    /// The `[workspace.metadata.xtask]` key holding the level's list,
    /// `validate-<name>`.
    pub fn list_key(self) -> String {
        format!("validate-{}", self.name())
    }
}

/// The keys xtask read before the levels, each refused naming what
/// replaced it, so a workspace that set one is not silently given the
/// default.
const RETIRED_KEYS: &[(&str, &str)] = &[
    ("validate", "it is validate-full now"),
    (
        "profiles",
        "the profile is the command's now, `cargo xtask validate <level> --release` or \
         `--profile PROFILE`, dev by default",
    ),
];

/// A bin target of a workspace member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bin {
    /// The target's name, the binary's file name.
    pub name: String,
    /// Its package's name.
    pub package: String,
    /// Whether its package is a default member, built by a plain
    /// `cargo build`.
    pub default_member: bool,
}

/// What the tasks know of the workspace.
#[derive(Debug, PartialEq, Eq)]
pub struct Workspace {
    /// Cargo's target directory.
    pub target_dir: PathBuf,
    /// The members' bin targets, xtask's own left out.
    pub bins: Vec<Bin>,
    /// Whether a member has the test target [`SMOKE_TEST`].
    pub smoke_test: bool,
    /// `[workspace.metadata.xtask] default-bin`.
    pub default_bin: Option<String>,
    /// The root package's `default-run`, when the root is a package.
    pub default_run: Option<String>,
    /// `[workspace.metadata.xtask] validate-full`.
    pub validate_full: Option<Vec<Vec<String>>>,
    /// `[workspace.metadata.xtask] validate-fast`.
    pub validate_fast: Option<Vec<Vec<String>>>,
    /// `[workspace.metadata.xtask] validate-smoke`.
    pub validate_smoke: Option<Vec<Vec<String>>>,
    /// `[workspace.metadata.xtask.install-names]`, each profile's
    /// installed name by the profile's name, `{bin}` the binary's.
    pub install_names: BTreeMap<String, String>,
    /// `[workspace.metadata.xtask] version-check`, false when absent.
    pub version_check: bool,
    /// `[workspace.metadata.xtask.tasks]`, each task's commands by its
    /// name.
    pub tasks: BTreeMap<String, Vec<Vec<String>>>,
    /// Each member's version by its name, xtask's included.
    pub versions: BTreeMap<String, String>,
}

impl Workspace {
    /// Read the workspace at `root` through `cargo metadata`.
    pub fn read(root: &Path) -> Result<Workspace, String> {
        let out = command(cargo())
            .current_dir(root)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ])
            .output()
            .map_err(|e| format!("cargo metadata did not run: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "cargo metadata failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let meta: serde_json::Value = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("cargo metadata printed no JSON: {e}"))?;
        Workspace::from_metadata(&meta, env!("CARGO_PKG_NAME"))
    }

    /// The workspace in `cargo metadata`'s JSON, the package named
    /// `own`, xtask's, left out of the binaries.
    pub fn from_metadata(meta: &serde_json::Value, own: &str) -> Result<Workspace, String> {
        let text = |v: &serde_json::Value| v.as_str().map(str::to_string);
        let target_dir = text(&meta["target_directory"])
            .map(PathBuf::from)
            .ok_or("cargo metadata named no target_directory")?;
        let root = text(&meta["workspace_root"]).ok_or("cargo metadata named no workspace_root")?;
        let root_manifest = Path::new(&root).join("Cargo.toml");
        let defaults: Vec<&str> = match meta["workspace_default_members"].as_array() {
            Some(ids) => ids.iter().filter_map(|id| id.as_str()).collect(),
            None => Vec::new(),
        };
        let mut bins = Vec::new();
        let mut smoke_test = false;
        let mut default_run = None;
        let mut versions = BTreeMap::new();
        for package in meta["packages"].as_array().into_iter().flatten() {
            if let (Some(name), Some(version)) = (text(&package["name"]), text(&package["version"]))
            {
                versions.insert(name, version);
            }
            // OK: a package with no manifest path is no root package
            if Path::new(package["manifest_path"].as_str().unwrap_or_default()) == root_manifest {
                default_run = text(&package["default_run"]);
            }
            if package["name"] == own {
                continue;
            }
            let default_member = package["id"]
                .as_str()
                .is_some_and(|id| defaults.contains(&id));
            for target in package["targets"].as_array().into_iter().flatten() {
                let is = |kind: &str| {
                    target["kind"]
                        .as_array()
                        .is_some_and(|kinds| kinds.iter().any(|k| k == kind))
                };
                smoke_test |= is("test") && target["name"] == SMOKE_TEST;
                let is_bin = is("bin");
                if let (true, Some(name)) = (is_bin, text(&target["name"])) {
                    bins.push(Bin {
                        name,
                        // OK: cargo metadata names every package
                        package: text(&package["name"]).unwrap_or_default(),
                        default_member,
                    });
                }
            }
        }
        let settings = &meta["metadata"]["xtask"];
        for (key, now) in RETIRED_KEYS {
            if !settings[*key].is_null() {
                return Err(format!(
                    "[workspace.metadata.xtask] {key} is retired: {now}"
                ));
            }
        }
        Ok(Workspace {
            target_dir,
            bins,
            smoke_test,
            default_bin: text(&settings["default-bin"]),
            default_run,
            validate_full: commands(&settings["validate-full"], "validate-full")?,
            validate_fast: commands(&settings["validate-fast"], "validate-fast")?,
            validate_smoke: commands(&settings["validate-smoke"], "validate-smoke")?,
            install_names: install_names(&settings["install-names"])?,
            version_check: flag(&settings["version-check"], "version-check")?,
            tasks: tasks(&settings["tasks"])?,
            versions,
        })
    }

    /// The members whose version is `version`, by name.
    pub fn at_version(&self, version: &str) -> Vec<&str> {
        self.versions
            .iter()
            .filter(|(_, v)| *v == version)
            .map(|(name, _)| name.as_str())
            .collect()
    }

    /// The binary a task takes: `requested`, else the default, refused
    /// when there is none or it names no binary of the workspace.
    pub fn bin(&self, requested: Option<&str>) -> Result<&Bin, String> {
        let names = || {
            self.bins
                .iter()
                .map(|b| format!("`{}`", b.name))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let find = |name: &str, from: &str| {
            self.bins.iter().find(|b| b.name == name).ok_or_else(|| {
                format!(
                    "{from} names `{name}`, not a binary of the workspace, whose are {}",
                    names()
                )
            })
        };
        if let Some(name) = requested {
            return find(name, "--bin");
        }
        if let Some(name) = &self.default_bin {
            return find(name, "[workspace.metadata.xtask] default-bin");
        }
        if let Some(name) = &self.default_run {
            return find(name, "the root package's default-run");
        }
        match self.bins.as_slice() {
            [one] => Ok(one),
            [] => Err("the workspace has no binary".to_string()),
            _ => Err(format!(
                "the workspace has binaries {}, and none is the default: pass --bin NAME, or name \
                 one in [workspace.metadata.xtask] default-bin",
                names()
            )),
        }
    }

    /// Where the build of `profile` leaves `bin`.
    pub fn binary(&self, profile: &str, bin: &Bin) -> PathBuf {
        self.target_dir.join(profile_dir(profile)).join(format!(
            "{}{}",
            bin.name,
            std::env::consts::EXE_SUFFIX
        ))
    }

    /// The commands `level` runs, its own list then, at the fast level,
    /// the smoke's before it, so it starts the binary before its slower
    /// tests.
    pub fn validation(&self, level: Level) -> Vec<Vec<String>> {
        let mut lists = match level {
            Level::Fast => self.own_validation(Level::Smoke),
            _ => Vec::new(),
        };
        lists.extend(self.own_validation(level));
        lists
    }

    /// The level's own list, the workspace's when it gives one, else
    /// [`DEFAULTS`]', the smoke's only when there is a test target
    /// [`SMOKE_TEST`].
    pub fn own_validation(&self, level: Level) -> Vec<Vec<String>> {
        let given = match level {
            Level::Smoke => &self.validate_smoke,
            Level::Fast => &self.validate_fast,
            Level::Full => &self.validate_full,
        };
        match (given, level) {
            (Some(lists), _) => lists.clone(),
            (None, Level::Smoke) if !self.smoke_test => Vec::new(),
            (None, level) => default_validation(level),
        }
    }

    /// The `[workspace.metadata.xtask]` list keys the workspace sets,
    /// in the levels' order.
    pub fn validation_set(&self) -> Vec<String> {
        LEVELS
            .into_iter()
            .filter(|level| match level {
                Level::Smoke => self.validate_smoke.is_some(),
                Level::Fast => self.validate_fast.is_some(),
                Level::Full => self.validate_full.is_some(),
            })
            .map(Level::list_key)
            .collect()
    }
}

/// The installed names, `[workspace.metadata.xtask.install-names]`, a
/// table of profile names, each a name with `{bin}` for the binary's.
/// Absent is none, each profile its default.
fn install_names(value: &serde_json::Value) -> Result<BTreeMap<String, String>, String> {
    if value.is_null() {
        return Ok(BTreeMap::new());
    }
    let bad = || {
        "[workspace.metadata.xtask] install-names is not a table of profiles, each a name, \
         `{bin}` standing for the binary's, such as dev = \"{bin}-dev\""
            .to_string()
    };
    let table = value.as_object().ok_or_else(bad)?;
    let mut out = BTreeMap::new();
    for (profile, name) in table {
        let name = name.as_str().filter(|n| !n.is_empty()).ok_or_else(bad)?;
        out.insert(profile.clone(), name.to_string());
    }
    Ok(out)
}

/// A setting that is `true` or `false`, absent being false, and
/// anything else refused naming `key`.
fn flag(value: &serde_json::Value, key: &str) -> Result<bool, String> {
    match value {
        serde_json::Value::Null => Ok(false),
        serde_json::Value::Bool(b) => Ok(*b),
        _ => Err(format!(
            "[workspace.metadata.xtask] {key} is not true or false"
        )),
    }
}

/// The workspace's own tasks, `[workspace.metadata.xtask.tasks]`, a
/// table of names, each a list of commands. Absent is none.
fn tasks(value: &serde_json::Value) -> Result<BTreeMap<String, Vec<Vec<String>>>, String> {
    if value.is_null() {
        return Ok(BTreeMap::new());
    }
    let table = value.as_object().ok_or(
        "[workspace.metadata.xtask] tasks is not a table of tasks, each a name and its list of \
         commands, such as docs = [[\"cargo\", \"doc\"]]",
    )?;
    let mut out = BTreeMap::new();
    for (name, value) in table {
        let key = format!("tasks.{name}");
        let Some(lists) = commands(value, &key)? else {
            return Err(format!("[workspace.metadata.xtask] {key} is empty"));
        };
        out.insert(name.clone(), lists);
    }
    Ok(out)
}

/// A list of commands in the settings, `key` naming it in an error:
/// absent is `None`, and anything but a non-empty array of non-empty
/// arrays of strings is refused.
fn commands(value: &serde_json::Value, key: &str) -> Result<Option<Vec<Vec<String>>>, String> {
    if value.is_null() {
        return Ok(None);
    }
    let bad = || {
        format!(
            "[workspace.metadata.xtask] {key} is not a list of commands, each an array of words, \
             such as [[\"cargo\", \"test\"]]"
        )
    };
    let lists = value.as_array().filter(|l| !l.is_empty()).ok_or_else(bad)?;
    lists
        .iter()
        .map(|words| {
            let words = words.as_array().filter(|w| !w.is_empty()).ok_or_else(bad)?;
            words
                .iter()
                .map(|w| w.as_str().map(str::to_string).ok_or_else(bad))
                .collect()
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A package of a test workspace: its name, its bin targets, its
    /// `default-run`, and whether it is the root package.
    type Package<'a> = (&'a str, &'a [&'a str], Option<&'a str>, bool);

    /// `cargo metadata`'s JSON for a workspace at `/w` of `packages`,
    /// each a name, its bin targets, its `default-run`, and whether
    /// it is the root package, every one a default member.
    fn meta(packages: &[Package], xtask: serde_json::Value) -> serde_json::Value {
        let packages: Vec<_> = packages
            .iter()
            .map(|(name, bins, default_run, root)| {
                let manifest = match root {
                    true => "/w/Cargo.toml".to_string(),
                    false => format!("/w/{name}/Cargo.toml"),
                };
                let mut targets: Vec<_> = bins
                    .iter()
                    .map(|b| json!({"name": b, "kind": ["bin"]}))
                    .collect();
                targets.push(json!({"name": name, "kind": ["lib"]}));
                json!({
                    "name": name,
                    "id": format!("id-{name}"),
                    "manifest_path": manifest,
                    "default_run": default_run,
                    "targets": targets,
                })
            })
            .collect();
        let defaults: Vec<_> = packages_defaults(&packages);
        json!({
            "target_directory": "/w/target",
            "workspace_root": "/w",
            "workspace_default_members": defaults,
            "packages": packages,
            "metadata": {"xtask": xtask},
        })
    }

    /// Every package a default member, as a workspace with no
    /// `default-members` has it.
    fn packages_defaults(packages: &[serde_json::Value]) -> Vec<serde_json::Value> {
        packages.iter().map(|p| p["id"].clone()).collect()
    }

    fn names(ws: &Workspace) -> Vec<&str> {
        ws.bins.iter().map(|b| b.name.as_str()).collect()
    }

    /// The binaries are the members' bin targets, xtask's left out, and
    /// the default follows `--bin`, `default-bin`, `default-run`, then
    /// the one binary.
    #[test]
    fn the_default_binary_is_declared_or_the_only_one() {
        let one = Workspace::from_metadata(
            &meta(
                &[
                    ("app", &["app"], None, true),
                    ("xtask", &["xtask"], None, false),
                ],
                json!(null),
            ),
            "xtask",
        )
        .unwrap();
        assert_eq!(names(&one), ["app"]);
        assert_eq!(one.bin(None).unwrap().name, "app");
        assert_eq!(
            one.binary("dev", one.bin(None).unwrap()),
            PathBuf::from(format!(
                "/w/target/debug/app{}",
                std::env::consts::EXE_SUFFIX
            ))
        );

        let two = |xtask: serde_json::Value, default_run: Option<&str>| {
            Workspace::from_metadata(
                &meta(
                    &[
                        ("root", &[], default_run, true),
                        ("a", &["a"], None, false),
                        ("b", &["b", "b2"], None, false),
                        ("xtask", &["xtask"], None, false),
                    ],
                    xtask,
                ),
                "xtask",
            )
            .unwrap()
        };
        let none = two(json!(null), None);
        assert_eq!(names(&none), ["a", "b", "b2"]);
        let e = none.bin(None).unwrap_err();
        assert!(
            e.contains("`a`, `b`, `b2`") && e.contains("--bin NAME"),
            "{e}"
        );
        assert_eq!(none.bin(Some("b2")).unwrap().name, "b2");
        let e = none.bin(Some("xtask")).unwrap_err();
        assert!(e.contains("not a binary of the workspace"), "{e}");
        assert_eq!(
            two(json!({"default-bin": "b"}), None)
                .bin(None)
                .unwrap()
                .name,
            "b"
        );
        assert_eq!(two(json!(null), Some("a")).bin(None).unwrap().name, "a");
        assert_eq!(
            two(json!({"default-bin": "b"}), Some("a"))
                .bin(None)
                .unwrap()
                .name,
            "b",
            "default-bin outranks default-run"
        );
        let e = two(json!({"default-bin": "c"}), None)
            .bin(None)
            .unwrap_err();
        assert!(e.contains("default-bin names `c`"), "{e}");
    }

    /// The validation is the workspace's when given, else the defaults,
    /// and a malformed list is refused naming its key.
    /// The compiled-in defaults parse, each level's list as it was a
    /// constant, and the same text in a workspace's `Cargo.toml` gives
    /// the same lists, so a level copied from the file runs as it did.
    #[test]
    fn the_defaults_file_holds_each_levels_list() {
        assert_eq!(
            default_validation(Level::Smoke),
            [["cargo", "test", "--test", "smoke"]]
        );
        assert_eq!(
            default_validation(Level::Fast),
            [["cargo", "test", "--bins"]]
        );
        assert_eq!(
            default_validation(Level::Full),
            [
                vec!["cargo", "fmt"],
                vec!["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
                vec!["cargo", "test", "--", "--include-ignored"],
            ]
        );
    }

    /// A defaults file missing a level, or giving one that is no list
    /// of commands, is refused naming the key.
    #[test]
    fn a_defaults_file_without_a_level_is_refused() {
        let missing = "[workspace.metadata.xtask]\nvalidate-fast = [[\"cargo\", \"test\"]]\n";
        let e = parse_defaults(missing).unwrap_err();
        assert!(e.contains("validate-smoke"), "{e}");
        let bad = "[workspace.metadata.xtask]\nvalidate-smoke = []\nvalidate-fast = [[\"a\"]]\n\
                   validate-full = [[\"a\"]]\n";
        let e = parse_defaults(bad).unwrap_err();
        assert!(
            e.contains("validate-smoke is not a list of commands"),
            "{e}"
        );
    }

    #[test]
    fn the_validation_is_the_workspaces_or_the_defaults() {
        let ws = |xtask| {
            Workspace::from_metadata(&meta(&[("app", &["app"], None, true)], xtask), "xtask")
        };
        let plain = ws(json!(null)).unwrap();
        assert!(plain.validation(Level::Smoke).is_empty());
        assert!(plain.validation_set().is_empty());
        assert_eq!(plain.validation(Level::Full).len(), 3);
        assert_eq!(
            plain.validation(Level::Full)[2],
            ["cargo", "test", "--", "--include-ignored"]
        );
        assert_eq!(plain.validation(Level::Fast), [["cargo", "test", "--bins"]]);
        let given = ws(json!({"validate-full": [["cargo", "test"]]})).unwrap();
        assert_eq!(given.validation(Level::Full), [["cargo", "test"]]);
        assert_eq!(given.validation(Level::Fast), [["cargo", "test", "--bins"]]);
        assert_eq!(given.validation_set(), ["validate-full"]);
        let smoke = ws(json!({"validate-smoke": [["cargo", "test", "--test", "smoke"]]})).unwrap();
        assert_eq!(
            smoke.validation(Level::Smoke),
            [["cargo", "test", "--test", "smoke"]]
        );
        assert_eq!(
            smoke.validation(Level::Fast),
            [
                vec!["cargo", "test", "--test", "smoke"],
                vec!["cargo", "test", "--bins"]
            ],
            "the fast level runs the smoke's list first"
        );
        for key in ["validate-fast", "validate-smoke", "validate-full"] {
            for bad in [json!([]), json!([[]]), json!(["cargo test"]), json!([[1]])] {
                let e = ws(json!({ key: bad })).unwrap_err();
                assert!(
                    e.contains(&format!("{key} is not a list of commands")),
                    "{e}"
                );
            }
        }
    }

    /// A key read before the levels is refused, naming its new one.
    #[test]
    fn a_retired_key_names_its_new_one() {
        let ws = |xtask| {
            Workspace::from_metadata(&meta(&[("app", &["app"], None, true)], xtask), "xtask")
        };
        let e = ws(json!({"validate": [["cargo", "test"]]})).unwrap_err();
        assert!(
            e.contains("validate is retired: it is validate-full now"),
            "{e}"
        );
        let e = ws(json!({"profiles": {"closing": ["release"]}})).unwrap_err();
        assert!(
            e.contains("profiles is retired: the profile is the command's"),
            "{e}"
        );
    }

    /// With no list given, the smoke runs the test target `smoke` when a
    /// member has one, and nothing when none does.
    #[test]
    fn the_default_smoke_is_the_smoke_test_target() {
        let mut meta = meta(&[("app", &["app"], None, true)], json!(null));
        assert!(
            Workspace::from_metadata(&meta, "xtask")
                .unwrap()
                .validation(Level::Smoke)
                .is_empty()
        );
        meta["packages"][0]["targets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": "smoke", "kind": ["test"]}));
        let ws = Workspace::from_metadata(&meta, "xtask").unwrap();
        assert_eq!(
            ws.validation(Level::Smoke),
            [["cargo", "test", "--test", "smoke"]]
        );
        assert_eq!(ws.validation(Level::Fast).len(), 2);
    }

    /// The installed names are read by profile, none when absent, and
    /// a malformed table is refused.
    #[test]
    fn the_installed_names_are_the_workspaces() {
        let ws = |xtask| {
            Workspace::from_metadata(&meta(&[("app", &["app"], None, true)], xtask), "xtask")
        };
        assert!(ws(json!(null)).unwrap().install_names.is_empty());
        let given = ws(json!({"install-names": {"dev": "{bin}-next"}})).unwrap();
        assert_eq!(given.install_names["dev"], "{bin}-next");
        for bad in [json!(["dev"]), json!({"dev": ""}), json!({"dev": 1})] {
            let e = ws(json!({ "install-names": bad })).unwrap_err();
            assert!(
                e.contains("install-names is not a table of profiles"),
                "{e}"
            );
        }
    }

    /// The version check is off unless the workspace turns it on, and
    /// anything but a boolean is refused.
    #[test]
    fn the_version_check_is_the_workspaces_to_turn_on() {
        let ws = |xtask| {
            Workspace::from_metadata(&meta(&[("app", &["app"], None, true)], xtask), "xtask")
        };
        assert!(!ws(json!(null)).unwrap().version_check);
        assert!(ws(json!({"version-check": true})).unwrap().version_check);
        let e = ws(json!({"version-check": "true"})).unwrap_err();
        assert!(e.contains("version-check is not true or false"), "{e}");
    }

    /// The workspace's own tasks are read by name, none when absent,
    /// and a malformed one is refused naming it.
    #[test]
    fn the_workspaces_tasks_are_its_commands_by_name() {
        let ws = |xtask| {
            Workspace::from_metadata(&meta(&[("app", &["app"], None, true)], xtask), "xtask")
        };
        assert!(ws(json!(null)).unwrap().tasks.is_empty());
        let given = ws(json!({"tasks": {"docs": [["cargo", "doc", "--no-deps"]]}})).unwrap();
        assert_eq!(given.tasks["docs"], [["cargo", "doc", "--no-deps"]]);
        let e = ws(json!({"tasks": {"docs": "cargo doc"}})).unwrap_err();
        assert!(e.contains("tasks.docs is not a list of commands"), "{e}");
        let e = ws(json!({"tasks": [["cargo", "doc"]]})).unwrap_err();
        assert!(e.contains("tasks is not a table of tasks"), "{e}");
    }

    /// The members at a version are those whose version it is, xtask's
    /// among them when it is.
    #[test]
    fn the_members_at_a_version_are_named() {
        let package = |name: &str, version: &str| {
            json!({
                "name": name,
                "version": version,
                "manifest_path": format!("/w/{name}/Cargo.toml"),
                "targets": [],
            })
        };
        let meta = json!({
            "target_directory": "/w/target",
            "workspace_root": "/w",
            "packages": [
                package("app", "0.2.0-1"),
                package("lib", "0.2.0-1"),
                package("xtask", "0.1.0"),
            ],
        });
        let ws = Workspace::from_metadata(&meta, "xtask").unwrap();
        assert_eq!(ws.at_version("0.2.0-1"), ["app", "lib"]);
        assert_eq!(ws.at_version("0.1.0"), ["xtask"]);
        assert!(ws.at_version("9.9.9").is_empty());
    }
}
