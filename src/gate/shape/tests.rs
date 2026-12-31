use super::Gate;
use crate::cli::scratch::{git, put, scratch};
use crate::core::cache::Caches;
use crate::kind::Purpose;
use crate::kind::{Kind, Row, Tables, check};
use crate::pin::PinTable;
use crate::pipeline::{Job, row_document};
use crate::registry::{RunnerRow, parse};
use crate::script::Script;
use crate::system::RunnerTable;
use crate::yaml::GITLAB;

fn row(cells: &str) -> Option<Row> {
    checked(cells, &RunnerTable::builtin())
}

/// The row checked as lablith checks it, `-` resolved over `runners`.
fn checked(cells: &str, runners: &RunnerTable) -> Option<Row> {
    let text = format!(
        "format 1\n## workflows\nid|kind|systems|cache|args\n{cells}\n"
    );
    let raw = parse(&text).ok()?.workflows.first().cloned()?;
    check(&Gate, &raw, runners, &Caches::default()).ok()
}

fn jobs(cells: &str) -> Vec<Job> {
    skipping(cells, &[]).unwrap_or_default()
}

/// The row's jobs with `skip` systems marked `-` in `## runners`.
fn skipping(cells: &str, skip: &[&str]) -> Result<Vec<Job>, String> {
    let rows: Vec<RunnerRow> = skip
        .iter()
        .map(|&s| RunnerRow {
            line: 1,
            system: s.into(),
            tags: Vec::new(),
        })
        .collect();
    let runners = RunnerTable::builtin().with_overrides(&rows);
    let tables = Tables {
        pins: PinTable::builtin(),
        runners: runners.map_err(|e| e.to_string())?,
    };
    let row = checked(cells, &tables.runners).ok_or("row refused")?;
    Gate.jobs(&row, &tables).map_err(|e| e.to_string())
}

/// Each job's own lines, past the runner system check (`src/kind:V77`).
fn scripts(jobs: &[Job]) -> Vec<String> {
    jobs.iter()
        .flat_map(|j| j.script.iter().skip(1).map(|t| t.render(&GITLAB)))
        .collect()
}

#[test]
fn a_default_row_gates_every_default_system() {
    let names: Vec<String> =
        jobs("ci|gate|-|-|-").into_iter().map(|j| j.name).collect();
    assert_eq!(
        names,
        [
            "ci:gate:x86_64-linux",
            "ci:gate:aarch64-linux",
            "ci:gate:aarch64-darwin"
        ]
    );
}

#[test]
fn without_a_cache_the_command_runs_alone() {
    let got = scripts(&jobs("ci|gate|x86_64-linux|-|-"));
    assert_eq!(got, ["nix develop --command hk check --all --check"]);
    let row = row("ci|gate|-|-|-");
    let none =
        row.map(|r| (Gate.secrets(&r).is_empty(), Gate.scripts(&r).is_empty()));
    assert_eq!(none, Some((true, true)));
}

#[test]
fn with_a_cache_the_command_runs_through_cachix_sh_as_one_word() {
    let got = scripts(&jobs(
        "ci|gate|x86_64-linux|pr0d1r2|command=hk check \\| tee log",
    ));
    let want = "bash scripts/lablith/cachix.sh pr0d1r2 'hk check | tee log'";
    assert_eq!(got, [want]);
}

#[test]
fn a_cached_row_declares_the_cachix_secret_and_script() {
    let row = row("ci|gate|-|pr0d1r2|-");
    let secrets = row.as_ref().map(|r| {
        Gate.secrets(r)
            .into_iter()
            .map(|s| s.purpose)
            .collect::<Vec<_>>()
    });
    assert_eq!(secrets, Some(vec![Purpose::CachePush]));
    assert_eq!(row.map(|r| Gate.scripts(&r)), Some(vec![Script::Cachix]));
}

/// The row file of `ci|gate|x86_64-linux|pr0d1r2|-`, every byte.
const GOLDEN: &str = include_str!("../../../tests/fixtures/gate/ci.yml");

