//! An owner whose directory is, or lies under, a submodule (`services/*` over a gitlink): when it
//! is not checked out, L1, L3 and L6 skip its targets, and targets naming no owner, and L13
//! reports them.

#[path = "../common/mod.rs"]
mod common;

fn rules_hit(v: &serde_json::Value) -> Vec<String> {
    let mut hit: Vec<String> =
        v["items"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap().to_string()).collect();
    hit.sort();
    hit
}

fn messages(v: &serde_json::Value) -> Vec<String> {
    v["items"].as_array().unwrap().iter().map(|f| f["message"].as_str().unwrap().to_string()).collect()
}

fn gitlink(r: &common::Repo, at: &str) {
    let out = std::process::Command::new("git").args(["rev-parse", "HEAD"]).current_dir(r.path()).output().unwrap();
    let head = String::from_utf8(out.stdout).unwrap();
    std::fs::create_dir_all(r.path().join(at)).unwrap();
    r.git(&["update-index", "--add", "--cacheinfo", &format!("160000,{},{at}", head.trim())]);
}

/// A repository whose `services/cart` is a gitlink (when `linked`) or a plain directory, left
/// empty, and a document of shop citing three documents of the owner cart: two body references
/// and a relation. README.md, a [cites] file, cites a fourth. Returns the document's id and path.
fn citing_cart(linked: bool) -> (common::Repo, String, String) {
    let r = common::repo();
    r.write("spec.toml", &(r.read("spec.toml") + "[cites]\npaths = [\"README.md\"]\n"));
    if linked {
        gitlink(&r, "services/cart");
    } else {
        std::fs::create_dir_all(r.path().join("services/cart")).unwrap();
    }
    let doc = r.new_doc("plan", "services/shop", "Checkout uses the cart");
    let path = r.json(&["resolve", &doc]).1["path"].as_str().unwrap().to_string();
    let body = "\nSee [[plan:cart/20260101000000]] and [[sot:cart/20260101000001#totals]].\n";
    r.write(&path, &(r.read(&path) + body));
    assert_eq!(r.json(&["set", &doc, "rel.depends_on+=adr:cart/20260101000002", "--write"]).0, 0);
    r.write("README.md", "Cart rules: [[sot:cart/20260101000003]]\n");
    (r, doc, path)
}

fn check(r: &common::Repo, extra: &[&str]) -> (i32, serde_json::Value) {
    let mut args = vec!["check", "--rule", "L1", "--rule", "L3", "--rule", "L6", "--rule", "L13"];
    args.extend_from_slice(extra);
    r.json(&args)
}

fn depend_on_bare(r: &common::Repo, doc: &str) {
    assert_eq!(r.json(&["set", doc, "rel.depends_on+=app-cart", "--write"]).0, 0);
}

#[test]
fn l13_owner_in_unchecked_out_submodule_warns_once_with_count() {
    let (r, _, _) = citing_cart(true);
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (0, vec!["L13".to_string()]), "{v}");
    let f = &v["items"][0];
    assert_eq!(f["severity"], "warn", "{v}");
    assert_eq!(f["path"].as_str(), Some("README.md"), "the first citation in path order: {v}");
    let m = f["message"].as_str().unwrap();
    assert!(m.contains("owner cart lives in submodule services/cart, which is not checked out"), "{m}");
    assert!(m.contains("4 targets unchecked") && m.contains("git submodule update --init -- services/cart"), "{m}");
}

#[test]
fn l13_severity_error_fails_the_check() {
    let (r, _, _) = citing_cart(true);
    r.write("spec.toml", &format!("{}[check.severity]\nL13 = \"error\"\n", r.read("spec.toml")));
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (1, vec!["L13".to_string()]), "{v}");
    assert_eq!(v["errors"].as_u64(), Some(1), "{v}");
}

