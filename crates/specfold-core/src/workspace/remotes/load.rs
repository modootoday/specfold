//! Reading a remote repository from the directory it is checked out in, once per process.

use super::types::Loaded;
use crate::config::Config;
use crate::corpus::graph::Graph;
use crate::corpus::{Corpus, LoadOptions};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

type Cache = Mutex<HashMap<PathBuf, Option<Arc<Loaded>>>>;

fn cache() -> &'static Cache {
    static C: OnceLock<Cache> = OnceLock::new();
    C.get_or_init(Default::default)
}

/// The remote's directory: the first of `path` and `paths` on disk, else `path`.
pub fn dir(cfg: &Config, name: &str) -> Option<PathBuf> {
    let r = cfg.raw.remotes.get(name)?;
    let first = cfg.expand_path(&r.path);
    Some(r.paths.iter().map(|p| cfg.expand_path(p)).find(|p| p.is_dir()).filter(|_| !first.is_dir()).unwrap_or(first))
}

/// Loads the remote corpus once per process; `None` when the directory is absent.
pub fn load(cfg: &Config, name: &str) -> Option<Arc<Loaded>> {
    load_dir(&dir(cfg, name)?, name)
}

/// Loads the repository in `dir` once per process, whatever names it (a remote, the mounting
/// workspace); `None` when the directory is absent. `name` labels the trace line.
pub fn load_dir(dir: &Path, name: &str) -> Option<Arc<Loaded>> {
    // One directory reached by two spellings (`../..` and a parent walk) is read once.
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    // The lock is never held while loading: a load runs rayon jobs, and a thread waiting on them
    // may steal a rule job that calls back in here. A racing duplicate load is dropped.
    if let Some(hit) = lock().get(&dir) {
        return hit.clone();
    }
    let loaded = read(&dir, name);
    lock().entry(dir).or_insert(loaded).clone()
}

fn lock() -> std::sync::MutexGuard<'static, HashMap<PathBuf, Option<Arc<Loaded>>>> {
    cache().lock().unwrap_or_else(|e| e.into_inner())
}

fn read(dir: &Path, name: &str) -> Option<Arc<Loaded>> {
    if !dir.is_dir() {
        return None;
    }
    let start = std::time::Instant::now();
    let rc = Config::discover(dir).ok()?;
    let corpus = Corpus::load(rc, &LoadOptions { include_local: false });
    let graph = Graph::build(&corpus);
    if crate::corpus::trace::enabled() {
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("specfold:   remote {name:<12} {ms:>7.1} ms, {} documents", corpus.docs.len());
    }
    Some(Arc::new(Loaded { corpus, graph }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    use std::sync::mpsc;
    use std::time::Duration;

    fn repo(root: &Path, name: &str) -> PathBuf {
        let dir = root.join(name);
        std::fs::create_dir_all(dir.join(".spec/guide")).unwrap();
        std::fs::write(dir.join("spec.toml"), "[spec]\nschema = 1\n").unwrap();
        for i in 0..8 {
            let text = format!("---\nid: guide:{name}/doc{i}\ntitle: Doc {i}\nstatus: active\n---\n\n# Doc {i}\n");
            std::fs::write(dir.join(format!(".spec/guide/doc{i}.guide.md")), text).unwrap();
        }
        dir
    }

    #[test]
    fn concurrent_loads_from_rule_jobs_finish_and_share_one_value() {
        let tmp = tempfile::tempdir().unwrap();
        let dirs: Vec<PathBuf> = (0..4).map(|i| repo(tmp.path(), &format!("remote{i}"))).collect();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(2).build().unwrap();
            let loaded: Vec<(usize, Option<Arc<Loaded>>)> =
                pool.install(|| (0..32).into_par_iter().map(|i| (i % 4, load_dir(&dirs[i % 4], "remote"))).collect());
            let _ = tx.send(loaded);
        });
        let loaded = rx.recv_timeout(Duration::from_secs(60)).expect("loads deadlocked");
        for k in 0..4 {
            let mut same = loaded.iter().filter(|(i, _)| *i == k).map(|(_, l)| l.as_ref().unwrap());
            let first = same.next().unwrap();
            assert_eq!(first.corpus.docs.len(), 8);
            assert!(same.all(|l| Arc::ptr_eq(l, first)));
        }
    }

    #[test]
    fn missing_directory_loads_as_none_and_stays_cached() {
        let tmp = tempfile::tempdir().unwrap();
        let gone = tmp.path().join("gone");
        assert!(load_dir(&gone, "gone").is_none());
        assert!(lock().contains_key(&gone));
    }
}
