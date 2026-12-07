mod scan;
pub use scan::{ScanOptions, scan, scan_with_threads};
pub fn scan_dir(p: &std::path::Path) -> std::io::Result<crate::models::Node> {
    scan(p, &ScanOptions::default())
}
