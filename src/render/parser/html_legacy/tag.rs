use super::attr::attributes;
use crate::render::dom::element::AttrMap;
use combine::{
    between,
    error::ParseError,
    many, many1, optional,
    parser::char::{char, newline, space},
    satisfy, Parser, Stream,
};

pub fn open_tag<Input>() -> impl Parser<Input, Output = (String, AttrMap, bool)>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    let open_tag_name = many1::<String, _, _>(satisfy(is_tag_name_char));
    let open_tag_content = (
        open_tag_name,
        many::<String, _, _>(space().or(newline())),
        attributes().skip(many::<String, _, _>(space().or(newline()))),
        optional(char('/').skip(many::<String, _, _>(space().or(newline())))),
    )
        .map(|v: (String, _, AttrMap, Option<char>)| (v.0, v.2, v.3.is_some()));
    between(char('<'), char('>'), open_tag_content)
}

pub fn close_tag<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    let close_tag_name = many1::<String, _, _>(satisfy(is_tag_name_char));
    let close_tag_content = (
        char('/'),
        many::<String, _, _>(space().or(newline())),
        close_tag_name,
        many::<String, _, _>(space().or(newline())),
    )
        .map(|v| v.2);
    between(char('<'), char('>'), close_tag_content)
}

fn is_tag_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':')
}

#[cfg(test)]
mod tests {
    use combine::EasyParser;

    use super::*;

    #[test]
    fn test_parse_open_tag() {
        {
            assert_eq!(
                open_tag().easy_parse("<p>aaaa"),
                Ok((("p".to_string(), AttrMap::new(), false), "aaaa"))
            );
        }
        {
            let mut attributes = AttrMap::new();
            attributes.insert("id".to_string(), "test".to_string());
            assert_eq!(
                open_tag().easy_parse("<p id=\"test\">"),
                Ok((("p".to_string(), attributes, false), ""))
            )
        }

        {
            let result = open_tag().easy_parse("<p id=\"test\" class=\"sample\">");
            let mut attributes = AttrMap::new();
            attributes.insert("id".to_string(), "test".to_string());
            attributes.insert("class".to_string(), "sample".to_string());
            assert_eq!(result, Ok((("p".to_string(), attributes, false), "")));
        }

        {
            let result = open_tag().easy_parse("<meta charset=\"utf-8\" />");
            let mut attributes = AttrMap::new();
            attributes.insert("charset".to_string(), "utf-8".to_string());
            assert_eq!(result, Ok((("meta".to_string(), attributes, true), "")));
        }

        {
            assert!(open_tag().easy_parse("<p id=>").is_err());
        }
    }

    #[test]
    fn test_parse_close_tag() {
        let result = close_tag().easy_parse("</p>");
        assert_eq!(result, Ok(("p".to_string(), "")))
    }
}
