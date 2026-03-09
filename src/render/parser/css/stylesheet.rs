use crate::render::cssom::Stylesheet;
use crate::render::parser::rules;
use combine::{error::StringStreamError, Parser};

pub fn parse_css(raw: String) -> Result<Stylesheet, StringStreamError> {
    let raw = strip_css_comments(&raw);
    if let Ok((rules, _)) = rules().parse(raw.as_str()) {
        return Ok(Stylesheet::new(rules));
    }

    let mut parsed_rules = Vec::new();
    for chunk in split_rule_chunks(&raw) {
        let selector = chunk.split('{').next().unwrap_or("").trim_start();
        if selector.starts_with('@') {
            continue;
        }

        if let Ok((mut rules, _)) = rules().parse(chunk.as_str()) {
            parsed_rules.append(&mut rules);
        }
    }

    Ok(Stylesheet::new(parsed_rules))
}

fn strip_css_comments(raw: &str) -> String {
    let mut stripped = String::with_capacity(raw.len());
    let mut index = 0;

    while index < raw.len() {
        let remaining = &raw[index..];
        if remaining.starts_with("/*") {
            if let Some(end) = remaining.find("*/") {
                index += end + 2;
            } else {
                break;
            }
            continue;
        }

        let ch = remaining.chars().next().unwrap();
        stripped.push(ch);
        index += ch.len_utf8();
    }

    stripped
}

fn split_rule_chunks(raw: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut depth = 0usize;
    let mut start = None;

    for (index, ch) in raw.char_indices() {
        if start.is_none() && !ch.is_whitespace() {
            start = Some(index);
        }

        match ch {
            '{' => depth += 1,
            '}' => {
                if depth == 0 {
                    start = None;
                    continue;
                }
                depth -= 1;
                if depth == 0 {
                    if let Some(start_index) = start.take() {
                        chunks.push(raw[start_index..=index].to_string());
                    }
                }
            }
            _ => {}
        }
    }

    chunks
}
