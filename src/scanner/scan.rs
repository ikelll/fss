use crate::models::Node;
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
#[derive(Clone, Debug, Default)]
pub struct ScanOptions {
    pub follow_symlinks: bool,
    pub one_file_system: bool,
    pub count_links: bool,
    pub excludes: Vec<String>,
    pub threads: usize,
}
#[cfg(unix)]
fn id(m: &fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (m.dev(), m.ino())
}
#[cfg(not(unix))]
fn id(_: &fs::Metadata) -> (u64, u64) {
    (0, 0)
}
fn excluded(p: &Path, x: &[String]) -> bool {
    x.iter().any(|q| p.to_string_lossy().contains(q))
}
fn alloc(m: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        m.blocks().saturating_mul(512)
    }
    #[cfg(not(unix))]
    {
        m.len()
    }
}
enum Frame {
    Enter(PathBuf, fs::Metadata),
    Exit(PathBuf, usize, u64),
}
pub fn scan(path: &Path, o: &ScanOptions) -> io::Result<Node> {
    scan_with_threads(path, o).map(|(root, _)| root)
}

/// Returns the scan result and the number of scanning threads used.
pub fn scan_with_threads(path: &Path, o: &ScanOptions) -> io::Result<(Node, usize)> {
    if o.threads > 1 {
        return scan_parallel(path, o);
    }
    scan_sequential(path, o).map(|root| (root, 1))
}

