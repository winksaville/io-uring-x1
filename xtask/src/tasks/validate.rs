//! `cargo xtask validate <level> [--release | --profile NAME]`: check
//! the source at a level, smoke, fast, or full, in a profile, `dev` by
//! default, stopping at the first failure, then record the binary it
//! passed on, and `validate list` to print each level's commands as they
//! will run.
//!
//! - A level runs the workspace's `validate-<level>` list, else the
//!   defaults in [`crate::workspace`]: the test target `smoke` for the
//!   smoke, `cargo test --bins` for the fast level, which runs the
//!   smoke's list first, and `cargo fmt`, `cargo clippy --all-targets --
//!   -D warnings`, and `cargo test -- --include-ignored` for the full
//!   level. A closing runs `full`, then `full --release`.
//! - A cargo command that builds is given the profile, and a command
//!   that builds nothing, or names its own profile, runs as given.
//! - The commands run with the build's provenance, as `build`'s do, so
//!   the test build compiles with the commit and state the build that
//!   follows it has, which then reuses it rather than recompiling.
//! - Where the workspace sets `version-check`, the full validation first
//!   checks that a change to `xtask/` since the landed `trunk()` raised
//!   xtask's own version ([`crate::own_version`]).
//! - A pass builds the profile, as `build` does, a build the tests
//!   already made reused, and keeps each default member's binary with
//!   its hash ([`crate::record`]), the file `install` then copies.

use std::path::Path;
use std::process::ExitCode;

use super::build::build_args;
use crate::own_version;
use crate::provenance::Provenance;
use crate::record;
use clap_complete::ArgValueCandidates;

use crate::util::{cargo_at, command_at, profile_candidates, profile_of, root, status};
use crate::workspace::{LEVELS, Level, Workspace};

/// The task's arguments: the level to run, or `list`, and the profile,
/// options of `validate` itself, so its help lists them, and global, so
/// they follow the level too.
#[derive(clap::Args, Debug)]
#[command(
    about = "Run a validation level: smoke, fast, or full",
    help_template = "{about-with-newline}Defaults: xtask/defaults.toml. Your own: ./Cargo.toml, \
                     see xtask/README.md.\n\n{usage-heading} {usage}\n\n{all-args}{after-help}",
    arg_required_else_help = true
)]
pub struct Args {
    #[command(subcommand)]
    pub what: What,

    /// Shorthand for `--profile release`
    #[arg(long, global = true, conflicts_with = "profile")]
    pub release: bool,

    /// A Cargo profile by name: `dev`, `release`, or one Cargo.toml declares
    #[arg(
        long,
        global = true,
        value_name = "PROFILE",
        default_value = "dev",
        add = ArgValueCandidates::new(profile_candidates)
    )]
    pub profile: String,
}

impl Args {
    /// The profile the flags name, `dev` by default.
    pub fn profile(&self) -> String {
        profile_of(self.release, Some(&self.profile), "dev")
    }
}

/// What `validate` does: run a level, or list them.
#[derive(clap::Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// The quickest, at the end of a run of edits: the few tests that start the binary
    Smoke,
    /// Before a diff is read: the smoke, then the unit tests
    Fast,
    /// After a commit, and with --release before a release: fmt, clippy, and every test
    Full,
    /// Print each level's commands as they will run in the profile, running nothing
    List,
}

impl What {
    /// The level named, `None` for `list`.
    pub fn level(self) -> Option<Level> {
        match self {
            What::Smoke => Some(Level::Smoke),
            What::Fast => Some(Level::Fast),
            What::Full => Some(Level::Full),
            What::List => None,
        }
    }
}

/// The cargo subcommands that build, and so take `--profile`.
const BUILDING: &[&str] = &[
    "build", "b", "check", "c", "clippy", "test", "t", "bench", "run", "r", "doc", "d", "rustc",
    "rustdoc",
];

/// `words` in `profile`, `--profile` after the cargo subcommand, when
/// it is a cargo command that builds and names no profile of its own,
/// else `None`, the command running once.
pub fn in_profile(words: &[String], profile: &str) -> Option<Vec<String>> {
    if words.first().map(String::as_str) != Some("cargo") {
        return None;
    }
    let sub = words
        .iter()
        .skip(1)
        .position(|w| !w.starts_with('-') && !w.starts_with('+'))?
        + 1;
    let own = words[sub..]
        .iter()
        .take_while(|w| *w != "--")
        .any(|w| w == "--release" || w == "--profile" || w.starts_with("--profile="));
    if !BUILDING.contains(&words[sub].as_str()) || own {
        return None;
    }
    let mut out = words[..=sub].to_vec();
    out.extend(["--profile".to_string(), profile.to_string()]);
    out.extend_from_slice(&words[sub + 1..]);
    Some(out)
}

