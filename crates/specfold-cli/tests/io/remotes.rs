//! Documents in other repositories named `<remote>:<id>` through `[remotes.<name>]`.

#[path = "../common/mod.rs"]
mod common;

#[test]
fn remote_references_resolve_read_only_and_absent_remotes_are_skipped() {
    let shared = common::repo();
    let decision = shared.new_doc("guide", "services/shop", "Shared setup");
    let app = common::repo();
    let cfg = app.read("spec.toml");
    let dir = common::toml_path(shared.path());
    app.write(
        "spec.toml",
        &format!("{cfg}[remotes.org]\npath = {dir}\n[remotes.ci]\npath = \"/nonexistent/shared\"\n"),
    );
    let me = app.new_doc("guide", "services/shop", "Uses the shared setup");
    let p = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    let ok = format!("org:{decision}");
    let set = |rel: &str| {
        let (code, v) = app.json(&["set", &me, rel, "--write"]);
        assert_eq!(code, 0, "{v}");
    };
    set(&format!("rel.depends_on+={ok}"));
    set("rel.depends_on+=ci:guide:shop/anything");
    app.write(&p, &(app.read(&p) + &format!("\nSee [[{ok}]] and [[ci:adr:x/y]].\n")));
    let (code, v) = app.json(&["check", "--rule", "L1", "--rule", "L3"]);
    assert_eq!((code, v["errors"].as_u64()), (0, Some(0)), "{v}");

    set("rel.depends_on+=org:guide:shop/missing");
    set(&format!("rel.evidence+={ok}"));
    app.write(&p, &(app.read(&p) + &format!("\n[[{ok}#nope]]\n")));
    let (_, v) = app.json(&["check", "--rule", "L1", "--rule", "L3"]);
    let msgs: Vec<String> =
        v["items"].as_array().unwrap().iter().map(|f| f["message"].as_str().unwrap().to_string()).collect();
    assert_eq!(v["errors"], 3, "{v}");
    assert!(msgs.iter().any(|m| m.contains("names no document in the remote org")), "{msgs:?}");
    assert!(msgs.iter().any(|m| m.contains("which rel.evidence cannot point at")), "{msgs:?}");
    assert!(msgs.iter().any(|m| m.contains("has no anchor #nope")), "{msgs:?}");

    let (code, v) = app.json(&["show", &ok]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["remote"], "org", "{v}");
    assert_eq!(v["id"], decision.as_str(), "{v}");
    let (code, _) = app.json(&["show", "ci:guide:shop/anything"]);
    assert_ne!(code, 0);
    // Writes never reach the other repository.
    let before = shared.read(shared.json(&["resolve", &decision]).1["path"].as_str().unwrap());
    assert_ne!(app.json(&["set", &ok, "status=archived", "--write"]).0, 0);
    assert_eq!(shared.read(shared.json(&["resolve", &decision]).1["path"].as_str().unwrap()), before);
}

fn linked() -> (common::Repo, common::Repo, String) {
    let shared = common::repo();
    let doc = shared.new_doc("guide", "services/shop", "Shared setup");
    let app = common::repo();
    let cfg = app.read("spec.toml");
    let dir = common::toml_path(shared.path());
    app.write(
        "spec.toml",
        &format!(
            "{cfg}[cites]\npaths = [\"README.md\"]\n[remotes.org]\npath = {dir}\n[remotes.ci]\npath = \"/nonexistent/shared\"\n"
        ),
    );
    (shared, app, doc)
}

#[test]
fn cites_outside_documents_are_checked_against_remotes() {
    let (_shared, app, doc) = linked();
    app.write("README.md", &format!("See [[org:{doc}]] and [[ci:guide:a/b]].\n"));
    let (code, v) = app.json(&["check", "--rule", "L6"]);
    assert_eq!((code, v["errors"].as_u64()), (0, Some(0)), "{v}");
    app.write("README.md", "See [[org:guide:shop/missing]].\n");
    let (code, v) = app.json(&["check", "--rule", "L6"]);
    assert_eq!(code, 1, "{v}");
    assert!(v["items"][0]["message"].as_str().unwrap().contains("names no document in the remote org"), "{v}");
}

#[test]
fn a_translation_of_a_remote_source_records_and_tracks_its_revision() {
    let (shared, app, doc) = linked();
    let ko = app.new_doc("guide", "services/shop", "Setup in Korean");
    let rel = format!("rel.translation_of+=org:{doc}");
    assert_eq!(app.json(&["set", &ko, "lang=ko", &rel, "--write"]).0, 0);
    let (_, v) = app.json(&["check", "--rule", "R1"]);
    assert_eq!(v["warnings"], 1, "{v}");
    assert_eq!(app.json(&["set", &ko, "--source-rev", "--write"]).0, 0);
    assert_eq!(app.json(&["check", "--rule", "R1"]).1["warnings"], 0);
    let p = shared.json(&["resolve", &doc]).1["path"].as_str().unwrap().to_string();
    shared.write(&p, &(shared.read(&p) + "\nA new step.\n"));
    let (_, v) = app.json(&["check", "--rule", "R1"]);
    assert!(v["items"][0]["message"].as_str().unwrap().contains("changed since source_rev"), "{v}");
}