#[test]
fn l13_checked_out_submodule_with_missing_ids_still_errors() {
    let (r, _, _) = citing_cart(true);
    r.write("services/cart/README.md", "# Cart\n");
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (1, vec!["L1".into(), "L1".into(), "L3".into(), "L6".into()]), "{v}");
    assert!(v.to_string().contains("[[plan:cart/20260101000000]] names no document"), "{v}");
}

#[test]
fn l13_plain_empty_owner_directory_is_not_skipped() {
    let (r, _, _) = citing_cart(false);
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (1, vec!["L1".into(), "L1".into(), "L3".into(), "L6".into()]), "{v}");
    assert!(v.to_string().contains("target adr:cart/20260101000002 names no document"), "{v}");
}

#[test]
fn l13_staged_run_reports_only_a_change_that_adds_a_target() {
    let (r, _, path) = citing_cart(true);
    r.git(&["add", "--", ".", ":!services/cart"]);
    r.git(&["commit", "-qm", "cite the cart"]);
    r.write(&path, &(r.read(&path) + "\nAn unrelated line.\n"));
    r.git(&["add", "--", &path]);
    let (code, v) = check(&r, &["--staged"]);
    assert_eq!((code, rules_hit(&v)), (0, vec![]), "an old citation is not the change's: {v}");
    r.write(&path, &(r.read(&path) + "\nAnd [[guide:cart/20260101000004]].\n"));
    r.git(&["add", "--", &path]);
    let (code, v) = check(&r, &["--staged"]);
    assert_eq!((code, rules_hit(&v)), (0, vec!["L13".to_string()]), "{v}");
    assert!(v["items"][0]["message"].as_str().unwrap().contains("1 target unchecked"), "{v}");
}

#[test]
fn l13_owner_kind_nested_under_unchecked_gitlink_is_counted() {
    let (r, _, path) = citing_cart(true);
    let kind = "[[owners.kinds]]\npattern = \"libs/family/tiers/*\"\nid = \"pkg.tier-{1}\"\n[public]";
    r.write("spec.toml", &r.read("spec.toml").replacen("[public]", kind, 1));
    gitlink(&r, "libs/family");
    let refs = "\nTiers: [[sot:pkg.tier-internal/20260101000005]] [[sot:pkg.tier-open/20260101000006]].\n";
    r.write(&path, &(r.read(&path) + refs));
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (0, vec!["L13".to_string(), "L13".to_string()]), "{v}");
    let want = "owners pkg.tier-internal, pkg.tier-open live in submodule libs/family, which is not checked out: 2 targets unchecked";
    assert!(messages(&v).iter().any(|m| m.contains(want)), "{v}");
}

#[test]
fn l13_bare_target_with_unchecked_gitlink_gets_its_own_finding() {
    let (r, doc, _) = citing_cart(true);
    depend_on_bare(&r, &doc);
    let (code, v) = check(&r, &[]);
    assert_eq!((code, rules_hit(&v)), (0, vec!["L13".to_string(), "L13".to_string()]), "{v}");
    let m = messages(&v);
    let bare = "1 target without an owner unchecked while submodule services/cart is not checked out";
    assert!(m.iter().any(|x| x.contains(bare)), "{v}");
    assert!(m.iter().any(|x| x.contains("owner cart lives") && x.contains("4 targets unchecked")), "{v}");
}

#[test]
fn l13_bare_target_with_every_submodule_checked_out_is_an_error() {
    let (r, doc, _) = citing_cart(true);
    r.write("services/cart/README.md", "# Cart\n");
    depend_on_bare(&r, &doc);
    let (code, v) = check(&r, &[]);
    assert_eq!(code, 1, "{v}");
    assert!(!rules_hit(&v).contains(&"L13".to_string()), "{v}");
    assert!(v.to_string().contains("target app-cart names no document"), "{v}");
    let (r, doc, _) = citing_cart(false);
    depend_on_bare(&r, &doc);
    let (code, v) = check(&r, &[]);
    assert_eq!(code, 1, "{v}");
    assert!(!rules_hit(&v).contains(&"L13".to_string()), "{v}");
    assert!(v.to_string().contains("target app-cart names no document"), "{v}");
}
