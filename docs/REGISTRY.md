# The `.lablith` registry

`.lablith` at the repository root is the one file you write. lablith
reads it, and nothing else, to decide which pipeline files exist and what
goes into them; `lablith gen` renders it, and `lablith check` holds the
project to it. The same file with the same lablith version always renders
the same bytes: no clock, hostname or network goes into the output.

`lablith seed --init` writes a first one from what your project already
has. After that it is yours: lablith never rewrites it, except
`lablith pin`, which rewrites only its `## images` section.

## Shape

```text
format 1

# A comment line starts with `#`.

## workflows
id|kind|systems|cache|args
ci|gate|-|my-cache|-
pkg|build|x86_64-linux,aarch64-linux|my-cache|package=hk,timeout=60

## images
image|version|digest
nixos/nix|2.35.3|sha256:ff480dbb23511aa1c10710aa068ceea5b93fed9bfce5f5379f3a6b07282cbc7b

## runners
system|tags
aarch64-linux|nix, arm64

## hand-written
path|reason
.gitlab/ci/release.yml|publishes a release; no kind for it yet
```

- The first line is `format 1`. A file with a newer format is refused, so
  an old lablith never misreads a new file.
- Each section starts with `## <name>` and a header row, then one row per
  line, cells split on `|`.
- `-` is an empty cell. `\|` is a literal pipe inside a cell.
- Lines starting with `#` are comments, anywhere.
- A bad row stops everything (exit 2) with the line number and the fix:

  ```text
  .lablith:5: unknown kind `lint`
    fix: use one of `gate`, `build`, `update-pins`, `upstream`
  ```

## `## workflows`

The same section, with the same columns and rules, as actlith's: a row
valid here is valid in `.actlith`. Each row is written to
`.gitlab/ci/<id>.yml`, and `.gitlab-ci.yml` includes it.

| column | meaning |
| --- | --- |
| `id` | the file name and the prefix of every job: `<id>:<job>` |
| `kind` | `gate`, `build`, `update-pins` or `upstream`; see [KINDS-GITLAB.md](KINDS-GITLAB.md) |
| `systems` | nix systems, comma-separated; `-` = the kind's default |
| `cache` | a `## caches` row's name, or a built-in cachix cache; `-` = no cache |
| `args` | `key=value` pairs, comma-separated, checked against the kind |

An unknown kind, arg or system is an error, never ignored. Args and
systems split on `,`, so an arg value cannot hold a comma. Every kind
takes `timeout` (job minutes, default 30). `gate` also takes the
GitLab-only `keep` (paths `git clean` spares, `;`-separated; see
[KINDS-GITLAB.md](KINDS-GITLAB.md)), the one arg `lablith portable`
names.

## `## images`

Optional. lablith ships a pin for the `nixos/nix` image its jobs run, by
its multi-arch index digest. A row here replaces or adds a pin.
`lablith pin` fills this section from the registry, and
`lablith pin --dry-run` prints the rows without writing them. GitLab
only: it does not move to `.actlith`.

## `## runners`

Optional. Each nix system's jobs carry the tags `nix` and the system name
unless a row here gives that system its own tags. A self-hosted fleet
chooses its own tags; this repository ships none of anyone's. GitLab
only.

`x86_64-darwin` has no built-in tags: a row may list it, and a `-` row
covers it, only when a row here names the repository's own Intel Mac
runner, for example `x86_64-darwin|nix, x86_64-darwin`. Without that row
a row listing it is refused, naming the fix, and `-` leaves it out.

A row whose tags are `-` skips that system on this forge, for a fleet
with no runner for it: its gate and build jobs are not rendered, the
build kind's `check` still evaluates it, and `lablith report` marks it
skipped. The `## workflows` rows stay as they are, so they still match
`.actlith`. A row left with no system to run on, a bump row on a skipped
system, and a skipped `x86_64-linux` under a build row (whose `check`
and `verify-cache` run there) are refused.

```text
## runners
system|tags
aarch64-linux|-
aarch64-darwin|-
```

## `## caches`

Optional, and the same section as in `.actlith` (pipelith's): a row
names a nix binary cache a `## workflows` row's `cache` cell may use.
`secret:NAME` names a GitLab CI/CD variable that holds the value; which
cells take a literal, a secret or `-` depends on the kind (table
below). A row with a built-in cache's name replaces it.

```text
## caches
name|kind|url|key|push
example-cache|https|https://cache.example.org|example-cache-1:<base64>|secret:EXAMPLE_NETRC
hidden-cache|https|secret:HIDDEN_URL|secret:HIDDEN_KEY|-
private-cache|https|https://private.example.org|private-cache-1:<base64>|read=secret:PRIVATE_READ_NETRC, push=secret:PRIVATE_PUSH_NETRC
own-cachix|cachix|-|own-cachix.cachix.org-1:<base64>|secret:OWN_CACHIX_TOKEN
```

What each cell takes; anything else is refused while the file is read:

| column | `cachix` | `https` |
| --- | --- | --- |
| `name` | the cachix cache name: lower-case letters, digits, `-` | letters, digits, `.`, `_`, `-`; not starting with `-` |
| `url` | `-` or `https://<name>.cachix.org`; never a secret | required: `https://<host>...` with no `user@`, or `secret:NAME` |
| `key` | `<keyname>:<base64>`, `secret:NAME`, or `-` when pipelith knows the cache's key | required: `<keyname>:<base64>` of an ed25519 key, or `secret:NAME` |
| `push` | `-` (read-only) or `secret:NAME` (the auth token); never a literal | `-` (read-only), `secret:NAME` (a netrc file), or args `read=secret:R, push=secret:P` (either or both); never a literal |

`NAME` is letters, digits and `_`, not starting with a digit. Each name
appears once in the section.

A private https cache, one that answers only with credentials, names
the netrc it is read with as `read=secret:R` in the `push` cell, with
`push=secret:P` beside it when it is pushed to as well; the two may be
the same variable. A `push` cell without `=` keeps its plain meaning.
`read` is refused on a `cachix` row.

Make each variable protected, so only protected refs see it. A url or
key variable, and a cachix token, are of type Variable and masked; mask
a secret url above all, since `nix copy` and nix's own errors can print
it. An https `push` variable, and a `read` one, is of type File holding
a netrc for the cache's host; keep a read-only credential in `read` and
the one that may write in `push`. pipelith checks every row while it reads the file; see
[KINDS-GITLAB.md](KINDS-GITLAB.md) for what each renders to.

## `## hand-written`

CI files lablith does not generate, each with the reason. The root file
includes each one. `lablith check` fails on a CI file that is neither
generated by a row nor listed here, on a listed path that does not
exist, and on a path both listed and generated.