#[test]
fn doctor_lists_remotes_and_whether_they_are_present() {
    let (_shared, app, _doc) = linked();
    let (_, v) = app.json(&["doctor"]);
    let r = v["remotes"].as_array().unwrap();
    assert_eq!(r.len(), 2, "{v}");
    assert_eq!(r.iter().find(|x| x["name"] == "org").unwrap()["present"], true, "{v}");
    assert_eq!(r.iter().find(|x| x["name"] == "ci").unwrap()["present"], false, "{v}");
}

#[test]
fn a_pinned_remote_document_warns_when_it_changes() {
    let (shared, app, doc) = linked();
    let me = app.new_doc("guide", "services/shop", "Relies on the shared setup");
    let pin = format!("org:{doc}");
    let (code, v) = app.json(&["set", &me, "--pin", &pin, "--write"]);
    assert_eq!(code, 0, "{v}");
    let (_, v) = app.json(&["check"]);
    assert_eq!(v["errors"], 0, "{v}");
    assert!(app.json(&["check", "--rule", "S1"]).1["items"].as_array().unwrap().is_empty());
    assert!(app.json(&["check", "--rule", "L7"]).1["items"].as_array().unwrap().is_empty());
    let p = shared.json(&["resolve", &doc]).1["path"].as_str().unwrap().to_string();
    shared.write(&p, &(shared.read(&p) + "\nA new step.\n"));
    let (_, v) = app.json(&["check", "--rule", "L7"]);
    assert!(v["items"][0]["message"].as_str().unwrap().contains("changed since the pinned"), "{v}");
    assert_eq!(app.json(&["set", &me, "--pin", &pin, "--write"]).0, 0);
    assert!(app.json(&["check", "--rule", "L7"]).1["items"].as_array().unwrap().is_empty());
    assert_ne!(app.json(&["set", &me, "--pin", "ci:guide:a/b", "--write"]).0, 0);
    let mp = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    let text = app.read(&mp).replacen("pins:\n", "pins:\n  org:guide:shop/missing: sha256:0123456789ab\n", 1);
    app.write(&mp, &text);
    let (code, v) = app.json(&["check", "--rule", "L7"]);
    assert_eq!(code, 1, "{v}");
}

#[test]
fn consumers_of_a_shared_document_are_listed_from_either_side() {
    let (shared, app, doc) = linked();
    let me = app.new_doc("guide", "services/shop", "Relies on the shared setup");
    assert_eq!(app.json(&["set", &me, "--pin", &format!("org:{doc}"), "--write"]).0, 0);
    let (code, v) = app.json(&["graph", "consumers", &format!("org:{doc}")]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["items"][0]["repo"], ".", "{v}");
    assert_eq!(v["items"][0]["id"], me.as_str(), "{v}");
    assert_eq!(v["items"][0]["via"], "pins", "{v}");
    let cfg = shared.read("spec.toml");
    shared.write("spec.toml", &format!("{cfg}[remotes.apps]\npath = {}\n", common::toml_path(app.path())));
    let (code, v) = shared.json(&["graph", "consumers", &doc]);
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["items"][0]["repo"], "apps", "{v}");
    assert_eq!(v["items"].as_array().unwrap().len(), 1, "{v}");
    assert_ne!(app.json(&["graph", "consumers", "ci:guide:a/b"]).0, 0);
    let (_, t) = app.text(&["graph", "consumers", &format!("org:{doc}")]);
    assert!(t.contains("repo") && t.contains("via") && t.contains("repo '.' is this repository"), "{t}");
    assert!(t.contains("1 consumer of"), "{t}");
}

#[test]
fn no_consumers_says_so_and_names_where_it_searched() {
    let r = common::repo();
    let doc = r.new_doc("guide", "services/shop", "Nobody uses this");
    let (code, t) = r.text(&["graph", "consumers", &doc]);
    assert_eq!(code, 0, "{t}");
    assert!(t.contains("0 consumers of") && t.contains("no [remotes] in spec.toml"), "{t}");
    assert!(r.json(&["graph", "consumers", &doc]).1["searched"].as_str().unwrap().contains("this repository"));
}

