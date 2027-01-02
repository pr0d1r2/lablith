//! The hardened nix job every kind builds on (`src/kind:V11` to
//! `src/kind:V14`, `src/kind:V57`): the pinned nix image with flakes on,
//! the row's cache as a substituter, the system's runner tags, the row's
//! timeout and a per-kind clone depth. Its first command checks that
//! the runner's nix system is the job's (`src/kind:V77`), and generated
//! jobs are guarded against a fork's merge request (`src/kind/rules:V76`).

use super::contract::Tables;
use super::error::KindError;
use super::row::Row;
use crate::core::cache::BinaryCache;
use crate::core::yaml::{Comment, Text};
use crate::pipeline::{Job, Rule, Stage};
use crate::script::Script;
use crate::system::System;

/// The image every job runs in.
pub(crate) const NIX_IMAGE: &str = "nixos/nix";

/// The nix settings every job needs: flakes, which the image leaves off.
const FLAKES: &str = "experimental-features = nix-command flakes\n";

/// `GIT_DEPTH` per kind (`src/kind:V53`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Depth {
    /// Full history: tdd-order reads the push range, a semver step the
    /// last tag, and a bump branch is pushed from it.
    Full,
    /// One commit: a build needs only the tree.
    Shallow,
}

/// What a kind decides about one job; the rest comes from the row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NixJob<'a> {
    /// The name after `<id>:`, e.g. `gate:x86_64-linux`.
    pub(crate) name: String,
    /// The stage.
    pub(crate) stage: Stage,
    /// The system whose runner tags the job carries.
    pub(crate) system: System,
    /// The clone depth.
    pub(crate) depth: Depth,
    /// When the job runs.
    pub(crate) rules: Vec<Rule>,
    /// The commands, one per line.
    pub(crate) script: Vec<Text>,
    /// The comment above the job.
    pub(crate) why: Option<&'a str>,
}

impl NixJob<'_> {
    /// A job named `name` on `stage` running `script`: on x86_64-linux,
    /// shallow, never on a schedule, with no comment. Kinds override the
    /// rest with struct update syntax.
    pub(crate) fn on(name: String, stage: Stage, script: Vec<Text>) -> Self {
        Self {
            name,
            stage,
            system: System::X86_64Linux,
            depth: Depth::Shallow,
            rules: super::rules::change_rules(),
            script,
            why: None,
        }
    }
}

/// The row's systems this forge runs: those `## runners` skips are left
/// out, and a row left with none is refused (`src/system:V72`).
pub(crate) fn runnable(
    row: &Row,
    tables: &Tables,
) -> Result<Vec<System>, KindError> {
    let runner = row.args.get("runner");
    let systems: Vec<System> = row
        .systems
        .iter()
        .copied()
        .filter(|&s| runnable_system(s, runner, tables))
        .collect();
    if systems.is_empty() {
        let what = format!("every system of row `{}` is skipped", row.id);
        let fix = "give one of its systems runner tags in `## runners`";
        return Err(KindError::row(row.line, what, fix));
    }
    Ok(systems)
}

fn runnable_system(
    system: System,
    runner: Option<&str>,
    tables: &Tables,
) -> bool {
    !tables.runners.skips(system)
        || runner.is_some_and(|name| tables.runners.covers_named(system, name))
}

/// The job: `<id>:<name>`, interruptible unless it is a bump
/// (`src/kind:V12`), which instead takes the row's resource group.
#[allow(clippy::too_many_lines)]
pub(crate) fn nix_job(
    row: &Row,
    tables: &Tables,
    spec: NixJob<'_>,
) -> Result<Job, KindError> {
    let bump = spec.stage == Stage::Bump;
    Ok(Job {
        name: format!("{}:{}", row.id, spec.name),
        comment: spec.why.map(Comment::new),
        stage: spec.stage,
        image: tables.pins.image(NIX_IMAGE)?,
        tags: tables
            .runners
            .tags(spec.system, row.args.get("runner"))?
            .to_vec(),
        timeout: row.args.timeout()?,
        interruptible: !bump,
        resource_group: bump.then(|| format!("lablith-{}", row.id)),
        needs: Vec::new(),
        rules: guarded(spec.rules),
        variables: variables(spec.depth, row.cache.as_ref()),
        script: checked(spec.system, read(row.cache.as_ref(), spec.script)),
    })
}

/// `script` after `runner-system.sh <system>` (`src/kind:V77`).
fn checked(system: System, script: Vec<Text>) -> Vec<Text> {
    let path = Script::RunnerSystem.path();
    let check = Text::lit(&format!("bash {path} {}", system.name()));
    std::iter::once(check).chain(script).collect()
}

/// `script` after the line that reads a secret cache setting, if the
/// row's cache has one (`src/cache/read:V81`).
fn read(cache: Option<&BinaryCache>, script: Vec<Text>) -> Vec<Text> {
    let line = crate::cache::read_line(cache).map(|l| Text::lit(&l));
    line.into_iter().chain(script).collect()
}

/// `rules` behind the fork guard (`src/kind/rules:V76`). The guard is part of the
/// fork's CI configuration, which a parent-project pipeline for a fork merge
/// request loads from the fork's branch. A fork can remove it, so the guard
/// does not prevent fork code from running on parent runners.
fn guarded(rules: Vec<Rule>) -> Vec<Rule> {
    std::iter::once(super::rules::never_from_fork())
        .chain(rules)
        .collect()
}

/// `GIT_DEPTH` and `NIX_CONFIG`.
fn variables(
    depth: Depth,
    cache: Option<&BinaryCache>,
) -> Vec<(&'static str, Text)> {
    let depth = match depth {
        Depth::Full => "0",
        Depth::Shallow => "1",
    };
    let config = crate::cache::nix_config(cache);
    vec![
        ("GIT_DEPTH", Text::lit(depth)),
        ("NIX_CONFIG", Text::lit(&format!("{FLAKES}{config}"))),
    ]
}

#[cfg(test)]
mod tests;
