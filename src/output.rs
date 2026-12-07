use crate::Node;
use std::borrow::Cow;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::time::Duration;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const BAR_WIDTH: usize = 20;
const SIZE_WIDTH: usize = 11;
const SHARE_WIDTH: usize = 6;
const NAME_COLUMN: usize = 1 + SIZE_WIDTH + 2 + SHARE_WIDTH + 2 + BAR_WIDTH + 2;

#[derive(Clone, Debug)]
pub struct RenderOptions {
    pub depth: usize,
    pub allocated: bool,
    pub reverse: bool,
    pub top: Option<usize>,
    pub ascii: bool,
    pub color: bool,
    pub width: Option<usize>,
    pub elapsed: Duration,
    pub threads: usize,
}

pub fn render_table(root: &Node, options: &RenderOptions, mut out: impl Write) -> io::Result<()> {
    let total = root.size(options.allocated);
    let dot = if options.ascii { "|" } else { "·" };
    writeln!(out, " FSS {dot} File Space Scanner")?;
    let path = escape_name(root.path.as_os_str(), options.ascii);
    writeln!(
        out,
        "\n Path:  {}",
        truncate(
            &path,
            options.width.map(|w| w.saturating_sub(8)),
            options.ascii
        )
    )?;
    writeln!(out, " Total: {}", Node::human_size(total, true))?;
    writeln!(
        out,
        "\n {:>SIZE_WIDTH$}  {:>SHARE_WIDTH$}  {:<BAR_WIDTH$}  NAME",
        "SIZE", "SHARE", "USAGE"
    )?;

    let rule =
        if options.ascii { "-" } else { "─" }.repeat(options.width.unwrap_or(63).saturating_sub(1));
    writeln!(out, " {rule}")?;
    let mut rows = Rows::new(root, options, false);
    while let Some((node, branches, last)) = rows.next() {
        let size = node.size(options.allocated);
        let share = if total == 0 {
            0.0
        } else {
            size as f64 * 100.0 / total as f64
        };
        let bar = usage_bar(size, total, options.ascii);
        let size = Node::human_size(size, true);
        let share = format!("{share:.1}%");
        let name = row_name(node, branches, last, options);
        write!(out, " {size:>SIZE_WIDTH$}  {share:>SHARE_WIDTH$}  ")?;
        if options.color {
            writeln!(out, "\x1b[36m{bar}\x1b[0m  {name}")?;
        } else {
            writeln!(out, "{bar}  {name}")?;
        }
    }
    writeln!(out, " {rule}")?;
    let dirs = directory_count(root);
    let stats = format!(
        " {} files {dot} {dirs} dirs {dot} {} errors {dot} {:.2}s {dot} {} threads",
        root.files,
        root.errors,
        options.elapsed.as_secs_f64(),
        options.threads,
    );
    if options.width.is_some_and(|width| stats.width() > width) {
        writeln!(
            out,
            "{}",
            truncate(
                &format!(
                    " {} files {dot} {dirs} dirs {dot} {} errors",
                    root.files, root.errors
                ),
                options.width,
                options.ascii
            )
        )?;
        writeln!(
            out,
            " {:.2}s {dot} {} threads",
            options.elapsed.as_secs_f64(),
            options.threads
        )?;
    } else {
        writeln!(out, "{stats}")?;
    }
    Ok(())
}

pub fn render_plain(root: &Node, options: &RenderOptions, mut out: impl Write) -> io::Result<()> {
    let mut rows = Rows::new(root, options, true);
    while let Some((node, _, _)) = rows.next() {
        writeln!(
            out,
            "{}  [{}]",
            escape_name(node.path.as_os_str(), options.ascii),
            Node::human_size(node.size(options.allocated), true)
        )?;
    }
    Ok(())
}

pub fn render_json(root: &Node, mut out: impl Write) -> io::Result<()> {
    serde_json::to_writer(&mut out, root)?;
    writeln!(out)
}

pub fn render_csv(root: &Node, mut out: impl Write) -> io::Result<()> {
    let path = root.path.to_string_lossy();
    let path = if path
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
    {
        escape_name(root.path.as_os_str(), false).into()
    } else {
        path
    };
    let path = if path.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", path.replace('"', "\"\"")).into()
    } else {
        path
    };
    writeln!(out, "path,apparent,allocated,files,errors")?;
    writeln!(
        out,
        "{path},{},{},{},{}",
        root.apparent, root.allocated, root.files, root.errors
    )
}

struct Rows<'a> {
    levels: Vec<std::vec::IntoIter<&'a Node>>,
    branches: Vec<bool>,
    options: &'a RenderOptions,
    include_root: bool,
}

impl<'a> Rows<'a> {
    fn new(root: &'a Node, options: &'a RenderOptions, include_root: bool) -> Self {
        Self {
            levels: vec![if include_root {
                vec![root].into_iter()
            } else if options.depth > 0 {
                sorted_children(root, options)
            } else {
                Vec::new().into_iter()
            }],
            branches: Vec::new(),
            options,
            include_root,
        }
    }

