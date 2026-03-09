use crate::render::dom::element::AttrMap;
use combine::{
    attempt, between,
    error::ParseError,
    many, many1, optional,
    parser::char::{char, newline, space},
    satisfy, Parser, Stream,
};

/// `attributes` consumes `name1="value1" name2="value2" ... name="value"`
pub fn attributes<Input>() -> impl Parser<Input, Output = AttrMap>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many(attempt(
        attribute().skip(many::<String, _, _>(space().or(newline()))),
    ))
    .map(|attrs: Vec<(String, String)>| {
        let m: AttrMap = attrs.into_iter().collect();
        m
    })
}

/// `attribute` consumes `name="value"` and boolean attributes like `disabled`.
fn attribute<Input>() -> impl Parser<Input, Output = (String, String)>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        attribute_name(),
        optional((
            many::<String, _, _>(space().or(newline())),
            char('='),
            many::<String, _, _>(space().or(newline())),
            attribute_value(),
        )),
    )
        .map(|(name, value)| match value {
            Some((_, _, _, value)) => (name, value),
            None => (name, String::new()),
        })
}

fn attribute_name<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1::<String, _, _>(satisfy(is_attribute_name_char))
}

fn attribute_value<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    let double_quoted = between(
        char('"'),
        char('"'),
        many::<String, _, _>(satisfy(|c: char| c != '"')),
    );
    let single_quoted = between(
        char('\''),
        char('\''),
        many::<String, _, _>(satisfy(|c: char| c != '\'')),
    );
    let unquoted = many1::<String, _, _>(satisfy(|c: char| {
        !c.is_whitespace() && c != '>' && c != '/'
    }));

    combine::choice((double_quoted, single_quoted, unquoted))
        .map(|value| value.replace("&quot;", "\"").replace("&apos;", "'"))
}

fn is_attribute_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':')
}

#[cfg(test)]
mod tests {
    use combine::EasyParser;

    use super::*;
    // parsing tests of attributes
    #[test]
    fn test_parse_attribute() {
        assert_eq!(
            attribute().easy_parse("test=\"foobar\""),
            Ok((("test".to_string(), "foobar".to_string()), ""))
        );

        assert_eq!(
            attribute().easy_parse("test = \"foobar\""),
            Ok((("test".to_string(), "foobar".to_string()), ""))
        );

        assert_eq!(
            attribute().easy_parse("test = \"&quot;&quot;\""),
            Ok((("test".to_string(), "\"\"".to_string()), ""))
        );

        assert_eq!(
            attribute().easy_parse("data-id='foobar'"),
            Ok((("data-id".to_string(), "foobar".to_string()), ""))
        );

        assert_eq!(
            attribute().easy_parse("disabled"),
            Ok((("disabled".to_string(), "".to_string()), ""))
        );
    }

    #[test]
    fn test_parse_attributes() {
        let mut expected_map = AttrMap::new();
        expected_map.insert("test".to_string(), "foobar".to_string());
        assert_eq!(
            attributes().easy_parse("test=\"foobar\""),
            Ok((expected_map, ""))
        );

        assert_eq!(attributes().easy_parse(""), Ok((AttrMap::new(), "")))
    }
}
