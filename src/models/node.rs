use serde::Serialize;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Serialize)]
pub struct Node {
    #[serde(serialize_with = "serialize_path")]
    pub path: PathBuf,
    pub apparent: u64,
    pub allocated: u64,
    pub files: u64,
    pub errors: u64,
    pub children: Vec<Node>,
    #[serde(skip)]
    pub is_dir: bool,
}

fn serialize_path<S>(path: &Path, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&path.to_string_lossy())
}
impl Node {
    pub fn empty(path: PathBuf) -> Self {
        Self {
            path,
            apparent: 0,
            allocated: 0,
            files: 0,
            errors: 0,
            children: Vec::new(),
            is_dir: true,
        }
    }
    pub fn file(path: PathBuf, a: u64, b: u64) -> Self {
        Self {
            path,
            apparent: a,
            allocated: b,
            files: 1,
            errors: 0,
            children: Vec::new(),
            is_dir: false,
        }
    }
    pub fn add(&mut self, c: Node) {
        self.apparent = self.apparent.saturating_add(c.apparent);
        self.allocated = self.allocated.saturating_add(c.allocated);
        self.files = self.files.saturating_add(c.files);
        self.errors = self.errors.saturating_add(c.errors);
        self.children.push(c)
    }
    pub fn size(&self, a: bool) -> u64 {
        if a { self.allocated } else { self.apparent }
    }
    pub fn human_size(bytes: u64, binary: bool) -> String {
        let base = if binary { 1024.0 } else { 1000.0 };
        let u = if binary {
            ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"]
        } else {
            ["B", "KB", "MB", "GB", "TB", "PB", "EB"]
        };
        let (mut n, mut i) = (bytes as f64, 0);
        while n >= base && i < 6 {
            n /= base;
            i += 1
        }
        if i == 0 {
            format!("{} B", bytes)
        } else {
            format!("{n:.2} {}", u[i])
        }
    }
}
