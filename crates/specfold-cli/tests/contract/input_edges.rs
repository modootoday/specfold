//! Input edge cases from the evaluation rounds: values that start with `-`, `--text -`, files
//! that are not UTF-8, the checks `set aliases=` points at, slugs that drop words, and errors
//! whose next step is a real command (C74-C79).

#[path = "../common/mod.rs"]
mod common;

#[test]
fn values_may_start_with_a_hyphen() {
    let r = common::repo();
    let (code, v) = r.json(&["new", "adr", "--governs", "services/shop", "--title", "-1 retries", "--write"]);
    assert_eq!(code, 0, "{v}");
    let id = v["id"].as_str().unwrap().to_string();
    assert!(r.json(&["show", &id]).1.to_string().contains("-1 retries"));
    let (code, v) = r.json(&["edit", &id, "--section", "Decision", "--text", "- [ ] wire gateway", "--write"]);
    assert_eq!(code, 0, "{v}");
    let path = r.json(&["show", &id]).1["path"].as_str().unwrap().to_string();
    let s = r.read(&path);
    assert!(s.contains("- [ ] wire gateway"), "{s}");
}

#[test]
fn text_dash_is_refused_with_the_stdin_flag() {
    let r = common::repo();
    let id = r.new_doc("adr", "services/shop", "Pick a gateway");
    let before = r.text(&["show", &id]).1;
    let (code, v) = r.json(&["edit", &id, "--section", "Decision", "--text", "-", "--write"]);
    assert_ne!(code, 0, "{v}");
    assert!(v.to_string().contains("--file -"), "{v}");
    assert_eq!(v["next"], format!("spec edit {id} --section Decision --file - --write"));
    assert_eq!(r.text(&["show", &id]).1, before, "nothing written");
}

#[test]
fn a_file_that_is_not_utf8_is_named_with_its_line() {
    let r = common::repo();
    let id = r.new_doc("adr", "services/shop", "Pick a gateway");
    let path = r.json(&["show", &id]).1["path"].as_str().unwrap().to_string();
    let mut bytes = std::fs::read(r.path().join(&path)).unwrap();
    let lines_before = bytes.iter().filter(|b| **b == b'\n').count();
    bytes.extend_from_slice(b"bad \xff byte\n");
    std::fs::write(r.path().join(&path), bytes).unwrap();
    let line = format!("line {}", lines_before + 1);
    let (_, v) = r.json(&["check"]);
    let s = v.to_string();
    assert!(s.contains("not valid UTF-8") && s.contains(&line), "{s}");
    assert!(!s.contains("no frontmatter block"), "{s}");
    let (_, out) = r.text(&["fix", "--rule", "S1"]);
    assert!(out.contains("not valid UTF-8") && out.contains(&path), "{out}");
    let (code, v) = r.json(&["show", &id]);
    assert_ne!(code, 0);
    // The error names the file by its absolute path, written with the platform's separator.
    let s = v["error"].as_str().unwrap_or_default().replace('\\', "/");
    assert!(s.contains("not valid UTF-8") && s.contains(&line) && s.contains(&path), "{v}");
}

#[test]
fn set_aliases_points_at_the_duplicate_alias_check() {
    let r = common::repo();
    let a = r.new_doc("adr", "services/shop", "First");
    let (_, v) = r.json(&["set", &a, "aliases=PAY-1", "--write"]);
    assert!(v["next"].as_str().unwrap().contains("--rule I2"), "{v}");
}

#[test]
fn dropped_non_ascii_words_warn() {
    let r = common::repo();
    let (code, v) = r.json(&["new", "adr", "--governs", "services/shop", "--title", "결제 비교 Gateway", "--write"]);
    assert_eq!(code, 0, "{v}");
    let note = v["slug_note"].as_str().unwrap_or_else(|| panic!("{v}"));
    assert!(note.contains("결제 비교"), "{note}");
    assert!(v["next"].as_str().unwrap().starts_with("spec mv "), "{v}");
    let (_, v) = r.json(&["new", "adr", "--governs", "services/shop", "--title", "Plain Gateway", "--write"]);
    assert!(v.get("slug_note").is_none(), "{v}");
}