fn scan_sequential(path: &Path, o: &ScanOptions) -> io::Result<Node> {
    let meta = if o.follow_symlinks {
        fs::metadata(path)?
    } else {
        fs::symlink_metadata(path)?
    };
    let dev = id(&meta).0;
    let mut seen = HashSet::new();
    let mut seen_dirs = HashSet::new();
    let mut frames = vec![Frame::Enter(path.to_path_buf(), meta)];
    let mut results: Vec<Node> = Vec::new();
    while let Some(f) = frames.pop() {
        match f {
            Frame::Enter(p, m) => {
                if excluded(&p, &o.excludes) {
                    continue;
                }
                if !m.file_type().is_dir() {
                    if o.count_links || seen.insert(id(&m)) {
                        results.push(Node::file(p, m.len(), alloc(&m)));
                    }
                    continue;
                }
                if o.follow_symlinks && !seen_dirs.insert(id(&m)) {
                    continue;
                }
                if o.one_file_system && id(&m).0 != dev {
                    continue;
                }
                let mut entries = Vec::new();
                let mut errors = 0;
                match fs::read_dir(&p) {
                    Ok(es) => {
                        for e in es {
                            match e {
                                Ok(e) => entries.push(e),
                                Err(_) => errors += 1,
                            }
                        }
                    }
                    Err(_) => errors = 1,
                }
                frames.push(Frame::Exit(p.clone(), results.len(), errors));
                for e in entries.into_iter().rev() {
                    let q = e.path();
                    let mm = match if o.follow_symlinks {
                        e.metadata()
                    } else {
                        q.symlink_metadata()
                    } {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    frames.push(Frame::Enter(q, mm));
                }
            }
            Frame::Exit(p, base, errors) => {
                let children: Vec<Node> = results.drain(base..).collect();
                let mut n = Node::empty(p);
                n.errors = errors;
                for c in children {
                    n.add(c)
                }
                results.push(n)
            }
        }
    }
    results.pop().ok_or_else(|| io::Error::other("empty scan"))
}

fn scan_parallel(path: &Path, o: &ScanOptions) -> io::Result<(Node, usize)> {
    let meta = if o.follow_symlinks {
        fs::metadata(path)?
    } else {
        fs::symlink_metadata(path)?
    };
    if !meta.file_type().is_dir() {
        return scan_sequential(path, o).map(|root| (root, 1));
    }
    let entries = fs::read_dir(path)?;
    let workers = o.threads.max(1);
    let (sender, receiver) = mpsc::sync_channel::<fs::DirEntry>(workers.saturating_mul(4).max(1));
    let receiver = std::sync::Arc::new(std::sync::Mutex::new(receiver));
    let mut handles = Vec::with_capacity(workers);
    for _ in 0..workers {
        let receiver = std::sync::Arc::clone(&receiver);
        let options = o.clone();
        handles.push(thread::spawn(move || {
            let mut out = Vec::new();
            loop {
                let entry = receiver.lock().ok().and_then(|q| q.recv().ok());
                let Some(entry) = entry else { break };
                if excluded(&entry.path(), &options.excludes) {
                    continue;
                }
                if let Ok(node) = scan_sequential(
                    &entry.path(),
                    &ScanOptions {
                        threads: 1,
                        count_links: true,
                        ..options.clone()
                    },
                ) {
                    out.push(node);
                }
            }
            out
        }));
    }
    for entry in entries.flatten() {
        if sender.send(entry).is_err() {
            break;
        }
    }
    drop(sender);
    let mut root = Node::empty(path.to_path_buf());
    for handle in handles {
        if let Ok(nodes) = handle.join() {
            for node in nodes {
                root.add(node);
            }
        }
    }
    if !o.count_links {
        deduplicate(&mut root);
    }
    Ok((root, workers.min(o.threads.max(1))))
}

fn deduplicate(node: &mut Node) {
    let mut seen = HashSet::new();
    deduplicate_inner(node, &mut seen);
}

fn deduplicate_inner(node: &mut Node, seen: &mut HashSet<(u64, u64)>) {
    if node.children.is_empty() {
        return;
    }
    let own_errors = node.errors;
    let mut children = Vec::with_capacity(node.children.len());
    for mut child in node.children.drain(..) {
        deduplicate_inner(&mut child, seen);
        if child.children.is_empty()
            && child.files == 1
            && let Ok(metadata) = fs::symlink_metadata(&child.path)
            && !seen.insert(id(&metadata))
        {
            continue;
        }
        children.push(child);
    }
    node.children = children;
    node.apparent = 0;
    node.allocated = 0;
    node.files = 0;
    node.errors = own_errors;
    for child in &node.children {
        node.apparent = node.apparent.saturating_add(child.apparent);
        node.allocated = node.allocated.saturating_add(child.allocated);
        node.files = node.files.saturating_add(child.files);
    }
    for child in &node.children {
        node.errors = node.errors.saturating_add(child.errors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn hard_links_are_counted_once_by_default() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("one"), b"1234").unwrap();
        fs::hard_link(dir.path().join("one"), dir.path().join("two")).unwrap();
        let node = scan(dir.path(), &ScanOptions::default()).unwrap();
        assert_eq!(node.files, 1);
        assert_eq!(node.apparent, 4);
        let counted = scan(
            dir.path(),
            &ScanOptions {
                count_links: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(counted.files, 2);
        assert_eq!(counted.apparent, 8);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_not_followed_by_default() {
        use std::os::unix::fs::symlink;
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("target"), b"data").unwrap();
        symlink("target", dir.path().join("link")).unwrap();
        let node = scan(dir.path(), &ScanOptions::default()).unwrap();
        assert_eq!(node.files, 2);
        assert_eq!(node.apparent, 10);
    }

    #[test]
    fn deeply_nested_directories_do_not_use_the_call_stack() {
        let dir = tempdir().unwrap();
        let mut path = dir.path().to_path_buf();
        for _ in 0..200 {
            path.push("d");
            fs::create_dir(&path).unwrap();
        }
        fs::write(path.join("file"), b"x").unwrap();
        assert_eq!(scan(dir.path(), &ScanOptions::default()).unwrap().files, 1);
    }

    #[cfg(unix)]
    #[test]
    fn following_symlinks_stops_on_cycles() {
        use std::os::unix::fs::symlink;
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("child")).unwrap();
        symlink("..", dir.path().join("child/up")).unwrap();
        let node = scan(
            dir.path(),
            &ScanOptions {
                follow_symlinks: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(node.errors, 0);
    }

    #[test]
    fn parallel_scan_matches_sequential_scan() {
        let dir = tempdir().unwrap();
        fs::create_dir(dir.path().join("a")).unwrap();
        fs::create_dir(dir.path().join("b")).unwrap();
        fs::write(dir.path().join("a/x"), b"123").unwrap();
        fs::write(dir.path().join("b/y"), b"4567").unwrap();
        let sequential = scan(dir.path(), &ScanOptions::default()).unwrap();
        let parallel = scan(
            dir.path(),
            &ScanOptions {
                threads: 2,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            (sequential.apparent, sequential.files),
            (parallel.apparent, parallel.files)
        );
    }
}
