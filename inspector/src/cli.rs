use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// default font size for bounding box labels
const DEFAULT_LABEL_SIZE: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
#[allow(clippy::missing_docs_in_private_items)]
pub enum LogLevel {
    Warn,
    Info,
    Debug,
    Trace,
    Error,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
#[allow(clippy::missing_docs_in_private_items)]
pub enum BoolOperation {
    And,
    Or,
}

impl ToString for BoolOperation {
    fn to_string(&self) -> String {
        match self {
            BoolOperation::And => return String::from("and"),
            BoolOperation::Or => return String::from("or"),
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

/// basic structure that represents the CLI input
#[derive(Parser)]
#[command(author = "Tomáš Lebeda <tom.lebeda@gmail.com>")]
#[command(about = "CLI tool for inspecting reference descriptions of scenes")]
pub struct Cli {
    /// path to the file with reference description (.json)
    pub ref_desc_file: PathBuf,

    /// level of logging details (into stderr)
    #[arg(short, long, value_enum, default_value_t = LogLevel::Trace)]
    pub log_level: LogLevel,

    /// print the logging information into stdout instead of stderr
    #[arg(long = "logstdout", default_value_t = false)]
    pub log_to_stdout: bool,

    /// path to the file with the original image (affects only `show_objects`)
    #[arg(short = 'i', long = "image")]
    pub image_path: Option<PathBuf>,

    /// print basic statistics of the provided reference description
    #[arg(long = "stats")]
    pub print_stats: bool,

    /// list all the objects that are in the reference description
    #[arg(long = "list_objects", alias = "lo")]
    pub list_objects: bool,

    /// list all the tags that are in the reference description
    #[arg(long = "list_tags", alias = "lt")]
    pub list_tags: bool,

    /// list all the tags that are in the reference description
    #[arg(short = 'c', long = "list_connections", alias = "lc")]
    pub list_connections: bool,

    /// list all the attributes that are in the reference description
    #[arg(short = 'a', long = "list_attributes", alias = "la")]
    pub list_attributes: bool,

    /// if set, objects containing "group" tag will be excluded (affects only `show_objects`)
    #[arg(long = "nogroup")]
    pub skip_groups: bool,

    /// if set, bounding boxes will not have labels
    #[arg(long = "nolabel")]
    pub no_labels: bool,

    /// font size for the labels
    #[arg(long = "label_size", default_value_t = DEFAULT_LABEL_SIZE)]
    pub label_font_size: f32,

    /// include objects that have at least one of the given tags (affects only `show_objects`)
    ///
    /// values starting with `!` will be considered negated (meaning you don't want objects with those tags)
    #[arg(short = 't', long = "tag")]
    pub tag_query: Vec<String>,

    /// include objects that match the given names (affects only `show_objects`)
    ///
    /// matching is done by 'starts-with' so you can specify just first few letters
    /// values starting with `!` will be considered negated (meaning you don't want objects with names starting by that string)
    #[arg(short = 'n', long = "name")]
    pub name_query: Vec<String>,

    /// boolean operator for the final filter decision (combining tags and names)
    #[arg(long, default_value_t = BoolOperation::And)]
    pub query_combine_method: BoolOperation,

    /// draw bounding boxes around the objects and show the output
    #[arg(short = 's', long = "show_objects", alias = "so")]
    pub show_objects: bool,

    /// don't show the GUI pop-up window with image with drawn bboxes
    #[arg(long = "nogui")]
    pub no_gui: bool,

    /// path where to save the image with bboxes
    #[arg(short, long = "out", alias = "save")]
    pub out_img: Option<String>,

    /// create necessary directories and overwrite anything that stands in the way when saving the output image
    #[arg(short = 'f', long = "force")]
    pub force_output: bool,
}