#[test]
fn pins_are_removed_with_unpin_and_pin_errors_name_the_case() {
    let (_shared, app, doc) = linked();
    let me = app.new_doc("guide", "services/shop", "Relies on the shared setup");
    let local = app.new_doc("guide", "services/shop", "Local one");
    let msg = |args: &[&str]| {
        let (code, v) = app.json(args);
        assert_ne!(code, 0, "{v}");
        v.to_string()
    };
    assert!(msg(&["set", &me, "--pin", "zzz:guide:a/b", "--write"]).contains("'zzz' is not a configured remote"));
    assert!(msg(&["set", &me, "--pin", &local, "--write"]).contains("a document in this repository"));
    assert!(msg(&["set", &me, "--pin", "org:guide:shop/none", "--write"]).contains("the remote org has no document"));
    assert!(msg(&["set", &me, "--pin", "ci:guide:a/b", "--write"]).contains("not on disk"));
    let pin = format!("org:{doc}");
    let (_, v) = app.json(&["set", &me, "--pin", &pin, "--write"]);
    assert!(v["next"].as_str().unwrap_or_default().contains("--rule L7"), "{v}");
    assert!(msg(&["set", &me, "--unpin", "org:guide:shop/other", "--write"]).contains("has no pin"));
    assert_eq!(app.json(&["set", &me, "--unpin", &pin, "--write"]).0, 0);
    let p = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    assert!(!app.read(&p).contains("pins"), "{}", app.read(&p));
}

#[test]
fn a_translation_cannot_start_from_a_remote_source() {
    let (_shared, app, doc) = linked();
    let (code, v) = app.json(&["new", "--translation", "ko", "--from", &format!("org:{doc}"), "--write"]);
    assert_ne!(code, 0, "{v}");
    assert!(v.to_string().contains("never copies from"), "{v}");
}

#[test]
fn governs_into_another_project_is_external_for_p1_and_l5() {
    let app = common::repo();
    let cfg = app.read("spec.toml");
    app.write("spec.toml", &format!("{cfg}[remotes.child]\npath = \"../nowhere\"\npaths = [\"vendor/child\"]\n"));
    let me = app.new_doc("sot", "services/shop", "Uses child code");
    for g in ["rel.governs+=vendor/child/src", "rel.governs+=child:src/lib.rs"] {
        let (code, v) = app.json(&["set", &me, g, "--write"]);
        assert_eq!(code, 0, "{v}");
    }
    let (_, v) = app.json(&["check", "--rule", "P1", "--rule", "L5"]);
    assert_eq!(v["errors"], 0, "{v}");
    assert_eq!(v["warnings"], 0, "{v}");
}

#[test]
fn a_submodule_with_its_own_spec_toml_is_a_read_only_remote_when_asked() {
    let child = common::repo();
    let rule = child.new_doc("sot", "services/shop/src", "Child rule");
    child.write("services/shop/src/a.rs", "fn a() {}\n");
    child.commit("child");
    let app = common::repo();
    let url = child.path().to_str().unwrap();
    app.git(&["-c", "protocol.file.allow=always", "submodule", "add", "-q", url, "vendor/child"]);
    let me = app.new_doc("guide", "services/shop", "Uses child");
    let p = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    app.write(&p, &(app.read(&p) + &format!("\nSee [[child:{rule}]].\n")));
    assert_eq!(app.json(&["check", "--rule", "L1"]).1["errors"], 1, "off by default");
    app.write("spec.toml", &app.read("spec.toml").replace("schema = 1\n", "schema = 1\nsubmodule_remotes = true\n"));
    let (code, v) = app.json(&["check", "--rule", "L1"]);
    assert_eq!((code, v["errors"].as_u64()), (0, Some(0)), "{v}");
    let (code, t) = app.text(&["context", "vendor/child/services/shop/src/a.rs"]);
    assert_eq!(code, 0, "{t}");
    assert!(t.contains("owner child:shop, read-only remote") && t.contains(&format!("child:{rule}")), "{t}");
}

#[test]
fn another_repository_is_read_with_show_in_and_a_retired_remote_target_warns_when_asked() {
    let shared = common::repo();
    let old = shared.new_doc("guide", "services/shop", "Old setup");
    let app = common::repo();
    let dir = shared.path().to_string_lossy().to_string();
    let (code, t) = app.text(&["show", &old, "--in", &dir]);
    assert!(code == 0 && t.contains("Old setup"), "{t}");
    app.write("spec.toml", &format!("{}[remotes.org]\npath = {}\n", app.read("spec.toml"), common::toml_path(&dir)));
    let me = app.new_doc("guide", "services/shop", "Uses it");
    assert_eq!(app.json(&["set", &me, &format!("rel.depends_on+=org:{old}"), "--write"]).0, 0);
    let new = shared.new_doc("guide", "services/shop", "New setup");
    assert_eq!(shared.json(&["set", &new, &format!("rel.supersedes+={old}"), "--write"]).0, 0);
    assert_eq!(shared.json(&["set", &old, "status=superseded", "--write"]).0, 0, "{}", shared.json(&["show", &old]).1);
    assert_eq!(app.json(&["check", "--rule", "L3"]).1["warnings"], 0, "off by default");
    app.write("spec.toml", &format!("{}[check]\nremote_status = true\n", app.read("spec.toml")));
    let (code, t) = app.text(&["check", "--rule", "L3"]);
    assert_eq!(code, 0, "{t}");
    assert!(t.contains("is superseded in its repository") && t.contains(&format!("rel.depends_on+=org:{new}")), "{t}");
}

