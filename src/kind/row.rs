//! A `## workflows` row checked for its kind by pipelith's
//! `Row::check_with` (systems, cache, args, timeout and row rules;
//! `src/registry:V28`) against the file's `## caches` rows. A kind builds
//! only from a checked row. A `-` row keeps only the systems the runner
//! table covers (`src/system:V75`).

use std::ops::Deref;

use super::contract::Kind;
use super::error::KindError;
use crate::core::cache::{BinaryCache, Caches};
use crate::core::kind::{
    ArgDefault, ArgSpec, Checked, Extras, GATE, KindSpec, Row as Base,
};
use crate::registry::WorkflowRow;
use crate::system::RunnerTable;

/// The GitLab-only `gate` arg `keep` (`src/gate:V88`): paths `git clean`
/// spares between jobs on a runner whose checkout persists.
pub(crate) const KEEP: ArgSpec = ArgSpec {
    key: "keep",
    required: false,
    default: ArgDefault::None,
};

/// The GitLab-only named runner selector.
pub(crate) const RUNNER: ArgSpec = ArgSpec {
    key: "runner",
    required: false,
    default: ArgDefault::None,
};

/// The kinds and arg keys only lablith knows: `keep` alone, which
/// `portable` names so a release drops it (`.:V4`, `src/check:V21`).
pub(crate) const EXTRAS: Extras<'static> = Extras {
    kinds: &[],
    keys: &[KEEP, RUNNER],
};

/// A checked row: pipelith's row, read through `Deref`, and the cache it
/// trusts. Cache steps render from `cache` only, never from the 0.2.0
/// `Base::cache`, which a `## caches` row leaves empty (`src/cache:V80`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// pipelith's checked row.
    pub(crate) base: Base,
    /// The cache the row trusts, from `## caches` or built in.
    pub(crate) cache: Option<BinaryCache>,
}

impl Deref for Row {
    type Target = Base;

    fn deref(&self) -> &Base {
        &self.base
    }
}

impl From<Checked> for Row {
    fn from(checked: Checked) -> Self {
        Self {
            base: checked.row,
            cache: checked.cache,
        }
    }
}

#[cfg(test)]
impl Row {
    /// `row` checked against `spec` with the built-in caches only, as a
    /// `.lablith` without `## caches` is. Tests build rows with it;
    /// rendering checks every row with the file's caches (`check`).
    ///
    /// # Errors
    ///
    /// As pipelith's `Row::check_with`.
    pub(crate) fn check(
        spec: &KindSpec,
        row: &WorkflowRow,
        extras: &Extras<'_>,
    ) -> Result<Self, KindError> {
        let checked = Base::check_with(spec, row, extras, &Caches::default())?;
        Ok(checked.into())
    }
}

/// `row` checked against `kind` and the file's `caches`; for `-`,
/// pipelith's default systems that `runners` covers, so `x86_64-darwin`
/// joins only with its own `## runners` row (`src/system:V75`).
pub(crate) fn check(
    kind: &dyn Kind,
    row: &WorkflowRow,
    runners: &RunnerTable,
    caches: &Caches,
) -> Result<Row, KindError> {
    let spec = kind.spec();
    let mut checked: Row = Base::check_with(spec, row, &EXTRAS, caches)?.into();
    if spec.name != GATE.name && checked.args.get(KEEP.key).is_some() {
        return Err(foreign_keep(spec, row.line));
    }
    if row.systems.is_empty() {
        let runner = checked.args.get(RUNNER.key).map(str::to_owned);
        checked
            .base
            .systems
            .retain(|&s| runners.covers(s, runner.as_deref()));
    }
    Ok(checked)
}

/// `keep` on a kind other than `gate`, which alone keeps paths from
/// `git clean` (`src/gate:V88`).
fn foreign_keep(spec: &KindSpec, line: usize) -> KindError {
    let keys: Vec<&str> = spec.schema.iter().map(|a| a.key).collect();
    KindError::row(
        line,
        format!("kind `{}` has no arg `keep`", spec.name),
        format!(
            "remove `keep`, which only `gate` takes, or use one of: {}",
            keys.join(", ")
        ),
    )
}

#[cfg(test)]
mod tests;
