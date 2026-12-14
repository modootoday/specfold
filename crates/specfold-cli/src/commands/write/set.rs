//! `spec set`.

use super::preview;
use crate::cli::args::{global::Global, write::SetArgs};
use crate::output::Output;
use crate::session;
use anyhow::{Result, anyhow, bail};
use specfold_core::authoring::set::{self, Assign, Op};
use specfold_core::corpus::translation;

/// CLI-1: `set` previews unless --write (--dry-run previews too), as every write command does.
pub fn run(g: &Global, a: &SetArgs) -> Result<Output> {
    let s = session::open(g)?;
    let idx = session::resolve(&s, &a.doc)?;
    let mut assigns = a.assignments.iter().map(|x| Assign::parse(x)).collect::<Result<Vec<_>>>()?;
    if assigns.iter().any(|x| x.key == "title" && x.value.contains(session::LINE_BREAKS)) {
        let id = &s.corpus.docs[idx].id;
        bail!(
            "the title has a line break; give it on one line; next: spec set {id} title=\"<one-line title>\" --write"
        );
    }
    let mut shown = a.assignments.clone();
    crate::commands::outbound::refuse_redacted(
        &s.corpus.cfg.spec_home,
        &s.corpus.docs[idx].path,
        &a.assignments.join("\n"),
    )?;
    flag_assigns(&s, idx, a, &mut shown, &mut assigns)?;
    let assigns = set::qualify(&s.corpus, idx, &assigns);
    let me = s.corpus.docs[idx].id.to_string();
    for x in &assigns {
        if x.key == "rel.exception_of"
            && !matches!(x.op, Op::Remove)
            && x.value.split(',').any(|v| session::resolve(&s, v.trim()).is_ok_and(|j| j == idx))
        {
            bail!("{me} cannot be an exception to itself; name the rule or decision it departs from");
        }
    }
    check_values(&assigns)?;
    let plan = set::plan(&s.corpus, idx, &assigns)?;
    // A plan is archived when its work is done: open tasks refuse the move unless --force.
    let open = open_tasks(&s.corpus, idx, &assigns);
    let id = s.corpus.docs[idx].id.to_string();
    let ty = s.corpus.docs[idx].id.ty.clone();
    let unknown: Vec<String> =
        assigns.iter().filter_map(|x| specfold_core::check::rules::unknown_key(&s.corpus, &ty, &x.key)).collect();
    let o = Output::new("set").unpaged().field("id", id.clone()).head(format!("{id}: {}", shown.join(" ")));
    if plan.changes.is_empty() {
        // C117: already so; nothing written, no undo, `updated` untouched.
        return Ok(o
            .field("written", false)
            .field("changed", false)
            .foot("no change: the document already has these values")
            .next(format!("spec show {}", specfold_core::suggest::shell::word(&id))));
    }
    if !open.is_empty() && !a.force {
        let shown_open: Vec<String> = open.iter().take(5).map(|t| format!("open  {t}")).collect();
        let more = open.len().saturating_sub(5);
        let o = o
            .field("open_tasks", open.clone())
            .foot(format!(
                "{} {} still open; a plan is archived when its tasks are done{}",
                open.len(),
                if open.len() == 1 { "task is" } else { "tasks are" },
                if more > 0 { format!(" ({more} more not shown)") } else { String::new() }
            ))
            .next(format!(
                "spec show {} --tasks   # tick or drop them; or archive anyway: spec set {} {} --write --force",
                specfold_core::suggest::shell::word(&id),
                specfold_core::suggest::shell::word(&id),
                a.assignments.join(" ")
            ));
        let o = shown_open.into_iter().fold(o, |o, l| o.foot(l));
        return Ok(if a.write { o.code(crate::output::Code::Refused) } else { o });
    }
    let o = preview::finish(o, &plan, &s.corpus.cfg.spec_home, a.write, &rerun(a))?;
    let o = unknown.iter().fold(o.field("warnings", unknown.clone()), |o, w| o.foot(format!("warn  S1  {w}")));
    Ok(if !a.write { o } else { o.next(check_next(&s, a, &assigns, &ty, &id)) })
}