#[test]
fn a_public_repository_mapped_to_a_private_root_resolves_ids_and_writes_nothing_in_its_tree() {
    let private = common::repo();
    let id = private.new_doc("guide", "services/shop", "Private note");
    let public = tempfile::tempdir().unwrap();
    let pubdir = public.path().join("lib");
    std::fs::create_dir_all(&pubdir).unwrap();
    assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&pubdir).status().unwrap().success());
    let roots = public.path().join("roots.toml");
    let run = |args: &[&str]| {
        let out = private.spec().current_dir(&pubdir).env("SPECFOLD_ROOTS", &roots).args(args).output().unwrap();
        (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
    };
    assert_ne!(run(&["show", &id]).0, 0, "unmapped: the public repository has no such document");
    let text =
        format!("[[root]]\nrepo = {}\nspec = {}\n", common::toml_path(&pubdir), common::toml_path(private.path()));
    std::fs::write(&roots, text).unwrap();
    let (code, t) = run(&["show", &id]);
    assert!(code == 0 && t.contains("Private note"), "{t}");
    let (code, t) = run(&["new", "guide", "--title", "Another", "--owner", "shop", "--write"]);
    assert_eq!(code, 0, "{t}");
    let names: Vec<_> = std::fs::read_dir(&pubdir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from(".git")], "nothing written in the public tree");
}

#[test]
fn an_id_prefix_resolves_from_the_user_level_roots_file_and_an_unknown_one_is_named() {
    let other = common::repo();
    let id = other.new_doc("guide", "services/shop", "Over there");
    let app = common::repo();
    let roots = app.path().join("roots.toml");
    let run = |args: &[&str]| {
        let out = app.spec().env("SPECFOLD_ROOTS", &roots).args(args).output().unwrap();
        let both = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
        (out.status.code().unwrap_or(-1), both)
    };
    std::fs::write(&roots, format!("[prefix]\nlib = {}\n", common::toml_path(other.path()))).unwrap();
    let (code, t) = run(&["show", &format!("lib:{id}")]);
    assert!(code == 0 && t.contains("Over there"), "{t}");
    let (code, t) = run(&["show", &format!("zz:{id}")]);
    assert!(code == 2 && t.contains("unknown id prefix 'zz'") && t.contains("--root <repo>"), "{t}");
    let (code, t) = run(&["show", &id, "--root", other.path().to_str().unwrap()]);
    assert!(code == 0 && t.contains("Over there"), "{t}");
}

/// A spec root publishing packages/cli (its documents kept with services/shop), and a public
/// clone of that package outside it, mapped in a roots.toml that does not exist yet.
fn spec_root_and_public_clone(public: &str) -> (common::Repo, tempfile::TempDir, std::path::PathBuf) {
    let private = common::repo();
    let toml = private.read("spec.toml");
    let head = toml.split("[public]").next().unwrap();
    private.write(
        "spec.toml",
        &format!(
            "{head}[[owners.kinds]]\npattern = \"packages/*\"\nid = \"pkg.{{1}}\"\n[public]\npaths = [{public}]\n[public.companion]\n\"packages/cli\" = \"services/shop\"\n"
        ),
    );
    private.write("packages/cli/Cargo.toml", "[package]\nname = \"cli\"\n");
    private.commit("publish packages/cli");
    let outside = tempfile::tempdir().unwrap();
    let clone = outside.path().join("cli-public");
    std::fs::create_dir_all(clone.join("src")).unwrap();
    assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&clone).status().unwrap().success());
    (private, outside, clone)
}

fn run_in(private: &common::Repo, dir: &std::path::Path, roots: &std::path::Path, args: &[&str]) -> (i32, String) {
    let out = private.spec().current_dir(dir).env("SPECFOLD_ROOTS", roots).args(args).output().unwrap();
    let both = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (out.status.code().unwrap_or(-1), both)
}

