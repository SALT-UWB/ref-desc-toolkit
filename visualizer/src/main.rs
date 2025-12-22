//! This is a tool for creating visualizations for parsed SPGF results

use std::{collections::HashMap, fs::create_dir, path::PathBuf};

use clap::{builder::OsStr, Parser};
use cli::Cli;
use itertools::Itertools;
use lazy_static::lazy_static;
use log::*;
use spgf_lib::types::{Node, ParseResult};
use tree_sitter_highlight::{HighlightConfiguration, Highlighter, HtmlRenderer};

/// Name of the html file with detailed tables
static DETAIL_HTML_FILE: &str = "detail.html";

/// Name of the html file with overview
static OVERVIEW_HTML_FILE: &str = "overview.html";

/// List of known highlight names (Treesitter-SPT)
static HIGHLIGHT_NAMES: &[&str] = &[
    "tag",
    "tag_open_brace",
    "tag_close_brace",
    "tag_content",
    "token",
    "rule",
    "special_null",
    "special_garbage",
    "special_void",
    "special_end",
    "special_begin",
    "line",
    "offset_open_bracket",
    "offset_close_bracket",
    "offset_number",
    "offset_dots",
    "offset",
];

lazy_static! {
    static ref CLASSES: Vec<String> = HIGHLIGHT_NAMES
        .iter()
        .map(|name| format!("class=\"{}\"", name))
        .collect();
}

pub mod cli;

