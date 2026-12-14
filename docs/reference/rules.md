---
title: Rules
description: Every rule spec check runs, grouped by family.
---

# Rules

> [!TIP]
> Each finding names a rule id. `spec explain <id>` says why the rule exists and how to fix a
> finding; `spec check --rule <id>` runs just that rule.

## Structure

| rule | checks that |
| --- | --- |
| **S1** | frontmatter parses and has the required keys |
| **S2** | id matches the path |
| **S3** | every file in a spec directory belongs to a document |
| **S4** | status is one the type allows |
| **S5** | dates are ISO and updated is not before created |
| **S6** | a status has the fields it requires |
| **S7** | a document has the sections its type requires (`spec new` writes them; the finding names the `spec edit --new-section` command) |
| **S8** | a required field has a usable value: not a placeholder (`TBD`, `Pending`, `TODO`, `?` by default), of its declared kind, distinct where asked (warning) |
| **S9** | a full run names the untracked documents it left out, in one warning (warning) |

A full `spec check` reads the files git tracks, the local directory (`[local] path`) and the
external roots spec.toml names, and never `.git`. Documents not yet added are left out and counted
by S9; `spec check --include-untracked` (or `SPECFOLD_INCLUDE_UNTRACKED=1`) reads every file on
disk, as before 0.8.0. `--staged`, `--changed` and files named on the command line are unchanged.

## Identity

| rule | checks that |
| --- | --- |
| **I1** | ids are unique across every root |
| **I2** | aliases do not shadow ids and point at one document of each owner |
| **I3** | the alias table gains no rows |

## Links

| rule | checks that |
| --- | --- |
| **L1** | every [[reference]] resolves to one document |
| **L2** | documents are cited by id, not by path |
| **L3** | relations resolve and point at the right types |
| **L4** | anchors are unique within a document |
| **L5** | governed paths exist |
| **L6** | citations outside documents still resolve |
| **L7** | pinned remote documents are unchanged |
| **L8** | local Markdown links, images and `#fragments` lead somewhere (warn) |
| **L9** | images have alt text (warn) |
| **L10** | governed paths start with the mount, in a repository a workspace mounts (`[owners] mount`) |
| **L11** | every cited remote is on disk (warn) |
| **L12** | the mounting workspace is on disk when targets are left to it (warn) |
| **L13** | the submodules holding owners are checked out (warn) |

A reference or relation written `<name>:<id>` names a document in another repository listed
under `[remotes.<name>]`. L1 and L3 check it when that directory is on disk, with the same type
rules as local targets, and skip it when the directory is absent, so a CI job without that
checkout does not fail. `spec show <name>:<id>` reads it; nothing writes there.
L11 warns once for each remote that is cited (a body reference, relation, pin or `[cites]`
citation) while none of its directories is on disk, naming every directory it tried, or while its
directory is there but its spec.toml cannot be read, naming that directory; a remote nobody cites
stays quiet. Staged and ranged runs warn only when the change adds such a citation.
To require the remote, raise it: `[check.severity] L11 = "error"`.
A remote whose own spec.toml sets `[spec] subset = true` is a vendored copy holding only some
documents of the real repository. An id it does not hold may exist there, so L1, L3, L6 and L7
report it as an L11 warning at each citation instead of an error. Ids it does hold are checked
as usual: their type, anchors and pins.
In a repository with `[owners] mount`, a reference or relation target that names nothing here, and
a superseded document's successor (T1), are looked up in the workspace that mounts it: the
repository root minus the mount, when it holds a spec.toml, read once with its aliases. A target it
lacks too is an error; when that workspace is not on disk (a clone checked out on its own), such
targets are skipped, and L12 warns once with how many and where the workspace was looked for.
L12 is its own rule so a project can hold it to another level than L11, for example `"off"` in a
clone that is meant to be checked alone.
An owner from `[owners.kinds]` may live in a submodule (`apps/*` over gitlinks), or under one
(`libs/family/tiers/*` inside the submodule `libs/family`); its directory is found by reading the
owner id back through the kind's id template. When that submodule is not checked out, its
directory is empty, so a reference, relation or `[cites]` citation of one of its documents cannot
be found; L1, L3 and L6 skip it, and L13 warns once per submodule with the owners cited there, the
number of citations and `git submodule update --init -- <path>`. While such a submodule is absent,
a reference or relation target that names no owner (a slug, an alias, an old path) and is found
nowhere may name a document there: L1 and L3 skip it, and L13 counts those in a finding of their
own that lists the submodules not checked out. A checked-out submodule, or a plain empty
directory, is read as usual, so a missing id there stays an error, and with every such submodule
checked out a target without an owner that names nothing stays an error too. Staged and ranged
runs warn only when the change adds such a citation; raise it with
`[check.severity] L13 = "error"`, or turn it off for a job that never checks submodules out.
L8 checks plain links offline: a relative path must exist and a `#fragment` must match a
heading's GitHub slug (a repeat gets `-1`, `-2`) or a `{#anchor}` in the target file. URLs and
ids are skipped, and so are targets matching `[check] link_ignore` globs.
L6 checks `[[<name>:<id>]]` in files listed under `[cites]` the same way. For checking only, a
translation may name a remote source (`rel.translation_of: [org:guide:root/setup]`); R1 compares
its `source_rev` with the remote body, and `spec set <id> --source-rev --write` records it. `spec new
--translation` does not start from a remote source, because nothing is copied out of a remote:
copy the document into this repository first, or translate it in its own repository. `spec doctor` lists every remote,
its directory and whether it is present.