#[test]
fn e1_a_path_typed_in_a_mapped_public_clone_is_read_below_its_public_path() {
    let (private, outside, clone) = spec_root_and_public_clone("\"packages/cli\"");
    let roots = outside.path().join("roots.toml");
    let (code, before) =
        run_in(&private, private.path(), &roots, &["new", "adr", "X", "--governs", "services/shop/src"]);
    assert!(code == 0 && before.contains("would create adr:shop/"), "without roots.toml nothing changes: {before}");
    let (_, want) =
        run_in(&private, private.path(), &roots, &["new", "adr", "X", "--governs", "packages/cli/src/a.rs"]);
    assert!(want.contains("would create adr:shop/"), "{want}");
    std::fs::write(
        &roots,
        format!("[[root]]\nrepo = {}\nspec = {}\n", common::toml_path(&clone), common::toml_path(private.path())),
    )
    .unwrap();
    let (code, t) = run_in(&private, &clone, &roots, &["new", "adr", "X", "--governs", "src/a.rs"]);
    assert!(code == 0 && t.contains("would create adr:shop/"), "{t}");
    assert_eq!(t.lines().nth(1), want.lines().nth(1), "the same owner as the spec root's own path");
    let (code, t) = run_in(&private, &clone.join("src"), &roots, &["context", "a.rs"]);
    assert!(code == 0 && t.contains("packages/cli/src/a.rs  (owner pkg.cli)"), "{t}");
    let (code, t) = run_in(&private, &clone, &roots, &["new", "adr", "X"]);
    assert!(code == 0 && t.contains("would create adr:shop/"), "the clone itself is packages/cli: {t}");
    let names: Vec<_> = std::fs::read_dir(&clone).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 2, "previews write nothing in the clone: {names:?}");
}

/// A repository with a present remote `org`, an absent remote `ci` tried at two directories, and
/// one document here, returned as its id and path after the remote document's id.
fn with_absent_remote() -> (common::Repo, common::Repo, String, String, String) {
    let (shared, app, doc) = linked();
    let toml = app.read("spec.toml").replace(
        "[remotes.ci]\npath = \"/nonexistent/shared\"\n",
        "[remotes.ci]\npath = \"/nonexistent/shared\"\npaths = [\"vendor/shared\"]\n",
    );
    app.write("spec.toml", &toml);
    let me = app.new_doc("guide", "services/shop", "Uses the shared setup");
    let p = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    (shared, app, doc, me, p)
}

fn l11(app: &common::Repo, extra: &[&str]) -> (i32, Vec<serde_json::Value>) {
    let mut args = vec!["check", "--rule", "L11"];
    args.extend_from_slice(extra);
    let (code, v) = app.json(&args);
    (code, v["items"].as_array().unwrap().clone())
}

#[test]
fn l11_a_cited_absent_remote_warns_once_naming_every_directory_tried() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write(&p, &(app.read(&p) + "\nSee [[ci:guide:a/b]] and [[ci:adr:x/y]].\n"));
    let (code, items) = l11(&app, &[]);
    assert_eq!(code, 0, "{items:?}");
    assert_eq!(items.len(), 1, "one finding per remote: {items:?}");
    let f = &items[0];
    assert_eq!((f["rule"].as_str(), f["severity"].as_str()), (Some("L11"), Some("warn")), "{f}");
    // The directories tried are shown in the platform's own form.
    let m = f["message"].as_str().unwrap().replace('\\', "/");
    assert!(m.contains("remote ci") && m.contains("2 citations"), "{m}");
    assert!(m.contains("/nonexistent/shared") && m.contains("vendor/shared"), "{m}");
    assert_eq!(f["path"].as_str(), Some(p.as_str()), "{f}");
}

#[test]
fn l11_an_uncited_absent_remote_is_silent() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write(&p, &(app.read(&p) + "\nNo remote here.\n"));
    let (code, items) = l11(&app, &[]);
    assert_eq!((code, items.len()), (0, 0), "{items:?}");
}

#[test]
fn l11_a_cited_present_remote_is_silent() {
    let (_shared, app, doc, me, p) = with_absent_remote();
    app.write(&p, &(app.read(&p) + &format!("\nSee [[org:{doc}]].\n")));
    assert_eq!(app.json(&["set", &me, "--pin", &format!("org:{doc}"), "--write"]).0, 0);
    let (code, items) = l11(&app, &[]);
    assert_eq!((code, items.len()), (0, 0), "{items:?}");
}

#[test]
fn l11_severity_error_fails_the_check() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write(&p, &(app.read(&p) + "\nSee [[ci:guide:a/b]].\n"));
    app.write("spec.toml", &format!("{}[check.severity]\nL11 = \"error\"\n", app.read("spec.toml")));
    let (code, v) = app.json(&["check", "--rule", "L11"]);
    assert_eq!((code, v["errors"].as_u64()), (1, Some(1)), "{v}");
}

