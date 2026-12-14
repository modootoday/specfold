# Changelog

Release notes for each version are also on
[GitHub releases](https://github.com/modootoday/specfold/releases).

## 0.18.0 - 2026-12-14

### Added

- A remote whose own spec.toml sets `[spec] subset = true` (a vendored snapshot that holds only
  some documents of another repository) reports a citation of an id it does not hold as an L11
  warning instead of an L1, L3, L6 or L7 error. Ids the subset holds are checked as before. Raise
  it with `[check.severity] L11 = "error"`. A remote without the key behaves as before.

## 0.17.0 - 2026-12-11

### Added

- L13: when an owner from `[owners.kinds]` lives in, or under, a submodule that is not checked out
  (an empty gitlink directory, as in CI with submodules off), L1, L3 and L6 skip citations of its
  documents instead of reporting that they name no document, and L13 warns once per submodule with
  the owners, the number of citations left unchecked and `git submodule update --init -- <path>`.
  The owner's directory is found by reading its id back through the kind's id template. While such
  a submodule is absent, a target that names no owner (a slug, an alias, an old path) and is found
  nowhere is skipped by L1 and L3 too, and counted in a separate L13 finding. A checked-out
  submodule is read as before. Raise it with `[check.severity] L13 = "error"`.

### Fixed

- A check that loads `[remotes]` could deadlock: the remote cache lock was held while a remote
  loaded, and a rule job stolen by that load locked it again. The lock is now released while
  loading.
- `init --upgrade` reads spec.toml from the same canonical directory as `check`, so on Windows the
  refusal of a newer schema names the file once.

## 0.16.0 - 2026-12-10

### Added

- L11 warns once for each `[remotes]` entry that is cited (a body reference, relation, pin or `[cites]`
  citation) while none of its directories is on disk, or its directory holds a spec.toml that cannot be read.
  L1, L3, L6 and L7 skip such citations, so a repository cloned on its own used to pass without them being
  read; the finding names the remote, the number of citations and every directory tried, or the directory
  whose spec.toml failed. A remote nobody cites stays quiet, and staged and ranged runs warn only
  when the change adds a citation. Raise it with `[check.severity] L11 = "error"` to require the checkout.
- L12 does the same for `[owners] mount`: when targets that name nothing here are left to a mounting workspace
  that is not on disk, it warns once with their count and the directory looked in. It is a separate rule so a
  clone meant to be checked alone can turn it off while keeping L11.

## 0.15.0 - 2026-12-06

### Added

- `[budgets] own_submodules = true`: every matching budget judges the files of the repository's own
  submodules (its gitlinks and `.gitmodules` entries), so one glob such as `packages/**/AGENTS.md` covers
  them without a row per submodule. A gitlink nested inside one of them still needs a budget naming it.

## 0.14.0 - 2026-12-05

### Changed

- B1 sees gitlinks nested inside checked-out gitlinks. A gitlink inside another one is its own repository, so a
  budget reaches into it only when its glob names a path inside it; the deepest gitlink owns a path. A link
  directory that is a symlink to an ancestor checkout is walked once.

## 0.13.0 - 2026-12-01

### Changed

- `spec mv` to another owner carries the moved document's `[ratchet]` counts with it: for every ratcheted rule
  and audit kind, what the document counts today moves from the old owner's entry to the new owner's in the
  record, in the same write and shown in the preview (`ratchet` in `--json`). The record's total does not
  change, so the next full `spec check` reports no W1 rise for the new owner and no fall for the old one. A
  move inside one owner, and the `gap` kind (counted per owner, not per file), change nothing.

## 0.12.0 - 2026-11-29

### Added

- `spec audit` honours an explicit `review_by` date on active plans when diagnosing `stalled` items: plans with
  a valid `review_by` in the future are skipped until due, overdue plans are flagged once past `review_by`, and
  plans without `review_by` fall back to the `updated` window.
- `[ratchet]` in `spec.toml` accepts `audit_kinds` alongside `rules`, tracking each configured audit kind as
  `audit:<kind>` per owner in `spec.ratchet.v1` under rule `W1` and `--write-ratchet`.

## 0.11.0 - 2026-11-24

### Changed

- Aliases are scoped by owner. When documents of different owners declare the same alias (two areas each numbering
  their own series `01`, `02`, ...), a reference, relation or cite written inside one of those owners names that
  owner's document (L1, L3, L6, V2 and the graph's edges); a reference from any other owner is still ambiguous and
  an error at its use. I2 warns only when two documents of one owner share an alias, and
  `spec fix --rule I2 --pick` removes the alias only from the picked owner's other documents and table rows, so
  another owner's alias of the same name stays.
- An alias table row with an empty old name is not read: it names nothing a reference could write, and it made I2
  report one alias shared by every document such rows point at.

## 0.10.0 - 2026-11-18

### Changed

- In a repository with `[owners] mount`, L1, L3 and T1 look a target that does not resolve here up in the workspace
  that mounts it (the repository root minus the mount, when it holds a spec.toml), with its aliases, read once and
  only on a miss. Workspace ids, ids of other repositories the workspace holds, its slugs and its old paths then
  resolve from a standalone check. A target the workspace lacks too is still an error; when the workspace is not on
  disk, such targets are skipped, as targets of an absent remote are.
- D1 does not ask a document about a package manifest or lockfile (`package.json`, `bun.lock`, `Cargo.toml`,
  `Cargo.lock`) whose change only moves version values and the integrity hashes that follow them, unless the
  document's text names one of the moved packages. Any other change to the file still asks.
- specfold-core: `workspace::remotes::load_dir`, `parent`, `resolve_in_parent` and `superseded_in_parent`.

## 0.9.0 - 2026-11-17

### Added

- `[owners] mount = "<dir>"`: the directory a larger workspace mounts this repository at. Documents then write
  `rel.governs` from that workspace's root (`<dir>/src/**`), so one document reads the same from both repositories.
  The value must be a relative directory with no `..`, no leading `/` and no wildcard; spec.toml is refused otherwise.
- L10 (error, on commit): in a repository with a mount, a `rel.governs` entry that is neither the mount nor inside it
  is reported with a fix that rewrites it as `<dir>/<path>`. Entries in other projects (`<remote>:<path>`) are left
  alone. Before, such an entry passed here and was refused by the workspace's P1 only when it was pushed.
- specfold-core: `workspace::vcs::staged_pin_texts`, the Markdown files of a staged gitlink as the index pins them.

### Fixed

- In a repository with a mount, L5 looks `<dir>/<path>` up as `<path>` from the repository root instead of warning that
  the mount's first segment does not exist; P1, `spec mv`, `spec new`, D1 and `spec context` read governs the same way.
- `spec check --staged` from a git hook reads gitlinks again. Git exports `GIT_DIR` and `GIT_INDEX_FILE` to hooks, and
  every git call inside a submodule inherited them, so it read the outer repository, found nothing changed inside a
  moved pin and checked none of its documents. Calls inside a submodule now run without the repository-local
  variables (`git rev-parse --local-env-vars`); calls in the repository itself drop them too and keep only
  `GIT_INDEX_FILE` (such as the temporary index of `git commit --only`) when it belongs to that repository.
- `spec check --staged` reads a document inside a moved gitlink at the commit the index pins, not from the
  submodule's checkout, which may sit on another commit. Reading a file "at the base" or "in the index" for a path
  inside a submodule (`git show`) now asks the submodule at the pinned commit; it used to find nothing.

## 0.8.2 - 2026-11-16

0.8.2 is a patch release: every command, flag and spec.toml key of 0.8.1 keeps its name and meaning.

### Fixed

- `spec set` writes a relation key given without its `rel.` prefix (such as `governs=` or `depends_on+=`) under
  `rel:`, where documents keep their relations, instead of as a top-level key that S1 then reported as unknown; a
  top-level copy an earlier version wrote is folded into `rel:` rather than duplicated.
- D1 no longer asks a change note again once it has landed: a change note answers for the range its own file is in,
  and a committed note outside the range is not asked. Files inside a bumped submodule ask only documents whose
  governed path is that submodule or lies inside it, not documents that govern a wider tree such as `packages/**`.

## 0.8.1 - 2026-11-10

0.8.1 is a patch release: every command, flag and spec.toml key of 0.8.0 keeps its name and meaning. The test suite now compiles and runs on Windows; some of its tests still fail there and are fixed in a later release.

### Fixed

- B1 no longer judges files inside a submodule by a budget that only matches them: a full run lists tracked files with the files of checked-out submodules, so `**/AGENTS.md` measured every submodule's AGENTS.md, which the parent repository does not own. Inside a gitlink only a budget that names it explicitly counts: one whose literal prefix (the path segments before the first one holding `*`, `?`, `[` or `{`) is the submodule's path or lies below it, such as `vendor/lib/AGENTS.md` or `vendor/lib/**/*.md`; `**/AGENTS.md` and `vendor/**` do not. `spec check --rule B1 --path <file>` inside a submodule that no such budget names passes with a note, and `--json` lists it under `out_of_scope` (`path`, `gitlink`).
- X1 and G1 take turns on one command pool. Rules run in parallel, and each started its own `[verify] jobs` workers, so a run could hold twice the configured commands at once. A run now stays within `jobs` light commands plus one heavy one; the default for `jobs` is unchanged (the number of CPUs, at most 8). Each command's deadline is counted from its own start, as before; the rule texts and the configuration reference now say so, and tests pin that a command waiting for a worker loses none of its deadline while one that hangs still fails at it.
- `spec set` keeps numeric frontmatter as numbers. A field read as a whole number (`verify_timeout_ms`) is written as a YAML number (`verify_timeout_ms: 180000`, not `"180000"`), and a value that is not a whole number is refused. A key with no known type is written as a number when the value is an integer in its own spelling (`42`, not `007`) and the key holds no text yet; otherwise as text. `spec schema sot` gives `verify_timeout_ms` the type `integer`.
- `spec set` keeps the frontmatter's key order. It sorted the keys on every write (common keys first, `rel` and `files` last), so changing one value also moved keys such as `verify_note`, `decided_because` or `derives` and showed as a large diff. A changed value is now written where it stands (a list or map as one block in its place), a removed key drops out, and a new key goes at the end; other lines keep their bytes, quoting included. `spec new` and `spec import` still write keys in the usual order.
- `spec check --rule B1 --stdin-path <file>` without `--path` implies `--path <file>`. It read the file as a document and failed with "not a document" (exit 2) for files such as AGENTS.md. The implication holds when B1 is the only rule named and no file, `--staged` or `--changed` is given; otherwise `--stdin-path` still names a document.
- The test suite compiles on Windows: the tests that make symbolic links (c194, c195) run on Unix only, as the others that use Unix-only APIs already did, and a variable only those tests use is declared inside them.
- Two tests that failed off x86-64 Linux are deterministic. c163 picked the document to edit as the first Markdown file whose path held "cart", and the export it had just run wrote a copy with that name; directory order differs by file system (macOS, ARM Linux), so it sometimes edited the copy and found no error. It now edits the document at the path `spec show` gives. c187 named the trash folders it pre-took with GNU `date -d @<seconds>`, which BSD date on macOS lacks, so no folder was taken and the write got the plain stamp; it now takes the stamps from the library's own stamp functions, for the next minute instead of five seconds.