A document can pin a remote document by content when it depends on that exact text:
`spec set <id> --pin org:guide:root/setup --write` records `pins: {org:guide:root/setup: sha256:…}`, the
same body hash as a translation's `source_rev`. L7 warns when the remote body has changed; review
the change, then pin again. `spec set <id> --unpin org:guide:root/setup --write` removes a pin. A pin of a document that does not exist there is an error, and an
absent remote directory is skipped (L11 reports it).

## Lifecycle

| rule | checks that |
| --- | --- |
| **T1** | superseded documents have exactly one successor; a draft successor leaves the old one in force |
| **T2** | status only moves forward |
| **T3** | sealed documents keep their body |
| **T4** | an edited body moves its updated date |
| **T5** | exceptions are reviewed by their date |
| **D1** | changed code moves its governing document (staged and ranged runs only; a warning) |

A document that departs from another on purpose names it with `rel.exception_of` and sets
`review_by: YYYY-MM-DD`. T5 warns when `review_by` is missing or not a date, and once the date has
passed (UTC). Renew it with `spec set <id> review_by=<date> --write` (set refuses a value that is not a date). When the
rule is kept again, retire the exception with `status=rejected`, or supersede it with a newer one.
Superseded and rejected exceptions are not checked. An exception that names itself is refused by
`spec set` and warned by T5. `spec audit --kind exception` lists the overdue ones. A local exception
lives in `.spec.local`, so it stays out of the shared repository.

T5 is a warning by default. To fail the check on an overdue exception, raise it in `spec.toml`:

```toml
[check.severity]
T5 = "error"
```

D1 runs only with `--staged` or `--changed`. Each changed file that is not a document is matched
against the explicit `rel.governs` of active, committed documents; a document whose code changed
must change in the same range, or be named by a `change` note that does. Otherwise D1 warns with
the changed paths, including deleted files and the old paths of renames. Documents that govern only
through their owner directory are not asked. To clear it, update the document (or its `verified_at`)
or link a change note: `spec new change --title … --depends-on <id> --write` (several: `--depends-on a,b`, or `--depends-on-file ids.txt` with one id per line).

A moved submodule pointer (gitlink) is read as the files that changed inside the submodule between
the old and new commits, so a README-only bump does not ask a document that governs `vendor/src`.
When the submodule is not checked out or lacks either commit, the pointer stands for the whole
directory and D1 adds a warning: `submodule objects missing; … next: git submodule update`.

A moved gitlink is one change for D1, whatever it holds. A pin bump is named once per document,
`vendor/lib (pin a1b2c3d..e4f5a6b, 12 file(s) changed inside)`, instead of file by file. A folder
turned into a submodule (a split) compares each file with what the repository held at the same
path: a file moved in with the same content is neither removed nor changed, so a split of
thousands of unchanged files asks nothing; only new or different files, and files the submodule
lacks, are asked about. `--json` lists each one under `gitlinks` with its `kind` (`split`,
`bump`, `added`), the two commits and the `moved` and `changed` counts.

Inside a pin bump only documents whose `governs` names a path at or inside the submodule are
asked: one governing a wider tree (`governs: [vendor/**]`) is about where submodules sit, which a
bump does not change. A `change` note is asked only in the range that adds or edits it; once it is
committed, its change has landed and later code changes belong to another note.

