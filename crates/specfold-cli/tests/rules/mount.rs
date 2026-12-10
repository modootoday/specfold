//! A repository a larger workspace mounts (`[owners] mount`): governs are written from the
//! workspace root (L10), and L5 finds them from this repository's root.

#[path = "../common/mod.rs"]
mod common;

fn rules_hit(v: &serde_json::Value) -> Vec<String> {
    v["items"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap().to_string()).collect()
}

fn mounted(at: &str) -> common::Repo {
    let r = common::repo();
    let toml = r.read("spec.toml").replacen("root = \"ws\"\n", &format!("root = \"ws\"\nmount = \"{at}\"\n"), 1);
    r.write("spec.toml", &toml);
    r
}

#[test]
fn l10_governs_written_from_the_repository_is_an_error_with_a_fix() {
    let r = mounted("apps/shop");
    r.new_doc("plan", "services/shop", "Local form");
    let (code, v) = r.json(&["check", "--rule", "L10"]);
    assert_eq!(code, 1, "{v}");
    assert_eq!(rules_hit(&v), ["L10"], "{v}");
    assert!(v.to_string().contains("rel.governs+=apps/shop/services/shop"), "{v}");
}

#[test]
fn l10_governs_under_the_mount_passes() {
    let r = mounted("apps/shop");
    r.new_doc("plan", "apps/shop/services/shop", "Workspace form");
    r.new_doc("plan", "apps/shop", "The whole repository");
    let (code, v) = r.json(&["check", "--rule", "L10"]);
    assert_eq!((code, rules_hit(&v)), (0, vec![]), "{v}");
}

#[test]
fn l10_without_a_mount_reports_nothing() {
    let r = common::repo();
    r.new_doc("plan", "services/shop", "Local form");
    let (code, v) = r.json(&["check", "--rule", "L10"]);
    assert_eq!((code, rules_hit(&v)), (0, vec![]), "{v}");
}

#[test]
fn l5_reads_a_mounted_governs_from_the_repository_root() {
    let r = mounted("apps/shop");
    r.new_doc("plan", "apps/shop/services/shop/src/**", "Existing code");
    let (_, v) = r.json(&["check", "--rule", "L5"]);
    assert!(rules_hit(&v).is_empty(), "{v}");
    r.new_doc("plan", "apps/shop/services/gone", "Missing code");
    let (_, v) = r.json(&["check", "--rule", "L5"]);
    assert_eq!(rules_hit(&v), ["L5"], "{v}");
    assert!(v.to_string().contains("services/gone does not exist"), "{v}");
}

#[test]
fn a_mount_with_a_parent_step_or_a_root_is_refused() {
    for bad in ["../shop", "/apps/shop", "apps/*", "apps/../shop", ""] {
        let r = mounted(bad);
        let (code, out) = r.text(&["check"]);
        assert_eq!(code, 2, "mount {bad:?}: {out}");
    }
}

/// A workspace with a root document, a document of another owner and an alias, and a repository
/// it mounts at `apps/<dir>` with one document citing all three.
struct Mounted {
    ws: common::Repo,
    brand: common::Repo,
    doc: String,
    path: String,
}

fn in_workspace() -> Mounted {
    let ws = common::repo();
    let root = ws.new_doc("sot", "spec.toml", "Workspace layout");
    let sibling = ws.new_doc("sot", "services/blog", "Blog rules");
    let plan = ws.new_doc("plan", "services/shop", "Old plan");
    ws.write(".spec/_aliases.tsv", &format!("# old\tnew\nplan/old-plan.md\t{plan}\n"));
    std::fs::create_dir_all(ws.path().join("apps")).unwrap();
    let brand = common::Repo::new(tempfile::tempdir_in(ws.path().join("apps")).unwrap());
    let mount = format!("apps/{}", brand.path().file_name().unwrap().to_str().unwrap());
    brand.git(&["init", "-q", "-b", "main"]);
    brand.write("spec.toml", &format!("[spec]\nschema = 1\n[owners]\nroot = \"brand\"\nmount = \"{mount}\"\n"));
    let doc = brand.new_doc("sot", &mount, "Brand rules");
    let path = brand.json(&["resolve", &doc]).1["path"].as_str().unwrap().to_string();
    brand.write(&path, &(brand.read(&path) + &format!("\n[[{root}]] [[{sibling}]] [[plan/old-plan.md]]\n")));
    assert_eq!(brand.json(&["set", &doc, &format!("rel.depends_on+={sibling}"), "--write"]).0, 0);
    assert_eq!(brand.json(&["set", &doc, "rel.depends_on+=plan/old-plan.md", "--write"]).0, 0);
    Mounted { ws, brand, doc, path }
}