#[test]
fn errors_name_a_real_next_command() {
    let r = common::repo();
    let id = r.new_doc("adr", "services/shop", "Pick a gateway");
    let (code, v) = r.json(&["edit", &id, "--section", "Risks", "--text", "none", "--write"]);
    assert_ne!(code, 0);
    assert_eq!(v["next"], format!("spec edit {id} --new-section Risks --text=none --write"), "{v}");
    let (code, v) = r.json(&["graph", "--format", "json"]);
    assert_eq!(code, 2, "{v}");
    assert!(v.to_string().contains("--json"), "{v}");
    assert_eq!(v["next"], "spec graph --json");
}

#[cfg(unix)]
#[test]
fn c215_non_utf8_arguments_are_a_usage_error() {
    use std::os::unix::ffi::OsStrExt;
    let r = common::repo();
    let bad = std::ffi::OsStr::from_bytes(b"services/\xff");
    let out = r.spec().arg("context").arg(bad).arg("--json").output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", String::from_utf8_lossy(&out.stderr));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v["error"].as_str().unwrap().contains("not valid UTF-8"), "{v}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
    let out = r.spec().arg("context").arg(bad).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stdout).contains("next: spec help"));
}

#[test]
fn c199_writes_keep_a_leading_bom() {
    let r = common::repo();
    let id = r.new_doc("guide", "services/shop", "Bom");
    let (_, v) = r.json(&["show", &id]);
    let path = v["path"].as_str().unwrap().to_string();
    r.write(&path, &format!("\u{FEFF}{}", r.read(&path).replace('\n', "\r\n")));
    r.commit("bom");
    let (code, v) = r.json(&["set", &id, "title=X", "--write"]);
    assert_eq!(code, 0, "{v}");
    assert!(!v.to_string().contains("\\ufeff"), "the preview shows no BOM change: {v}");
    for args in
        [&["set", &id, "title=X", "--write"][..], &["edit", &id, "--section", "Steps", "--text", "Two.", "--write"]]
    {
        let (code, v) = r.json(args);
        assert_eq!(code, 0, "{v}");
        let text = r.read(&path);
        assert!(text.starts_with("\u{FEFF}---\r\n"), "{args:?}: {text:?}");
    }
}