A package manifest or lockfile (`package.json`, `bun.lock`, `Cargo.toml`, `Cargo.lock`) whose
change only moves version values, with the integrity hashes or checksums that follow them, asks
only the documents whose text names one of the moved packages as a whole name (`@acme/tool`, not
`@acme/tool-linux-x64`). A document that governs the manifest as a whole is not asked about a
version bump; adding a dependency, a script or any other line still asks it.

An overview or census that governs a whole tree (`governs: [services]`) is asked about every file
below it, beside the narrower document. `[check] d1 = "specific"` asks only the most specific
documents governing each file; the default `"all"` keeps asking every one.

## Visibility

| rule | checks that |
| --- | --- |
| **V1** | no spec documents under public paths |
| **V2** | committed documents do not cite local ones |
| **V3** | external sources name documents and paths that exist (warn) |

V3 reads every `[external.<name>]` source, a directory or one file, outside the repository or in
it. With `--external` it checks their `[[references]]` and spec-path citations. Per source,
`ids = true` checks every document id written there, bare or in brackets, and `check_paths = true`
every backticked repository path outside code blocks; a path inside a submodule counts as existing
when the commit its gitlink pins holds it. These two run without `--external`: over the whole
source in a full run, and over its changed files in the repository in staged and ranged runs.

## Placement and attachments

| rule | checks that |
| --- | --- |
| **P1** | documents live with the owner of the code they govern |
| **P2** | every attachment is registered |
| **P3** | repository attachments stay small |
| **E1** | recorded attachments carry a matching hash |
| **E2** | stored attachments exist in the store |

P1 leaves governs inside another project (a submodule, a remote checked out in the repository, or
`<remote>:<path>`) out of the owner decision. Since 0.5.0, a document governing such a path beside
its own code can therefore belong to a narrower owner than in 0.4.0, and P1 reports it. Run
`spec mv <id> --owner <owner> --write`, as P1 prints it (on 0.5.0 the `--owner` is needed; from 0.5.1 plain `spec mv <id> --write` picks the same owner): the document moves to that owner and its `[check] baseline` entries follow.

## Retired layouts

| rule | checks that |
| --- | --- |
| **Z1** | retired layouts and identifiers stay retired |

## Verification

| rule | checks that |
| --- | --- |
| **X1** | a source of truth's verify commands pass |
| **X2** | an active source of truth says how it is verified |

## Generated documents

| rule | checks that |
| --- | --- |
| **G1** | generated documents match their generator |
| **G2** | the `[generated] manifest` reads and the sources it names exist |

## Limits

| rule | checks that |
| --- | --- |
| **B1** | files stay within the bytes and lines `[budgets]` sets for their glob, read from spec.toml or from another file; an unreadable source is an error |
| **W1** | the warning counts `[ratchet]` records per rule and owner do not rise |

B1 runs at commit on the changed files, in a full run on every file a budget names, and on named
files with `spec check --rule B1 --path <file> --json` (see the configuration reference for the
JSON). Generated files are measured too, since their size is what a reader loads. A file inside a
submodule belongs to that repository, so only a budget that names the submodule explicitly judges
it: one whose literal prefix (the segments before the first wildcard) is the submodule's path or
lies below it, such as `vendor/lib/AGENTS.md`; `**/AGENTS.md` does not. A gitlink nested inside
another one is its own repository: a budget reaches into it only when its glob names a path inside it.
A repository that keeps its own submodules to the same limits sets `[budgets] own_submodules = true`:
every matching budget then judges files in its gitlinks and `.gitmodules` entries, while a gitlink
nested inside one of them still needs a budget naming it.

W1 keeps a pile of warnings or audit items from growing while it is worked down. `[ratchet] rules = ["L8"]`,
`audit_kinds = ["stalled"]` and `file = ".spec/ratchet.json"` record, per rule or `audit:<kind>` and owner,
the warnings or items a full run finds; a later full run that finds more fails, and `spec check --write-ratchet --yes`
takes every count that fell. A count only rises by editing the record, which a review then sees. `spec mv` to
another owner carries the moved document's recorded counts to that owner in the same write, so the move alone
is neither a rise nor a fall.

## Guards

| rule | checks that |
| --- | --- |
| **U1** | guards pass |
| **U2** | documents hold no secrets (the built-in check `spec export` runs; `spec guard secrets`), repository text attachments included; a warning in local documents |

## Agent assets