fn errors(r: &common::Repo) -> (u64, serde_json::Value) {
    let (_, v) = r.json(&["check", "--rule", "L1", "--rule", "L3"]);
    (v["errors"].as_u64().unwrap(), v)
}

#[test]
fn a_mounted_repository_resolves_workspace_sibling_and_alias_targets_in_its_parent() {
    let m = in_workspace();
    let (n, v) = errors(&m.brand);
    assert_eq!(n, 0, "{v}");
}

#[test]
fn a_target_the_mounting_workspace_lacks_is_still_an_error() {
    let m = in_workspace();
    m.brand.write(&m.path, &(m.brand.read(&m.path) + "\n[[plan:ws/19990101000000]]\n"));
    assert_eq!(m.brand.json(&["set", &m.doc, "rel.depends_on+=nowhere", "--write"]).0, 0);
    let (n, v) = errors(&m.brand);
    assert_eq!(n, 2, "{v}");
    assert!(v.to_string().contains("[[plan:ws/19990101000000]] names no document"), "{v}");
    assert!(v.to_string().contains("target nowhere names no document"), "{v}");
}

#[test]
fn l12_targets_left_to_an_absent_workspace_warn_once_naming_where_it_was_looked_for() {
    let m = in_workspace();
    std::fs::rename(m.ws.path().join("spec.toml"), m.ws.path().join("spec.toml.off")).unwrap();
    let (code, v) = m.brand.json(&["check", "--rule", "L12"]);
    assert_eq!((code, rules_hit(&v)), (0, vec!["L12".to_string()]), "{v}");
    let f = &v["items"][0];
    assert_eq!(f["severity"], "warn", "{v}");
    let msg = f["message"].as_str().unwrap();
    let ws = std::fs::canonicalize(m.ws.path()).unwrap();
    assert!(msg.contains("5 references") && msg.contains(ws.to_str().unwrap()), "{msg}");
}

#[test]
fn l12_counts_a_relation_whose_anchor_is_missing_here_as_l3_hands_it_over() {
    let m = in_workspace();
    let target = format!("rel.depends_on+={}#no-such-section", m.doc);
    assert_eq!(m.brand.json(&["set", &m.doc, &target, "--write"]).0, 0);
    std::fs::rename(m.ws.path().join("spec.toml"), m.ws.path().join("spec.toml.off")).unwrap();
    let (_, v) = m.brand.json(&["check", "--rule", "L12"]);
    let msg = v["items"][0]["message"].as_str().unwrap_or_default().to_string();
    assert!(msg.contains("6 references"), "{v}");
}

#[test]
fn l12_reads_the_workspace_only_when_a_target_is_handed_to_it() {
    let m = in_workspace();
    let trace = |r: &common::Repo| {
        let o = r.spec().args(["check", "--rule", "L12"]).env("SPECFOLD_TRACE", "1").output().unwrap();
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    let t = trace(&m.brand);
    assert!(t.contains("remote workspace"), "{t}");
    std::fs::remove_file(m.brand.path().join(&m.path)).unwrap();
    let t = trace(&m.brand);
    assert!(!t.contains("remote workspace"), "{t}");
}

#[test]
fn l12_with_the_workspace_on_disk_reports_nothing() {
    let m = in_workspace();
    let (code, v) = m.brand.json(&["check", "--rule", "L12"]);
    assert_eq!((code, rules_hit(&v)), (0, vec![]), "{v}");
}

#[test]
fn l12_a_clone_on_its_own_warns_only_when_a_target_was_left_to_the_workspace() {
    let r = mounted("apps/shop");
    let doc = r.new_doc("plan", "apps/shop/services/shop", "Workspace form");
    let (code, v) = r.json(&["check", "--rule", "L12"]);
    assert_eq!((code, rules_hit(&v)), (0, vec![]), "{v}");
    assert_eq!(r.json(&["set", &doc, "rel.depends_on+=plan:ws/19990101000000", "--write"]).0, 0);
    let toml = r.read("spec.toml");
    r.write("spec.toml", &format!("{toml}[check.severity]\nL12 = \"error\"\n"));
    let (code, v) = r.json(&["check", "--rule", "L12"]);
    assert_eq!((code, rules_hit(&v)), (1, vec!["L12".to_string()]), "{v}");
    assert!(v["items"][0]["message"].as_str().unwrap().contains("apps/shop"), "{v}");
}

#[test]
fn without_the_mounting_workspace_on_disk_its_targets_are_skipped() {
    let m = in_workspace();
    m.brand.write(&m.path, &(m.brand.read(&m.path) + "\n[[plan:ws/19990101000000]]\n"));
    std::fs::rename(m.ws.path().join("spec.toml"), m.ws.path().join("spec.toml.off")).unwrap();
    let (n, v) = errors(&m.brand);
    assert_eq!(n, 0, "{v}");
}
