//! CLI types and functions

use std::path::PathBuf;

use clap::{command, ValueEnum};

use clap::Parser;
use clap_stdin::FileOrStdin;

#[derive(Parser)]
#[command(author = "Tomáš Lebeda <tom.lebeda@gmail.com>")]
#[command(
    about = "Tool for evaluating extracted semantic entities and producing loss-vector (based on `Sémantická korespondence obrazu a řeči`)"
)]
/// basic structure that represents the CLI input
pub struct Cli {
    /// path to the file with reference description of the image (.json)
    pub scene_file: PathBuf,

    /// path to the file with text that should be parsed OR pass them directly via stdin
    pub extracts: FileOrStdin,

    /// path to file where output will be stored (in csv format)
    #[arg(long, short, alias = "out")]
    pub out_file: Option<PathBuf>,

    /// path to the file with loss table (json), or unit loss
    ///
    /// Default value of 1 will be used everywhere if this is left empty.
    #[arg(short, long, alias = "loss")]
    pub loss_file: Option<PathBuf>,

    /// level of logging details (into stderr)
    #[arg(short, long, value_enum, default_value_t)]
    pub log_level: LogLevel,

    /// print the logging information into stdout instead of stderr
    #[arg(long = "logstdout")]
    pub log_to_stdout: bool,

    /// print the output also into stdout
    #[arg(short, long)]
    pub dump: bool,

    /// print the output (into stdout, when --dump is set) in a csv format
    #[arg(short, long)]
    pub csv: bool,

    /// print more details
    #[arg(short, long)]
    pub verbose: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Default)]
#[allow(clippy::missing_docs_in_private_items)]
pub enum LogLevel {
    Warn,
    Info,
    Debug,
    #[default]
    Trace,
    Error,
    Off,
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