| rule | checks that |
| --- | --- |
| **A1** | agent assets have the frontmatter their tools read |
| **A2** | asset names are unique within a tool |
| **A3** | paths and spec commands in agent assets exist |
| **A4** | agent assets use repository paths, not machine paths |

A3 does not read URLs, ids, globs, placeholders such as `<id>`, or git refs such as `origin/main` and `refs/heads/main` as paths. A4 reports home directories (`/Users/<name>`, `/home/<name>`, `C:\Users\<name>`) but not the hosted CI runner's `/home/runner/`, which is the same on every run; `/home/runner2/` is still reported.

## Translations

| rule | checks that |
| --- | --- |
| **R1** | translations are current with their source |
| **R2** | translations are where the `[translations]` layout expects them |

A translation names its source with `rel.translation_of` and records `source_rev`, a hash of the source body (`sha256:` and 12 hex digits) with frontmatter removed and whitespace collapsed, so it needs no git history and reformatting does not count. For a bundle, the hash covers the main file and then its chapters in path order. When the source body changes, R1 warns until the translation is updated and `spec set <id> --source-rev --write` records the source again. When git still has a commit with the recorded revision, the warning names the sections that changed since, for example `in Install (1 paragraph changed), Support (new)`; chapter sections are prefixed with the chapter file name. A source that no longer exists is an L3 finding. `spec census --translations` lists every translation's state, the changed sections of those behind, and the sources each language lacks. It exits 1 when anything is behind or missing; `--fail-on stale` fails only on translations that are behind or unrecorded, and `--fail-on none` reports without failing.

R1 also checks the values. `lang` must be a language tag (BCP 47, such as `ko`, `ja`, `pt-BR`). `source_rev` must be `sha256:` and 12 hex digits; `spec set` refuses other values. One source should have one translation per language. A translation must name an original: naming itself or another translation is an error, and the message names the original to use. `spec census --translations` lists only originals as sources. A translation's frontmatter looks like this:

```yaml
lang: ko
rel:
  translation_of: [guide:shop/setup]
source_rev: sha256:3f2a9c0b1d4e
```

A translation can also be paired by place, without frontmatter, when `spec.toml` sets `[translations] layout`. With `layout = "suffix"`, `guide:shop/setup-ko` is the `ko` translation of `guide:shop/setup`: same type and spec directory, slug ending in `-<lang>`. With `layout = "dir"`, the translation has the source's slug under an owner in a `<lang>` directory of the source's owner, for example `services/shop/ko/.spec/guide/setup.guide.md`; that directory must be an owner (`[[owners.kinds]] pattern = "services/*/ko"`). `<lang>` is one of `languages`. Timestamp-keyed translations keep their own timestamp and are paired by slug. `rel.translation_of` and `lang` in frontmatter win over the layout. R2 reports a document placed as a translation with no source, or more than one, in the matching place; `rel.translation_of` that names another document than the layout; and `lang` that differs from the language of its place. R2 warns; `strict = true` makes it an error. `spec fix --translations` previews writing `rel.translation_of` and `lang` into every pair the layout infers, and `--write` applies it.

`spec new --translation <lang> --from <id> --write` starts a translation: it takes the source's type, gets its own key, is placed by the layout (`<slug>-<lang>` beside the source without one), copies the source body (and the chapters and files of a bundle), and records `lang`, `rel.translation_of` and `source_rev`. It starts as `draft` where the type has that status. The tag in the name is lower case (`setup-pt-br`); `lang` keeps the BCP 47 form (`pt-BR`). A source that is itself a translation is refused with the original's id.

## Numbers

| rule | checks that |
| --- | --- |
| **N1** | counts in spec:count markers are current |

## Hidden characters

| rule | checks that |
| --- | --- |
| **H1** | no invisible characters in documents, declared agent assets, or well-known agent files |

Well-known agent files are checked even when they are not declared: `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.github/copilot-instructions.md`, `.agents/skills/*/SKILL.md`, `.claude/skills/*/SKILL.md`, `.claude/agents/*.md`, `.claude/commands/*.md`, and `.cursor/rules/*.mdc`. Joiners used inside emoji (U+200C, U+200D) are allowed. Output never prints the characters themselves: messages, fixes, previews, and editor quick fixes show them as `\u{XXXX}`, and in an editor the warning covers just the one character. `spec fix` shows each changed line before and after.

A4 (machine-local paths) checks the same files as H1: declared agent assets and the well-known agent files, each once.

Plugin rules are named `x.<plugin>.<id>` and are explained the same way.