#[test]
fn c200_wrong_type_title_and_status_are_errors() {
    let r = common::repo();
    let id = r.new_doc("guide", "services/shop", "Typed");
    let (_, v) = r.json(&["show", &id]);
    let path = v["path"].as_str().unwrap().to_string();
    let (code, v) = r.json(&["set", &id, "title=[x, y]", "--write"]);
    assert_eq!(code, 0, "{v}");
    assert!(
        r.read(&path).contains("title: '[x, y]'") || r.read(&path).contains("title: \"[x, y]\""),
        "{}",
        r.read(&path)
    );
    let (_, v) = r.json(&["show", &id]);
    assert_eq!(v["frontmatter"]["title"], "[x, y]", "{v}");
    let text = r.read(&path);
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("title:") {
                "title: [x, y]".into()
            } else if l.starts_with("status:") {
                "status: [active]".into()
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    r.write(&path, &text);
    let (code, v) = r.json(&["check"]);
    assert_eq!(code, 1, "{v}");
    let s = v.to_string();
    assert!(s.contains("not a non-empty string") && s.contains("S1"), "{s}");
    assert!(s.contains("not a string") && s.contains("S4"), "{s}");
}

/// C229: runs a suggested next line through the shell from `dir`, as a user pasting it would.
fn run_next(dir: &std::path::Path, r: &common::Repo, next: &str) -> std::process::Output {
    let path = format!("{}:{}", common::bin_dir().display(), std::env::var("PATH").unwrap_or_default());
    std::process::Command::new("sh")
        .arg("-c")
        .arg(next)
        .current_dir(dir)
        .env("PATH", path)
        .env("SPECFOLD_CACHE", r.path().join(".cache"))
        .envs(r.isolated_env())
        .output()
        .unwrap()
}

#[test]
fn every_suggested_next_with_a_dash_value_runs() {
    let r = common::repo();
    let parent = r.path().parent().unwrap().to_path_buf();
    let name = r.path().file_name().unwrap().to_str().unwrap().to_string();
    let cases: Vec<Vec<&str>> = vec![
        vec!["find", "--tag=-q"],
        vec!["find", "--owner=-z"],
        vec!["find", "--type=adr", "--status=-s"],
        vec!["find", "--", "-nope"],
        vec!["new", "adr", "--title", "x", "--slug", "-x", "--write"],
    ];
    for case in cases {
        let mut argv = vec!["-C", name.as_str(), "--json"];
        argv.extend(case.iter().copied());
        let out = r.spec().current_dir(&parent).args(&argv).output().unwrap();
        let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let next = v["next"].as_str().unwrap_or_else(|| panic!("{case:?}: no next in {v}"));
        assert!(next.starts_with(&format!("spec -C {name} ")), "{case:?}: {next}");
        let ran = run_next(&parent, &r, next);
        let all = format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
        let parse = ["unexpected argument", "a value is required", "unrecognized"];
        assert!(!parse.iter().any(|p| all.contains(p)), "{case:?}: `{next}` does not parse: {all}");
        assert!(ran.status.code().is_some(), "{case:?}: `{next}` did not run");
    }
}

/// C238: a `#` line indented four spaces is code, so it neither ends a section nor is refused.
#[test]
fn c238_indented_hash_lines_stay_inside_their_section() {
    let r = common::repo();
    let id = r.new_doc("adr", "services/shop", "Pick a store");
    let text = "Run this:\n\n    # install the tool\n    cargo install x\n\nThen use Postgres.";
    let (code, v) = r.json(&["edit", &id, "--section", "Decision", "--text", text, "--write"]);
    assert_eq!(code, 0, "{v}");
    let (_, s) = r.text(&["show", &id, "--section", "Decision"]);
    assert!(s.contains("Then use Postgres."), "{s}");
    let (code, v) = r.json(&["edit", &id, "--section", "Decision", "--text", "Use SQLite.", "--write"]);
    assert_eq!(code, 0, "{v}");
    let path = r.json(&["show", &id]).1["path"].as_str().unwrap_or("").to_string();
    let body = r.read(&path);
    assert!(body.contains("Use SQLite.") && !body.contains("install the tool") && !body.contains("Postgres"), "{body}");
}

/// C241: a usage error whose missing piece is not the document does not fill the id in again,
/// and `--format json` with another bare option is not rewritten into a rerun that fails too.
#[test]
fn c241_usage_next_fills_only_a_missing_document() {
    let r = common::repo();
    let id = r.new_doc("adr", "services/shop", "Pick a store");
    for args in
        [vec!["edit", &id, "--cell", "S=x", "--text", "x"], vec!["edit", &id, "--after", "Context", "--text", "x"]]
    {
        let (code, v) = r.json(&args);
        assert_eq!(code, 2, "{v}");
        assert_eq!(v["next"], "spec help edit", "{v}");
    }
    let (code, v) = r.json(&["edit", "--text", "x"]);
    assert_eq!(code, 2, "{v}");
    assert!(v["next"].as_str().unwrap_or("").starts_with("spec edit "), "a missing doc is still filled: {v}");
    let (_, v) = r.json(&["graph", "impact", &id, "--format", "json", "--depth"]);
    assert!(!v["next"].as_str().unwrap_or("").ends_with("--depth"), "{v}");
    let (_, v) = r.json(&["graph", "impact", &id, "--format", "json"]);
    assert!(v["next"].as_str().unwrap_or("").contains("--json"), "{v}");
}
