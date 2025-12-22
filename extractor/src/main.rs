//! CLI tool for extracting semantic entities

use clap::Parser;
use cli::Cli;
use extraction::Extractable;
use log::*;
use ref_desc_lib::dataloader::{Extract, Scene};
use spgf_lib::types::ParseResult;

/// CLI types and functions
mod cli;
/// types and functions for extraction of semantic entities
mod extraction;

fn main() {
    let cli = Cli::parse();

    env_logger::Builder::new()
        .filter_module("extractor", cli.log_level.to_log_filter())
        .format_timestamp_micros()
        .target(match cli.log_to_stdout {
            true => env_logger::Target::Stdout,
            false => env_logger::Target::Stderr,
        })
        .init();

    let scene = match Scene::from_file(&cli.scene_file) {
        Ok(scene) => {
            trace!("loaded scene from {}", &cli.scene_file.to_string_lossy());
            scene
        }
        Err(e) => {
            error!("can't load scene: {e}");
            std::process::exit(1);
        }
    };

    let results_raw_str = match cli.input.contents() {
        Ok(s) => s,
        Err(e) => {
            error!("failed to read input: {e}");
            std::process::exit(1);
        }
    };

    let parse_results: Vec<ParseResult> = match serde_json::from_str(&results_raw_str) {
        Ok(data) => {
            trace!("input data parsed succesfully");
            data
        }
        Err(e) => {
            error!("failed to deserialize input data: {e}");
            std::process::exit(1);
        }
    };

    // NOTE:
    // In previous versions, there was an algorithm that would try to add numbers to objects
    // that were not numbered (the parsing doesn't specify numbers in numbered objects).
    // It was removed, because the algorithm was quite complex and buggy and the added numbering
    // didn't matter that much for the final results.
    // In future, some version of WFC could be suitable implementation.

    let ignore_numbers: bool = true;
    let (extracts, filtered_results): (Vec<Extract>, Vec<ParseResult>) = parse_results
        .into_iter()
        .filter_map(|res| -> Option<(Extract, ParseResult)> {
            if let Some((obj_name, start_ms, end_ms)) = Extractable(&res.tree).extract_object() {
                if scene.contains_object(&obj_name, ignore_numbers) {
                    trace!("keep: obj: {}", obj_name);
                    return Some((
                        Extract::Object {
                            obj_name,
                            start_ms,
                            end_ms,
                        },
                        res,
                    ));
                } else {
                    trace!("remove: obj: {} (not in scene)", obj_name);
                    return None;
                }
            };
            if let Some((topic_name, start_ms, end_ms)) = Extractable(&res.tree).extract_topic() {
                trace!("keep: topic: {}", topic_name);
                return Some((
                    Extract::Topic {
                        topic_name,
                        start_ms,
                        end_ms,
                    },
                    res,
                ));
            };
            if let Some(attr) = Extractable(&res.tree).extract_attribute() {
                // let ignore_val = !matches!(attr.property.as_str(), "action"); // don't ignore values for "action" property, otherwise do
                let ignore_val = false;
                if scene.contains_attribute(&attr, ignore_val, ignore_numbers) {
                    trace!("keep: attribute: {}", &attr);
                    return Some((
                        Extract::Attribute {
                            object: attr.object,
                            property: attr.property,
                            value: attr.value,
                        },
                        res,
                    ));
                } else {
                    trace!("remove: attribute: {} (not in scene)", attr);
                    return None;
                }
            }
            if let Some(triplet) = Extractable(&res.tree).extract_link() {
                if scene.contains_triplet(&triplet, ignore_numbers) {
                    trace!("keep: triplet: {}", &triplet);
                    return Some((
                        Extract::Link {
                            from: triplet.from,
                            predicate: triplet.predicate,
                            to: triplet.to,
                        },
                        res,
                    ));
                } else {
                    trace!("remove: triplet: {} (not in scene)", triplet);
                    return None;
                }
            }
            return None;
        })
        .collect();

    if let Some(path) = &cli.save_filtered {
        match serde_json::to_string_pretty(&filtered_results) {
            Ok(s) => match std::fs::write(path, s) {
                Ok(_) => info!("filtered results saved into {}", path.display()),
                Err(e) => error!("failed to write filtered results: {e}"),
            },
            Err(e) => error!("failed to serialize filtered results: {e}"),
        }
    }

    if let Some(out_file) = &cli.out_file {
        match serde_json::to_string_pretty(&extracts) {
            Ok(s) => match std::fs::write(out_file, s) {
                Ok(_) => info!("output written into {}", out_file.display()),
                Err(e) => error!("received io error when writing output: {e}"),
            },
            Err(e) => error!("failed to serializace extracts into json: {e}"),
        };
    } else {
        match serde_json::to_string(&extracts) {
            Ok(s) => println!("{s}"),
            Err(e) => error!("failed to serializace extracts into json: {e}"),
        };
    }
}
