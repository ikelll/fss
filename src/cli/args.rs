use clap::{Parser, ValueEnum};
#[derive(Parser, Debug)]
#[command(name = "fss", version, about = "File space scanner")]
pub struct Args {
    #[arg(value_name = "PATH", default_value = ".")]
    pub paths: Vec<std::path::PathBuf>,
    #[arg(short = 'd', long, default_value_t = 1)]
    pub depth: usize,
    #[arg(short = 'L', long)]
    pub follow_symlinks: bool,
    #[arg(short = 'x', long)]
    pub one_file_system: bool,
    #[arg(long)]
    pub count_links: bool,
    #[arg(long, default_value_t = false)]
    pub apparent_size: bool,
    #[arg(long)]
    pub allocated_size: bool,
    #[arg(long)]
    pub exclude: Vec<String>,
    /// Show only totals for each root in text formats.
    #[arg(long)]
    pub summary: bool,
    #[arg(long,value_enum,default_value_t=Format::Tree)]
    pub format: Format,
    #[arg(long)]
    pub reverse: bool,
    #[arg(long, default_value_t = false)]
    pub no_color: bool,
    /// Use ASCII characters in terminal output.
    #[arg(long)]
    pub ascii: bool,
    /// Show the N largest entries per directory in text formats.
    #[arg(long, value_name = "N")]
    pub top: Option<usize>,
    #[arg(short = 'j', long, default_value_t = 1, value_parser = parse_threads)]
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
