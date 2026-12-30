# SPEC

## §G GOAL

`src/check` — `check` totality over `.gitlab-ci.yml` & `.gitlab/ci/`, portability findings, `portable` verb.

## §N NAV

rel|path|lens
up|.|-
up|src|the tool: facade, registry, runners, pins, YAML dialect, pipeline model, kinds, render, verbs, CLI
self|src/check|`check` totality over `.gitlab-ci.yml` & `.gitlab/ci/`, portability findings, `portable` verb
sib|src/core|facade: ONE node naming `pipelith`; re-exports its neutral modules, converts its errors to `.lablith:N:` shape
sib|src/registry|parse `.lablith`: `## workflows`, `## images`, `## runners`, `## hand-written`; row & file errors
sib|src/yaml|GitLab dialect for pipelith YAML writer: `$NAME` expressions, `$` escapes
sib|src/system|nix system → runner tags table, built-in + `## runners`
sib|src/pin|image pin table: built-in + `## images`; `image:` lines
sib|src/fetch|OCI registry tag → digest for `pin` via `curl`; ONLY network code
sib|src/pipeline|GitLab pipeline model: root `.gitlab-ci.yml`, per-row file, stages, `workflow: rules`, job-name prefix
sib|src/cache|`## caches` on GitLab: read, push, verify, secrets
sib|src/kind|what every kind shares: `Kind` trait, job rules, timeout, interruptible, `GIT_DEPTH`, nix & cachix parts, secrets
sib|src/gate|kind `gate`: hk gate per system
sib|src/build|kind `build`: build, flake check, verify-cache
sib|src/bump|kinds `update-pins` & `upstream`: scheduled bump MRs
sib|src/script|seeded shell scripts shipped in crate (`update-pins.sh`, `open-mr.sh`) & their bats
sib|src/render|`.lablith` rows → ordered set of files (path, bytes)
sib|src/gen|`gen` & `gen --check`: write or compare rendered files
sib|src/detect|`detect` & `seed --init`: rows from tracked files
sib|src/report|`report` text, json, md: rows × systems × pins, secrets, schedules, token
sib|src/cli|clap verbs, flags, exit codes, completions, man page

## §V INVARIANTS

V6: totality: `.gitlab-ci.yml` & ∀ file ∈ `.gitlab/ci/` ∈ generated set ∪ `## hand-written`; listed path missing → finding; generated file w/o row → finding
V21: `portable` & `check`: 1 finding per row | system | arg key actlith cannot render (`kind::portable`); `## images` & `## runners` ⊥ findings. `keep` (`src/gate:V88`): `portable` finding, fix = drop it; `check` ⊥ finding ∵ dropping it loses ⊥ behaviour
V65: hand-written path ∉ generated set; listed path also rendered → `check` finding. hand-written jobs ⊥ use a row's `<id>:` prefix (doc rule, `docs/INTEGRATION.md`; `check` reads paths only, ⊥ YAML)

## §T TASKS

id|status|task|cites
T26|x|`check` totality + portability|V6,V21,`.:I.cmd`
T27|x|`portable`|V21,`.:I.cmd`
T52|x|AFTER T26: hand-written ∩ generated → finding; `docs/INTEGRATION.md` hand-written job rules|V65
