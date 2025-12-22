use std::path::PathBuf;

use clap::{command, ValueEnum};

use clap::Parser;
use clap_stdin::FileOrStdin;

#[derive(Parser)]
#[command(author = "Tomáš Lebeda <tom.lebeda@gmail.com>")]
#[command(
    about = "Tool for extracting semantic entities based on `Sémantická korespondence obrazu a řeči`"
)]
/// basic structure that represents the CLI input
pub struct Cli {
    /// path to the file with reference description of the image (.json)
    pub scene_file: PathBuf,

    /// path to file where parsing results are stored (.json) OR pass the input directly via stdin
    pub input: FileOrStdin,

    /// path to file where output will be stored (.json)
    ///
    /// the output will be printed to stdout if this field is ignored
    #[arg(short = 'o', long, alias = "out")]
    pub out_file: Option<PathBuf>,

    /// path to file where filtered parsing results will be stored
    #[arg(short = 'f', long, alias = "sf")]
    pub save_filtered: Option<PathBuf>,

    /// level of logging details (into stderr)
    #[arg(short, long, value_enum, default_value_t)]
    pub log_level: LogLevel,

    /// print the logging information into stdout instead of stderr
    #[arg(long = "logstdout")]
    pub log_to_stdout: bool,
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
