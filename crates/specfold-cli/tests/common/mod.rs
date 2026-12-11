//! A throwaway repository for CLI tests: two apps, one library, a git history.

#![allow(dead_code)]

use assert_cmd::Command;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub struct Repo {
    pub dir: tempfile::TempDir,
    /// The home and config directory every spawned command sees, so no test reads the user's.
    pub home: tempfile::TempDir,
}

impl Repo {
    pub fn new(dir: tempfile::TempDir) -> Repo {
        Repo { dir, home: tempfile::tempdir().unwrap() }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn write(&self, rel: &str, text: &str) {
        let p = self.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.path().join(rel)).unwrap()
    }

    pub fn git(&self, args: &[&str]) {
        let ok =
            std::process::Command::new("git").args(args).current_dir(self.path()).output().unwrap().status.success();
        assert!(ok, "git {args:?} failed");
    }

    pub fn commit(&self, msg: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", msg]);
    }

    /// `isolated_env` for this repository's home directory.
    pub fn isolated_env(&self) -> [(&'static str, PathBuf); 3] {
        isolated_env(self.home.path())
    }

    pub fn spec(&self) -> Command {
        let mut c = Command::cargo_bin("spec").unwrap();
        c.current_dir(self.path())
            .envs(self.isolated_env())
            .env("SPECFOLD_CACHE", self.path().join(".cache"))
            // Fixtures write documents without adding them; tests of the tracked-only default
            // remove this.
            .env("SPECFOLD_INCLUDE_UNTRACKED", "1")
            // Box drawing depends on the locale: pin it so tests do not follow the host.
            .env("LC_ALL", "C.UTF-8")
            .env_remove("LC_CTYPE")
            .env_remove("LANG")
            .env_remove("COLUMNS")
            .timeout(std::time::Duration::from_secs(30));
        c
    }

    /// Runs with --json and returns (exit code, parsed output).
    pub fn json(&self, args: &[&str]) -> (i32, Value) {
        let out = self.spec().args(args).arg("--json").output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        let v: Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("spec {args:?} printed non-JSON ({e}): {text}"));
        (out.status.code().unwrap_or(-1), v)
    }

    pub fn text(&self, args: &[&str]) -> (i32, String) {
        let out = self.spec().args(args).output().unwrap();
        (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Creates a document and returns its id.
    pub fn new_doc(&self, ty: &str, governs: &str, title: &str) -> String {
        let (code, v) = self.json(&["new", ty, "--governs", governs, "--title", title, "--write"]);
        assert_eq!(code, 0, "{v}");
        v["id"].as_str().unwrap().to_string()
    }
}

pub fn repo() -> Repo {
    let dir = tempfile::tempdir().unwrap();
    let r = Repo::new(dir);
    r.git(&["init", "-q", "-b", "main"]);
    r.git(&["config", "user.email", "test@example.com"]);
    r.git(&["config", "user.name", "tester"]);
    // A host-wide core.autocrlf (the Windows default) would make git restore write CRLF.
    r.git(&["config", "core.autocrlf", "false"]);
    r.write("services/shop/src/cart/total.rs", "fn total() {}\n");
    r.write("services/blog/src/main.rs", "fn main() {}\n");
    r.write("libs/auth/Cargo.toml", "[package]\nname = \"auth\"\n");
    r.write("libs/open/go.mod", "module open\n");
    r.write(
        "spec.toml",
        "[spec]\nschema = 1\n[owners]\nroot = \"ws\"\n[[owners.kinds]]\npattern = \"services/*\"\nid = \"{1}\"\n[[owners.kinds]]\npattern = \"libs/*\"\nid = \"lib.{1}\"\nmanifest = true\n[public]\npaths = [\"libs/open\"]\n[public.companion]\n\"libs/open\" = \"libs/auth\"\n[aliases]\nfile = \".spec/_aliases.tsv\"\n",
    );
    r.write(".gitignore", ".cache/\n.spec.local/\n");
    r.commit("init");
    r
}

/// The environment that keeps a spawned command off the user's files, such as
/// ~/.config/specfold/roots.toml. A test that needs one of them sets it after this.
pub fn isolated_env(home: &Path) -> [(&'static str, PathBuf); 3] {
    [
        ("HOME", home.to_path_buf()),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("SPECFOLD_ROOTS", home.join("no-roots.toml")),
    ]
}

pub fn bin_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_spec")).parent().unwrap().to_path_buf()
}

/// `p` as a quoted TOML string; a Windows path holds backslashes that TOML would read as escapes.
pub fn toml_path(p: impl AsRef<Path>) -> String {
    let s = p.as_ref().to_string_lossy();
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `p` as one word of a sh -c script; the shell would read backslashes as escapes.
pub fn sh_path(p: impl AsRef<Path>) -> String {
    let s = p.as_ref().to_string_lossy().replace('\\', "/");
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// A suggested command split back into its words, undoing the single quotes of shell quoting.
pub fn shell_words(cmd: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted, mut any) = (vec![], String::new(), false, false);
    let mut chars = cmd.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' => (quoted, any) = (!quoted, true),
            '\\' if !quoted => {
                cur.extend(chars.next());
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                }
                any = false;
            }
            _ => {
                cur.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(cur);
    }
    out
}

/// LSP messages framed with Content-Length headers, as an editor sends them.
pub fn lsp_frames(msgs: &[serde_json::Value]) -> String {
    msgs.iter()
        .map(|m| {
            let b = m.to_string();
            format!("Content-Length: {}\r\n\r\n{b}", b.len())
        })
        .collect()
}

/// The JSON messages in a framed LSP stream.
pub fn lsp_replies(out: &[u8]) -> Vec<serde_json::Value> {
    let text = String::from_utf8_lossy(out);
    text.split("Content-Length: ")
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_str(s.split_once("\r\n\r\n").unwrap().1).unwrap())
        .collect()
}

/// A repository with a MADR import map committed (and one MADR record when `sources`), and
/// its `git status` after the commit.
pub fn madr_repo(sources: bool) -> (Repo, String) {
    let r = repo();
    if sources {
        r.write(
            "docs/adr/0001-use-files.md",
            "# Use files\n\n* Status: accepted\n* Date: 2026-03-01\n\n## Context\n\nWhy.\n",
        );
    }
    let (_, map) = r.text(&["import", "--preset", "madr"]);
    r.write("import.toml", &map);
    r.commit("legacy");
    let status = |r: &Repo| {
        let o =
            std::process::Command::new("git").args(["status", "--porcelain"]).current_dir(r.path()).output().unwrap();
        String::from_utf8_lossy(&o.stdout).to_string()
    };
    let s = status(&r);
    (r, s)
}

/// The repository-relative path of a document.
pub fn doc_path(r: &Repo, id: &str) -> String {
    let (_, d) = r.json(&["show", id]);
    d["path"].as_str().unwrap().to_string()
}

/// Every Markdown file under `dir`.
pub fn md_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    files_with_ext(dir, "md")
}

/// Every file under `dir` whose extension is `ext`.
pub fn files_with_ext(dir: &std::path::Path, ext: &str) -> Vec<std::path::PathBuf> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files_with_ext(&p, ext))
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p)
        }
    }
    out
}
