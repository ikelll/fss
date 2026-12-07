use clap::{Parser, ValueEnum};
#[derive(Parser, Debug)]
#[command(name = "fss", version, about = "File space scanner")]
pub struct Args {
    #[arg(value_name = "PATH", default_value = ".")]
    pub paths: Vec<String>,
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
    #[arg(long, default_value_t = false)]
    pub summary: bool,
    #[arg(long,value_enum,default_value_t=Format::Tree)]
    pub format: Format,
    #[arg(long)]
    pub reverse: bool,
    #[arg(long, default_value_t = false)]
    pub no_color: bool,
}
#[derive(ValueEnum, Clone, Debug)]
pub enum Format {
    Tree,
    Plain,
    Json,
    Csv,
}