/// The assignments --source-rev, --pin and --unpin stand for, added to `assigns` and shown as
/// written in `shown`.
fn flag_assigns(
    s: &session::Session,
    idx: usize,
    a: &SetArgs,
    shown: &mut Vec<String>,
    assigns: &mut Vec<Assign>,
) -> Result<()> {
    if a.source_rev {
        let d = &s.corpus.docs[idx];
        let remote = translation::source_ref(&s.corpus, idx)
            .and_then(|r| specfold_core::workspace::remotes::rev(&s.corpus.cfg, &r));
        let src = translation::source_of(&s.corpus, &s.graph, idx);
        if let (None, Some((_, rev))) = (src, remote) {
            shown.push(format!("{}={rev}", translation::KEY));
            assigns.push(Assign { key: translation::KEY.into(), op: Op::Set, value: rev });
        } else if let Some(src) = src {
            let rev = translation::rev_of(&s.corpus, src)
                .ok_or_else(|| anyhow!("cannot read {}", s.corpus.docs[src].path))?;
            shown.push(format!("{}={rev}", translation::KEY));
            assigns.push(Assign { key: translation::KEY.into(), op: Op::Set, value: rev });
        } else {
            bail!(
                "{} has no rel.translation_of that names a document; add it first: spec set {} rel.translation_of+=<source id> --write",
                d.id,
                d.id
            );
        }
    }
    for target in &a.pin {
        let Some((rid, rev)) = specfold_core::workspace::remotes::rev(&s.corpus.cfg, target) else {
            bail!("{}", pin_problem(s, target));
        };
        let key = format!("pins.{rid}");
        shown.push(format!("{key}={rev}"));
        assigns.push(Assign { key, op: Op::Set, value: rev });
    }
    for target in &a.unpin {
        let d = &s.corpus.docs[idx];
        let pins: Vec<String> = d
            .fm()
            .and_then(|m| m.get("pins"))
            .and_then(|p| p.as_object())
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        let key = specfold_core::workspace::remotes::rev(&s.corpus.cfg, target).map(|(rid, _)| rid);
        let Some(key) = key.filter(|k| pins.contains(k)).or_else(|| pins.iter().find(|p| *p == target).cloned()) else {
            bail!(
                "{} has no pin {target} (pinned: {}); next: spec show {}",
                d.id,
                if pins.is_empty() { "none".to_string() } else { pins.join(", ") },
                d.id
            );
        };
        shown.push(format!("pins-={key}"));
        assigns.push(Assign { key: "pins".into(), op: Op::Remove, value: key });
    }
    Ok(())
}

/// Why `--pin <target>` names nothing to pin, with the next step for that case.
fn pin_problem(s: &session::Session, target: &str) -> String {
    use specfold_core::workspace::remotes::{self, Remote};
    let cfg = &s.corpus.cfg;
    let known: Vec<&str> = cfg.raw.remotes.keys().map(String::as_str).collect();
    let known = if known.is_empty() { "none configured".to_string() } else { format!("known: {}", known.join(", ")) };
    match remotes::resolve(cfg, target) {
        Remote::Local => {
            if session::resolve(s, target).is_ok() {
                format!(
                    "{target} is a document in this repository, not a remote one; pins are for <remote>:<id> ({known}); next: spec set <id> rel.<kind>+={target} --write"
                )
            } else if let Some((name, _)) = target.split_once(':').filter(|(n, _)| cfg.registry.get(n).is_none()) {
                format!(
                    "'{name}' is not a configured remote ({known}); next: add [remotes.{name}] path = \"<dir>\" to spec.toml"
                )
            } else {
                format!("{target} is not a remote reference <remote>:<id> ({known}); next: spec doctor")
            }
        }
        Remote::Absent { name, path } => {
            format!(
                "the remote {name} is not on disk ({}); check it out there first; next: spec doctor",
                path.display()
            )
        }
        Remote::Missing { name, id } | Remote::OutsideSubset { name, id } | Remote::MissingAnchor { name, id, .. } => {
            format!("the remote {name} has no document {id}; next: spec find <words> in that repository")
        }
        Remote::Ambiguous { name, ids } => format!("{target} is ambiguous in the remote {name}: {}", ids.join(", ")),
        Remote::Found { .. } => format!("{target} has no readable body to pin"),
    }
}