## 0.8.0 - 2026-11-09

0.8.0 is a minor release because a full `spec check` changes its default: it reads the files git tracks and names untracked documents in one S9 warning instead of checking them. D1 reads a moved gitlink as one change, and four new spec.toml sections add checks: size budgets (`[budgets]`, B1, with `spec check --path` and `--stdin-path`), generated files (`[generated]`, G2), path and id checks for external sources (`[external.<name>] check_paths` and `ids`, V3) and a warning ratchet (`[ratchet]`, W1, with `spec check --write-ratchet`). Every command and flag of 0.7.2 keeps its name and meaning; `spec check --include-untracked` restores the old full-run default.

An older `spec` refuses a spec.toml that uses `[budgets]`, `[generated]`, `[ratchet]` or the new `[external.<name>]` keys (`check_paths`, `ids`), as it does any key it does not know.

### Changed

- A full `spec check` reads only the files git tracks, the local directory (`[local] path`) and the external roots spec.toml names; `.git` is never read by any walk. Documents in a spec directory that git does not track are no longer checked one by one: the new rule S9 reports them in one warning with their count and first paths, and the first 100 in `candidates` with `--json`. `spec check --include-untracked` (or `SPECFOLD_INCLUDE_UNTRACKED=1`) reads every file on disk as before. `--staged`, `--changed`, `--commits` and files named on the command line read what they read before. A draft made with `spec new --write` is checked by a full run once it is added (`git add`), or when named (`spec check <file>`).
- D1 reads a moved gitlink as one change. A pin bump is named once per document (`<path> (pin <old>..<new>, N file(s) changed inside)`) instead of listing every file that changed inside the submodule. A folder turned into a submodule (a split) compares each file with what the repository held at the same path: files moved in with the same content are neither removed nor changed, so a split of thousands of unchanged files asks nothing; new or different files and files the submodule lacks are still asked about. `spec check --staged` and `--changed` list such gitlinks under `gitlinks` in `--json` (`path`, `kind` split, bump or added, `old`, `new`, `moved`, `changed`) and in one line each.

### Added

- `[budgets]` and rule B1: size limits in bytes, lines or both per path glob, written in spec.toml (`[budgets.paths]`) or read from the file that owns them (`from = "<file>#<key>"`, a TOML or JSON table of glob to `{ bytes, lines }`, or an array of `{ path | paths, bytes, lines }`). A limit exceeded is an error; a source that cannot be read or parsed, a table of the wrong shape, a bad glob or an entry with neither limit is an error on spec.toml, never a pass.
- `spec check --path <file>` (repeatable) judges named repository files, documents or not, instead of a run over the repository; with `--stdin-path` naming one of them its text comes from standard input. `spec check --rule B1 --path <file> --json` adds `budgets`: per file `path`, `bytes`, `lines`, `over` and `limits` (`glob`, `source`, `max_bytes`, `max_lines`, `over_bytes`, `over_lines`). D1 and guards (U1) do not run on named paths.
- `[generated] manifest = "<file>[#<key>]"` and rule G2: a JSON or TOML manifest of files another tool generates (entries with `path` and optionally `source` or `sources`). Generated copies are left out of the agent-asset rules (A1-A4, H1) and of L6; G2 reports a manifest that cannot be read and a source that does not exist.
- `[external.<name>] check_paths = true` and `ids = true` (rule V3, off by default): every backticked repository path in the source must exist, a path inside a submodule counting when the commit its gitlink pins holds it, and every document id it names, bare or in `[[…]]`, must resolve. They run without `--external`, over the whole source in a full run and over its changed files in staged and ranged runs. An external `path` may now be one file and may lie in the repository. V3 runs at commit.
- `[ratchet] rules = [...]`, `file = "<path>"` and rule W1: the warning counts of those rules per owner (the owner of the path, or `external.<name>`) are kept in a committed record (`spec.ratchet.v1`); a full run that finds more fails, and `spec check --write-ratchet` (preview; `--yes` writes) records every count that fell and every rule not recorded yet. A count rises only by editing the record. `--json` adds `ratchet` (`rose`, `fell`, `unrecorded`).

### For specfold-core library users

- New public fields: `Config.tracked`, `Corpus.untracked`, `Scope.gitlinks`, `Report.gitlinks`, `Report.ratchet`, `Expansion.moves`, `ExternalRoot.check_paths` and `ids`, and `RawConfig.budgets`, `generated` and `ratchet`; `Range::Paths` is a new variant. A struct literal or an exhaustive `match` on them must add them.

## 0.7.2 - 2026-11-05

0.7.2 makes staged and ranged runs fast again on changes that touch thousands of files, such as a directory turned into a submodule. No command, flag, spec.toml key, finding or exit code changes, and the specfold-core library only gains items.

### Fixes

- D1 (`spec check --staged`, `--changed`) took minutes on a change of thousands of files: for every changed or removed path it compiled every document's `governs` globs again. The globs are compiled once per run and filed by the literal folder a match must lie in, so each path is matched only against the documents that can claim it. A directory of 3,000 files turned into a submodule, under 2,400 governing documents, takes 1.7 s instead of 371 s. Findings, their order and their fixes are unchanged.
- `spec verify --changed` chose its sources of truth the same way, twice (X1 and G1), and looked on disk once per document and changed path for a submodule. It uses the same index and looks once per path: 1.6 s instead of 372 s on the same change.

### Added

- specfold-core: `corpus::graph::query::GoverningIndex` answers `governing` for many paths with the globs compiled once; `query::governing` keeps its signature and result.

## 0.7.1 - 2026-11-03

0.7.1 fixes five problems found adopting 0.7.0. No command, flag or spec.toml key is added or renamed, and the specfold-core library only gains items. One behaviour changes on purpose: `spec new --from` on a type that starts as a draft supersedes the old document when the new one becomes active, not when it is created.

### Changed

- `spec new <type> --from <old>` no longer marks the old document superseded while the new one is still a draft. It writes `rel.supersedes` on the new document and leaves the old one in force; `spec set <new> status=active --write` marks the old one superseded in the same write. A type that starts active (research, guide, runbook) supersedes at once, as before. A type with its own lifecycle takes effect at the first current status after its initial one. `spec new` says which document stays in force and the command that moves it on.
- T1 asks an old document to be `superseded` only once a successor has taken effect (active, or a status reached from it), so a pending draft successor, or one that ended `rejected`, is no finding. Documents written by earlier versions, old document already superseded by a draft, stay valid.
- A refusal to give a document a second successor reads "already has a successor" and names a pending one.

### Fixes

- `spec context .` (and `./`) was refused as "not a path inside the repository". The repository root is a path to look up: it lists the documents whose `governs` cover the whole repository (`**`), and with none suggests `spec new <type> --governs '**'`. `spec new --governs .` is still refused; a document governs a path below the root.
- Next-step hints named a type the project disabled (`[types.sot] enabled = false`). `spec context` and an empty `spec export` suggest sot, else adr, else the first type the project added, and `spec schema` when none is enabled. The audit reports no gaps when sot is disabled, and D1 suggests `spec set <id> verified_at=HEAD --write` when the change type is.
- `spec set 'key=["7.3"]'` stored the quotes (`"\"7.3\""`). A list given as a JSON array with strings is read as JSON, so `["7.3", "a, b"]` stores `7.3` and `a, b`; `[7.3, 10.20]` and `[a, b]` are still split on commas as typed.
- `spec set <id> status=<s>` wrote a status whose required fields (`[types.<name>] require_when`) the document lacked, and S6 found it later. It is refused (exit 2, nothing written), naming the missing fields, with the `spec set` command that sets them together with the status.

## 0.7.0 - 2026-11-03

0.7.0 is a minor release because the specfold-core library breaks: its modules are grouped by context and `Config.root` is `Config.spec_home`. The command line has no breaking change: every command and flag of 0.6.2 keeps its name and meaning, and a repository that uses none of the new keys gets the same output and exit codes. A type can keep its documents in a directory of its own (`[types.<name>] dir`), number them (`key = "number"`), choose which statuses are current and ignore a README or template there; `spec sync visibility` writes the manifest V1 reads.

An older `spec` refuses a spec.toml that uses the new `[types.<name>]` keys (`dir`, `current`, `ignore`), `key = "number"` or the `"url|link"` field kind, as it does any key it does not know.

### Breaking changes for specfold-core library users

None of these reach the command line. Code that uses specfold-core directly must update:

- **Module moves.** `markdown` is `model::markdown`; `graph`, `search` and `translation` are under `corpus`; `placement` and `remotes` under `workspace`; `audit` and `guards` under `check`; `import` and `files` under `authoring`; `runner` under `plugins`; `shell` under `suggest`. The crate root keeps its re-exports (`Config`, `Corpus`, `LoadOptions`, `census`, `trace`, `Graph`, `Doc`, `DocId`) and has no aliases for the moved modules. `config::reader::newer_schema` is `config::validate::newer_schema`.
- **Remotes and project boundaries moved.** `specfold_core::remotes` is `specfold_core::workspace::remotes` (`Remote`, `Loaded`, `Consumer`, `load`, `resolve` and the rest). `remotes::is_external` and `remotes::submodule_at` are `workspace::projects::is_external` and `workspace::projects::submodule_at`; `workspace::nested` is gone (`workspace::walk` and `workspace::projects::nested_remotes` replace it), and `workspace::projects::submodule_urls` pairs each submodule with its `.gitmodules` URL.
- **Config fields renamed.** `Config.root` is `Config.spec_home`, the directory holding spec.toml. The new `Config.repo_root` is the repository the configuration was found from: the spec home, or under a `roots.toml` mapping the public repository mapped to it. Code paths typed there are named from `repo_root`.
- **Visibility manifest.** It has one owner, `workspace::visibility`: its format, the `Forge` trait with `GitHub`, and `measure`.
- **New public fields and variants.** `TypeDef` gains `dir`, `current` and `ignore`; `TypeOverride` gains `dir`, `current` and `ignore`; `corpus::SpecRoot` gains `ty` and `former`. A struct literal that lists every field must add them (`TypeOverride` has `Default`). `KeyKind::Number` and `FieldKind::UrlOrLink` are new variants, so an exhaustive `match` on either enum needs an arm.
- **One git call per corpus load.** `Corpus::load` reads spec.toml at HEAD (`git show`) to find type directories the working spec.toml dropped; outside a repository it reads nothing.

### Added

- `spec sync visibility` writes the `[public] submodules_manifest` that V1 reads, which until now had to be kept by hand. It lists every submodule (gitlinks first, then `.gitmodules`), asks GitHub through the `gh` client whether each one is public, and previews the manifest until `--write`. The file keeps its key order and its submodules' order; a run that finds nothing new leaves it untouched, `measuredAt` included. A submodule URL off github.com, a submodule with no URL, or no way to reach GitHub stops the run and writes nothing.
- V1's findings for a missing or stale manifest end with `next: spec sync visibility --write`.
- `[types.<name>] dir` keeps a type's documents in a directory of its own, relative to each owner's root, such as `adr/` or `proposals/` at the top of a repository, instead of `<[spec] dir>/<type>/`. Ids, citations, `spec new`, `spec mv`, every check, the census, translations, the language server and export treat them as before. spec.toml is refused when such a directory is absolute, climbs out of the owner, is the owner's root, overlaps `[spec] dir` or `[local] path`, is shared by two types or lies in another type's. Documents left in the spec directory after `dir` is set are reported by S3 with `spec mv <id> --write`, which moves them over.
- `[types.<name>] key = "number"` names documents `NNNN-<slug>.<type>.md` with ids `<type>:<owner>/NNNN`. `spec new` takes the owner's next free number, padded to four digits; `spec new --number N` picks one and is refused when it is taken.
- `[types.<name>] current` lists the statuses `spec find`, `spec context` and `spec audit` show without `--all`, so a type with its own lifecycle (draft, accepted, final, withdrawn) keeps its accepted and final documents in view. Without it, draft and active stay the current statuses. The help for `spec find --all` and `spec context --all` says so.
- `[types.<name>] ignore = ["README.md", "TEMPLATE.md"]`: globs, relative to the type's directory, of files there that are neither documents nor strays, so S3 and the census leave an index page or a template alone. It applies to a type kept in the spec directory too. A glob that is absolute, climbs out with `..` or does not parse is refused when spec.toml is read.
- The field kind `"url|link"` (`fields = { conformance = "url|link" }`) takes either an http(s) URL or a document id, alias or path; S8 reports a value that is neither.
- Dropping or changing a type's `dir` while documents remain in the old directory is refused by S3: `documents remain in former type dir <p>; move them with spec mv first`, each with `spec mv <id> --write`. The old directory is the one spec.toml at HEAD names; until the change is committed its documents are still read, so `spec mv` can take them to the type's new place. The finding is reported whatever range the check runs on, so the pre-commit hook stops the change.
- V1's `npm-files` and `cargo-include` detectors also look at a package's type directories (`[types.<name>] dir`), not only its spec directory: an npm `files` list or a Cargo `include` that takes in `adr/`, or a package with neither that ships it, is a published path.

### Fixes

- A nested project (`[owners] nested`) was still walked by four readers that start at the repository root: N1 read the files `[check] count_paths` matched inside it, the census counted its `[forbid] paths` matches as legacy paths, `[[assets]]` roots read its skills, rules and instructions, and V3 read its notes when an `[external]` root contained it. They now leave it out, as V1, L6 and Z1 already did.

## 0.6.2 - 2026-11-03

0.6.2 stops reading bash tests such as `[[ -f x ]]` and `[[ $a == b ]]` in code comments and scripts as `[[references]]`, and keeps the test suite off the user's own `roots.toml`. A link written with spaces inside its brackets, `[[ adr:x/1 ]]`, is no longer read; write `[[adr:x/1]]`.

### Fixes

- A bash test in a code comment or script, such as `[[ -f x ]]` or `[[ $a == b ]]`, was read as a `[[reference]]`. A `[[...]]` whose text starts with whitespace, `-`, `$` or `!`, or holds a shell operator after a space (`==`, `!=`, `=~`, `-eq`, `-ne`, `-lt`, `-gt`, `-le`, `-ge`, `&&`, `||`), is no longer a reference anywhere: L1, L6 and export read references the same way. Ids never contain spaces, so `[[ adr:x/1 ]]` with inner spaces is no longer a link; write `[[adr:x/1]]`.
- The test suite read the user's `~/.config/specfold/roots.toml`, so on a machine with one, tests of `spec doctor` and remotes failed. Every command the tests spawn now gets a temporary `HOME` and `XDG_CONFIG_HOME` and a `SPECFOLD_ROOTS` that names no file, unless a test sets one on purpose.

## 0.6.1 - 2026-11-03

0.6.1 fixes repository paths typed inside a public repository that `roots.toml` maps to a private spec root: they are read below the spec root's `[public]` path for that repository instead of from the spec root, so `spec new --governs src/a.rs` there places the document with that package's owner. A `[[root]]` entry may name that path with the new optional `public` key; an older binary ignores it.

### Fixes

- Run inside a public repository that `roots.toml` maps to a private spec root, a repository path (`spec new --governs`, `spec context`, `spec graph governs`, and the directory `spec new` starts from) was read from the spec root, so `--governs src/a.rs` placed the document at the root owner. It is now read below the spec root's `[public]` path that the repository is a copy of: the entry's new optional `public` key, else the only public path, else the one named like the repository's directory. When none applies, a path that does not exist under the spec root is refused and the message says how to name it.

## 0.6.0 - 2026-11-03