#[test]
fn l11_relations_pins_and_outside_cites_each_count_as_citations() {
    let (_shared, app, _, me, p) = with_absent_remote();
    assert_eq!(app.json(&["set", &me, "rel.depends_on+=ci:guide:a/b", "--write"]).0, 0);
    assert_eq!(l11(&app, &[]).1.len(), 1, "a relation");
    assert_eq!(app.json(&["set", &me, "rel.depends_on-=ci:guide:a/b", "--write"]).0, 0);
    assert_eq!(l11(&app, &[]).1.len(), 0);
    let text = app.read(&p).replacen("\nstatus:", "\npins:\n  ci:guide:a/b: sha256:0123456789ab\nstatus:", 1);
    app.write(&p, &text);
    assert_eq!(l11(&app, &[]).1.len(), 1, "a pin: {}", app.read(&p));
    app.write(&p, &text.replacen("pins:\n  ci:guide:a/b: sha256:0123456789ab\n", "", 1));
    assert_eq!(l11(&app, &[]).1.len(), 0);
    app.write("README.md", "See [[ci:guide:a/b]].\n");
    let (_, items) = l11(&app, &[]);
    assert_eq!(items.len(), 1, "a cite outside documents: {items:?}");
    assert_eq!(items[0]["path"], "README.md", "{items:?}");
}

#[test]
fn l11_staged_runs_report_only_a_change_that_adds_a_citation() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write(&p, &(app.read(&p) + "\nSee [[ci:guide:a/b]].\n"));
    app.commit("cite an absent remote");
    app.write(&p, &(app.read(&p) + "\nAn unrelated line.\n"));
    app.git(&["add", &p]);
    let (code, items) = l11(&app, &["--staged"]);
    assert_eq!((code, items.len()), (0, 0), "an old citation is not the change's: {items:?}");
    app.write(&p, &(app.read(&p) + "\nAnd [[ci:adr:x/y]].\n"));
    app.git(&["add", &p]);
    let (_, items) = l11(&app, &["--staged"]);
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(items[0]["message"].as_str().unwrap().contains("1 citation "), "{items:?}");
}

#[test]
fn l11_a_remote_directory_with_an_unreadable_spec_toml_is_reported_as_such() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write("vendor/shared/spec.toml", "this is = not [toml\n");
    app.write(&p, &(app.read(&p) + "\nSee [[ci:guide:a/b]].\n"));
    let (code, items) = l11(&app, &[]);
    assert_eq!((code, items.len()), (0, 1), "{items:?}");
    let m = items[0]["message"].as_str().unwrap().replace('\\', "/");
    assert!(m.contains("vendor/shared is on disk but its spec.toml cannot be read"), "{m}");
    assert!(!m.contains("none of its directories"), "{m}");
}

#[test]
fn l11_a_target_under_an_unknown_relation_is_not_counted() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    let text = app.read(&p).replacen("  governs:", "  inspired_by: [ci:guide:a/b]\n  governs:", 1);
    app.write(&p, &text);
    let (code, items) = l11(&app, &[]);
    assert_eq!((code, items.len()), (0, 0), "{items:?}");
}

#[test]
fn l11_staged_body_prose_naming_an_old_relation_target_adds_no_citation() {
    let (_shared, app, _, me, p) = with_absent_remote();
    assert_eq!(app.json(&["set", &me, "rel.depends_on+=ci:guide:a/b", "--write"]).0, 0);
    app.commit("relate to an absent remote");
    app.write(&p, &(app.read(&p) + "\nThe old ci:guide:a/b note still applies.\n"));
    app.git(&["add", &p]);
    let (code, items) = l11(&app, &["--staged"]);
    assert_eq!((code, items.len()), (0, 0), "prose is not a frontmatter line: {items:?}");
    app.write(&p, &(app.read(&p) + "\nSee [[ci:guide:a/b]].\n"));
    app.git(&["add", &p]);
    let (_, items) = l11(&app, &["--staged"]);
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(items[0]["message"].as_str().unwrap().contains("1 citation "), "counted once: {items:?}");
}

#[test]
fn l11_staged_a_longer_id_on_an_added_line_does_not_count_its_prefix() {
    let (_shared, app, _, me, p) = with_absent_remote();
    assert_eq!(app.json(&["set", &me, "rel.depends_on+=ci:guide:a/b", "--write"]).0, 0);
    app.commit("relate to an absent remote");
    let text = app.read(&p).replacen("  governs:", "  evidence: [ci:guide:a/b0]\n  governs:", 1);
    app.write(&p, &text);
    app.git(&["add", &p]);
    let (_, items) = l11(&app, &["--staged"]);
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(items[0]["message"].as_str().unwrap().contains("1 citation "), "only a/b0: {items:?}");
}

