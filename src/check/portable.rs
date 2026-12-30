//! Portability (`src/check:V21`): each row, kind or arg key actlith could
//! not render, from pipelith's `kind::portable`. lablith declares one
//! forge-only key, `gate`'s `keep` (`src/gate:V88`), and no kind;
//! `## images` and `## runners` are sections, never findings.

use std::fmt;

use crate::core::kind::{Finding, portable as neutral};
use crate::kind::{EXTRAS, KEEP};
use crate::registry::Registry;

/// The fix for a forge-only kind or key other than `keep`.
const CATALOGUE_FIX: &str = "use a catalogue kind and its args (docs/KINDS.md)";

/// The fix for `keep`: a fresh checkout has nothing to keep.
const KEEP_FIX: &str = "drop `keep=` from the row before `actlith gen`";

/// One reason a row would not survive the move to GitHub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PortFinding(pub(crate) Finding);

impl PortFinding {
    /// A `keep` arg: dropping it loses no behaviour, only the kept
    /// paths, so `check` lets it pass (`src/check:V21`).
    fn droppable(&self) -> bool {
        matches!(&self.0, Finding::Key { key, .. } if key == KEEP.key)
    }
}

/// Every portability finding of `registry`'s rows, in file order.
pub(crate) fn portable(registry: &Registry) -> Vec<PortFinding> {
    let row = |raw| neutral(raw, &EXTRAS).into_iter().map(PortFinding);
    registry.workflows.iter().flat_map(row).collect()
}

/// The findings `check` fails on: every one but a droppable `keep`.
pub(crate) fn blocking(registry: &Registry) -> Vec<PortFinding> {
    let mut found = portable(registry);
    found.retain(|f| !f.droppable());
    found
}

impl fmt::Display for PortFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (line, what) = match &self.0 {
            Finding::Kind { line, kind } => (line, format!("kind `{kind}`")),
            Finding::Key { line, key } => (line, format!("arg `{key}`")),
        };
        let fix = if self.droppable() {
            KEEP_FIX
        } else {
            CATALOGUE_FIX
        };
        write!(
            f,
            ".lablith:{line}: {what} is GitLab-only; actlith cannot render \
             it\n  fix: {fix}"
        )
    }
}

#[cfg(test)]
mod tests;