pub const DEFAULT_TREE_CSS: &str = "body { font-family: monospace; }
.table_line { white-space: pre; }
.tag { color: #8839ef; }
.tag_open_brace { color: red; }
.tag_close_brace { color: red; }
.tag_content { color: #8839ef; }
.token { color: #40a02b; }
.rule { color: blue; }
.special_null { color: #df8e1d; }
.special_garbage { color: #df8e1d; }
.special_void { color: #df8e1d; }
.special_end { color: #df8e1d; }
.special_begin { color: #df8e1d; }
.line { color: black; }
.offset_open_bracket { }
.offset_close_bracket { }
.offset_number { color: #04a5e5; }
.offset_dots { }
.offset { color: teal; }
";

pub const DEFAULT_CSS: &str = ".token {
}

body {
  font-family: monospace;
}

.rule_name {
  text-align: right;
  font-family: monospace;
}

.link {
}

.empty {
}

.used {
  color: green;
}

.unused {
  color: red;
}

table,
th,
td {
  white-space: nowrap;
  border: 1px solid black;
  border-collapse: collapse;
  padding: 5px;
  text-align: center;
}
";

pub const DEFAULT_CSS_FILE_NAME: &str = "style.css";
pub const DEFAULT_TREE_CSS_FILE_NAME: &str = "style_trees.css";
pub const TREES_DIR_NAME: &str = "trees";

fn main() {
    let cli = Cli::parse();

    env_logger::Builder::new()
        .filter_module("visualizer", cli.log_level.to_log_filter())
        .format_timestamp_micros()
        .target(match cli.log_to_stdout {
            true => env_logger::Target::Stdout,
            false => env_logger::Target::Stderr,
        })
        .init();

    if !cli.output_dir.is_dir() {
        error!("provided output directory does not exist or it is not a directory");
        std::process::exit(exitcode::CONFIG);
    }

    let file_contents: Vec<(String, PathBuf)> = match std::fs::metadata(&cli.parse_results) {
        Ok(meta) if meta.is_file() => match std::fs::read_to_string(&cli.parse_results) {
            Ok(s) => vec![(s, cli.parse_results.clone())],
            Err(e) => {
                error!(
                    "failed to load file {}: {}",
                    cli.parse_results.to_string_lossy(),
                    e
                );
                std::process::exit(exitcode::IOERR);
            }
        },
        Ok(meta) if meta.is_dir() => {
            let dir_entries = match std::fs::read_dir(&cli.parse_results) {
                Ok(files) => files,
                Err(e) => {
                    error!("can't read directory: {e}");
                    std::process::exit(exitcode::IOERR);
                }
            };
            let files: Vec<PathBuf> = dir_entries
                .filter_map(|dir_entry| match dir_entry {
                    Err(e) => {
                        warn!("skipping dir_entry that returned err: {e}");
                        return None;
                    }
                    Ok(entry) => {
                        let path = entry.path();
                        if path.is_file() {
                            return Some(path);
                        } else {
                            warn!("skipping dir_entry that is not a file: {}", path.display());
                            return None;
                        }
                    }
                })
                .collect();
            let contents = files
                .iter()
                .filter_map(|f| match std::fs::read_to_string(f) {
                    Ok(s) => return Some((s, f.clone())),
                    Err(e) => {
                        warn!("skipping unreadable file: {e}");
                        return None;
                    }
                })
                .collect();
            contents
        }
        _ => {
            error!("parse results is neither existing file, nor existing directory");
            std::process::exit(exitcode::DATAERR);
        }
    };

    let parse_results: Vec<ParseResult> = file_contents
        .iter()
        .filter_map(|(content, file)| {
            let results: Vec<ParseResult> = match serde_json::from_str(content) {
                Ok(x) => x,
                Err(e) => {
                    warn!("can't parse contents of file {}: {e}", file.display());
                    return None;
                }
            };
            return Some(results);
        })
        .flatten()
        .collect_vec();

    if cli.quick {
        for (i, result) in parse_results.iter().enumerate() {
            let report = result.construct_report(i, true);
            println!("{report}");
        }
        return;
    }

    // we already checked if the value is existing directory at the start of main()
    let Some(out_dir) = cli.output_dir.to_str() else {
        error!("provided output dir is not valid utf-8");
        std::process::exit(exitcode::CONFIG);
    };

    let overview_html = render_overview(&file_contents);

    let fname: PathBuf = [out_dir, OVERVIEW_HTML_FILE].iter().collect();
    match std::fs::write(&fname, overview_html) {
        Ok(_) => info!("output written into '{}'", &fname.to_string_lossy()),
        Err(e) => error!("failed to write '{}': {}", &fname.to_string_lossy(), e),
    };

    // keep ALL the results numbered so we can refer to them later, like an ID
    let numbered_results = parse_results.iter().enumerate().collect_vec();

    let detail_html = render_detail_html(&cli, &parse_results, &numbered_results);

    generate_tree_files(&cli, &numbered_results);

    if cli.css.is_none() {
        // no css was specified => generate a default one
        let fname: PathBuf = [out_dir, DEFAULT_CSS_FILE_NAME].iter().collect();
        match std::fs::write(&fname, DEFAULT_CSS) {
            Ok(_) => info!("stylesheet written into '{}'", &fname.to_string_lossy()),
            Err(e) => error!("failed to write '{}': {}", &fname.to_string_lossy(), e),
        };
    }

    if cli.trees_css.is_none() {
        // no css for trees was specified => generate a default one
        let fname: PathBuf = [out_dir, TREES_DIR_NAME, DEFAULT_TREE_CSS_FILE_NAME]
            .iter()
            .collect();
        match std::fs::write(&fname, DEFAULT_TREE_CSS) {
            Ok(_) => info!("stylesheet written into '{}'", &fname.to_string_lossy()),
            Err(e) => error!("failed to write '{}': {}", &fname.to_string_lossy(), e),
        };
    }

    let fname: PathBuf = [out_dir, DETAIL_HTML_FILE].iter().collect();
    match std::fs::write(&fname, detail_html) {
        Ok(_) => info!("output written into '{}'", &fname.to_string_lossy()),
        Err(e) => error!("failed to write '{}': {}", &fname.to_string_lossy(), e),
    };
}

/// Create a html table
fn produce_html_table(cli: &Cli, tokens: &[&str], map: &HashMap<String, Vec<Vec<u32>>>) -> String {
    let link_extension = match cli.no_highlight {
        true => "txt",
        false => "html",
    };
    let mut buf = String::new();
    buf += "<table>\n"; // table begin
    buf += "<thead><tr> "; // header row
    buf += "<td><button onclick=\"toggleTable(this)\">toggle this table</button></td>"; // first header cell has toggle button
    tokens.iter().enumerate().for_each(|(token_idx, token)| {
        // add tokens into the header
        let used_times: usize = map
            .iter()
            .map(|(_rule_name, token_vec)| -> usize {
                return token_vec[token_idx].len();
            })
            .sum();
        let classes = match used_times > 0 {
            true => "token used",
            false => "token unused",
        };
        buf += &format!("<td class=\"{classes}\">");
        buf += token;
        buf += "</td> ";
    });
    buf += "</tr></thead>\n"; // end header row
    buf += "<tbody>\n"; // start body
    map.iter()
        // sort the lines alphabetically by the rule name
        .sorted_unstable_by_key(|x| return x.0)
        .for_each(|(rule_name, token_vec)| {
            buf += "<tr>\n"; // start a new row
            buf += "<td class=\"rule_name\">$"; // start a new cell
            buf += rule_name; // add the rule name as a 1st cell
            buf += "</td>\n"; // end the cell
            token_vec.iter().for_each(|num_vec| {
                let classes = match num_vec.is_empty() {
                    true => "empty",
                    false => "link",
                };
                buf += &format!("<td class=\"{classes}\">"); // start a new cell
                num_vec.iter().enumerate().for_each(|(idx, num)| {
                    buf += &format!("<a href=\"./trees/tree_{num}.{link_extension}\">"); // add the link
                    buf += &num.to_string(); // add the link text which is the parse-result ID
                    buf += "</a>"; // end the link
                    if idx != num_vec.len() - 1 {
                        buf += ", "
                    }
                });
                if num_vec.is_empty() {
                    buf += "-";
                }
                buf += "</td>\n"; // end the cell
            });
            buf += "</tr>\n" // end the row
        });
    buf += "</tbody>\n"; // end body
    buf += "</table>"; // table end
    return buf;
}

/// Generates the tree files to display in browser
fn generate_tree_files(cli: &Cli, results: &[(usize, &ParseResult)]) {
    // we already checked if the value is existing directory at the start of main()
    let Some(dir) = cli.output_dir.to_str() else {
        error!("provided output dir is not valid utf-8");
        std::process::exit(exitcode::CONFIG);
    };

    let css_link = match cli.css {
        None => DEFAULT_TREE_CSS_FILE_NAME,
        Some(ref css) => match css.to_str() {
            Some(s) => s,
            None => {
                error!("provided css path isn't valid utf-8");
                std::process::exit(exitcode::CONFIG);
            }
        },
    };

    let trees_dir: PathBuf = [dir, TREES_DIR_NAME].iter().collect();
    if let Ok(true) = trees_dir.try_exists() {
        warn!("{} already exists", trees_dir.to_string_lossy())
    } else {
        match create_dir(&trees_dir) {
            Ok(_) => trace!("created {}", &trees_dir.to_string_lossy()),
            Err(e) => {
                error!("can't create {}: {}", &trees_dir.to_string_lossy(), e);
                std::process::exit(exitcode::CANTCREAT);
            }
        }
    }
    for (idx, res) in results {
        let report = res.construct_report(*idx, true);
        let fname = format!("tree_{idx}.txt");
        let fname: PathBuf = [dir, TREES_DIR_NAME, &fname].iter().collect();
        match std::fs::write(&fname, report) {
            Ok(_) => trace!("succesfully written {}", &fname.to_string_lossy()),
            Err(err) => error!(
                "error occured when writing file {}: {}",
                &fname.to_string_lossy(),
                err
            ),
        }
        if cli.no_highlight {
            continue;
        }

        let mut highlighter = Highlighter::new();
        let spt_lang = tree_sitter_spt::language();
        let spt_query = tree_sitter_spt::HIGHLIGHTS_QUERY;

        let mut spt_config = match HighlightConfiguration::new(spt_lang, "spt", spt_query, "", "") {
            Ok(x) => x,
            Err(e) => {
                error!("faield to create highlight configuration: {e}");
                std::process::exit(exitcode::SOFTWARE);
            }
        };
        spt_config.configure(HIGHLIGHT_NAMES);

        let src = res.tree.construct_spt();
        let highlights =
            match highlighter.highlight(&spt_config, src.as_bytes(), None, |_| return None) {
                Ok(x) => x,
                Err(e) => {
                    error!("highlighting failed: {e}");
                    std::process::exit(exitcode::SOFTWARE);
                }
            };

        let mut html_renderer: HtmlRenderer = HtmlRenderer::new();

        if let Err(e) = html_renderer.render(highlights, src.as_bytes(), &|highlight| {
            return CLASSES[highlight.0].as_bytes();
        }) {
            error!("treesitter failed to render html: {e}");
        }

        let mut html_buf = String::new();
        html_buf += "<!--- WARN: Re-formatting the html source will break how the trees are rendered! --->\n";
        html_buf += "<!doctype html> <html> <head> <link rel=\"stylesheet\" href=\"";
        html_buf += css_link;
        html_buf += "\"> </head> <body>\n";
        html_buf += "<table>";

        for line in res.construct_report(*idx, false).lines() {
            html_buf += "<tr><td class=\"table_line\">";
            html_buf += line;
            html_buf += "</td></tr>\n";
        }
        html_buf += "<tr><td>- parsing tree:</td></tr>\n";

        html_renderer.lines().for_each(|line| {
            html_buf += &format!("<tr class=\"table_line\"><td>{}</td></tr>\n", line);
        });
        html_buf += "</table>";
        html_buf += "</body></html>";

        let fname = format!("tree_{idx}.html");
        let fname: PathBuf = [dir, TREES_DIR_NAME, &fname].iter().collect();
        match std::fs::write(&fname, html_buf) {
            Ok(_) => trace!("succesfully written {}", fname.to_string_lossy()),
            Err(e) => error!("failed to write {}: {}", fname.to_string_lossy(), e),
        };
    }
}

/// Creates a html with overview and saves it into a file.
fn render_overview(file_contents: &[(String, PathBuf)]) -> String {
    let mut html_buf: String = String::new();
    html_buf += r"<html> <head> <style>
            .used { background-color: lightgreen; }
            .not-used { background-color: white; }
            .garbage-only { background-color: pink; }
            .token { display: inline-block; padding: 2px 4px; margin: 2px; }
        </style> </head> <body>";
    for (content, fname) in file_contents.iter() {
        html_buf += &format!(
            "<hr> {}:<br>\n",
            fname
                .file_stem()
                .unwrap_or(&OsStr::from("unknown-file"))
                .to_string_lossy()
        );
        let mut map: HashMap<(String, u32), u32> = HashMap::new();
        // let mut map: HashMap<u32, u32> = HashMap::new();
        match serde_json::from_str::<Vec<ParseResult>>(content) {
            Err(e) => {
                warn!("can't parse contents of file {}: {e}", fname.display());
                html_buf += "[CAN'T PARSE CONTENTS OF THE FILE]\n"
            }
            Ok(parse_results) => {
                for pr in parse_results.iter() {
                    for (token_offset, token, rule_chain) in
                        pr.tree.tokens_dfpo_with_chain(&mut vec![])
                    {
                        let key = (pr.text.to_string(), token_offset);
                        // let key = token_offset;
                        if rule_chain.last().is_some_and(|s| return s == "GARBAGE") {
                            // insert item with score 0 if it doesn't exist (it has been matched, but only with $GARBAGE)
                            map.entry(key).or_insert(0);
                        } else {
                            // insert item with score 1 if it doesn't exist, or increment the existing one
                            map.entry(key).and_modify(|n| *n += 1).or_insert(1);
                        }
                    }
                }
                for line in parse_results
                    .iter()
                    .map(|r| return r.text.to_string())
                    .unique()
                {
                    for (token_offset, token) in line.split_whitespace().enumerate() {
                        // let key = (token.to_owned(), token_offset as u32);
                        let key = (line.clone(), token_offset as u32);
                        match map.get(&key) {
                            None => {
                                // the is not in the map => it wasn't matched at all
                                html_buf +=
                                    &format!("<span class=\"token not-used\">{token}</span>\n")
                            }
                            Some(n) if *n == 0 => {
                                // the token is mapped, but with score 0 => it was matched only by GARBAGE rules
                                html_buf +=
                                    &format!("<span class=\"token garbage-only\">{token}</span>\n")
                            }
                            Some(_n) => {
                                // the token is mapped with some score n => it was matched n times by non-GARBAGE rule
                                html_buf += &format!("<span class=\"token used\">{token}</span>\n")
                            }
                        }
                    }
                    html_buf += "<br>\n"
                }
            }
        };
    }
    html_buf += "</body> </html>";
    return html_buf;
}

/// Render the detailed html with interactive tables
fn render_detail_html(
    cli: &Cli,
    parse_results: &[ParseResult],
    numbered_results: &[(usize, &ParseResult)],
) -> String {
    // output is segmented by text lines (source text for the parsing results)
    // if all results are from the same text, the output will have only one table
    // otherwise each unique source-text will have it's own table (text is first line of the table)
    let lines = parse_results
        .iter()
        .map(|parse_res| return &parse_res.text)
        .unique()
        .collect_vec();
    trace!("obtained {} unique text line(s)", &lines.len());
    let css_link = match cli.css {
        None => DEFAULT_CSS_FILE_NAME,
        Some(ref css) => match css.to_str() {
            Some(s) => s,
            None => {
                error!("provided css path isn't valid utf-8");
                std::process::exit(exitcode::CONFIG);
            }
        },
    };

    let mut html_buf = String::new();
    html_buf += "<!doctype html> <html> <head> <link rel=\"stylesheet\" href=\"";
    html_buf += css_link;
    html_buf += "\"> </head> <body>\n";
    html_buf += r#"
    <script>
      function toggleTable(button) {
        const table = button.closest("table");
        const tbody = table.querySelector("tbody");
        tbody.style.display =
          tbody.style.display === "none" || tbody.style.display === ""
            ? "table-row-group"
            : "none";
      }
      function toggleAllTables(action) {
        const tables = document.querySelectorAll("table tbody");

        tables.forEach((tbody) => {
          if (action === "expand") {
            tbody.style.display = "table-row-group"; // Show all tbody elements
          } else if (action === "collapse") {
            tbody.style.display = "none"; // Hide all tbody elements
          }
        });
      }
    </script>
"#;
    html_buf += "<p><span style=\"font-weight: bold\">timestamp:</span> ";
    html_buf += &chrono::Local::now().to_string();
    html_buf += "</p>\n";
    if cli.no_highlight {
        html_buf += "<p><span style=\"font-weight: bold\">highlighting:</span> disabled (using only raw .txt)</p>\n";
    } else {
        html_buf += "<p><span style=\"font-weight: bold\">highlighting:</span> enabled (using colored .html produced by Treesitter)</p>\n";
    }
    html_buf += &format!(
        "<p><span style=\"font-weight: bold\">rule filter:</span> {:?}</p>\n",
        cli.filters
    );
    html_buf += &format!(
        "<p><span style=\"font-weight: bold\">ignore GARBAGE:</span> {}</p>\n",
        cli.ignore_garbage
    );
    html_buf += &format!(
        "<details>\n<summary>{}</summary>{}</details><br>",
        "<span style=\"font-weight: bold\">full text:</span>",
        lines.iter().join("<br>")
    );
    // html_buf += &format!("<p><span style=\"font-weight: bold\">full text:</span> <span style=\"font-style: italic\"><br>{}</span></p>\n",
    //     lines.iter().join("<br>"));
    html_buf += r#"
    <button onclick="toggleAllTables('expand')">Expand all tables</button>
    <button onclick="toggleAllTables('collapse')">Collapse all tables</button>
"#;
    html_buf += "\n<hr />\n";

    // now process each line separately
    for line in lines {
        // mapping rule names to tokens and their usage
        // the double Vec is: Vector of tokens and inside is a vector of parsing result IDs where the match occurs
        let mut map: HashMap<String, Vec<Vec<u32>>> = HashMap::new();
        let line = line.trim();
        let line_tokens = line.split_whitespace().collect_vec();
        trace!("processing line: '{}'", line);
        let mut pieces = numbered_results
            .iter()
            // keep only the results that match the current line
            .filter(|(_res_idx, res)| return res.text == line)
            // get all rule nodes from the tree
            .map(|(result_idx, result)| {
                return (result_idx, result.tree.rule_nodes_dfpo());
            })
            // flatten the nodes
            .flat_map(|(idx, vector)| {
                return vector
                    .into_iter()
                    .map(move |(node, value)| return (idx, node, value));
            })
            // some nodes are duplicit, so remove them to reduce redundant operation in the next steps
            .unique()
            // lift the insides of a Node::Rule for easier access
            .map(|(result_idx, node, depth)| {
                return match node {
                    Node::Rule {
                        offset,
                        tokens_consumed,
                        rule_name,
                        expansion,
                    } => (
                        result_idx,
                        offset,
                        tokens_consumed,
                        rule_name,
                        expansion,
                        depth,
                    ),
                    _ => unreachable!(),
                };
            })
            .collect_vec();
        // keep only the ones that pass the filtering
        for filter in &cli.filters {
            pieces = pieces
                .into_iter()
                .filter(
                    |(_result_idx, _start, _shift, rule_name, _expansion, depth)| {
                        let (negated, matches) = match &filter {
                            cli::Filter::PublicRules { negated } => (negated, *depth == 0), // public rules have depth 0
                            cli::Filter::All { negated } => (negated, true),
                            cli::Filter::Regex { negated, regex } => {
                                (negated, regex.is_match(rule_name))
                            }
                            cli::Filter::MaxDepth {
                                negated,
                                depth: max_depth,
                            } => (negated, depth <= max_depth),
                        };
                        if *negated {
                            return !matches;
                        } else {
                            return matches;
                        }
                    },
                )
                .collect_vec();
        }
        pieces
            .into_iter()
            .filter(
                // optionally filter out $GARBAGE matches
                |(_result_idx, _start, _shift, rule_name, _expansion, _depth)| {
                    return !(cli.ignore_garbage && **rule_name == "GARBAGE");
                },
            )
            // now we can filter only the unique items
            .unique()
            // and fill in the map that corresponds to the tables
            .for_each(
                |(result_idx, start, shift, rule_name, _expansion, _depth)| {
                    let a = *start as usize;
                    let b = (start + shift) as usize;
                    let rule_range = a..b;
                    match map.get_mut(*rule_name) {
                        None => {
                            let new_value = line_tokens
                                .iter()
                                .enumerate()
                                .map(|(token_idx, _token)| {
                                    if rule_range.contains(&token_idx) {
                                        return vec![*result_idx as u32];
                                    } else {
                                        return vec![];
                                    }
                                })
                                .collect_vec();
                            map.insert(rule_name.to_string(), new_value);
                        }
                        Some(val) => {
                            line_tokens
                                .iter()
                                .enumerate()
                                .for_each(|(token_idx, _token)| {
                                    if rule_range.contains(&token_idx) {
                                        val[token_idx].push(*result_idx as u32);
                                    }
                                })
                        }
                    }
                },
            );

        let html_table = produce_html_table(cli, &line_tokens, &map);
        html_buf += &html_table; // add the table
        html_buf += "\n <br />\n"; // make space between tables

        // html_buf += "\n<hr />\n"; // make lines between the tables
    }
    html_buf += "</body></html>";
    return html_buf;
}
