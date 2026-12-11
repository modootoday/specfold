//! External sources (V3): ids and backticked repository paths, per source, with paths inside a
//! gitlink read from the commit it pins; and warning counts held by `[ratchet]` (W1).

#[path = "../common/mod.rs"]
mod common;

use serde_json::Value;

fn found(v: &Value) -> Vec<(String, u64, String)> {
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            let s = |k: &str| f[k].as_str().unwrap().to_string();
            (s("path"), f["line"].as_u64().unwrap(), s("message"))
        })
        .collect()
}

fn git_in(dir: &std::path::Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "protocol.file.allow=always"])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

const NOTE: &str = "# Memory\n\
Cart total lives in `services/shop/src/cart/total.rs`; the old `services/shop/src/gone.rs` moved.\n\
Decided in adr:ws/20990101000000, see also [[adr:ws/20990101000001]] and {ID}.\n\
```\nservices/none/in/a/fence.rs `services/none/either.rs`\n```\n";

fn memory(r: &common::Repo, flags: &str) -> (tempfile::TempDir, String) {
    let id = r.new_doc("adr", "services/shop", "Cart totals");
    let mem = tempfile::tempdir().unwrap();
    std::fs::write(mem.path().join("note.md"), NOTE.replace("{ID}", &id)).unwrap();
    let toml = format!("[external.memory]\npath = {}\n{flags}", common::toml_path(mem.path()));
    r.write("spec.toml", &(r.read("spec.toml") + &toml));
    (mem, id)
}

#[test]
fn v3_ids_and_paths_are_checked_per_source_without_external() {
    let r = common::repo();
    let (_mem, _) = memory(&r, "ids = true\ncheck_paths = true\n");
    let (code, v) = r.json(&["check", "--rule", "V3"]);
    assert_eq!(code, 0, "warnings only: {v}");
    let f = found(&v);
    let msgs: Vec<&str> = f.iter().map(|(_, _, m)| m.as_str()).collect();
    assert_eq!(
        msgs,
        [
            "names services/shop/src/gone.rs, which does not exist",
            "names adr:ws/20990101000000, which is no document here",
            "names adr:ws/20990101000001, which is no document here",
        ],
        "{v}"
    );
    assert!(f.iter().all(|(p, _, _)| p == "memory:note.md"), "{v}");
}

#[test]
fn v3_new_checks_are_off_unless_a_source_sets_them() {
    let r = common::repo();
    let (_mem, _) = memory(&r, "");
    let (code, v) = r.json(&["check", "--rule", "V3"]);
    assert_eq!((code, v["warnings"].as_u64()), (0, Some(0)), "{v}");
    let (_, v) = r.json(&["check", "--rule", "V3", "--external"]);
    let msgs: Vec<String> = found(&v).into_iter().map(|(_, _, m)| m).collect();
    assert_eq!(msgs, ["[[adr:ws/20990101000001]] names no document"], "--external keeps its citation check: {v}");
}

#[test]
fn v3_a_path_inside_a_gitlink_counts_when_the_pinned_commit_holds_it() {
    let lib = common::Repo::new(tempfile::tempdir().unwrap());
    git_in(lib.path(), &["init", "-q", "-b", "main"]);
    lib.write("src/a.rs", "fn a() {}\n");
    git_in(lib.path(), &["add", "-A"]);
    git_in(lib.path(), &["commit", "-qm", "lib"]);
    let r = common::repo();
    git_in(r.path(), &["submodule", "add", "-q", lib.path().to_str().unwrap(), "vendor/lib"]);
    r.write("AGENTS.md", "# Agents\nUse `vendor/lib/src/a.rs`, not `vendor/lib/src/zz.rs`.\n");
    r.write("spec.toml", &(r.read("spec.toml") + "[external.agents]\npath = \"AGENTS.md\"\ncheck_paths = true\n"));
    r.commit("agents");
    std::fs::remove_file(r.path().join("vendor/lib/src/a.rs")).unwrap();
    let (_, v) = r.json(&["check", "--rule", "V3"]);
    assert_eq!(found(&v), [("agents:AGENTS.md".into(), 2, "names vendor/lib/src/zz.rs, which does not exist".into())]);
}

