use super::{EXTRAS, check};
use crate::core::cache::Caches;
use crate::kind::{
    BUILD, GATE, Kind, KindError, KindSpec, Row, Secret, Tables,
};
use crate::pipeline::Job;
use crate::registry::parse;
use crate::script::Script;
use crate::system::RunnerTable;

/// A kind for the check alone: pipelith's spec, no jobs.
struct Probe(&'static KindSpec);

impl Kind for Probe {
    fn spec(&self) -> &'static KindSpec {
        self.0
    }
    fn secrets(&self, _: &Row) -> Vec<Secret> {
        Vec::new()
    }
    fn scripts(&self, _: &Row) -> Vec<Script> {
        Vec::new()
    }
    fn jobs(&self, _: &Row, _: &Tables) -> Result<Vec<Job>, KindError> {
        Ok(Vec::new())
    }
}

fn row(cells: &str) -> Result<Row, KindError> {
    probed(&GATE, cells)
}

/// `cells` checked as a row of `spec`.
fn probed(spec: &'static KindSpec, cells: &str) -> Result<Row, KindError> {
    let text = format!(
        "format 1\n## workflows\nid|kind|systems|cache|args\n{cells}\n"
    );
    let reg = parse(&text).unwrap_or_default();
    let raw = reg.workflows.first().cloned().unwrap_or_default();
    check(
        &Probe(spec),
        &raw,
        &RunnerTable::builtin(),
        &Caches::default(),
    )
}

/// GitLab-only keys are `keep` and the named runner selector, with no kind.
#[test]
fn lablith_declares_keep_as_its_only_forge_only_key() {
    let keys: Vec<&str> = EXTRAS.keys.iter().map(|k| k.key).collect();
    assert_eq!((EXTRAS.kinds.len(), keys), (0, vec!["keep", "runner"]));
}

#[test]
fn a_gate_row_takes_keep() {
    let r = row("ci|gate|-|-|keep=target;vendor/bundle");
    let got = r.map(|r| r.args.get("keep").map(str::to_owned));
    assert_eq!(got, Ok(Some("target;vendor/bundle".to_owned())));
}

/// `src/gate:V88`: only `gate` keeps paths; another kind refuses `keep`.
#[test]
fn another_kind_refuses_keep_naming_the_fix() {
    let e = probed(&BUILD, "pkg|build|-|pr0d1r2|package=x,keep=target");
    let e = e.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(
        e.starts_with(".lablith:4: kind `build` has no arg `keep`"),
        "{e}"
    );
    assert!(e.contains("fix: remove `keep`"), "{e}");
}

#[test]
fn a_valid_row_is_checked_with_its_defaults() {
    let r = row("ci|gate|-|pr0d1r2|-");
    let got =
        r.map(|r| (r.systems.len(), r.args.get("command").map(str::to_owned)));
    let command = "nix develop --command hk check --all --check".to_owned();
    assert_eq!(got, Ok((3, Some(command))));
}

#[test]
fn an_unknown_key_is_refused_in_lablith_shape() {
    let e = row("ci|gate|-|-|nope=1").err().map(|e| e.to_string());
    let e = e.unwrap_or_default();
    assert!(e.starts_with(".lablith:4: "), "{e}");
    assert!(e.contains("nope"), "{e}");
}