#[test]
fn l11_staged_a_new_pin_does_not_count_the_relation_to_the_same_target() {
    let (_shared, app, _, me, p) = with_absent_remote();
    assert_eq!(app.json(&["set", &me, "rel.depends_on+=ci:guide:a/b", "--write"]).0, 0);
    app.commit("relate to an absent remote");
    app.write(&p, &app.read(&p).replacen("\nstatus:", "\npins:\n  ci:guide:a/b: sha256:0123456789ab\nstatus:", 1));
    app.git(&["add", &p]);
    let (_, items) = l11(&app, &["--staged"]);
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(items[0]["message"].as_str().unwrap().contains("1 citation "), "only the pin: {items:?}");
}

#[test]
fn l11_staged_reads_the_frontmatter_of_a_file_saved_with_a_byte_order_mark() {
    let (_shared, app, _, _me, p) = with_absent_remote();
    app.write(&p, &format!("\u{feff}{}", app.read(&p)));
    app.commit("save with a byte order mark");
    app.write(&p, &app.read(&p).replacen("  governs:", "  depends_on: [ci:guide:a/b]\n  governs:", 1));
    app.git(&["add", &p]);
    let (_, items) = l11(&app, &["--staged"]);
    assert_eq!(items.len(), 1, "{items:?}");
}