#[test]
fn v3_a_staged_run_checks_a_changed_source_in_the_repository() {
    let r = common::repo();
    r.write("AGENTS.md", "# Agents\n");
    r.write("spec.toml", &(r.read("spec.toml") + "[external.agents]\npath = \"AGENTS.md\"\nids = true\n"));
    r.commit("agents");
    r.write("AGENTS.md", "# Agents\nFollow adr:ws/20990101000000.\n");
    let (_, v) = r.json(&["check", "--staged", "--rule", "V3"]);
    assert_eq!(v["warnings"], 0, "an unstaged change is not checked: {v}");
    r.git(&["add", "AGENTS.md"]);
    let (_, v) = r.json(&["check", "--staged", "--rule", "V3"]);
    assert_eq!(found(&v).len(), 1, "{v}");
}

fn w1(v: &Value) -> Vec<(String, String)> {
    let items = v["items"].as_array().unwrap().iter().filter(|f| f["rule"] == "W1");
    items.map(|f| (f["severity"].as_str().unwrap().into(), f["message"].as_str().unwrap().into())).collect()
}

#[test]
fn w1_ratcheted_warning_counts_may_fall_but_not_rise() {
    let r = common::repo();
    let (mem, id) = memory(&r, "ids = true\n[ratchet]\nrules = [\"V3\"]\nfile = \".spec-ratchet.json\"\n");
    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(w1(&v), [("warn".into(), "no recorded counts for V3; record them".into())], "{v}");
    let (_, v) = r.json(&["check", "--write-ratchet"]);
    assert_eq!(v["written"], false, "a preview writes nothing: {v}");
    let (code, v) = r.json(&["check", "--write-ratchet", "--yes"]);
    assert_eq!((code, &v["written"]), (0, &Value::Bool(true)), "{v}");
    let rec: Value = serde_json::from_str(&r.read(".spec-ratchet.json")).unwrap();
    assert_eq!(rec["counts"]["V3"]["external.memory"], 2, "{rec}");
    let note = mem.path().join("note.md");
    let text = std::fs::read_to_string(&note).unwrap();
    std::fs::write(&note, format!("{text}And adr:ws/20990101000002.\n")).unwrap();
    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 1, "{v}");
    let msg = "V3 warnings of external.memory rose from 2 to 3; fix the new ones (the record only falls)";
    assert_eq!(w1(&v), [("error".into(), msg.into())], "{v}");
    std::fs::write(&note, format!("Only {id} and adr:ws/20990101000000.\n")).unwrap();
    let (code, v) = r.json(&["check"]);
    assert_eq!((code, v["ratchet"]["fell"].as_u64()), (0, Some(1)), "{v}");
    assert_eq!(r.json(&["check", "--write-ratchet", "--yes"]).0, 0);
    let rec: Value = serde_json::from_str(&r.read(".spec-ratchet.json")).unwrap();
    assert_eq!(rec["counts"]["V3"]["external.memory"], 1, "{rec}");
}

fn backdate_updated(r: &common::Repo, id: &str, date: &str) {
    let path = common::doc_path(r, id);
    let next: Vec<String> = r
        .read(&path)
        .lines()
        .map(|l| if l.starts_with("updated:") { format!("updated: {date}") } else { l.to_string() })
        .collect();
    r.write(&path, &(next.join("\n") + "\n"));
}

#[test]
fn stalled_honours_review_by_on_active_plans() {
    let r = common::repo();
    let future = r.new_doc("plan", "services/shop", "Future review");
    assert_eq!(r.json(&["set", &future, "status=active", "review_by=2099-01-01", "--write"]).0, 0);
    backdate_updated(&r, &future, "2020-01-01");

    let overdue = r.new_doc("plan", "services/shop", "Overdue review");
    assert_eq!(r.json(&["set", &overdue, "status=active", "review_by=2020-01-01", "--write"]).0, 0);

    let plain = r.new_doc("plan", "services/shop", "Plain old plan");
    assert_eq!(r.json(&["set", &plain, "status=active", "--write"]).0, 0);
    backdate_updated(&r, &plain, "2020-01-01");

    let (code, v) = r.json(&["audit", "--kind", "stalled"]);
    assert_eq!(code, 0, "{v}");
    let items = v["items"].as_array().unwrap();
    assert_eq!(items.len(), 2, "{v}");
    let item_for = |id: &str| items.iter().find(|i| i["subject"] == id);
    assert!(item_for(&future).is_none(), "future review_by must not be stalled: {v}");
    assert!(item_for(&overdue).unwrap()["detail"].as_str().unwrap().contains("due for review on 2020-01-01"), "{v}");
    assert!(item_for(&plain).unwrap()["detail"].as_str().unwrap().contains("has no update"), "{v}");
}

