use clap::Parser;
use fss::{Node, ScanOptions, scan};
use std::path::Path;
fn print_tree(n: &Node, d: usize, l: usize, allocated: bool, rev: bool) {
    println!(
        "{}  [{}]",
        n.path.display(),
        Node::human_size(n.size(allocated), true)
    );
    if l >= d {
        return;
    }
    let mut c = n.children.clone();
    c.sort_by_key(|x| x.size(allocated));
    if !rev {
        c.reverse()
    }
    for x in c {
        println!(
            "{}{}",
            "  ".repeat(l + 1),
            x.path
                .file_name()
                .unwrap_or(x.path.as_os_str())
                .to_string_lossy()
        );
        print_tree(&x, d, l + 1, allocated, rev)
    }
}
fn main() {
    let a = cli::args::Args::parse();
    let allocated = a.allocated_size && !a.apparent_size;
    let o = ScanOptions {
        follow_symlinks: a.follow_symlinks,
        one_file_system: a.one_file_system,
        count_links: a.count_links,
        excludes: a.exclude,
    };
    let mut failed = false;
    for p in a.paths {
        match scan(Path::new(&p), &o) {
            Ok(n) => match a.format {
                cli::args::Format::Json => match serde_json::to_string(&n) {
                    Ok(s) => println!("{s}"),
                    Err(e) => {
                        eprintln!("serialization error: {e}");
                        failed = true
                    }
                },
                cli::args::Format::Csv => println!(
                    "path,apparent,allocated,files,errors\n{},{},{},{},{}",
                    n.path.display(),
                    n.apparent,
                    n.allocated,
                    n.files,
                    n.errors
                ),
                _ => print_tree(&n, a.depth, 0, allocated, a.reverse),
            },
            Err(e) => {
                eprintln!("fss: {}: {e}", p);
                failed = true
            }
        }
    }
    if failed {
        std::process::exit(2)
    }
}
mod cli;