#[test]
fn l11_loads_no_remote_when_none_is_cited() {
    let (_shared, app, doc, _me, p) = with_absent_remote();
    let trace = |app: &common::Repo| {
        let o = app.spec().args(["check", "--rule", "L11"]).env("SPECFOLD_TRACE", "1").output().unwrap();
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    let t = trace(&app);
    assert!(!t.contains("remote org"), "{t}");
    app.write(&p, &(app.read(&p) + &format!("\nSee [[org:{doc}]].\n")));
    let t = trace(&app);
    assert!(t.contains("remote org"), "a cited remote is loaded: {t}");
}

#[test]
fn l6_and_l11_share_one_cites_scan_per_run() {
    let (_shared, app, _, _me, _p) = with_absent_remote();
    app.write("README.md", "See [[ci:guide:a/b]].\n");
    let scans = |app: &common::Repo, extra: &[&str]| {
        let mut args = vec!["check", "--rule", "L6", "--rule", "L11"];
        args.extend_from_slice(extra);
        let o = app.spec().args(&args).env("SPECFOLD_TRACE", "1").output().unwrap();
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        (err.matches("L6 list").count(), err)
    };
    let (n, err) = scans(&app, &[]);
    assert_eq!(n, 1, "{err}");
    app.commit("cite outside documents");
    app.write("README.md", "See [[ci:guide:a/b]] and [[ci:adr:x/y]].\n");
    app.git(&["add", "README.md"]);
    let (n, err) = scans(&app, &["--staged"]);
    assert_eq!(n, 1, "{err}");
}

#[test]
fn a_run_selecting_neither_l6_nor_l11_does_not_scan_cites() {
    let (_shared, app, _, _me, _p) = with_absent_remote();
    app.write("README.md", "See [[ci:guide:a/b]].\n");
    let o = app.spec().args(["check", "--rule", "L1", "--rule", "L3"]).env("SPECFOLD_TRACE", "1").output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(err.contains("specfold:") && !err.contains("L6 list"), "{err}");
    let o = app.spec().args(["check", "--skip", "L6", "--skip", "L11"]).env("SPECFOLD_TRACE", "1").output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(!err.contains("L6 list"), "{err}");
}

#[test]
fn e1_a_clone_no_public_path_names_refuses_paths_missing_from_the_spec_root() {
    let (private, outside, clone) = spec_root_and_public_clone("\"libs/open\", \"packages/cli\"");
    let roots = outside.path().join("roots.toml");
    let entry =
        format!("[[root]]\nrepo = {}\nspec = {}\n", common::toml_path(&clone), common::toml_path(private.path()));
    std::fs::write(&roots, &entry).unwrap();
    let (code, t) = run_in(&private, &clone, &roots, &["new", "adr", "X", "--governs", "src/a.rs"]);
    assert!(code == 2 && t.contains("no [public] path there is named for that repository"), "{t}");
    assert!(t.contains("add public =") && !t.contains("would create"), "{t}");
    let (code, t) = run_in(&private, &clone, &roots, &["new", "adr", "X", "--governs", "services/shop/src"]);
    assert!(code == 0 && t.contains("would create adr:shop/"), "a path the spec root has is read there: {t}");
    std::fs::write(&roots, format!("{entry}public = \"packages/cli\"\n")).unwrap();
    let (code, t) = run_in(&private, &clone, &roots, &["graph", "governs", "src/a.rs", "--json"]);
    assert!(code == 0 && t.contains("spec context packages/cli/src/a.rs"), "{t}");
}

/// A shared repository read as the remote `org`, cited by one document of `app`; with `subset`,
/// the shared repository declares itself a vendored subset.
fn cited_remote(subset: bool) -> (common::Repo, common::Repo, String, String, String) {
    let shared = common::repo();
    let held = shared.new_doc("guide", "services/shop", "Shared setup");
    if subset {
        shared.write("spec.toml", &shared.read("spec.toml").replacen("[spec]\n", "[spec]\nsubset = true\n", 1));
    }
    let app = common::repo();
    let cfg = app.read("spec.toml");
    let dir = common::toml_path(shared.path());
    app.write("spec.toml", &format!("{cfg}[cites]\npaths = [\"README.md\"]\n[remotes.org]\npath = {dir}\n"));
    let me = app.new_doc("guide", "services/shop", "Uses the shared setup");
    let p = app.json(&["resolve", &me]).1["path"].as_str().unwrap().to_string();
    (shared, app, held, me, p)
}

fn messages(v: &serde_json::Value, rule: &str, severity: &str) -> Vec<String> {
    let items = v["items"].as_array().unwrap().iter();
    let picked = items.filter(|f| f["rule"] == rule && f["severity"] == severity);
    picked.map(|f| f["message"].as_str().unwrap().to_string()).collect()
}

#[test]
fn subset_remote_missing_ids_warn_under_l11_instead_of_failing() {
    let (_shared, app, _held, me, p) = cited_remote(true);
    let (code, v) = app.json(&["set", &me, "rel.depends_on+=org:guide:shop/elsewhere", "--write"]);
    assert_eq!(code, 0, "{v}");
    app.write(&p, &(app.read(&p) + "\nSee [[org:guide:shop/other]].\n"));
    app.write("README.md", "See [[org:guide:shop/third]].\n");
    let (code, v) = app.json(&["check", "--rule", "L1", "--rule", "L3", "--rule", "L6"]);
    assert_eq!((code, v["errors"].as_u64()), (0, Some(0)), "{v}");
    let warned = messages(&v, "L11", "warn");
    assert_eq!(warned.len(), 3, "{v}");
    for written in
        ["[[org:guide:shop/other]]", "rel.depends_on target org:guide:shop/elsewhere", "[[org:guide:shop/third]]"]
    {
        let m = format!("{written} is not in the vendored subset of the remote org");
        assert!(warned.iter().any(|w| w.starts_with(&m)), "{m}: {warned:?}");
    }
}

#[test]
fn subset_remote_held_ids_are_checked_as_before() {
    let (_shared, app, held, me, p) = cited_remote(true);
    let ok = format!("org:{held}");
    let (code, v) = app.json(&["set", &me, &format!("rel.depends_on+={ok}"), "--write"]);
    assert_eq!(code, 0, "{v}");
    app.write(&p, &(app.read(&p) + &format!("\nSee [[{ok}]].\n")));
    let (code, v) = app.json(&["check", "--rule", "L1", "--rule", "L3"]);
    assert_eq!((code, v["errors"].as_u64(), v["warnings"].as_u64()), (0, Some(0), Some(0)), "{v}");

    let (code, v) = app.json(&["set", &me, &format!("rel.evidence+={ok}"), "--write"]);
    assert_eq!(code, 0, "{v}");
    app.write(&p, &(app.read(&p) + &format!("\n[[{ok}#nope]]\n")));
    let (code, v) = app.json(&["check", "--rule", "L1", "--rule", "L3"]);
    assert_eq!(code, 1, "{v}");
    let errors = [messages(&v, "L1", "error"), messages(&v, "L3", "error")].concat();
    assert_eq!(errors.len(), 2, "{v}");
    assert!(errors.iter().any(|m| m.contains("which rel.evidence cannot point at")), "{errors:?}");
    assert!(errors.iter().any(|m| m.contains("has no anchor #nope")), "{errors:?}");
}

#[test]
fn remote_without_subset_missing_id_stays_an_error() {
    let (_shared, app, _held, me, p) = cited_remote(false);
    let (code, v) = app.json(&["set", &me, "rel.depends_on+=org:guide:shop/elsewhere", "--write"]);
    assert_eq!(code, 0, "{v}");
    app.write(&p, &(app.read(&p) + "\nSee [[org:guide:shop/other]].\n"));
    let (code, v) = app.json(&["check", "--rule", "L1", "--rule", "L3"]);
    assert_eq!((code, v["errors"].as_u64()), (1, Some(2)), "{v}");
    assert!(messages(&v, "L11", "warn").is_empty(), "{v}");
    let errors = [messages(&v, "L1", "error"), messages(&v, "L3", "error")].concat();
    assert!(errors.iter().all(|m| m.contains("names no document in the remote org")), "{errors:?}");
}
