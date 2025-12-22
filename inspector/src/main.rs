//! CLI tool for inspecting reference description of scenes

/// CLI types and functions
mod cli;

use std::path::PathBuf;

use ab_glyph::{FontRef, PxScale};
use clap::Parser;
use cli::Cli;
use image::{io::Reader as ImageReader, ImageBuffer, Rgb};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_hollow_rect_mut, draw_text_mut, text_size},
    rect::Rect,
};
use log::*;
use ref_desc_lib::dataloader::{Scene, SceneObject};

fn main() {
    let cli = Cli::parse();

    env_logger::Builder::new()
        .filter_module("inspector", cli.log_level.to_log_filter())
        .format_timestamp_micros()
        .target(match cli.log_to_stdout {
            true => env_logger::Target::Stdout,
            false => env_logger::Target::Stderr,
        })
        .init();

    let scene = match Scene::from_file(&cli.ref_desc_file) {
        Ok(scene) => scene,
        Err(e) => {
            error!("failed to load scene: {e}");
            return;
        }
    };

    let mut without_actions = true;

    if cli.list_objects {
        without_actions = false;
        println!("OBJECTS:");
        scene
            .objects
            .iter()
            .filter(|obj| {
                return filter_obj(&cli, obj);
            })
            .for_each(|obj| println!("{}", obj.name));
    }

    if cli.list_attributes {
        without_actions = false;
        println!("ATTRIBUTES:");
        for attr in scene.get_attribute_names() {
            println!("{}", attr);
        }
    }

    if cli.list_tags {
        without_actions = false;
        println!("TAGS:");
        for tag in scene.get_tags() {
            println!("{}", tag);
        }
    }

    if cli.list_connections {
        without_actions = false;
        println!("CONNECTIONS:");
        for triplet in &scene.triplets {
            println!("{}", triplet);
        }
    }

    if cli.print_stats {
        without_actions = false;
        println!("STATS:");
        println!(
            "reference description file: {}",
            cli.ref_desc_file.to_string_lossy()
        );
        println!("image path: {}", &scene.image_path);
        println!("image width [px]: {}", scene.width);
        println!("image height [px]: {}", scene.height);
        println!("number of objects: {}", scene.objects.len());
        println!(
            "number of unique attributes: {}",
            scene.get_attribute_names().len()
        );
        println!("number of unique tags: {}", scene.get_tags().len());
        println!("number of connections: {}", scene.triplets.len());
    }

    if cli.show_objects {
        without_actions = false;

        // get the image path
        let img_path = &cli
            .image_path
            .clone()
            .unwrap_or(PathBuf::from(scene.image_path));
        if !img_path.is_file() {
            println!(
                "Error: can't show objects, because `{}` doesn't point to an existing file.",
                img_path.to_string_lossy()
            );
            println!(
                "Pleache verify the contents of `{}` or use '--image' to specify the path.",
                cli.ref_desc_file.to_string_lossy()
            );
            return;
        }

        // load the image
        let img = match ImageReader::open(img_path) {
            Ok(img) => match img.decode() {
                Ok(img) => img,
                Err(e) => {
                    println!("Error: couldn't load image: {}", e);
                    return;
                }
            },
            Err(e) => {
                println!("Error: couldn't load image: {}", e);
                return;
            }
        };
        let mut img = img.into_rgb8();

        // draw the bounding boxes
        let color = Rgb([255u8, 0u8, 0u8]);
        scene
            .objects
            .iter()
            .filter(|obj| {
                return filter_obj(&cli, obj);
            })
            .for_each(|obj| {
                show_obj(obj, &mut img, color, !cli.no_labels, cli.label_font_size);
            });

        // display the image if not disabled
        if !cli.no_gui {
            imageproc::window::display_image(
                &img_path.file_name().unwrap_or_default().to_string_lossy(),
                &img,
                img.width(),
                img.height(),
            );
        }

        // save the image if given path
        if let Some(out_path) = cli.out_img {
            match img.save(&out_path) {
                Ok(_) => println!("image saved into \"{out_path}\""),
                Err(e) => println!("failed to write output image: {e:?}"),
            }
        }
    }

    if without_actions {
        println!("Please specify what you want me to show or do.");
        println!("For more information, try '--help'.");
    }
}