    fn next(&mut self) -> Option<(&'a Node, &[bool], bool)> {
        loop {
            let level = self.levels.last_mut()?;
            if let Some(node) = level.next() {
                let last = level.len() == 0;
                let depth = self.levels.len() - usize::from(self.include_root);
                let current = self.branches.len();
                if depth < self.options.depth && !node.children.is_empty() {
                    self.levels.push(sorted_children(node, self.options));
                    self.branches.push(!last);
                }
                return Some((node, &self.branches[..current], last));
            }
            self.levels.pop();
            self.branches.pop();
        }
    }
}

fn sorted_children<'a>(node: &'a Node, options: &RenderOptions) -> std::vec::IntoIter<&'a Node> {
    let mut children: Vec<_> = node.children.iter().collect();
    children.sort_unstable_by(|a, b| {
        b.size(options.allocated)
            .cmp(&a.size(options.allocated))
            .then_with(|| a.path.cmp(&b.path))
    });
    if let Some(limit) = options.top {
        children.truncate(limit);
    }
    if options.reverse {
        children.reverse();
    }
    children.into_iter()
}

fn directory_count(root: &Node) -> u64 {
    let mut count = u64::from(root.is_dir);
    let mut levels = vec![root.children.iter()];
    while let Some(level) = levels.last_mut() {
        if let Some(node) = level.next() {
            count += u64::from(node.is_dir);
            if !node.children.is_empty() {
                levels.push(node.children.iter());
            }
        } else {
            levels.pop();
        }
    }
    count
}

fn row_name(node: &Node, branches: &[bool], last: bool, options: &RenderOptions) -> String {
    let (vertical, middle, end) = if options.ascii {
        ("|  ", "|- ", "`- ")
    } else {
        ("│  ", "├─ ", "└─ ")
    };
    let mut prefix = String::new();
    let available = options.width.map(|w| w.saturating_sub(NAME_COLUMN).max(5));
    // Keep room for the name and the current branch in narrow, deeply nested tables.
    let max_branches = available.map_or(branches.len(), |w| w.saturating_sub(12) / 3);
    let hidden = branches.len().saturating_sub(max_branches);
    if hidden > 0 {
        prefix.push_str(if options.ascii { ".. " } else { "…  " });
    }
    for &continues in &branches[hidden..] {
        prefix.push_str(if continues { vertical } else { "   " });
    }
    if available.is_none_or(|width| width >= prefix.width() + 5) {
        prefix.push_str(if last { end } else { middle });
    }
    let raw = node.path.file_name().unwrap_or(node.path.as_os_str());
    let name = escape_name(raw, options.ascii);
    let suffix = if node.is_dir { "/" } else { "" };
    let remaining = available.map(|width| width.saturating_sub(prefix.width() + suffix.len()));
    format!(
        "{prefix}{}{suffix}",
        truncate(&name, remaining, options.ascii)
    )
}

fn usage_bar(value: u64, total: u64, ascii: bool) -> String {
    let eighths = (u128::from(value) * BAR_WIDTH as u128 * 8)
        .checked_div(u128::from(total))
        .unwrap_or(0)
        .min(BAR_WIDTH as u128 * 8) as usize;
    let full = eighths / 8;
    if ascii {
        return format!("{}{}", "#".repeat(full), ".".repeat(BAR_WIDTH - full));
    }
    let partial = eighths % 8;
    let glyphs = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    format!(
        "{}{}{}",
        "█".repeat(full),
        glyphs[partial],
        "░".repeat(BAR_WIDTH - full - usize::from(partial > 0))
    )
}

pub fn escape_name(value: &OsStr, ascii: bool) -> String {
    let mut escaped = String::new();
    for chunk in value.as_encoded_bytes().utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '\\' => escaped.push_str("\\\\"),
                '\n' => escaped.push_str("\\n"),
                '\r' => escaped.push_str("\\r"),
                '\t' => escaped.push_str("\\t"),
                c if c.is_control()
                    || matches!(c, '\u{61c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
                    || (ascii && !c.is_ascii()) =>
                {
                    let _ = write!(escaped, "\\u{{{:x}}}", u32::from(c));
                }
                c => escaped.push(c),
            }
        }
        for byte in chunk.invalid() {
            let _ = write!(escaped, "\\x{byte:02x}");
        }
    }
    escaped
}

fn truncate(value: &str, width: Option<usize>, ascii: bool) -> Cow<'_, str> {
    let Some(width) = width.filter(|width| value.width() > *width) else {
        return value.into();
    };
    if width == 0 {
        return "".into();
    }
    let available = width - 1;
    let mut used = 0;
    let end = value
        .char_indices()
        .find_map(|(offset, c)| {
            used += c.width().unwrap_or(0);
            (used > available).then_some(offset)
        })
        .unwrap_or(value.len());
    let marker = if ascii { '~' } else { '…' };
    format!("{}{marker}", &value[..end]).into()
}
