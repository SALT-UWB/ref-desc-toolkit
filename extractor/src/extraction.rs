use itertools::Itertools;
use ref_desc_lib::dataloader::{Attribute, Link};
use spgf_lib::{types::Node, utils::merge_number_tags};

/// wrapper around [spgf_lib::types::Node] for trait extension
pub struct Extractable<'a>(pub &'a Node<'a>);

impl Extractable<'_> {
    /// Attempts to find an object within the ParseResult.
    /// Returns a (String, token_offset) that is the name of the object (without numbering) and
    /// token_offset from the beginning of the input text.
    ///
    /// Since objects are part of Links and Attributes as well,
    /// they could be find within those results as well.
    /// This function is specifically made for entities that are just a single object.
    pub fn extract_object(&self) -> Option<(String, Option<u32>, Option<u32>)> {
        let root: &Node<'_> = self.0;
        let tags: Vec<String> = merge_number_tags(&root.tags_dfpo());
        let tag_refs = tags.iter().map(|s| return s.as_str()).collect_vec();
        let obj_name = find_named_tag(&tag_refs, "type=object")?;
        let token_nodes = root.tokens_dfpo_nodes();
        let start_ms = match token_nodes.first().unwrap() {
            Node::Token { start_ms, .. } => start_ms,
            _ => unreachable!(),
        };
        let end_ms = match token_nodes.last().unwrap() {
            Node::Token { end_ms, .. } => end_ms,
            _ => unreachable!(),
        };
        return Some((obj_name, *start_ms, *end_ms));
    }

    /// Attempts to find a Topic within the ParseResult.
    pub fn extract_topic(&self) -> Option<(String, Option<u32>, Option<u32>)> {
        let root: &Node<'_> = self.0;
        let tags: Vec<String> = merge_number_tags(&root.tags_dfpo());
        let tag_refs = tags.iter().map(|s| return s.as_str()).collect_vec();
        let topic_name = find_named_tag(&tag_refs, "type=topic")?;
        let token_nodes = root.tokens_dfpo_nodes();
        let start_ms = match token_nodes.first().unwrap() {
            Node::Token { start_ms, .. } => start_ms,
            _ => unreachable!(),
        };
        let end_ms = match token_nodes.last().unwrap() {
            Node::Token { end_ms, .. } => end_ms,
            _ => unreachable!(),
        };
        return Some((topic_name, *start_ms, *end_ms));
    }

    /// Attempts to find a Links within the ParseResult.
    pub fn extract_link(&self) -> Option<Link> {
        let tags: Vec<String> = merge_number_tags(&self.0.tags_dfpo());
        let tag_refs = tags.iter().map(|s| return s.as_str()).collect_vec();
        if tag_refs.last().is_none_or(|tag| return tag != &"type=link") {
            return None;
        }

        let obj_name = find_named_tag(&tag_refs, "part=obj")?;
        let predicate = find_named_tag(&tag_refs, "part=predicate")?;
        let subj_name = find_named_tag(&tag_refs, "part=subj")?;

        return Some(Link {
            from: obj_name.to_string(),
            predicate: predicate.to_string(),
            to: subj_name.to_string(),
        });
    }

    /// Attempts to find an attribute withing the ParseResult
    pub fn extract_attribute(&self) -> Option<Attribute> {
        let tags: Vec<String> = merge_number_tags(&self.0.tags_dfpo());
        let tag_refs = tags.iter().map(|s| return s.as_str()).collect_vec();

        if tag_refs
            .last()
            .is_none_or(|tag| return tag != &"type=attribute")
        {
            return None;
        }

        let obj_name = find_named_tag(&tag_refs, "part=obj")?;
        let attr_name = find_named_tag(&tag_refs, "part=attr")?;
        let attr_val = find_named_tag(&tag_refs, "part=attr_val")?;

        return Some(Attribute {
            object: obj_name,
            property: attr_name,
            value: attr_val,
        });
    }
}

/// Searches through list of strings (tags) and returns the first string that is followed by specified `name`
fn find_named_tag(tags: &[&str], name: &str) -> Option<String> {
    return tags.iter().tuple_windows().find_map(|(tag1, tag2)| {
        if tag2 == &name {
            return Some(tag1.to_string());
        } else {
            return None;
        }
    });
}