/// The commands `level` runs in `profile`, in order, as they will run:
/// a cargo command that builds given the profile, any other as given.
pub fn plan(ws: &Workspace, level: Level, profile: &str) -> Vec<Vec<String>> {
    ws.validation(level)
        .iter()
        .map(|words| in_profile(words, profile).unwrap_or_else(|| words.clone()))
        .collect()
}

/// Run the level's commands in its profile, stopping at the first
/// failure, then record the binaries it passed on, or for `list` print
/// them.
pub fn run(args: &Args) -> Result<ExitCode, String> {
    let root = root();
    let ws = Workspace::read(&root)?;
    let profile = args.profile();
    let Some(level) = args.what.level() else {
        print!("{}", listing(&ws, &root.join("Cargo.toml"), &profile));
        return Ok(ExitCode::SUCCESS);
    };
    let commands = plan(&ws, level, &profile);
    let provenance = Provenance::read(&root);
    if ws.version_check && level == Level::Full {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let rel = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or("xtask's own directory has no name")?;
        let said = own_version::check(&root, &rel)?;
        eprintln!("validate: {said}");
    }
    for (i, words) in commands.iter().enumerate() {
        let what = format!("`{}`", words.join(" "));
        eprintln!("validate: {what}");
        let cmd = command_at(&root, provenance.as_ref(), words);
        status(cmd, &what).map_err(|e| {
            format!(
                "{e}, command {} of {} ({} in {profile})",
                i + 1,
                commands.len(),
                level.name()
            )
        })?;
    }
    record_profile(&root, &ws, provenance.as_ref(), level, &profile)?;
    println!(
        "validate: {} command(s) passed ({} in {profile})",
        commands.len(),
        level.name()
    );
    Ok(ExitCode::SUCCESS)
}

/// The text `validate list` prints: which list keys the manifest sets,
/// then each level's commands as they will run in `profile`, the build
/// that keeps its binary last.
pub fn listing(ws: &Workspace, manifest: &Path, profile: &str) -> String {
    let set = ws.validation_set();
    let mut out = format!(
        "{} [workspace.metadata.xtask] sets {}\n",
        manifest.display(),
        match set.is_empty() {
            true => "none of the validation's lists, so every level is xtask/defaults.toml's"
                .to_string(),
            false => format!("{}, the rest xtask/defaults.toml's", set.join(", ")),
        }
    );
    out.push_str(&format!(
        "Each level as it runs in {profile}, the profile --release or --profile PROFILE names, \
         dev by default.\n"
    ));
    let first = ws.bins.iter().find(|b| b.default_member);
    for level in LEVELS {
        out.push_str(&format!(
            "\n{}: cargo xtask validate {}\n",
            level.name(),
            level.name()
        ));
        for words in plan(ws, level, profile) {
            out.push_str(&format!("  {}\n", words.join(" ")));
        }
        if let Some(bin) = first {
            out.push_str(&format!(
                "  cargo {}, keeping its binary\n",
                build_args(profile, bin).join(" ")
            ));
        }
    }
    out
}

