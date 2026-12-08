use clap::Parser;
use cli::args::{Args, Format};
use fss::ScanOptions;
use fss::output::{
    RenderOptions, escape_name, render_csv, render_json, render_plain, render_table,
};
use fss::scanner::scan_with_threads;
use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::sync::{Arc, atomic::AtomicBool};
use std::time::Instant;

mod cli;

fn main() -> ExitCode {
    let args = Args::parse();
    let cancelled = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        let _ = signal_hook::flag::register(signal_hook::consts::SIGINT, Arc::clone(&cancelled));
        let _ = signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&cancelled));
    }
    let scan_options = ScanOptions {
        follow_symlinks: args.follow_symlinks,
        one_file_system: args.one_file_system,
        count_links: args.count_links,
        excludes: args.exclude,
        threads: args.threads,
        cancel: Some(cancelled),
    };
    let stdout = io::stdout();
    let tty = stdout.is_terminal();
    let color = tty
        && !args.no_color
        && !args.ascii
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var_os("TERM").is_none_or(|term| term != "dumb");
    let width = tty.then(|| {
        terminal_size::terminal_size_of(&stdout)
            .map(|(terminal_size::Width(columns), _)| usize::from(columns))
            .or_else(|| std::env::var("COLUMNS").ok()?.parse().ok())
            .unwrap_or(80)
            .max(51)
    });
    let mut out = stdout.lock();
    let mut status = ExitCode::SUCCESS;
    for path in args.paths {
        let started = Instant::now();
        let (root, threads) = match scan_with_threads(&path, &scan_options) {
            Ok(result) => result,
            Err(error) => {
                eprintln!(
                    "fss: {}: {error}",
                    escape_name(path.as_os_str(), args.ascii)
                );
                status = ExitCode::from(2);
                continue;
            }
        };
        let options = RenderOptions {
            depth: if args.summary { 0 } else { args.depth },
            allocated: args.allocated_size && !args.apparent_size,
            reverse: args.reverse,
            top: args.top,
            ascii: args.ascii,
            color,
            width,
            elapsed: started.elapsed(),
            threads,
        };
        let result = match args.format {
            Format::Tree => render_table(&root, &options, &mut out),
            Format::Plain => render_plain(&root, &options, &mut out),
            Format::Json => render_json(&root, &mut out),
            Format::Csv => render_csv(&root, &mut out),
        };
        if let Err(error) = result {
            if error.kind() == io::ErrorKind::BrokenPipe {
                return status;
            }
            eprintln!("fss: output error: {error}");
            status = ExitCode::from(2);
        }
    }
    status
}
