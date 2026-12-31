//! Kind `gate` (`src/gate:T19`): one job `<id>:gate:<system>` per system,
//! full history, the row's command. With a cache, the command runs
//! through `cachix.sh`, which pushes only where the pipeline may
//! (`src/kind:V14`).

use crate::cache::{self, Branches};
use crate::core::yaml::Text;
use crate::kind::{
    Depth, GATE, KEEP, Kind, KindError, KindSpec, NixJob, Row, Secret, Tables,
    change_rules, nix_job, runnable,
};
use crate::pipeline::{Job, Stage};
use crate::script::Script;
use crate::system::System;

/// The gate run when the row gives no `command` (pipelith's default).
const COMMAND: &str = "nix develop --command hk check --all --check";

const WHY: &str = "The hk gate on this system. Full history: tdd-order \
    reads the push\nrange, and a semver step compares with the last \
    release tag.";

/// The kind `gate`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Gate;

impl Kind for Gate {
    fn spec(&self) -> &'static KindSpec {
        &GATE
    }

    fn secrets(&self, row: &Row) -> Vec<Secret> {
        cache::secrets(row.cache.as_ref())
    }

    fn scripts(&self, row: &Row) -> Vec<Script> {
        cache::scripts(row.cache.as_ref(), false)
    }

    fn jobs(&self, row: &Row, tables: &Tables) -> Result<Vec<Job>, KindError> {
        let clean = clean_flags(row)?;
        let job = |&system: &System| {
            let script = vec![command(row, system)];
            let spec = NixJob {
                name: format!("gate:{}", system.name()),
                stage: Stage::Gate,
                system,
                depth: Depth::Full,
                rules: change_rules(),
                script,
                why: Some(WHY),
            };
            Ok(kept(nix_job(row, tables, spec)?, clean.as_ref()))
        };
        runnable(row, tables)?.iter().map(job).collect()
    }
}

/// The row's command, pushing to the row's cache on any ref when it may
/// (`src/cache:V82`); an https push copies the system's dev shell inputs,
/// everything `nix develop` needs, first.
fn command(row: &Row, system: System) -> Text {
    let command = row.args.get("command").unwrap_or(COMMAND);
    let shell =
        format!(".#devShells.{}.default.inputDerivation", system.name());
    Text::lit(&row.cache.as_ref().map_or_else(
        || command.to_owned(),
        |c| cache::push_line(c, Branches::Any, command, &shell),
    ))
}

/// `job` with `GIT_CLEAN_FLAGS` set to `flags`, if the row keeps paths.
fn kept(mut job: Job, flags: Option<&Text>) -> Job {
    if let Some(flags) = flags {
        job.variables.push(("GIT_CLEAN_FLAGS", flags.clone()));
    }
    job
}

/// `GIT_CLEAN_FLAGS` for the row's `keep` paths, if it gives any
/// (`src/gate:V88`): the runner's default `-ffdx` and one `-e` per path,
/// so a persistent checkout keeps them between jobs.
fn clean_flags(row: &Row) -> Result<Option<Text>, KindError> {
    let Some(keep) = row.args.get(KEEP.key) else {
        return Ok(None);
    };
    let mut flags = String::from("-ffdx");
    for path in keep.split(';') {
        if let Some((why, fix)) = refusal(path) {
            let what = format!("keep path `{path}` {why}");
            return Err(KindError::row(row.args.line(), what, fix));
        }
        flags.push_str(" -e ");
        flags.push_str(path);
    }
    Ok(Some(Text::lit(&flags)))
}

/// A check a kept path must pass: the fault, why it fails, the fix.
type Refusal = (fn(&str) -> bool, &'static str, &'static str);

/// What a kept path may not be (`.:B5`): it must stay inside the
/// checkout, and `git clean` reads each `-e` value as a gitignore
/// pattern, not a path, so only a plain relative path, segments of
/// letters, digits, `.`, `_` and `-`, matches itself and is kept. Those
/// chars also keep it one word in the quoted, whitespace-split flags.
const REFUSALS: [Refusal; 5] = [
    (
        str::is_empty,
        "is empty",
        "write `keep=<path>`, paths split by `;`, e.g. \
         `keep=target;vendor/bundle`",
    ),
    (
        |p| p.starts_with('/'),
        "is absolute",
        "write it relative to the checkout, e.g. `keep=target`",
    ),
    (
        |p| p.split('/').any(|part| part == ".."),
        "leaves the checkout",
        "drop `..`; keep only paths inside the checkout",
    ),
    (
        |p| p.split('/').any(|part| part.is_empty() || part == "."),
        "is not plain: `git clean` reads it as a pattern that keeps nothing",
        "name each directory once, with no `.` and no doubled or \
         trailing `/`: write `target`, not `./target`",
    ),
    (
        |p| p.contains(|c| !plain(c)),
        "has a char other than a letter, digit, `.`, `_`, `-` or `/`, \
         which `git clean` reads as a pattern or the runner splits on",
        "keep a parent directory whose path has none: `out`, not `out[1]`",
    ),
];

/// A char a kept path may hold: one `git clean` matches literally.
const fn plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')
}

/// Why `path` cannot be kept, and the fix (`src/gate:V88`).
fn refusal(path: &str) -> Option<(&'static str, &'static str)> {
    REFUSALS
        .iter()
        .find(|(fails, _, _)| fails(path))
        .map(|&(_, why, fix)| (why, fix))
}
#[cfg(test)]
mod tests;
