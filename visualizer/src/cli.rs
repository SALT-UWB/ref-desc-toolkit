use clap::Parser;
use clap::{command, ValueEnum};
use regex::Regex;
use std::fmt::Display;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Parser)]
#[command(author = "Tomáš Lebeda <tom.lebeda@gmail.com>")]
#[command(about = "Tool for visualization of parsing results for DDD project.")]
/// basic structure that represents the CLI input
pub struct Cli {
    /// path to file where the parsed results are stored
    pub parse_results: PathBuf,

    /// path to some existing directory where the output files will be stored
    pub output_dir: PathBuf,

    /// path to existing CSS file that will be linked by the output html file
    ///
    /// If left empty, default css file will be created and linked.
    #[arg(long, short, alias = "style")]
    pub css: Option<PathBuf>,

    /// path to existing CSS file that will be linked by the parsing-tree html files
    ///
    /// If left empty, default css file will be created and linked.
    #[arg(long, short, alias = "tree_style", alias = "ts")]
    pub trees_css: Option<PathBuf>,

    /// skip the highlighting step (for the parse trees) and use just raw txt files
    ///
    /// this will be slightly faster and not dependent on Tree-sitter being installed and configured on the machine,
    /// but the html links will be pointing only to plain .txt files without any formatting or colors
    #[arg(long, short = 'r', alias = "raw")]
    pub no_highlight: bool,

    /// what filters to use for displaying table lines (rule filtering)
    ///
    /// to display only public rules, use "PublicRules" or "pr"
    /// to display all rules, use "All" or "a"
    /// to display rules with some maximum depth , use "depth:<u32>" or "d:<u32>"
    /// to display rules which name match given regex, use "regex:<regex>" or "r:<regex>"
    ///
    /// rules starting with ! (exclamation mark) will be considered negative (matches will be excluded)
    ///
    /// rules are applied in the order they were given in
    /// the "first" (implicit) rule is include-all
    #[arg(short, long)]
    pub filters: Vec<Filter>,

    /// Ignore $GARBAGE matches
    #[arg(long, alias = "ig")]
    pub ignore_garbage: bool,

    /// level of logging details (into stderr)
    #[arg(short, long, value_enum, default_value_t)]
    pub log_level: LogLevel,

    /// print the logging information into stdout instead of stderr
    #[arg(long = "logstdout")]
    pub log_to_stdout: bool,

    /// print just the results into console in human readable format, skip the html generation
    #[arg(long, short)]
    pub quick: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Default)]
#[allow(clippy::missing_docs_in_private_items)]
pub enum LogLevel {
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
    Error,
    Off,
}

impl Display for Filter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Filter::PublicRules { negated } => {
                return write!(
                    f,
                    "{}Filter::PublicRules",
                    if *negated { "<NEG>" } else { "" }
                )
            }
            Filter::All { negated } => {
                return write!(f, "{}Filter::All", if *negated { "<NEG>" } else { "" })
            }
            Filter::Regex { negated, regex } => {
                return write!(
                    f,
                    "{}Filter::Regex({})",
                    if *negated { "<NEG>" } else { "" },
                    regex.as_str()
                )
            }
            Filter::MaxDepth { negated, depth } => {
                return write!(
                    f,
                    "{}Filter::MaxDepth({})",
                    if *negated { "<NEG>" } else { "" },
                    depth
                )
            }
        }
    }
}

impl LogLevel {
    /// converts LogLevel into log::LevelFilter for env_logger initialization
    pub fn to_log_filter(self) -> log::LevelFilter {
        match self {
            LogLevel::Trace => return log::LevelFilter::Trace,
            LogLevel::Warn => return log::LevelFilter::Warn,
            LogLevel::Info => return log::LevelFilter::Info,
            LogLevel::Debug => return log::LevelFilter::Debug,
            LogLevel::Error => return log::LevelFilter::Error,
            LogLevel::Off => return log::LevelFilter::Off,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Filter {
    /// Display only rules that are marked `public` in the SPGF grammar.
    ///
    /// Possible formats for this flag: "PublicRules" or "pr"
    PublicRules { negated: bool },

    /// Display all rules (unique by name).
    ///
    /// Possible formats for this flag: "All" or "a"
    All { negated: bool },

    /// Display all rules whose names match provided regex (including partial match anywhere).
    ///
    /// Possible formats for this flag: "regex:<regex>" or "r:<regex>",
    /// where regex syntax is rust-based (see https://docs.rs/regex/latest/regex/)
    Regex { negated: bool, regex: Regex },

    /// Display all rules whose depth is lesser or equal to given value
    ///
    /// Possible formats for this flag: "depth:<u32>" or "d:<u32>",
    /// where u32 is positive whole number (unsigned 32-bit number).
    MaxDepth { negated: bool, depth: u32 },
}

// deriving ValueEnum for non-unit enum types doesn't work, so this is the alternative
impl FromStr for Filter {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let negated = s.starts_with("!");
        let s = s.trim_start_matches("!");
        if ["Filter::PublicRules", "PublicRules", "pr"].contains(&s) {
            return Ok(Filter::PublicRules { negated });
        }
        if ["Filter::All", "All", "all", "a"].contains(&s) {
            return Ok(Filter::All { negated });
        }
        if s.starts_with("r:") {
            let s = s.trim_start_matches("r:");
            match Regex::new(s) {
                Ok(regex) => return Ok(Filter::Regex { negated, regex }),
                Err(e) => return Err(format!("{e}")),
            };
        }
        if s.starts_with("regex:") {
            let s = s.trim_start_matches("regex:");
            match Regex::new(s) {
                Ok(regex) => return Ok(Filter::Regex { negated, regex }),
                Err(e) => return Err(format!("{e}")),
            };
        }
        if s.starts_with("Filter::Regex(") && s.ends_with(")") {
            let s = s.trim_start_matches("Regex:");
            let s = s.trim_end_matches(")");
            match Regex::new(s) {
                Ok(regex) => return Ok(Filter::Regex { negated, regex }),
                Err(e) => return Err(format!("{e}")),
            };
        }
        if s.starts_with("d:") {
            let s = s.trim_start_matches("d:");
            match s.parse::<u32>() {
                Ok(depth) => return Ok(Filter::MaxDepth { negated, depth }),
                Err(e) => return Err(format!("{e}")),
            }
        }
        if s.starts_with("depth:") {
            let s = s.trim_start_matches("depth:");
            match s.parse::<u32>() {
                Ok(depth) => return Ok(Filter::MaxDepth { negated, depth }),
                Err(e) => return Err(format!("{e}")),
            }
        }
        if s.starts_with("Filter::MaxDepth(") && s.ends_with(")") {
            let s = s.trim_start_matches("Filter::MaxDepth");
            let s = s.trim_end_matches(")");
            match s.parse::<u32>() {
                Ok(depth) => return Ok(Filter::MaxDepth { negated, depth }),
                Err(e) => return Err(format!("{e}")),
            }
        }
        return Err(String::from("for allowed values and syntax see --help"));
    }
}
