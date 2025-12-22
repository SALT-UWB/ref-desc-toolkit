//! utility functions

use std::collections::HashMap;

use rayon::iter::{FromParallelIterator, IntoParallelRefIterator, ParallelIterator};
use ref_desc_lib::dataloader::Scene;

/// helper function for initializing the 'grouped_missing_objects' hashmap of [Score]
pub fn init_grouped_missing_objects(scene: &Scene) -> HashMap<String, f32> {
    return HashMap::from_par_iter(
        scene
            .get_tags()
            .par_iter()
            .map(|tag| return (tag.to_string(), 0.0)),
    );
}

/// helper function for initializing the 'grouped_missing_attributes' hashmap of [Score]
pub fn init_grouped_missing_attributes(scene: &Scene) -> HashMap<String, f32> {
    return HashMap::from_par_iter(
        scene
            .get_attributes()
            .par_iter()
            .map(|a| return (a.property.to_string(), 0.0)),
    );
}

/// helper function for initializing the 'grouped_missing_attributes' hashmap of [Score]
pub fn init_grouped_missing_triplets(scene: &Scene) -> HashMap<String, f32> {
    return HashMap::from_par_iter(
        scene
            .get_all_triplets_with_hierarchy()
            .par_iter()
            .map(|t| return (t.predicate.to_string(), 0.0)),
    );
}
/// helper function for initializing the 'grouped_missing_attributes' hashmap of [Score]
pub fn init_grouped_wrong_values(scene: &Scene) -> HashMap<String, f32> {
    return HashMap::from_par_iter(
        scene
            .get_attributes()
            .par_iter()
            .map(|a| return (a.property.to_string(), 0.0)),
    );
}

///// Filter provided extracts and keep only the objects (lifted)
// pub fn filter_objects(extracts: &[Extract]) -> Vec<&str> {
//     return extracts
//         .iter()
//         .filter_map(|ext| {
//             return match &ext {
//                 Extract::Object { obj_name } => Some(obj_name.as_str()),
//                 _ => None,
//             };
//         })
//         .collect_vec();
// }

///// Filter provided extracts and keep only the attributes (lifted)
// pub fn filter_attributes(extracts: &[Extract]) -> Vec<&Attribute> {
//     return extracts
//         .iter()
//         .filter_map(|ext| {
//             return match &ext{
//                 Extract::Attribute { object, attribute, value } => Some(Attr),
//                 _ => None,
//             };
//         })
//         .collect_vec();
// }
//
// /// Filter provided extracts and keep only the triplets (lifted)
// pub fn filter_triplets(extracts: &[Extract]) -> Vec<&Triplet> {
//     return extracts
//         .iter()
//         .filter_map(|ext| {
//             return match &ext.data {
//                 ExtractData::Triplet(trip) => Some(trip),
//                 _ => None,
//             };
//         })
//         .collect_vec();
// }