/// draw a bbox and label for given object in given image
fn show_obj(
    obj: &SceneObject,
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    color: Rgb<u8>,
    label: bool,
    label_font_size: f32,
) {
    let (x, y) = obj.top_left_corner;
    let (w, h) = obj.size;
    if label {
        let Ok(font) = FontRef::try_from_slice(include_bytes!("../assets/Iosevka.ttf")) else {
            return;
        };
        let scale = PxScale {
            x: label_font_size,
            y: label_font_size,
        };
        let text = &obj.name;
        let text_w = text_size(scale, &font, text).0;
        let tall_h = text_size(scale, &font, "jl").1;
        let small_h = text_size(scale, &font, "u").1;
        let height_diff = tall_h - small_h;
        let padding = small_h / 2;
        let white_box =
            Rect::at(x as i32, y as i32).of_size(text_w + 2 * padding, tall_h + 2 * padding);
        draw_filled_rect_mut(img, white_box, Rgb([255u8, 255u8, 255u8]));
        draw_text_mut(
            img,
            color,
            (x + padding) as i32,
            (y + padding - (height_diff / 2)) as i32,
            scale,
            &font,
            text,
        );
    }
    draw_hollow_rect_mut(img, Rect::at(x as i32, y as i32).of_size(w, h), color);
}

/// returns true if object should be displayed/printed based on the input queries
fn filter_obj(cli: &Cli, obj: &SceneObject) -> bool {
    if cli.skip_groups && obj.tags.contains(&String::from("group")) {
        return false;
    };
    if cli.name_query.is_empty() && cli.tag_query.is_empty() {
        // if there are no queries, show all objects
        return true;
    };

    let negative_name_queries = cli
        .name_query
        .iter()
        .filter(|q| return q.starts_with('!'))
        .map(|q| return q.trim_start_matches('!'))
        .collect::<Vec<_>>();

    let positive_name_queries = cli
        .name_query
        .iter()
        .filter(|q| return !q.starts_with('!'))
        .map(|q| return q.as_str())
        .collect::<Vec<_>>();

    // will be `true` if any of the positive will match
    let matches_positive_name_queries = positive_name_queries.is_empty()
        || positive_name_queries
            .iter()
            .any(|q| return obj.name.starts_with(q));

    // will be true if any of the negative will match
    let matches_negative_name_queries = negative_name_queries
        .iter()
        .any(|q| return obj.name.starts_with(q));

    // will be true if matches at least one positive and no negative
    let matches_name_queries = matches_positive_name_queries && !matches_negative_name_queries;

    let negative_tag_queries = cli
        .tag_query
        .iter()
        .filter(|q| return q.starts_with('!'))
        .map(|q| return q.trim_start_matches('!').to_string())
        .collect::<Vec<_>>();

    let positive_tag_queries = cli
        .tag_query
        .iter()
        .filter(|q| return !q.starts_with('!'))
        .collect::<Vec<_>>();

    // will be `true` if any of the positive will match
    let matches_positive_tag_queries = positive_tag_queries.is_empty()
        || positive_tag_queries
            .iter()
            .any(|q| return obj.tags.contains(q));

    // will be true if any of the negative will match
    let matches_negative_tag_queries = negative_tag_queries
        .iter()
        .any(|q| return obj.tags.contains(q));

    // will be true if object has at least one of the positive tags and none of the negatives
    let matches_tag_queries = matches_positive_tag_queries && !matches_negative_tag_queries;

    if cli.tag_query.is_empty() {
        return matches_name_queries;
    }
    if cli.name_query.is_empty() {
        return matches_tag_queries;
    }
    match cli.query_combine_method {
        cli::BoolOperation::And => return matches_name_queries && matches_tag_queries,
        cli::BoolOperation::Or => return matches_name_queries || matches_tag_queries,
    }
}