0.6.0 is a minor release because it adds configuration keys an older binary rejects (`[owners] nested`, a guard's `nested`), and because P1 now sees governs into a submodule owner that 0.5 left out, so a document that governs code of two owners is reported where it was not before. Documents about a product kept in its own repository and mounted as a submodule go to that product's spec directory again, `spec -C <dir> new` starts from the owner of `<dir>`, a workspace can declare the independent projects it mounts (`[owners] nested`) instead of turning rules off for them, a draft can be superseded, and ranged checks stop pointing at things outside their range.

### Upgrade notes

A workspace that turned P1, V1 and X1 off for an independent project with `[[check.override]]`, excluded it from `[cites]` and listed it by hand in a guard can write instead:

```toml
[owners]
nested = ["packages/cli"]   # its own spec.toml, documents and CI

[[guards]]
name = "nested-surface"
nested = true               # every [owners] nested project
```

`[owners] nested` and a guard's `nested` are new keys, so an older `spec` refuses a spec.toml that uses them.

### Behavior changes

- A submodule an owner kind claims (`apps/*` over a product kept in its own repository, with or without its own spec.toml) is that owner's code again: `spec new` and `spec mv` place a document governing it in that owner's spec directory, and P1 reports one left at the root, where 0.5.0 and 0.5.1 kept it at the root. A submodule no owner kind claims (vendored code) is still another project. Fix: `spec mv <id> --owner <owner> --write`, as P1 prints it.
- `spec new` without governs that decide an owner starts from the owner containing the directory it runs in, so `spec -C apps/brand new plan` is `plan:brand/…`. Before, it was always the root owner (a relative `--governs` was already read from `<dir>`).
- Status may move from draft to superseded once a newer document names it in rel.supersedes (T1 still requires one), so `spec new <type> --from <draft>` works and a draft a later document replaced records that instead of being archived. `spec set <draft> status=superseded` without a successor names both ways: `spec set <newer> rel.supersedes+=<draft> --write`, or `spec new <type> --from <draft>`.
- D1 stays quiet about a document when a change note in the range governs a path inside what the document governs (a note on a source file speaks for its test beside it). When a note in the range does not, D1's fix links it (`spec set <note> rel.depends_on+=<id> --write`) instead of writing a second one.
- The optional `spec check --write-baseline` hint counts only baseline entries the run judged: inside a staged or ranged run's changed files and checked documents, and of the rules that ran. A ranged run with nothing in range no longer suggests it.

### Added

- `[owners] nested`: independent projects mounted in the repository. A nested project is never an owner, its documents are not read (so its ids never clash with an owner's), governs into it are another project's (P1, L5), V1, L6 and Z1 do not walk into it, a guard's `public = true` leaves it out, and one with a spec.toml is the read-only remote named after its last path segment.
- A guard's `nested = true` reads every nested project, so the list is kept once in spec.toml.
- `spec explain status` (alias `lifecycle`): every type's statuses and where each may move, from the configuration in force. The `spec explain` listing names the topics beside rule ids.
- `spec verify --help` documents `--changed <base>` as a pre-push gate: it runs only sources of truth the change reaches (the document itself, its governed code or a path its command names), and every one when a `[verify] full_run_on` path changes.

## 0.5.1 - 2026-11-03

0.5.1 fixes P1's suggested move: since 0.5.0 P1 leaves governs inside a submodule or another project out of the owner decision, but `spec mv` and `spec new` did not, so the suggested `spec mv` moved nothing. P1's fix now names the owner, `mv` and `new` decide as P1 does, `spec fix` rewrites a bare path and its wikilink on one line in one run, and L6 caches the references of unchanged files for faster whole-tree checks, with finer `SPECFOLD_TRACE` timings.

### Behavior changes

- Since 0.5.0, P1 leaves governs inside another project (a submodule, a remote checked out in the repository, or `<remote>:<path>`) out of the owner decision. A document governing such a path beside its own code, for example `apps/billing` and the submodule `packages/commerce`, now belongs to the narrower owner (`billing`, not the root) and P1 reports it where 0.4.0 did not. Fix: `spec mv <id> --owner <owner> --write`, as P1 now prints it, moves it to that owner and its `[check] baseline` entries follow. `spec explain P1` says so. 0.5.0 listed this only under Added.

### Changed

- L6 reads cited files in parallel and, for whole-tree runs, reuses each unchanged file's references from the cache (B2). A file is read again whenever it changed or a path in it may now name a document, so a cached run reports what an uncached one would.
- `SPECFOLD_TRACE` splits L6 into listing, reads (disk, index or cache, with bytes and time), remote corpus loads and matching, X1 into selection, commands and the slowest commands, and times the other-owners pass of `spec check`.
- Documented that `[check] baseline` is one file per spec.toml, shared by every owner in it (N1).

### Fixed

- `spec mv <id> --write` (P1's fix) and `spec new` decide the owner the way P1 does, leaving governs inside another project out; `mv` reported success and moved nothing, so P1 stayed, and `new` placed such a document where P1 then failed it (C263, N4). P1's fix now names the owner (`--owner <owner>`), so it also works with 0.5.0. `spec mv` says how many other documents citing the moved one it rewrote and that files outside documents are left to L6; the alias table only has rows already pointing at the old id retargeted.
- `spec fix --write` rewrites a path written both bare and as `[[path|label]]` on one line in one run; it fixed only the wikilink and `spec check` failed again on the bare path (C264).

## 0.5.0 - 2026-11-02

0.5.0 adds a pre-push hook (`spec hook install`), per-path rule levels (`[[check.override]]`), `[check] d1 = "specific"`, per-commit checks (`spec check --commits`), submodule and remote document support, private roots for public repositories and finer tracing. A staged or ranged check now reports links left pointing at deleted documents, a write's undo no longer uses `git stash`, and several refusals and exit codes are stricter; see Behavior changes.

### Upgrade notes

Every new key below is opt-in; with none of them set, results stay the same apart from the fixes
listed under Behavior changes. Recommended after upgrading:

```toml
[check]
d1 = "specific"   # D1 asks only the most specific document governing a changed file
```

Also worth a look: `spec hook install` (preview) then `--write` for a pre-push gate on
`spec check --owners --changed`; `[spec] submodule_remotes = true` when submodules carry their own
spec.toml; `[check] remote_status = true` when you depend on documents in `[remotes]`; and
`~/.config/specfold/roots.toml` to keep a public repository's documents in a private root.

### Behavior changes

- A staged or ranged `spec check` that deletes documents now reports links left pointing at them (L1); before, such a commit passed with dangling links (N2).
- `spec new --from <id>` and `spec set <doc> rel.supersedes+=<id>` refuse (exit 2, nothing written, preview included) when another document already supersedes `<id>`, naming that successor: a second one failed T1 (C246).
- `spec export markdown` refuses (exit 2, also with `--dry-run` and `--yes`, nothing written) when `--out` already holds a file at a path it would write that no earlier export listed, naming it under `not_exported`: such a file was overwritten without notice (C251).
- `spec export` refuses (exit 3, nothing written) when an exported document's file is not UTF-8 text, naming the file; it was exported with an empty body (C252).
- A failing store command (`[files.store] kind = "command"`) exits 3 (environment) instead of 2; with nothing on stderr the message names the command and its exit status (C250).
- A write's `undo` no longer uses `git stash`, which every worktree of a repository shares: files the write created are removed with `rm -rf --` and tracked files come back with `git restore --`; uncommitted edits are still copied back from `.specfold/trash` (E2).

### Added

- A preview from `spec new` or `spec set` without `--write` ends its text with a `NOT WRITTEN: …` line after `next:`, and JSON gains `preview: true` beside `written: false`, so a reader of the last line cannot take it for a write; the exit code stays 0 (E1).
- Rule I3 lets the alias table grow in a `spec check --changed <base>` range when a commit in it carries the trailer `Specfold-Import: yes`, so an import needs no environment variable in CI; `SPECFOLD_IMPORT=1` still works, and `spec import` names the trailer (E8).
- `[check] d1 = "specific"` makes rule D1 ask only the most specific document governing a changed file, so an overview or census governing a whole tree no longer warns beside the narrower document; the default `"all"` keeps the 0.4 behavior, and an unknown value is refused when spec.toml loads (C2).
- `[[check.override]]` with `paths`, `rule` and `level` (`off`, `warn`, `error`) sets a rule's level for findings in files under those globs, after `[check.severity]`; the last matching entry wins, and its globs are checked when spec.toml loads (D2).
- `spec hook install` previews, and with `--write` writes, the git pre-push hook; an existing hook of another tool is refused (exit 4). `spec check --owners` (with `--changed`/`--staged`) fails only on errors of the owners the change touches and reports other owners' errors (owner, path, submodule) in `other_owners` without failing.
- `spec check --commits <sha>...` checks each commit on its own (the files it changed, read as they are now) and counts per commit the new errors against those the baseline holds.
- `[remotes.<name>] paths` lists more places a remote may be checked out; the first on disk wins. Governs into another project (`<remote>:<path>`, a submodule, or a remote checked out inside the repository) are external: P1 and L5 skip them, D1 still matches them.
- `[spec] submodule_remotes = true` registers submodules that carry their own spec.toml as read-only remotes (`child:<id>`), and `spec context` shows the submodule's owner and documents for paths inside it. Off by default.
- `spec show <id> --in <repo>` reads a document from another repository, read-only (same as `-C <repo>`; `--root` also accepted); otherwise `<prefix>:<id>` resolves through [remotes], then the `[prefix]` table of the user-level roots.toml, and an unknown prefix is an error naming it.
- `[check] remote_status = true`: rule L3 warns when a relation names a remote document that is superseded, archived or rejected in its repository, and names the successor. Off by default.
- A public repository with no spec.toml can keep its documents in a private directory mapped in a user-level roots.toml (`$SPECFOLD_ROOTS` or `~/.config/specfold/roots.toml`); commands run in the repository read and write there and nothing is written in the public tree.
- B2: `SPECFOLD_TRACE=1` now also times the scope, each rule, baseline matching and output; L6 looks up each remote citation target once per run.

### Changed

- D1 reads a moved submodule pointer as the files changed inside it; the pointer path itself no longer counts as a change. When the submodule objects are missing, the whole directory counts and D1 warns: next: git submodule update.
- N1: `spec mv` to another owner keeps the document's baseline entries held under the new path (regression test).
- N2: `spec check --staged` (and ranged runs) on a change that deletes documents now reports links left pointing at them (L1), found in one pass over the links; unrelated old dangling links stay out of scope.
- N3: [verify] full_run_on no longer runs every command for a spec.toml edit that only touches [remotes] or [check] baseline; when a full run happens, one stderr line says which path triggered it.

### Fixed

- `spec fix --write` rewrites every citation of a path on one line (`X p.md Y p.md`, `[[p.md|a]] … [[p.md|b]]`); it fixed only the first, so the next `spec check` failed again (C261).
- A `--write` run from a subfolder without `-C` gives an undo (and shell `next`) that starts with `cd <up to the root> &&`, so it works where it was typed; it named root-relative paths that removed nothing or failed there (C262).
- `spec check --commits <sha>` on a repository's first commit checks it against the empty tree; it failed (exit 2, `cannot read commit`) because that commit has no parent (C260).
- `spec edit` on a superseded document points at the document now in force (`spec edit <successor> …`, or `spec new <type> --from <successor> --write` when it is active) instead of a second `--from` of the old one (C246).
- `spec guard --write-baseline --yes` prints `next: git add <the written baseline files>`, shell-quoted, instead of a `<baseline files>` placeholder (C247).
- `spec guard --write-baseline --yes` with several guards measures them all before writing any baseline and does not count this run's own baseline files as uncommitted: it wrote the first and refused the second, leaving a partial write; `next` lists every written file (C254).
- The non-UTF-8 export refusal points at `spec explain S1` and names `iconv -f <encoding>`; its `iconv` next had no source encoding, failed on those files and left a `.utf8` file behind (C253).
- The editing guide puts a table in `Steps` before its `spec edit --row` example, which failed (exit 2, no table) on the template plan the guide creates, and runs the whole-body replacement last (C255).
- `spec explain S1` says how to convert a file that is not UTF-8 (`iconv -f <encoding> -t UTF-8 <file>`), as the non-UTF-8 export refusal and the export guide promise (C256).
- `spec fix --rule L2` rewrites a path written as a reference, `[[path]]` or `[[path|label]]`, to `[[id]]` or `[[id|label]]`; it wrote `[[[[id]]]]`. `spec mv` rewrites such cites the same way (C257).
- A path that does not exist yet (`new --governs`, `context`) given from a subfolder resolves in that subfolder; it was taken from the repository root, so the document governed a path that did not exist. Paths outside the repository are still refused (C258).
- `spec export markdown --out` refuses a symbolic link to a missing folder (exit 2, also in preview), naming the link and a `mkdir -p` for its target; the preview passed and the write failed with exit 3 without a path (C259).
- `spec mv` writes only what changes: documents that need no rewrite are left byte for byte, and a referring document's frontmatter keeps its quoting and order, with only the reference renamed; it re-rendered every document's frontmatter and dropped quotes (E3).
- `spec mv` moves the document's `[check] baseline` entries to its new path (a bundle's too), so its known errors stay held; they showed up as new. The `--write-baseline` next after fixed errors is marked optional, as it only lowers the baseline (D2).
- `spec set --help` lists the status values of each built-in type, and `spec schema <type>` prints a `statuses:` line (JSON `status_moves`) with the statuses each one may move to (E4).
- `spec check --changed <base>` and `--staged` print the base..head they compared with the resolved commits and a `rerun:` command, and JSON gains `range` (`base`, `base_commit`, `head`, `head_commit`), so a CI gate can be reproduced locally (C4).
- The user cache directory (`~/.cache/specfold`, `$SPECFOLD_CACHE`) no longer grows without bound: a file is touched when read, and at most once an hour a run removes files unused for 30 days, temporary files a crashed run left, and then the least recently used ones while the directory holds more than 64 MB (B4).
- `spec guard --range <r> --net` judges a range by its net change: a version one commit writes and a later commit in the range takes back is skipped (it still enters history, so the default stays per commit). A gitlink (submodule pointer) a range moves is no longer read as file content (F3).
- `spec new --depends-on` takes a comma list (`--depends-on a,b`), and `--depends-on-file <path>` reads the ids one per line (blank lines and `#` comments skipped, `-` for stdin); duplicates collapse (E6).
- `spec check <folder>` reports the documents under that folder, and a folder with none is refused with a next step instead of reading as an empty, passing check; `spec fix <folder>` follows (B2).
- The first `spec new --local --write` in a repository where `.spec.local/` was not yet ignored prints an `rm -f` undo; the `git stash` undo it printed did nothing once the exclude was written (C248).
- `spec attach` with a store uploads every file before copying anything into the bundle, so a failed upload leaves the bundle and the document as they were (C249).

## 0.4.0 - 2026-11-01

0.4.0 makes every write command preview by default: `spec new` and `spec set` now write only with `--write`, like the rest, so add `--write` where scripts and CI create or change documents. It also adds coverage audits, decision-maker import, `[check] link_ignore` and safer `--write` undo for files with uncommitted edits, and fixes about 100 issues across checks, hints and refusals.

### Behavior changes

What an existing command does differs from 0.3.0; check scripts and CI that call these.

**`spec new` and `spec set` now only preview without `--write`: add `--write` to every script, CI job and agent instruction that creates or changes documents with them.** Like every other write command, a run without `--write` (or with `--dry-run`, which does the same) writes nothing, shows the change with its diff, and exits 0 with `next:` naming the same command with `--write`; `--json` reports `written: false`. Their hints, help, docs and agent skills now give the `--write` form. The 0.3 stderr warning is gone.

`spec check --write-baseline` with `--rule` or `--skip` is refused with exit 2: a baseline is recorded from a full run only (C181).

Two or more `[[guards]]` with the same `baseline` file are refused when the config loads (exit 2, naming both guards): each guard's `--write-baseline` used to overwrite the other's entries (C184).

A `--write` (fix, edit, set and the rest) over a tracked file that already has uncommitted edits first copies it to `.specfold/trash/<timestamp>/`, and its `undo:` copies that back instead of `git stash`, which also took the user's own edits; the preview names such files. Files without uncommitted edits keep the `git stash` undo (C183).

`-C <dir>` now resolves relative path arguments against `<dir>`, and `next` commands include `-C <dir>`.

Write previews show an update's changed lines as unified-diff hunks (`@@ -old,n +new,m @@`): changes with an unchanged line between them, such as the refreshed `updated:` line and an edited section, are separate hunks instead of one block. In `--json`, update items carry `hunks` (each with `line`, `old_line`, `before`, `after`) in place of the top-level `before` and `after`; `line` is still the first changed line.
`spec sync --prune` previews name the trash folder `.specfold/trash/<timestamp>/` instead of the current second, so a preview and the refusal of the same write agree; the write itself uses the second it runs in and prints the real path. The pruned-files note names `.specfold/trash/`.
`spec check --rule`/`--skip` refuse (rc 2) a rule id that does not exist, as `--fail-on` does; a lower-case id is pointed at its upper-case form (C132).
`spec fix --pick` refuses (rc 2) an id that is not one of the finding's choices, listing them (C146).
`spec log --since` must be a real `YYYY-MM-DD` date, and `spec log --type`, `spec find --type` and `spec find --status` must name a known type or status; others are refused with rc 2 (C148, C153).
`--limit 0` is refused (rc 2) by every command that takes `--limit`; it showed nothing and its `--offset` hint pointed at itself (C152).
`spec new --governs` and `spec context` refuse (rc 2) an empty path or one outside the repository, instead of recording it or suggesting `spec new --governs` for it (C130).
A guard whose `range` is not `staged`, `push`, `all` or a git range (`a..b`) is refused by every command that loads `spec.toml`, naming the guard; `spec doctor` reports it as a `config` finding (C141).
- An id held by two files (I1, e.g. a `.spec/` and a `.spec.local/` copy) is refused (exit 2) by every command that takes a document, listing both paths; name one by its path. `spec doctor`'s fix names the path (C139).
- `spec edit --section`/`--new-section` refuses (exit 2) text holding a heading at the section's level or above, which would start or duplicate a section; deeper headings and fenced code are fine (C125).
- `spec import --apply --write` refuses (exit 4) while rows marked `!` still need a decision, lists them and suggests `--force`; the new `--force` imports anyway. Previews are unchanged (C155).
- `spec attach --into` refuses (exit 2) an absolute folder or one with `..`; it used to write outside the bundle (C142).
- `spec new skill|rule|agent` refuses (exit 2) a title with no ASCII words unless `--slug` is given, and a `--slug` that is not kebab-case (C147).
- `spec init` refuses (exit 2) an `--owner-kind` with an empty pattern or template, a `{n}` beyond the pattern's `*`s, or a suffix other than `:manifest`, and a `--root` that is not an owner id (C140).
- `spec set <id> title=` refuses (exit 2) emptying the required title (C128).
- `spec export … --dry-run` previews and writes nothing (it exported before): it lists `files` and, over an earlier export, `replaces` with exit 0; a plugin exporter is not called. `spec check -q` now shows config warnings too (C114, C115, C116).
- `spec set <plan> status=archived --write` refuses with exit 4 while the plan has open tasks and lists them; `--force` archives anyway, and `--dry-run` reports them with exit 0.
- Exit code `4` (CLI-17): a write flag was given but a safeguard refused it, so nothing was
  written (`--write` over `[write] max_files`, `sync --prune` without `--yes`, a hand-edited
  copy without `--force`, `export` over an earlier export or `attach` to the store without
  `--yes`). These exited `0` before.
- `spec set <id> key=[a, b]` stores a list, not the string `"[a, b]"`.
- `spec sync --prune --write --yes` no longer deletes: each pruned file moves to `.specfold/trash/<stamp>/` (ignored by git), and the undo line copies it back (`cp -Rp .specfold/trash/<stamp>/. .`), so a file never committed can be restored. The undo of a sync or copy lists only the files written, not their sources; a successful sync ends with `next: git status --short` (C100, C101, C106).
- `spec check --write-baseline` without `[check] baseline` says what to add to spec.toml before previewing, with `next: spec explain config` (C102). `--dry-run` is accepted on every command guarded by `--yes` or `--write` and writes nothing: check and guard ignore it, import previews even with `--apply` (C120), and export previews instead (C103, C114). An export whose `--out` is outside the repository suggests `ls <out>` instead of `git status` (C104).
- An invalid spec.toml points to `spec explain config` (C106).
- Overwrites need ownership or `--force` (CLI-4): `spec sync assets --write` overwrites a copy file only when its content is a version its source has had (git history or now); a hand-edited copy needs `--force`. `spec fetch` leaves a different existing file alone and fetches nothing unless `--force`. `init` upgrades and `export` are unchanged.
- Bulk writes are bounded (CLI-7): `[write] max_files = 50` (0 = no bound). When `spec mv`, `fix`, `sync` or `import` would change more files, the preview says how many and `--write` alone writes nothing; narrow the scope or add `--yes` (new on mv, fix and import).
- One meaning per shared flag (CLI-11): `spec guard --tree` (was `--all`), `spec find --body` (was `--text`), `spec init --owner-kind` (was `--owner`). The old names keep working as hidden aliases with a stderr warning; help JSON lists them under each flag's `deprecated_aliases`.
- `spec --help` and `spec help` list the 12 core commands (context, find, show, graph, new, set, edit, check, guard, fix, explain, init); `spec --help --all` / `spec help --all` list every command. `spec help --json`, `--markdown`, `--llms` and MCP still describe every command; JSON adds `core`.
- `spec guard --write-baseline` without `--yes` previews the hit counts it would record.
- CLI conventions CLI-1–CLI-16 (AGENTS.md, `tests/cli_contract.rs`). Actions that delete,
  overwrite or send files out now need `--yes` besides their write flag; without it they write
  nothing and `next` shows the command with `--yes`: `spec sync assets --prune --write`,
  `spec attach … --write` when a file goes to the store, `spec export markdown` replacing an
  earlier export in `--out`, and `spec check`/`spec guard --write-baseline`.

### Added

- `spec audit --kind coverage`: with `[audit] coverage_types = ["sot"]`, lists each `{#ANCHOR}` heading of a current document of those types that no other document cites as `[[<id>#ANCHOR]]`. Off by default.
- Import keeps who decided: MADR `decision-makers`/`deciders`, `consulted`, `informed` and MADR 2/Log4brains `* Deciders:` body lines become `decision_makers`, `consulted` and `informed` lists, now declared `adr` fields (no S1 warning).
- `[check] link_ignore`: globs of link targets rule L8 skips.
- A config warning when `require_when` names a status the type does not have.
- A config warning when `[audit] coverage_types` names a type that does not exist.
- Rules L8 and L9 (warn). L8 checks plain Markdown links and images offline: a relative path
  must exist and a `#fragment` must match a heading's GitHub slug (repeats get `-1`, `-2`) or a
  `{#anchor}` in the target file; URLs and ids are skipped. L9 flags an image without alt text.
- New rule S8 (warning): a field that `require_when` requires for the current status must hold a usable value — not a placeholder (`[types.<t>] placeholders`, default `TBD`, `Pending`, `TODO`, `?`), of the kind declared in `fields = { approvers = "people", resolution = "url", review_by = "date", decision = "link" }`, and not shared within a `distinct = [["authors", "approvers"]]` group. `fields` as a list works as before.
- `spec help --json` marks each command's `deprecated_aliases` (`name`, `use`, `since`). A deprecated name keeps running the new command and warns on stderr (none yet).
- `spec set ID key=` with an empty value deletes the key (an emptied `rel` is removed too).
- D1 also counts staged deletes and the old paths of renames (`p (removed)`). Its fix is a runnable `spec new change ... --depends-on ID --write`; `spec explain D1` points to `spec check --staged --rule D1`. A staged/changed run without documents says so in its summary.
- `spec new --depends-on ID` (repeatable) writes `rel.depends_on`.
- `spec export` reports attachments it did not scan for secrets (`not_scanned`); binary files no longer get the `scan_max_bytes` hint. Success `next` is `git status --short -- <out>`.
- `--dry-run` on every write command (`edit`, `mv`, `fix`, `init`, `attach`, `sync`, `audit`;
  `import --plan` takes it as an alias; `new` and `set` keep theirs).
- `spec help --json` gives each command a `risk`: read, write, destructive or external. MCP tools
  carry the matching `annotations` (readOnlyHint, destructiveHint, idempotentHint, openWorldHint).
- Writes report an `undo` command (`git stash push --include-untracked -- <paths>`).
- Rule D1 (warning, `spec check --staged` and `--changed` only): code changed under an active
  document's `rel.governs` while neither the document nor a `change` note naming it changed.
- Rule U2 runs the built-in secrets check (the one `spec export` always applies) over every
  document file, so the commit hook (`spec check --staged`) refuses what export would refuse.
  `spec guard secrets` runs it over any range, and `spec guard` with no secrets guard configured
  includes it. A configured `secrets = true` guard keeps reporting through U1 instead.
  Hits in local (git-ignored) documents are warnings; in committed documents, errors.
  U2 also reads each document's text attachments kept in the repository (up to the new
  `[files] scan_max_bytes`, 1 MiB by default; binary files are skipped), so a secret attached
  with a warning keeps being reported by `spec check` and `spec guard secrets`. `spec export`
  reads the same attachments of the documents it exports and refuses on a hit.
  Attachments it skips are named in one U2 warning (and a `not_scanned` line in
  `spec guard secrets`) that points at raising `[files] scan_max_bytes`.
- `spec attach` runs the built-in secrets check on every file, with no `[[guards]]` needed: a hit
  refuses a store upload (`--allow-hit secrets` lets it through) and warns for a repository file.
- A slug id (`plan:root/payment-rollout` for a timestamp-keyed plan) resolves in `[[…]]`
  references, Markdown links, export and `spec find`; L1 suggests the canonical id.
- `spec help <command>` shows the command's notes (limits, settings, what a refusal means)
  after its arguments and examples; `--markdown` and `--json` (`notes`) carry them too.
- The attachments guide, the config reference and `spec help attach` show a `[files.store]` example.

- Built-in secrets (`secrets = true` in a guard) now find connection strings with a password
  (`scheme://user:password@host`, any scheme: postgres, mysql, mongodb, redis, amqp …) and
  three-part JWTs. Not flagged: example and loopback hosts (`example.com|org|net`, `*.example`,
  `*.test`, `*.invalid`, `localhost`, `127.*`, `::1`, `0.0.0.0`); placeholder passwords
  (`${VAR}`, `$VAR`, `%VAR%`, `{{var}}`, `<var>`, one repeated character such as `xxxx`, words
  such as `password` or `changeme`, a password equal to the user name such as
  `postgres:postgres`, fewer than 4 characters); and the jwt.io sample token.
- `spec attach` runs every guard that reads content (secrets, denied terms or patterns, denied
  files) over files bound for the store before uploading; an error-level hit refuses, a warn
  hit is shown, and `--allow-hit <guard>` lets one guard's hits through. Matched values are
  never printed.
- `spec export` runs the built-in secrets check, and the guards marked `public = true`, over
  what leaves (the built-in tree, or the source files of the documents a plugin receives) and
  writes nothing, nor calls the plugin, on an error-level hit. The secrets check runs even when
  no guard is configured; `--no-guard` skips the check and the guards.
- Rule L1 warns about a Markdown link whose target is a document id (`[text](plan:root/…)`)
  and offers `[[id|text]]` (`spec fix --rule L1 --write`); the built-in export rewrites the
  ones that resolve into the target's link.
- A timestamp-keyed document resolves by its id with the slug in place of the timestamp:
  `plan:root/payment-rollout` names `plan:root/20261030020644`.
- `spec export markdown` ends with a next command, and its missing `--target`/`--out` and
  non-empty `--out` errors offer a runnable one. The export guide documents how same-named
  files get `-2`, `-3`.
- The Markdown source of the export guide is published at `/guides/export/index.md`.
- `spec mcp` replaces built-in secret matches with `[redacted: <pattern>]` in tool results and
  reports the count as `redacted`; `[mcp] redact = false` turns it off. `spec edit` and
  `spec set` refuse text holding a redaction marker the document does not already hold.
- `spec export markdown --target obsidian|mkdocs|docusaurus|github-wiki --out <dir>`: a
  built-in exporter that writes plain Markdown with each target's links, flattened
  frontmatter, a `.specfold-export.json` manifest, and a report of references written as text
  (`--fail-on unresolved` to fail instead). `--local` adds `.spec.local` documents; `--banner`
  names each page's source. The name `markdown` is reserved for it.
- Exporter plugins can declare `wants: ["body", "links"]` to receive each document's body,
  `source_rev` hash and resolved references with byte spans; past `--max-bytes`, bodies come as
  `body_path`.
- `spec graph consumers` prints a header, a count and scope footer, and `searched` in JSON.
- `spec help lsp` takes `--dir` and points to the editor setup guide.
- `spec new` warns when the slug leaves out words in another script ("결제 비교 Gateway" gives
  `gateway`), not only when most of the title is lost.

### Fixed
- `spec import --apply --write` of a CRLF source writes the new document CRLF throughout, its generated frontmatter included, instead of LF frontmatter over a CRLF body; LF sources stay LF (C243).
- A usage error missing some other required option (`spec edit <id> --cell S=x --text x` without --row) no longer suggests `spec edit <id> <id> ...`; it points to `spec help <command>`. `--format json` next to an option left without its value is no longer rewritten into a rerun that fails the same way (C241).
- `spec attach` refuses (exit 2, nothing written) the document's own file, or a file that would land on its bundle index name, which used to record a hash that could never match (C239).
- A heading's optional closing `#` run (`## Context ##`) is dropped from its text, so the outline shows "Context" and `[x](#context)` links pass L8 (C240).
- A line indented four or more spaces, or starting with seven or more `#`, is no longer read as a heading: outline, `show/edit --section`, edit's heading guard, required sections (S7) and anchors share one CommonMark heading parser (C238).
- `spec.toml` regexes and globs (`[verify] serial`, `full_run_on`, `[forbid]`, `[cites]`, guard and asset paths) are checked at load: a bad one stops with its line (exit 2) instead of being dropped. An empty or missing `[verify] shell` is reported by `spec doctor`, and `spec verify` names the shell and points to `spec doctor` (C237).
- Language tags compare case-insensitively in `spec census --translations` and R1's one-translation-per-language check, as `spec new --translation` does; `--lang` that is not a language tag exits 2 (C236).
- `spec doctor` on a spec.toml that does not load says to fix it at the line TOML names; `spec init --upgrade` on such a file fails with exit 2 instead of calling it current (C235).
- `spec mv` of a bundle document: the undo stashes the old and new folder and runs cleanly, and relative links to the bundle's attachments follow the move (C233, C234).
- Release notes come from the CHANGELOG section for the tag, falling back to the commit subjects since the previous tag.
- `spec help new` examples and the `spec agents` lines that start documents carry `--write` (C232).
- `spec guard --range A..B` reads files at `B` (HEAD when empty) instead of the checkout, and also reads every version a commit in the range wrote, so a value added and later removed inside the range still fails (C230, C231).
- Suggested next commands write option values starting with `-` as `--opt=value`, put such words after `--`, and a usage error's next keeps `-C <dir>` (C229).
- C227: every `spec set` that a fix, next, rule explanation or help example suggests carries `--write`, including both steps of the T1 fix for a draft, so it still writes once `set` previews by default
- C226: "section '…' matches N headings (line …)" from `spec edit` and `spec show --section` names file lines, not body lines
- C223: `spec set <doc> updated=` takes only a date, an RFC 3339 time or `today` (rc 2 otherwise, preview included), refuses `updated=` as it does `title=`, and its next runs S5
- C224: `spec mv` counts a referring document once when both its links and its rel lines change, in the preview, the write and --json
- C225: the undo of `spec attach --write --yes` over other content also puts the document file back, so one `cp -Rp` restores the files list and the replaced files
- C220: `spec guard --range` refuses an empty value and `..X` with their own message (rc 2, next `<base>..HEAD`); the `<rev>..HEAD` suggestion is built only for a single revision
- C222: `spec export markdown` in a repository with no documents creates the folder with the manifest alone (rc 0, next `spec new`) instead of a raw os error
- C221: `spec export markdown --out` resolves the nearest existing folder through symbolic links, so a link into `.spec`, `.spec.local` or `.git` (or one containing the repository) is refused like the plain path
- C216: `spec guard <unknown>` lists `secrets (built-in)` among the guards it has, with next `spec guard secrets`
- C214: `spec fix` resolves its targets like `spec check` (a missing file, a directory, a non-document or `:abc` is rc 2; ids are accepted)
- C204: T1 on a draft names the two-step fix (`status=active --write && status=superseded`), and T1 and `spec set status=superseded` ignore a cross-type `rel.supersedes` that L3 rejects
- C213: `spec graph chain` walks a supersede cycle once, reports `current: null` ("a supersede cycle, nothing is current") and points at `spec check --rule T1`
- C212: `spec census --translations` rows are paged items (--jsonl, --limit, --offset), and `spec graph --jsonl` streams one row per node, edge and governed path
- C211: `spec import` walks sources in path order, so records sharing a date get ids in file-name order on every filesystem
- C210: `spec init --owner-kind` and spec.toml refuse an owner pattern segment that mixes glob characters (`**`, `svc-*`) with rc 2, and {N} counts whole `*` segments
- C207: `context` and `graph governs` on a folder also list documents whose governs path or glob lies inside it, and no longer suggest `spec new sot` then
- C206: concurrent `spec new` runs reserve their timestamp id with create-new and take the next second on a clash; I1's explain gives a repair path for timestamp ids
- C201: inline code spans close only at a backtick run of the same length (CommonMark), so a link after ``a ` b`` is checked and counted
- C200: S1 reports a title that is not a non-empty string and S4 a status that is not a string; `spec set title=[x, y]` writes quoted text, not a list
- C199: set, edit and mv keep a document's leading UTF-8 BOM; the preview no longer shows line 1 changing
- C198: a section name picks an exact heading or {#anchor} before a heading that only starts with it; several prefix matches or duplicate headings are rc 2 listing them
- C215: an argument that is not UTF-8 is rc 2 with the argument named, instead of a panic
- C218: `spec help --markdown`/`--llms` put `--flag` words in prose in code spans, so the docs site no longer renders `--write` as an en dash
- `spec guard --range <rev>` without `..` is refused rc 2 (next: `--range <rev>..HEAD`), as the config already did; it used to scan the history of `<rev>` and pass the new commits.
- `spec edit --text`/`--file` refuses text that opens a code fence and never closes it (rc 2), which used to turn every later heading into code and hide sections and open tasks.
- Undo lines work for git-ignored paths (the local tier: `rm -f` instead of a stash git cannot reach) and for documents never committed (`set`/`edit` copy the old file to the trash instead of a stash that removes the whole document).
- `spec attach` no longer silently overwrites a bundle file with other content (repo or store): the preview marks it `replace`, the write needs `--yes` (and `--force` for a file the document does not list, as `spec fetch`), and the old file is copied to the trash with an `undo:` line.
- `spec mcp` refuses a tool argument whose type does not match the schema (a string for a boolean, a non-integer limit) and a positional value starting with `-`, so a value can no longer become a flag such as `--write` or `--yes`.
- `spec audit record` and `spec audit --record` accept `--slug` (validated like `spec new`), so a title with no ASCII words can be recorded; `--write` now prints an `undo:` line.
- A guard baseline that passes through a symbolic link into a folder that does not exist yet and back out (`lnk/sub/../.guard-base.json`) is compared where the write would land: the deepest existing part of the path is resolved before `..` is applied. Such baselines are refused as shared instead of overwriting another guard's baseline and creating `sub/` (C195).
- Two guards whose baselines reach one file through a symbolic link folder (`lnk/.guard-base.json` and `./.guard-base.json` with `lnk -> .`) are refused as sharing it: an existing folder is resolved before the paths are compared (C194).
- `spec graph --format dot` names nodes `d0`/`p0` with the text as `label`, like mermaid, so a governs path spelled like a document id no longer redeclares that document as a folder or lands its edge on it. Scripts that matched quoted id node names must match labels now (C190).
- `spec init --upgrade` reads a spec.toml that starts with a UTF-8 BOM (and keeps the BOM when it writes), so the upgrade `check` asks for no longer reports "is current" and loops (C191).
- `spec edit --new-section` refuses (exit 2) a name that is empty or blank, holds a line break, or starts with `#`, as `new --title` does, instead of writing an empty, doubled or `## ##` heading (C188).
- `-C <file>` is refused (exit 3) instead of running against no repository, and an empty `-C ` value points at the help of the command typed rather than an unrelated one (C193).
- `-C <subfolder>` now acts like `cd`: relative path arguments are read from it and rebased to the repository root (`context`, `new --governs`, …), and undo/fix shell commands run from the root (`git -C <root>`), so the printed undo works (C192).
- `spec export --local --no-local` is refused (exit 2) in either order instead of silently dropping the local documents the preview counted (C189).
- `spec context` and `spec check` hint `--governs` with glob characters escaped (`src/[[]a]/z.rs`), and `spec new --governs` escapes an existing literal path holding `[ * ? {`, so the document governs that file and not the ones a glob reading would match (C185).
- The shared-baseline check resolves `.` and `..` and paths under the repository root before comparing, so `x/../b.json` and `./b.json` count as one file (C186).
- Two writes in the same second no longer share a `.specfold/trash/<timestamp>/` folder: each write claims a fresh one (`<timestamp>-1`, `-2`, … when taken), so an earlier trash copy is never overwritten. This applies to edit, fix, set, mv, import and sync --prune (C187).
- `spec edit --row` with a key that several rows share now says so, lists their line numbers and points at editing the whole section; it asks for --section only when the rows sit in different sections (C182).
- `spec mv` rewrites reference definitions, angle-bracket and percent-encoded relative links too, and no longer touches links inside code (C180).
- `spec import --apply --write` now rewrites reference definitions, angle-bracket links and percent-encoded links (keeping the encoding), still skipping code; L8 also checks reference definitions (C180).

- `spec show <id> --body` cut by `--max-bytes` now continues with `spec show <id> --section …` instead of putting the body text where the id goes (C179).
- `spec new` with an option it does not have (`--tier local`, `--bogus x`) now points at `spec help new` instead of a next that repeats the same error (C178).
- `spec export markdown --dry-run` (and the replace refusal) now print a next that keeps `--banner`, `--local` and `--fail-on`, so following it writes what was previewed; `--no-guard` is still left for you to type (C177).
- Next steps and fix commands shell-quote every path and id through one function, so `spec context` and `audit` gap suggestions run as printed for paths with spaces, quotes, or non-ASCII names.
- Audit: `--kind stale` shell-quotes governed paths in its `git diff` next step.
- Audit: `--kind stale` suggests only `spec set <id> verified_at=HEAD` when `verified_at` is not a commit, instead of a `git diff` that cannot run.
- Help: `show` and `edit` examples name sections new documents have (`rule`, `Steps`).
- `spec context`: the next names `--section rule` only for a sot; other types get `spec show <id>`.
- `spec check --format sarif`: `artifactLocation.uri` percent-encodes each path segment (a space is `%20`).
- `spec init --upgrade`: a spec.toml from a newer version is refused with the same message and exit code as `spec check`, not reported as current.
- `spec init --upgrade`: a table header with a trailing comment (`[spec] # main`) is read as TOML reads it, so an old schema under it is raised as `spec check` asks.
- `spec fix --write` with nothing to fix says "no change" and reports `written: false`, with no empty undo line (as `mv` and `set`).
- `spec fix --rule`: an unknown or lower-case rule is refused (exit 2, "no such rule", upper-case hint) as in `spec check --rule`.
- `spec export`: a refused run's next keeps `--dry-run`, `--local`, `--banner` and `--fail-on`, so following it from a preview no longer writes.
- `spec new`: the draft-supersede refusal now names `spec new adr --title '…' --from <id>`, and the missing-`--title` next keeps `--from` and the other options given.
- C164: `spec mv` to the document's own id and path reports "no change" with `written: false` and no undo, as `set` does, instead of `0 change(s) written`.
- C163: with `-C <dir>`, shell commands in `next:` and `undo:` run from where you typed them: git ones get `git -C <dir>`, others `cd <dir> &&`; check `fix:` hints get `spec -C <dir>`. Output without `-C` is unchanged.
- C162: `new --title` and `set title=` also refuse U+0085, U+2028 and U+2029 (YAML 1.1 line breaks), as for `\n` and `\r`.
- C161: with `-C <dir>`, relative path arguments (`attach` files, `edit --file`, `import --map`, `export --out`, `audit --from`) are read from `<dir>` instead of the shell's directory, and `next:` commands keep `-C <dir>`.
- `spec new --title` and `spec set title=` refuse a title with a line break (exit 2, with a next
  command to give it on one line); it split the body heading and one-row-per-document lists.
- `spec export markdown` looks up relation targets by id instead of scanning every document for
  each one: 10,000 documents export in about 1 s instead of 4.8 s, with the same files.
A write preview of a very large change no longer runs out of memory: hunks are computed only while the compared region stays under about four million line pairs, and a larger change is shown as one hunk; 30,000 replaced lines had aborted (C158).
Preview hunk headers match `git diff -U0`: an empty side names the line before the change, a count of 1 is left out, and an insertion or deletion among repeated lines sits where git puts it; JSON `line` and `old_line` follow the same rule (C159).
The pre-push snippet from `spec hook print` no longer fails on a branch without an upstream: it compares with the merge-base of the default branch (`origin/HEAD`), and when there is neither it prints a note and skips (C126).
The `spec edit` preview diff on a CRLF document compares lines with their original endings, so it shows only the changed lines instead of the whole document (C157).
A refused `--slug` (e.g. `spec new skill --slug 'Bad Slug'`) is replaced in the suggested rerun instead of given twice (C156).
A failing `spec verify` suggests `spec show` with the failing document's id instead of a literal `<id>` (C129).
`spec log` suggests `spec show` with a real id, and no next when nothing was listed (C149).
`spec graph --format box` writes a cycle note on one line with ids only (C131).
`spec check --write-baseline` without `[check] baseline` now carries the reason in JSON `error` (C134).
LSP diagnostic messages keep a real line break before `fix:` instead of `\u{000A}` (C144).
The `spec fix` preview's next keeps `--staged`, `--pick` and the targets, so following it writes what was previewed (C145).
The usage-error next of `spec new` no longer takes option values as type or title, and keeps `--title`/`--governs` (C133).
A plugin that writes a lot to stderr no longer stalls until its timeout; stdout and stderr are read together and the error shows the last stderr line (C150).
A plugin that leaves a background child holding its pipes now stops at its `timeout_ms`; `spec plugins` reports a bad action before starting any plugin (C151).
- Writes keep a file's CRLF line endings instead of mixing in LF (C154).
- `spec mv` rewrites relative Markdown links to the moved file (fragment kept), and its next includes L8 (C137).
- `spec audit --record` cites findings as `[[id]]` so the record passes L2, and audit records are no longer reported as orphans (C136).
- `spec attach` previews and refusals keep `--into` in their next (C143).
- Code fences close only with the same character and at least the same length, so a ```` fence holding ``` lines or a `~~~` fence is read alike by every command (C135).
- `spec import` counts the alias table toward `[write] max_files` (C138).
- `spec fetch` downloads to a temporary file and replaces the target only after the checksum matches; on a mismatch it removes the temporary file, leaves the target alone and exits 3 (C127).
- `spec sync assets`: a path that is a folder on one side and a file on the other is named in the preview and the write alike (write refused, exit 4); `--prune` moves the copy's entry to the trash first. Folder errors name the path (C124).
- `spec import --apply --write`'s undo brings back source documents that were never committed: they are copied to `.specfold/trash/<stamp>/` before the write and copied back by the undo, alongside the `git stash` for committed sources (C123).
- `spec import --apply --dry-run` previews (rc 0, nothing written) instead of failing with a clash against `--plan`; `--dry-run` is listed in `spec help import`, and still refuses `--yes` (C120).
- `spec import --apply --write` lists the files it created, moved and updated (alias table included) and prints `undo:`; JSON gains `written`, `undo` and `changes`. With no source documents it writes nothing, not even the alias table (C121).
- `spec mv --write` on a document not yet committed offers an undo that works: a copy of the uncommitted file is kept under `.specfold/trash/` and the undo removes the new path and copies it back, instead of a `git stash` that failed on the old path and left a stray stash (C122).
- `spec set` with values the document already has writes nothing: it reports `no change`, exits 0, and neither bumps `updated` nor offers an undo.
- `spec import` plans note body lines (`* Status:`, `* Deciders:`, `* Date:` …) that repeat values moved into frontmatter, and an H1 that keeps a number the title dropped.
- `spec audit` suggests checking open tasks (or `--force`) before archiving an active plan that still has them; `spec check`'s summary counts spec.toml warnings (`+N in spec.toml`, field `config_warnings`); a mistyped `[audit] coverage_types` entry gets a did-you-mean, and `spec doctor` points at the type name to fix.
- `spec mv` previews keep `--owner`, `--slug`, `--tier` and `--cited-paths` in the next command.
- After `spec set` changes a status or a required field, the next check includes S6 and S8.
- Nexts add `--force` (sync over a hand-edited copy) and `--yes` (fix over `max_files`); the S6
  fix names every missing field.
- Docs say `--owner-kind` where they still said `--owner`.
- An attachment that changed because a secret was added to it lists U2 before E1, and E1
  points at `spec explain U2` instead of suggesting to attach the leaky file again. Secret
  findings now come first among findings of their level.
- `spec help <command>` gives the first example as `next` without its column padding and
  `# ...` comment (`spec help guard` ended with the padded example line).
- `spec export` secret refusals name the source document file and line (not the exported copy)
  and suggest `spec guard secrets`.
- `spec find` with no current match suggests the same search with `--all`, runnable as written.
- `spec attach` writes `updated` as an RFC 3339 timestamp, like `spec new` and `spec set`.
- Refusing text that holds the mcp redaction marker now suggests `spec edit <id> --append`.

### Changed

- `spec new` and `spec set` accept `--write` (they always write).
- A missing-section error from `spec edit` and `spec show` no longer lists the H1 title.
- `spec new --translation` no longer suggests `--title` when the title comes from the source.
- An error that ends with a runnable `spec …` command offers it as `next`.
- Exporter plugins no longer receive `.spec.local` documents unless `--local` is given; edges to
  them are left out and references to them arrive unresolved (`reason: "not exported"`).
- `spec edit --text`, `--new-section`, `--row` and `spec new --title` take values that start with
  `-`, such as `--text "- [ ] wire gateway"`.
- `spec edit --text -` is refused and points to `--file -` instead of writing a lone `-`.
- A file that is not UTF-8 is reported by `check` (S1), `fix` and `show` with its path and line,
  instead of "no frontmatter block".
- After `spec set <id> aliases=…`, the suggested check includes I2 (duplicate aliases).
- `spec edit --section` on a missing section offers the `--new-section` command as `next`;
  `spec graph --format json` says JSON output is `--json` and offers that command.

## 0.3.0

### Added

**Editors and automation**
- `spec lsp`: a language server over stdio. It reports check findings as diagnostics, checks
  unsaved buffers, offers `spec fix` replacements and each candidate (L1, L2) as quick fixes,
  runs only the `--write` fix commands it offered, and reuses the last check while nothing
  changed. Setup for Neovim, Helix and VS Code is in the editing guide.
- A composite GitHub Action that installs a verified release and runs `spec check`, with a
  merge-base comparison and `--fail-on`.
- `--max-bytes` output budget for lists and MCP (MCP default 40000).
- `cargo binstall specfold` downloads the release archive instead of compiling.

**Checking**
- `spec check` formats `github`, `sarif`, `gitlab`, `rdjson` and `editor`; `--summary`, `-q`,
  `--new` and `--fail-on`.
- `spec check <FILE|ID>...` reports only the named files or documents; `--stdin-path` checks an
  unsaved buffer, including a new file.
- New rules:
  - A1–A3: agent assets (skills, rules, subagents, instruction files).
  - A4: machine-local absolute paths (`/Users/`, `/home/`, `C:\Users\`) in agent assets.
  - H1: invisible characters (zero-width, word joiner, mid-file BOM, bidi controls) in documents
    and well-known agent files; `spec fix --rule H1` removes them.
  - N1: `spec:count` markers that disagree with the corpus; `spec fix` updates them.
  - S7: required sections per type (`[types.<t>] sections`).
  - R1: a translation whose source changed since its `source_rev`, naming the changed sections.
  - R2: translation layout (`[translations]` suffix or dir).
  - L7: pinned remote documents (`pins`).
  - T5: exceptions past their `review_by` date.
- S1 names the nearest known key for an unknown one; S4 suggests the nearest value.

**Translations**
- `rel.translation_of`, `lang` and `source_rev` track a translation against its source;
  `spec set <id> --source-rev` records the reviewed source.
- `spec new --translation <lang> --from <id>` copies a local source and records the pair.
- `spec fix --translations --write` writes down pairs found by the layout.
- `spec census --translations` reports per-language status, with `--fail-on any|stale|none`.

**Remotes and exceptions**
- `[remotes.<name>]` reads documents from another repository's checkout as `<name>:<id>`;
  L1, L3 and L6 check links to them, `spec show` and `spec resolve` read them, and `spec doctor`
  lists each remote.
- `spec set --pin <name>:<id>` and `--unpin` record or remove the remote revision you rely on.
- `rel.exception_of` and `review_by` record an exception to a rule with a date to revisit it;
  `spec audit` lists overdue exceptions.
- `spec graph consumers` lists documents that translate or pin a given document.

**Writing and navigation**
- `spec edit`: replace or add sections (`--new-section --after`), edit table rows (`--row`,
  `--cell`, `--append`), `--replace` and stdin input.
- `spec new`: title as a positional argument, slugs for non-ASCII titles, templates for skills,
  rules and agents, refusal of forbidden paths with a `--local` hint.
- `spec doctor`, `spec init --upgrade`, `spec assets`, `spec sync`, `spec show --tasks`,
  `spec find --open-tasks`; `list` and `ls` are aliases of `spec find`.
- `spec graph`: tree, box, mermaid and dot views; impact, chain and governs.
- A built-in `change` type for user-facing change notes.
- `spec import`: both spellings of "supersedes", supersession links recorded both ways, links
  between imported records rewritten, relations recorded as full ids, and a next-steps plan.
- Documents open by id prefix and by full timestamp.

### Changed
- `created` and `updated` are written as RFC 3339 UTC; plain dates and offsets are still read.
- Status moves must name a reachable status; `spec set` no longer guesses a finishing status.
- R1 reports translation chains and self-references as errors, which can fail an existing CI job.
- `spec new --translation` refuses a source in a remote or a source that is itself a
  translation; the language tag in the name is lower case.
- A self-exception is refused, and `review_by` must be a valid date.
- Every error ends with one runnable next command.
- spec.toml typo warnings appear once, in `spec check` (not `-q`) and `spec doctor`.
- pre-commit hooks use `language: unsupported`.
- `spec --version` includes the commit hash.
- `spec doctor --format json` gains a `remotes` field.

### Fixed
- `spec mv` rewrites stale path cites matched by file name, and cites in all tracked files
  (`--cited-paths`).
- A3 no longer treats git refs such as `origin/main` as paths; A4 ignores the CI runner home
  `/home/runner/`.
- `spec lsp` answers malformed JSON with -32700 and exits with a reason on a broken frame.
- `review_by` and `pins` are no longer reported as unknown keys by S1.
- `spec fix` previews show the line before and after.
