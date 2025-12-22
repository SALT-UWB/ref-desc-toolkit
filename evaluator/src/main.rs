//! CLI tool for evaluation of extracts and generating loss-vector

/// CLI types and functions
mod cli;
/// utility functions
mod utils;

use clap::Parser;
use cli::Cli;
use itertools::Itertools;
use log::*;
use ref_desc_lib::{
    dataloader::{Attribute, Extract, Link, LossTable, Scene, Score},
    utils::remove_number_from_obj,
};
use utils::*;

/// how many decimal places should be in the output
const OUTPUT_FLOAT_PRECISION: usize = 2;

fn main() {
    let cli = Cli::parse();

    env_logger::Builder::new()
        .filter_module("evaluator", cli.log_level.to_log_filter())
        .format_timestamp_micros()
        .target(match cli.log_to_stdout {
            true => env_logger::Target::Stdout,
            false => env_logger::Target::Stderr,
        })
        .init();

    let scene = match Scene::from_file(&cli.scene_file) {
        Ok(scene) => scene,
        Err(e) => {
            error!("can't load scene: {e}");
            std::process::exit(1);
        }
    };
    let loss_table = match &cli.loss_file {
        Some(path) => {
            let Ok(loss_table_str) = std::fs::read_to_string(path) else {
                error!("can't read file {:?} (file missing or corrupted?)", &path);
                std::process::exit(1);
            };
            let Ok(loss_table) = serde_json::from_str::<LossTable>(&loss_table_str) else {
                error!(
                    "can't parse content of file {:?} into JSON (invalid format?)",
                    &path
                );
                std::process::exit(1);
            };
            loss_table
        }
        None => LossTable {
            missing_objects: 1.0,
            missing_attributes: 1.0,
            missing_triplets: 1.0,
            numberless_penalty: 1.0,
            wrong_values: 1.0,
            missing_objects_override: vec![],
            missing_attributes_override: vec![],
            missing_triplets_override: vec![],
            wrong_values_override: vec![],
        },
    };
    let extracts_str = match cli.extracts.contents() {
        Ok(s) => s,
        Err(e) => {
            error!("can't read extracts-input {e}",);
            std::process::exit(1);
        }
    };

    let extracts = match serde_json::from_str(&extracts_str) {
        Ok(x) => x,
        Err(e) => {
            error!("can't parse extracts-input into JSON: {e}",);
            std::process::exit(1);
        }
    };
    trace!("starting evaluation...");
    let score: Score = eval(scene, extracts, loss_table, cli.verbose);
    trace!("evaluation finished");
    let mut strbuf = String::new();
    strbuf += &format!(
        "all_missing_objects,{:.OUTPUT_FLOAT_PRECISION$}\n",
        &score.missing_objects
    );
    strbuf += &format!(
        "all_missing_attributes,{:.OUTPUT_FLOAT_PRECISION$}\n",
        &score.missing_attributes
    );
    strbuf += &format!(
        "all_missing_triplets,{:.OUTPUT_FLOAT_PRECISION$}\n",
        &score.missing_triplets
    );
    strbuf += &format!(
        "all_wrong_values,{:.OUTPUT_FLOAT_PRECISION$}\n",
        &score.wrong_values
    );
    for (key, val) in &score.grouped_missing_objects {
        strbuf += &format!(
            "missing_obj_with_tag_{},{:.OUTPUT_FLOAT_PRECISION$}\n",
            key, val
        );
    }
    for (key, val) in &score.grouped_missing_attributes {
        strbuf += &format!(
            "missing_attribute_with_name_{},{:.OUTPUT_FLOAT_PRECISION$}\n",
            key.replace(' ', "_"),
            val
        );
    }
    for (key, val) in &score.grouped_missing_triplets {
        strbuf += &format!(
            "missing_triplet_with_predicate_{},{:.OUTPUT_FLOAT_PRECISION$}\n",
            key.replace(' ', "_"),
            val
        );
    }
    for (key, val) in &score.grouped_wrong_values {
        strbuf += &format!(
            "wrong_value_of_attribute_{},{:.OUTPUT_FLOAT_PRECISION$}\n",
            key.replace(' ', "_"),
            val
        );
    }
    if let Some(out_file) = &cli.out_file {
        match std::fs::write(out_file, &strbuf) {
            Ok(_) => info!("output written into \"{}\"", &out_file.display()),
            Err(e) => error!(
                "failed to write output into file \"{}\": {e}",
                &out_file.display()
            ),
        };
    }
    if cli.dump || cli.out_file.is_none() {
        if cli.csv {
            println!("{}", strbuf);
        } else {
            println!("{:#?}", &score);
        }
    }
}

