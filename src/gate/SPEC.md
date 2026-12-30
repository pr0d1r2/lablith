# SPEC

## §G GOAL

`src/gate` — kind `gate`: hk gate per system.

## §N NAV

rel|path|lens
up|.|-
up|src|the tool: facade, registry, runners, pins, YAML dialect, pipeline model, kinds, render, verbs, CLI
self|src/gate|kind `gate`: hk gate per system
sib|src/core|facade: ONE node naming `pipelith`; re-exports its neutral modules, converts its errors to `.lablith:N:` shape
sib|src/registry|parse `.lablith`: `## workflows`, `## images`, `## runners`, `## hand-written`; row & file errors
sib|src/yaml|GitLab dialect for pipelith YAML writer: `$NAME` expressions, `$` escapes
sib|src/system|nix system → runner tags table, built-in + `## runners`
sib|src/pin|image pin table: built-in + `## images`; `image:` lines
sib|src/fetch|OCI registry tag → digest for `pin` via `curl`; ONLY network code
sib|src/pipeline|GitLab pipeline model: root `.gitlab-ci.yml`, per-row file, stages, `workflow: rules`, job-name prefix
sib|src/cache|`## caches` on GitLab: read, push, verify, secrets
sib|src/kind|what every kind shares: `Kind` trait, job rules, timeout, interruptible, `GIT_DEPTH`, nix & cachix parts, secrets
sib|src/build|kind `build`: build, flake check, verify-cache
sib|src/bump|kinds `update-pins` & `upstream`: scheduled bump MRs
sib|src/script|seeded shell scripts shipped in crate (`update-pins.sh`, `open-mr.sh`) & their bats
sib|src/render|`.lablith` rows → ordered set of files (path, bytes)
sib|src/gen|`gen` & `gen --check`: write or compare rendered files
sib|src/check|`check` totality over `.gitlab-ci.yml` & `.gitlab/ci/`, portability findings, `portable` verb
sib|src/detect|`detect` & `seed --init`: rows from tracked files
sib|src/report|`report` text, json, md: rows × systems × pins, secrets, schedules, token
sib|src/cli|clap verbs, flags, exit codes, completions, man page

## §I INTERFACES

- kind `gate`: 1 job `<id>:gate:<system>` per row system, stage `gate`, row `command` (via `cachix.sh <cache>` when cached); rendering → `docs/KINDS-GITLAB.md`

## §V INVARIANTS

V68: `gate` row → ∀ row system 1 job `<id>:gate:<system>`, `GIT_DEPTH` 0, ⊥ schedule; command runs through `cachix.sh` iff row names a cache, as 1 quoted word
V88: `keep=a;b` → `GIT_CLEAN_FLAGS: '-ffdx -e a -e b'`; ⊥ `keep` → same bytes; bad path (empty, absolute, `..`, quote, `$`, space), other kind → exit 2

## §T TASKS

id|status|task|cites
T19|x|kind `gate`|`src/pipeline:V10`,`src/kind:V11`,`src/kind:V12`,`.:V24`
T80|.|`keep` arg|V88