/// Build `profile`, as `build` does, and record each default member's
/// binary the build left, by its hash.
fn record_profile(
    root: &Path,
    ws: &Workspace,
    provenance: Option<&Provenance>,
    level: Level,
    profile: &str,
) -> Result<(), String> {
    let bins: Vec<_> = ws.bins.iter().filter(|b| b.default_member).collect();
    let Some(first) = bins.first() else {
        return Ok(());
    };
    let words = build_args(profile, first);
    let mut cmd = cargo_at(root, provenance);
    cmd.args(&words);
    let what = format!("`cargo {}`", words.join(" "));
    eprintln!("validate: {what}");
    status(cmd, &what).map_err(|e| format!("{e}, building to record"))?;
    for bin in bins {
        let path = ws.binary(profile, bin);
        let hash = record::record(
            &ws.target_dir,
            &bin.name,
            &path,
            profile,
            level.name(),
            provenance,
        )?;
        eprintln!(
            "validate: kept {} ({profile}) {hash}",
            record::kept(&ws.target_dir, &bin.name, profile).display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| s.to_string()).collect()
    }

    /// A cargo command that builds is given the profile after its
    /// subcommand, and one that builds nothing, names its own profile,
    /// or is not cargo's, is not.
    #[test]
    fn a_building_command_takes_the_profile() {
        assert_eq!(
            in_profile(
                &words(&["cargo", "test", "--", "--include-ignored"]),
                "release"
            ),
            Some(words(&[
                "cargo",
                "test",
                "--profile",
                "release",
                "--",
                "--include-ignored"
            ]))
        );
        assert_eq!(
            in_profile(
                &words(&["cargo", "+nightly", "-q", "clippy", "--all-targets"]),
                "dev"
            ),
            Some(words(&[
                "cargo",
                "+nightly",
                "-q",
                "clippy",
                "--profile",
                "dev",
                "--all-targets"
            ]))
        );
        assert_eq!(in_profile(&words(&["cargo", "fmt"]), "dev"), None);
        assert_eq!(
            in_profile(&words(&["cargo", "test", "--release"]), "dev"),
            None
        );
        assert_eq!(
            in_profile(&words(&["cargo", "test", "--profile=soak"]), "dev"),
            None
        );
        assert_eq!(
            in_profile(&words(&["cargo", "run", "--", "--release"]), "dev"),
            Some(words(&[
                "cargo",
                "run",
                "--profile",
                "dev",
                "--",
                "--release"
            ])),
            "a word after `--` is the program's"
        );
        assert_eq!(in_profile(&words(&["make", "test"]), "dev"), None);
        assert_eq!(in_profile(&words(&["cargo"]), "dev"), None);
    }

    /// A workspace at `/w` of one binary, `xtask` its settings.
    fn ws(xtask: serde_json::Value) -> Workspace {
        let meta = serde_json::json!({
            "target_directory": "/w/target",
            "workspace_root": "/w",
            "workspace_default_members": ["id-app"],
            "packages": [{
                "name": "app",
                "id": "id-app",
                "manifest_path": "/w/Cargo.toml",
                "targets": [{"name": "app", "kind": ["bin"]}],
            }],
            "metadata": {"xtask": xtask},
        });
        Workspace::from_metadata(&meta, "xtask").unwrap()
    }

    /// With no settings the listing says so, and each level's commands
    /// are enumerated as they run in dev, the build last.
    #[test]
    fn the_listing_enumerates_each_levels_commands() {
        let out = listing(
            &ws(serde_json::Value::Null),
            Path::new("/w/Cargo.toml"),
            "dev",
        );
        assert!(
            out.starts_with(
                "/w/Cargo.toml [workspace.metadata.xtask] sets none of the validation's lists, \
                 so every level is xtask/defaults.toml's\n"
            ),
            "{out}"
        );
        assert!(out.contains("Each level as it runs in dev"), "{out}");
        assert!(
            out.contains(
                "\nsmoke: cargo xtask validate smoke\n  cargo build --profile dev --locked, \
                 keeping its binary\n"
            ),
            "no smoke test, the build alone: {out}"
        );
        assert!(
            out.contains("\nfast: cargo xtask validate fast\n  cargo test --profile dev --bins\n"),
            "{out}"
        );
        assert!(
            out.contains(
                "\nfull: cargo xtask validate full\n  cargo fmt\n  \
                 cargo clippy --profile dev --all-targets -- -D warnings\n  \
                 cargo test --profile dev -- --include-ignored\n  \
                 cargo build --profile dev --locked, keeping its binary\n"
            ),
            "{out}"
        );
        assert!(!out.contains("release:"), "{out}");
    }

    /// What the manifest sets is named at the top, and the levels run it.
    #[test]
    fn the_listing_names_what_the_manifest_sets() {
        let out = listing(
            &ws(serde_json::json!({"validate-full": [["cargo", "test"]]})),
            Path::new("/w/Cargo.toml"),
            "dev",
        );
        assert!(
            out.contains("sets validate-full, the rest xtask/defaults.toml's\n"),
            "{out}"
        );
        assert!(
            out.contains("\nfull: cargo xtask validate full\n  cargo test --profile dev\n"),
            "{out}"
        );
    }

    /// A level's plan gives each building command the profile, and runs
    /// the rest as given.
    #[test]
    fn a_levels_plan_is_in_its_profile() {
        let plan = plan(&ws(serde_json::Value::Null), Level::Full, "release");
        assert_eq!(
            plan,
            [
                words(&["cargo", "fmt"]),
                words(&[
                    "cargo",
                    "clippy",
                    "--profile",
                    "release",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings"
                ]),
                words(&[
                    "cargo",
                    "test",
                    "--profile",
                    "release",
                    "--",
                    "--include-ignored"
                ]),
            ]
        );
    }
}