/// Runs evaluation on the provided scene and list of extracts.
/// Prints out some statistics and comparisons that could be used as a feature vectors.
pub fn eval(scene: Scene, extracts: Vec<Extract>, loss_table: LossTable, verbose: bool) -> Score {
    let mut grouped_missing_objects = init_grouped_missing_objects(&scene);
    let mut grouped_missing_attributes = init_grouped_missing_attributes(&scene);
    let mut grouped_missing_triplets = init_grouped_missing_triplets(&scene);
    let mut grouped_wrong_values = init_grouped_wrong_values(&scene);

    // this madness sorts the incoming Extracts by their type and transforms them into the "inner" type
    let (extracted_objects, extracted_attributes, extracted_triplets, extracted_topics): (
        Vec<String>,
        Vec<Attribute>,
        Vec<Link>,
        Vec<String>,
    ) = extracts.into_iter().fold(
        (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
        |(mut objs, mut attrs, mut trips, mut topics), extr| {
            match extr {
                Extract::Object { obj_name, .. } => objs.push(obj_name),
                Extract::Topic { topic_name, .. } => topics.push(topic_name),
                Extract::Attribute {
                    object,
                    property,
                    value,
                } => attrs.push(Attribute {
                    object,
                    property,
                    value,
                }),
                Extract::Link {
                    from,
                    predicate,
                    to,
                } => trips.push(Link {
                    from,
                    predicate,
                    to,
                }),
            }
            return (objs, attrs, trips, topics);
        },
    );

    // handle missing objects
    let mut missing_objects = 0.0;
    for obj in scene.get_all_objects() {
        let name = &obj.name;
        if extracted_objects.contains(name) {
            continue;
        };
        let loss = match name.contains('#') {
            // we didn't found it immediately, so check if ignoring numbering could help
            // NOTE: the algorithm that was adding numbers to objects was removed, so all objects should be without numbers
            false => {
                if verbose {
                    warn!("missing object: {}", name)
                }
                loss_table.get_loss_missing_obj(obj)
            }
            true => {
                let numberless_name = remove_number_from_obj(name);
                match extracted_objects.contains(&numberless_name.to_string()) {
                    true => {
                        if verbose {
                            warn!("numberless object: {}", name)
                        }
                        loss_table.numberless_penalty
                    }
                    false => {
                        if verbose {
                            warn!("missing object: {}", name)
                        }
                        loss_table.get_loss_missing_obj(obj)
                    }
                }
            }
        };
        missing_objects += loss;
        for tag in &obj.tags {
            if let Some(val) = grouped_missing_objects.get_mut(tag) {
                *val += loss;
            }
        }
    }

    // handle missing attributes
    let mut missing_attributes = 0.0;
    for attr in scene.get_attributes() {
        if extracted_attributes.contains(&attr) {
            continue;
        }
        let loss = match attr.object.contains('#') {
            // we didn't found it immediately, so check if ignoring numbering could help
            false => {
                if verbose {
                    warn!("missing attribute: {}", attr)
                }
                loss_table.get_loss_missing_attr(&attr.property)
            }
            true => {
                // the object is numbered, so try to ignore it
                let numberless_name = remove_number_from_obj(&attr.object);
                match extracted_objects.contains(&numberless_name.to_string()) {
                    true => loss_table.numberless_penalty,
                    false => {
                        if verbose {
                            warn!("missing attribute: {}", attr)
                        }
                        loss_table.get_loss_missing_attr(&attr.property)
                    }
                }
            }
        };
        missing_attributes += loss;
        if let Some(v) = grouped_missing_attributes.get_mut(&attr.property) {
            *v += loss;
        }
    }

    // handle missing triplets
    let mut missing_triplets = 0.0;
    for trip in scene.get_all_triplets_with_hierarchy() {
        if extracted_triplets.contains(&trip) {
            continue;
        }
        let ignore_num_from = Link {
            from: remove_number_from_obj(&trip.from).to_string(),
            predicate: trip.predicate.clone(),
            to: trip.to.clone(),
        };
        let ignore_num_to = Link {
            from: trip.from.clone(),
            predicate: trip.predicate.clone(),
            to: remove_number_from_obj(&trip.to).to_string(),
        };
        let ignore_num_both = Link {
            from: remove_number_from_obj(&trip.from).to_string(),
            predicate: trip.predicate.clone(),
            to: remove_number_from_obj(&trip.to).to_string(),
        };
        let loss = if extracted_triplets.contains(&ignore_num_from)
            || extracted_triplets.contains(&ignore_num_to)
        {
            loss_table.numberless_penalty
        } else if extracted_triplets.contains(&ignore_num_both) {
            loss_table.numberless_penalty * 2.0
        } else {
            if verbose {
                warn!("missing triplet: {}", trip)
            }
            loss_table.get_loss_missing_triplet(&trip.predicate)
        };
        missing_triplets += loss;
        if let Some(v) = grouped_missing_triplets.get_mut(&trip.predicate) {
            *v += loss;
        }
    }

    // handle wrong values
    let mut wrong_values = 0.0;
    for a in extracted_attributes {
        if let Some(obj) = scene.get_object(&a.object) {
            // found the object
            let ref_values = obj
                .attributes
                .iter()
                .filter(|at| return at.0 == a.property) // keep attributes that match by name
                .map(|at| return &at.1) // extract the values
                .collect_vec();
            if ref_values.contains(&&a.value) {
                // there is exact match => no loss
                continue;
            } else {
                // there is no exact value match => compute loss
                // if there is multiple possible target values (two colors for example)
                // then we will use the minimum of those values
                let loss = ref_values
                    .iter()
                    .map(|rv| -> f32 {
                        return loss_table.get_loss_wrong_value(&a.value, rv, &a.property);
                    })
                    .reduce(f32::min) // f32 doesn't support min() because of NaN
                    .unwrap_or(loss_table.wrong_values);
                wrong_values += loss;
                if let Some(v) = grouped_wrong_values.get_mut(&a.property) {
                    *v += loss;
                };
            }
        } else {
            // no object found => try ignoring numbers
            let loss = scene
                .get_all_objects()
                .iter()
                .filter(|obj| return remove_number_from_obj(&obj.name) == a.object)
                .map(|obj| -> f32 {
                    let ref_values = obj
                        .attributes
                        .iter()
                        .filter(|at| return at.0 == a.property) // keep attributes that match by name
                        .map(|at| return &at.1) // extract the values
                        .collect_vec();
                    if ref_values.contains(&&a.value) {
                        return 0.0;
                    } else {
                        // there is no exact match => compute loss
                        // if there is multiple possible target values (two color for example)
                        // then we will use the minimum of those loss values
                        return ref_values
                            .iter()
                            .map(|rv| -> f32 {
                                return loss_table.get_loss_wrong_value(&a.value, rv, &a.property);
                            })
                            .reduce(f32::min) // f32 doesn't support min() because of NaN
                            .unwrap_or(loss_table.wrong_values);
                    }
                })
                .reduce(f32::min)
                .unwrap_or(loss_table.wrong_values);
            let loss = loss + loss_table.numberless_penalty;
            if verbose {
                warn!("wrong value: {}", a)
            }
            wrong_values += loss;
            if let Some(v) = grouped_wrong_values.get_mut(&a.property) {
                *v += loss;
            }
        }
    }
    let score = Score {
        missing_objects,
        missing_attributes,
        missing_triplets,
        wrong_values,
        grouped_missing_objects,
        grouped_missing_attributes,
        grouped_missing_triplets,
        grouped_wrong_values,
    };
    info!("evaluation: {:#?}", &score);
    return score;
}