#[test]
fn the_row_file_matches_its_golden_bytes() {
    let out = row_document(&jobs("ci|gate|x86_64-linux|pr0d1r2|-"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        let _ = std::fs::write("tests/fixtures/gate/ci.yml", &out);
    }
    assert_eq!(out, GOLDEN);
}

/// `src/system:V72`: a skipped system gets no gate job.
#[test]
fn a_skipped_system_gets_no_gate_job() {
    let names: Vec<String> = skipping("ci|gate|-|-|-", &["aarch64-linux"])
        .unwrap_or_default()
        .into_iter()
        .map(|j| j.name)
        .collect();
    assert_eq!(names, ["ci:gate:x86_64-linux", "ci:gate:aarch64-darwin"]);
}

/// `src/system:V72`: a row with every system skipped is refused.
#[test]
fn a_row_with_every_system_skipped_is_refused() {
    let e = skipping("ci|gate|aarch64-linux|-|-", &["aarch64-linux"]);
    let e = e.err().unwrap_or_default();
    assert!(e.contains("every system of row `ci` is skipped"), "{e}");
}

/// `src/gate:V88`: `keep` sets `GIT_CLEAN_FLAGS` on every job, one `-e`
/// per path.
#[test]
fn keep_spares_each_path_from_git_clean() {
    let out = row_document(&jobs(
        "ci|gate|x86_64-linux,aarch64-linux|-|keep=target;vendor/bundle",
    ));
    let line = "    GIT_CLEAN_FLAGS: '-ffdx -e target -e vendor/bundle'\n";
    assert_eq!(out.matches(line).count(), 2, "{out}");
}

/// `src/gate:V88`: without `keep` the jobs carry no `GIT_CLEAN_FLAGS`.
#[test]
fn without_keep_git_clean_is_left_alone() {
    let out = row_document(&jobs("ci|gate|x86_64-linux|-|timeout=60"));
    assert!(!out.contains("GIT_CLEAN_FLAGS"), "{out}");
}

/// A `keep` value and the path in it each refuses.
const BAD_KEEPS: [(&str, &str); 15] = [
    ("a;", ""),
    ("/abs", "/abs"),
    ("..", ".."),
    ("a/../b", "a/../b"),
    ("a b", "a b"),
    ("it's", "it's"),
    ("a\"b", "a\"b"),
    ("$HOME", "$HOME"),
    ("./target", "./target"),
    ("vendor//bundle", "vendor//bundle"),
    ("target/", "target/"),
    ("out[1]", "out[1]"),
    ("*.o", "*.o"),
    ("!a", "!a"),
    ("#a", "#a"),
];

/// `src/gate:V88`, `.:B5`: a path that is empty, leaves the checkout,
/// would break the quoted word or reads as a gitignore pattern other
/// than itself is refused, naming the path and the fix.
#[test]
fn keep_refuses_a_path_that_is_not_a_plain_relative_one() {
    for (value, path) in BAD_KEEPS {
        let e = skipping(&format!("ci|gate|x86_64-linux|-|keep={value}"), &[]);
        let e = e.err().unwrap_or_default();
        assert!(e.starts_with(".lablith:4: keep path `"), "{value}: {e}");
        assert!(e.contains(&format!("`{path}`")), "{value}: {e}");
        assert!(e.contains("\n  fix: "), "{value}: {e}");
    }
}

/// `.:B5`: `./target` is refused with the plain path as its fix.
#[test]
fn keep_names_the_plain_path_as_the_fix_for_a_dotted_one() {
    let e = skipping("ci|gate|x86_64-linux|-|keep=./target", &[]);
    let e = e.err().unwrap_or_default();
    assert!(e.contains("`target`, not `./target`"), "{e}");
}

/// The words of `GIT_CLEAN_FLAGS` on the job of a one-system `keep` row.
fn clean_words(keep: &str) -> Vec<String> {
    let row = format!("ci|gate|x86_64-linux|-|keep={keep}");
    let out = row_document(&jobs(&row));
    out.lines()
        .find_map(|l| l.trim().strip_prefix("GIT_CLEAN_FLAGS: '"))
        .and_then(|l| l.strip_suffix('\''))
        .map(|f| f.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// What `git_clean_with_the_rendered_flags_spares_the_kept_paths` puts in
/// the checkout, and whether each survives.
const CLEANED: [(&str, bool); 4] = [
    ("target/sentinel", true),
    ("vendor/bundle/sentinel", true),
    ("vendor/other/sentinel", false),
    ("junk/sentinel", false),
];

/// `src/gate:V88`, `.:B5`: real `git clean`, given the rendered flags as
/// the runner splits them, spares each kept path, nested ones included,
/// and removes everything else untracked.
#[test]
fn git_clean_with_the_rendered_flags_spares_the_kept_paths() {
    let root = scratch("gate-keep-clean");
    assert!(git(&root, &["init", "-q"]));
    for (path, _) in CLEANED {
        put(&root, path, "x\n");
    }
    let words = clean_words("target;vendor/bundle");
    let mut args = vec!["clean", "-q"];
    args.extend(words.iter().map(String::as_str));
    assert!(git(&root, &args), "{words:?}");
    for (path, kept) in CLEANED {
        assert_eq!(root.join(path).exists(), kept, "{path}: {words:?}");
    }
}
