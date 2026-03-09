//! This module includes some implementations on HTML.

#![allow(dead_code)]

use super::{
    super::super::dom::{chardata::Text, element::Element, node::Node},
    tag::{close_tag, open_tag},
};
use crate::render::dom::{document::Document, element::AttrMap};

#[allow(unused_imports)]
use combine::{
    attempt, choice,
    error::ParseError,
    error::{StreamError, StringStreamError},
    many, many1, parser, satisfy, EasyParser, Parser, Stream,
};
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum HTMLParseError {
    #[error("failed to parse; {0}")]
    InvalidResourceError(StringStreamError),
}

pub fn parse_html(html_string: &str) -> Result<Document, HTMLParseError> {
    let normalized_html = preprocess_html(html_string);
    let _nodes = nodes()
        .parse(normalized_html.as_str())
        .map(|(nodes, _)| nodes)
        .map_err(HTMLParseError::InvalidResourceError);

    match _nodes {
        Ok(nodes) => {
            let document_element = if nodes.len() == 1 {
                nodes.into_iter().next().unwrap()
            } else {
                Element::new("html".to_string(), AttrMap::new(), nodes)
            };
            Ok(Document::new(
                "".to_string(),
                "".to_string(),
                document_element,
            ))
        }
        Err(e) => Err(e),
    }
}

// `nodes_` (and `nodes`) tries to parse input as Element or Text.
pub fn nodes_<Input>() -> impl Parser<Input, Output = Vec<Box<Node>>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    attempt(many(choice((attempt(element()), attempt(text())))))
}

fn text<Input>() -> impl Parser<Input, Output = Box<Node>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1(satisfy(|c: char| c != '<')).map(Text::new)
}

fn element<Input>() -> impl Parser<Input, Output = Box<Node>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    choice((attempt(void_element()), normal_element()))
}

fn void_element<Input>() -> impl Parser<Input, Output = Box<Node>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    open_tag().and_then(|(open_tag_name, attributes, self_closing)| {
        if self_closing || is_void_element(&open_tag_name) {
            Ok(Element::new(open_tag_name, attributes, vec![]))
        } else {
            Err(<Input::Error as combine::error::ParseError<
                char,
                Input::Range,
                Input::Position,
            >>::StreamError::message_static_message(
                "not a void element"
            ))
        }
    })
}

fn normal_element<Input>() -> impl Parser<Input, Output = Box<Node>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (open_tag(), nodes(), close_tag()).and_then(
        |((open_tag_name, attributes, self_closing), children, close_tag_name)| {
            if self_closing || is_void_element(&open_tag_name) {
                Err(<Input::Error as combine::error::ParseError<
                    char,
                    Input::Range,
                    Input::Position,
                >>::StreamError::message_static_message(
                    "void element does not need a close tag",
                ))
            } else if open_tag_name == close_tag_name {
                Ok(Element::new(open_tag_name, attributes, children))
            } else {
                Err(<Input::Error as combine::error::ParseError<
                    char,
                    Input::Range,
                    Input::Position,
                >>::StreamError::message_static_message(
                    "tag name of open tag and close tag mismatched",
                ))
            }
        },
    )
}

fn is_void_element(tag_name: &str) -> bool {
    matches!(
        tag_name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn preprocess_html(html: &str) -> String {
    let mut normalized = String::with_capacity(html.len());
    let mut index = 0;

    while index < html.len() {
        let remaining = &html[index..];
        if remaining.starts_with("<!--") {
            if let Some(end) = remaining.find("-->") {
                index += end + 3;
            } else {
                break;
            }
            continue;
        }
        if remaining.starts_with("<!") {
            if let Some(end) = remaining.find('>') {
                index += end + 1;
            } else {
                break;
            }
            continue;
        }

        let ch = remaining.chars().next().unwrap();
        normalized.push(ch);
        index += ch.len_utf8();
    }

    normalized
}

parser! {
    fn nodes[Input]()(Input) -> Vec<Box<Node>>
    where [Input: Stream<Token = char>]
    {
        nodes_()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_element() {
        assert_eq!(
            element().easy_parse("<p></p>"),
            Ok((Element::new("p".to_string(), AttrMap::new(), vec![]), ""))
        );

        assert_eq!(
            element().easy_parse("<p>Hello World</p>"),
            Ok((
                Element::new(
                    "p".to_string(),
                    AttrMap::new(),
                    vec![Text::new("Hello World".to_string())]
                ),
                ""
            ))
        );

        assert_eq!(
            element().easy_parse("<img src=\"sample.png\">"),
            Ok((
                Element::new(
                    "img".to_string(),
                    [("src".to_string(), "sample.png".to_string())]
                        .iter()
                        .cloned()
                        .collect(),
                    vec![]
                ),
                ""
            ))
        );

        assert!(element().easy_parse("<p>Hello World</div>").is_err());
    }

    #[test]
    fn test_parse_text() {
        {
            assert_eq!(
                text().easy_parse("Hello World"),
                Ok((Text::new("Hello World".to_string()), ""))
            );
        }
        {
            assert_eq!(
                text().easy_parse("Hello World<"),
                Ok((Text::new("Hello World".to_string()), "<"))
            );
        }
    }

    #[test]
    fn test_preprocess_html() {
        let normalized = preprocess_html(
            "<!DOCTYPE html><!-- comment --><html><body><p>Hello</p></body></html>",
        );
        assert_eq!(normalized, "<html><body><p>Hello</p></body></html>");
    }
}
