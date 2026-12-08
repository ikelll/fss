use clap::{Parser, ValueEnum};
#[derive(Parser, Debug)]
#[command(
    name = "fss",
    version,
    about = "Analyze disk usage from the terminal",
    long_about = "FSS scans files and directories and reports their apparent or allocated size.\n\nBy default, the result is a compact tree table sorted by size. Symbolic links are not followed unless --follow-symlinks is specified. Errors for individual entries are accumulated in the summary instead of terminating the whole scan.\n\nUse --format json or --format csv for automation. These formats never contain ANSI color sequences.\n\nExamples:\n  fss .\n  fss --depth 2 --allocated-size /var\n  fss --top 10 --format json /home"
)]
pub struct Args {
    /// One or more directories or files to scan. Defaults to the current directory.
    #[arg(value_name = "PATH", default_value = ".")]
    pub paths: Vec<std::path::PathBuf>,
    /// Maximum directory depth shown in text output. The scan always traverses the full tree.
    #[arg(short = 'd', long, value_name = "N", default_value_t = 1)]
    pub depth: usize,
    /// Follow symbolic links while scanning. Disabled by default.
    #[arg(short = 'L', long)]
    pub follow_symlinks: bool,
    /// Do not descend into directories mounted on another filesystem.
    #[arg(short = 'x', long)]
    pub one_file_system: bool,
    /// Count every directory entry, including multiple hard links to the same inode.
    #[arg(long)]
    pub count_links: bool,
    /// Report logical file length. This is the default size mode.
    #[arg(long, conflicts_with = "allocated_size")]
    pub apparent_size: bool,
    /// Report allocated blocks, using filesystem metadata such as st_blocks on Unix.
    #[arg(long, conflicts_with = "apparent_size")]
    pub allocated_size: bool,
    /// Skip paths containing this pattern. May be supplied more than once.
    #[arg(long, value_name = "PATTERN")]
    pub exclude: Vec<String>,
    /// Show only totals for each root in text formats.
    #[arg(long)]
    pub summary: bool,
    /// Select output format. tree is the terminal table, plain is line-oriented text.
    #[arg(long, value_enum, default_value_t = Format::Tree, value_name = "FORMAT")]
    pub format: Format,
    /// Reverse the size ordering in text output.
    #[arg(long)]
    pub reverse: bool,
    /// Disable ANSI colors, even when stdout is a terminal.
    #[arg(long)]
    pub no_color: bool,
    /// Use ASCII characters in terminal output.
    #[arg(long)]
    pub ascii: bool,
    /// Show the N largest entries per directory in text formats.
    #[arg(long, value_name = "N")]
    pub top: Option<usize>,
    /// Number of worker threads used for scanning. Defaults to available CPUs.
    #[arg(short = 'j', long, value_name = "N", default_value_t = default_threads(), value_parser = parse_threads)]
    pub threads: usize,
}
#[derive(ValueEnum, Clone, Debug)]
pub enum Format {
    Tree,
    Plain,
    Json,
    Csv,
}

fn parse_threads(value: &str) -> Result<usize, String> {
    let value = value
        .parse::<usize>()
        .map_err(|_| "threads must be a positive integer".to_owned())?;
    (value > 0)
        .then_some(value)
        .ok_or_else(|| "threads must be greater than zero".to_owned())
}

fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}
