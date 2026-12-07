use crate::models::Node;
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, Default)]
pub struct ScanOptions {
    pub follow_symlinks: bool,
    pub one_file_system: bool,
    pub count_links: bool,
    pub excludes: Vec<String>,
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
}