/// The open task lines of a plan that `assigns` archives; empty for anything else.
fn open_tasks(c: &specfold_core::corpus::Corpus, idx: usize, assigns: &[Assign]) -> Vec<String> {
    use specfold_core::model::markdown::{frontmatter, tasks};
    let d = &c.docs[idx];
    let archives = assigns.iter().any(|x| x.key == "status" && matches!(x.op, Op::Set) && x.value == "archived");
    if d.id.ty != "plan" || !archives {
        return vec![];
    }
    let mut open = vec![];
    for file in std::iter::once(&d.path).chain(&d.chapters) {
        let Ok(text) = std::fs::read_to_string(c.cfg.spec_home.join(file)) else { continue };
        let split = frontmatter::split(&text);
        for t in tasks::list(split.body).into_iter().filter(|t| !t.done) {
            open.push(format!("{file}:{}: {}", split.body_line + t.line - 1, t.text));
        }
    }
    open
}

/// Refuses a set value that is malformed for its key.
fn check_values(assigns: &[Assign]) -> Result<()> {
    for x in assigns.iter().filter(|x| matches!(x.op, Op::Set)) {
        let problem = match x.key.as_str() {
            "lang" => translation::lang_problem(&x.value),
            "review_by" if !specfold_core::check::rules::is_date(&x.value) => {
                Some(format!("review_by '{}' is not a date (YYYY-MM-DD), for example review_by=2027-03-31", x.value))
            }
            // C223: updated takes a date, an RFC 3339 time, or `today`, as S5 reads it.
            "updated"
                if !x.value.trim().is_empty()
                    && x.value != "today"
                    && !specfold_core::model::stamp::is_date_value(&x.value) =>
            {
                Some(format!(
                    "updated '{}' is not a date (YYYY-MM-DD, an RFC 3339 time, or today), for example updated=today",
                    x.value
                ))
            }
            translation::KEY => translation::rev_problem(&x.value).map(|p| format!("{p}; record it with --source-rev")),
            _ => None,
        };
        if let Some(p) = problem {
            bail!("{p}");
        }
    }
    Ok(())
}

/// The check to run after a written set: the rules its keys touch.
fn check_next(s: &session::Session, a: &SetArgs, assigns: &[Assign], ty: &str, id: &str) -> String {
    let mut rules = vec!["S1", "T1", "S4", "L3"];
    if !a.pin.is_empty() || !a.unpin.is_empty() || assigns.iter().any(|x| x.key.starts_with("pins")) {
        rules.push("L7");
    }
    // C111: a new status can require fields, and a required field's value is checked.
    let required: Vec<&String> =
        s.corpus.cfg.registry.get(ty).map(|t| t.require_when.values().flatten().collect()).unwrap_or_default();
    if assigns.iter().any(|x| x.key == "status" || required.contains(&&x.key)) {
        rules.extend(["S6", "S8"]);
    }
    if assigns.iter().any(|x| x.key == "updated") {
        rules.push("S5");
    }
    if assigns.iter().any(|x| x.key.starts_with("aliases")) {
        rules.push("I2");
    }
    if assigns.iter().any(|x| x.key == "review_by" || x.key == "rel.exception_of") {
        rules.push("T5");
    }
    let rules: Vec<String> = rules.iter().map(|r| format!("--rule {r}")).collect();
    format!("spec check {}  # then: spec show {}", rules.join(" "), specfold_core::suggest::shell::word(id))
}

/// The same `spec set` with --write: the next step of a preview.
fn rerun(a: &SetArgs) -> String {
    use specfold_core::suggest::shell::{opt, word};
    let mut words: Vec<String> = std::iter::once(word(&a.doc)).chain(a.assignments.iter().map(word)).collect();
    if a.source_rev {
        words.push("--source-rev".into());
    }
    for (flag, vs) in [("--pin", &a.pin), ("--unpin", &a.unpin)] {
        words.extend(vs.iter().map(|v| opt(flag, v)));
    }
    let force = if a.force { " --force" } else { "" };
    format!("spec set {} --write{force}", words.join(" "))
}