#[test]
fn w1_ratchet_holds_audit_kinds_and_refuses_unknown_kind() {
    let r = common::repo();
    r.write(
        "spec.toml",
        &(r.read("spec.toml") + "\n[ratchet]\naudit_kinds = [\"stalled\"]\nfile = \".spec-ratchet.json\"\n"),
    );
    let p1 = r.new_doc("plan", "services/shop", "First stalled");
    assert_eq!(r.json(&["set", &p1, "status=active", "review_by=2020-01-01", "--write"]).0, 0);

    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(w1(&v), [("warn".into(), "no recorded counts for audit:stalled; record them".into())], "{v}");
    let (code, v) = r.json(&["check", "--write-ratchet", "--yes"]);
    assert_eq!((code, &v["written"]), (0, &Value::Bool(true)), "{v}");
    let rec: Value = serde_json::from_str(&r.read(".spec-ratchet.json")).unwrap();
    assert_eq!(rec["counts"]["audit:stalled"]["shop"], 1, "{rec}");

    let p2 = r.new_doc("plan", "services/shop", "Second stalled");
    assert_eq!(r.json(&["set", &p2, "status=active", "review_by=2020-01-01", "--write"]).0, 0);
    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 1, "{v}");
    let msg = "audit stalled items of shop rose from 1 to 2; fix the new ones (the record only falls)";
    assert_eq!(w1(&v), [("error".into(), msg.into())], "{v}");
    let fix =
        v["items"].as_array().unwrap().iter().find(|f| f["rule"] == "W1").unwrap()["fix"]["cmd"].as_str().unwrap();
    assert!(fix.contains("spec audit --kind stalled"), "{v}");

    assert_eq!(r.json(&["set", &p1, "review_by=2099-01-01", "--write"]).0, 0);
    assert_eq!(r.json(&["set", &p2, "review_by=2099-01-01", "--write"]).0, 0);
    let (code, v) = r.json(&["check"]);
    assert_eq!((code, v["ratchet"]["fell"].as_u64()), (0, Some(1)), "{v}");
    assert_eq!(r.json(&["check", "--write-ratchet", "--yes"]).0, 0);
    let rec: Value = serde_json::from_str(&r.read(".spec-ratchet.json")).unwrap();
    assert_eq!(rec["counts"]["audit:stalled"], serde_json::json!({}), "{rec}");

    r.write("spec.toml", &r.read("spec.toml").replace("[\"stalled\"]", "[\"bogus\"]"));
    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 1, "{v}");
    assert!(w1(&v).iter().any(|(sev, m)| sev == "error" && m.contains("unknown audit kind 'bogus'")), "{v}");
}

#[test]
fn w1_a_move_to_another_owner_carries_its_ratcheted_counts() {
    let r = common::repo();
    r.write(
        "spec.toml",
        &(r.read("spec.toml") + "\n[ratchet]\naudit_kinds = [\"stalled\"]\nfile = \".spec-ratchet.json\"\n"),
    );
    let kept = r.new_doc("plan", "services/shop", "Stalled and staying");
    let moving = r.new_doc("plan", "services/shop", "Stalled and moving");
    for id in [&kept, &moving] {
        assert_eq!(r.json(&["set", id, "status=active", "review_by=2020-01-01", "--write"]).0, 0);
    }
    assert_eq!(r.json(&["check", "--write-ratchet", "--yes"]).0, 0);
    let before = r.read(".spec-ratchet.json");

    let (code, v) = r.json(&["mv", &moving, "--owner", "blog"]);
    assert_eq!((code, v["ratchet"].as_str()), (0, Some(".spec-ratchet.json")), "{v}");
    assert_eq!(r.read(".spec-ratchet.json"), before, "a preview must not write");

    let (code, v) = r.json(&["mv", &moving, "--owner", "blog", "--write"]);
    assert_eq!(code, 0, "{v}");
    let rec: Value = serde_json::from_str(&r.read(".spec-ratchet.json")).unwrap();
    assert_eq!(rec["counts"]["audit:stalled"], serde_json::json!({"blog": 1, "shop": 1}), "{rec}");
    let (_, v) = r.json(&["check"]);
    assert!(w1(&v).is_empty(), "{v}");
    assert_eq!((v["ratchet"]["rose"].as_u64(), v["ratchet"]["fell"].as_u64()), (Some(0), Some(0)), "{v}");

    let (code, v) = r.json(&["mv", &kept, "--slug", "stalled-and-renamed", "--write"]);
    assert_eq!((code, &v["ratchet"]), (0, &Value::Null), "a move inside one owner carries nothing: {v}");
}
