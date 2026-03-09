use crate::render::cssom::{CSSValue, Declaration, Unit};
use crate::render::parser::utils::whitespaces;
use combine::error::StringStreamError;
use combine::{
    attempt, between, choice, many, many1, optional,
    parser::char::{char, digit, string},
    satisfy, sep_by1, sep_end_by, ParseError, Parser, Stream,
};

pub fn declarations<Input>() -> impl Parser<Input, Output = Vec<Declaration>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    sep_end_by(
        declaration().skip(whitespaces()),
        char(';').skip(whitespaces()),
    )
}

pub fn parse_inline_style(raw: &str) -> Result<Vec<Declaration>, StringStreamError> {
    declarations()
        .parse(raw)
        .map(|(declarations, _)| declarations)
}

fn declaration<Input>() -> impl Parser<Input, Output = Declaration>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        css_identifier().skip(whitespaces()),
        char(':').skip(whitespaces()),
        css_value(),
    )
        .map(|(k, _, v)| Declaration { name: k, value: v })
}

fn css_value<Input>() -> impl Parser<Input, Output = CSSValue>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    sep_by1(css_atom(), required_whitespace()).map(|values: Vec<CSSValue>| match values.len() {
        0 => unreachable!(),
        1 => values.into_iter().next().unwrap(),
        _ => CSSValue::List(values),
    })
}

fn css_atom<Input>() -> impl Parser<Input, Output = CSSValue>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    choice((
        attempt(color_function()),
        attempt(hex_color()),
        attempt(length_or_number()),
        attempt(quoted_string().map(CSSValue::String)),
        css_identifier().map(CSSValue::Keyword),
    ))
}

fn color_function<Input>() -> impl Parser<Input, Output = CSSValue>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        css_identifier(),
        between(
            char('('),
            char(')'),
            many::<String, _, _>(satisfy(|c| c != ')')),
        ),
    )
        .map(|(name, body)| {
            let value = format!("{}({})", name, body.trim());
            match name.as_str() {
                "rgb" | "rgba" | "hsl" | "hsla" => CSSValue::Color(value),
                _ => CSSValue::Keyword(value),
            }
        })
}

fn hex_color<Input>() -> impl Parser<Input, Output = CSSValue>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        char('#'),
        many1::<String, _, _>(satisfy(|c: char| c.is_ascii_hexdigit())),
    )
        .map(|(_, value)| CSSValue::Color(format!("#{}", value)))
}

fn length_or_number<Input>() -> impl Parser<Input, Output = CSSValue>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (number_value(), optional(unit())).map(|(value, unit)| match unit {
        Some(unit) => CSSValue::Length((value, unit)),
        None => CSSValue::Number(value),
    })
}

fn number_value<Input>() -> impl Parser<Input, Output = f32>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        optional(char('-')),
        many1::<String, _, _>(digit()),
        optional((char('.'), many1::<String, _, _>(digit()))),
    )
        .map(|(sign, integer, fraction)| {
            let mut raw = String::new();
            if sign.is_some() {
                raw.push('-');
            }
            raw.push_str(&integer);
            if let Some((dot, fraction)) = fraction {
                raw.push(dot);
                raw.push_str(&fraction);
            }
            raw.parse::<f32>().unwrap()
        })
}

fn unit<Input>() -> impl Parser<Input, Output = Unit>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    choice((
        attempt(string("rem").map(|_| Unit::Rem)),
        attempt(string("em").map(|_| Unit::Em)),
        attempt(string("px").map(|_| Unit::Px)),
        string("%").map(|_| Unit::Percent),
    ))
}

fn quoted_string<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    choice((
        between(
            char('"'),
            char('"'),
            many::<String, _, _>(satisfy(|c: char| c != '"')),
        ),
        between(
            char('\''),
            char('\''),
            many::<String, _, _>(satisfy(|c: char| c != '\'')),
        ),
    ))
}

fn css_identifier<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1::<String, _, _>(satisfy(is_css_identifier_char))
}

fn required_whitespace<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1::<String, _, _>(satisfy(|c: char| c.is_whitespace()))
}

fn is_css_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_css_value() {
        assert_eq!(
            css_value().parse("white"),
            Ok((CSSValue::Keyword("white".to_string()), ""))
        );
        assert_eq!(
            css_value().parse("100rem"),
            Ok((CSSValue::Length((100.0f32, Unit::Rem)), ""))
        );
        assert_eq!(
            css_value().parse("1.5em"),
            Ok((CSSValue::Length((1.5f32, Unit::Em)), ""))
        );
        assert_eq!(
            css_value().parse("100%"),
            Ok((CSSValue::Length((100.0f32, Unit::Percent)), ""))
        );
        assert_eq!(
            css_value().parse("#ff00aa"),
            Ok((CSSValue::Color("#ff00aa".to_string()), ""))
        );
        assert_eq!(
            css_value().parse("rgb(10, 20, 30)"),
            Ok((CSSValue::Color("rgb(10, 20, 30)".to_string()), ""))
        );
        assert_eq!(
            css_value().parse("1rem 2rem 3rem 4rem"),
            Ok((
                CSSValue::List(vec![
                    CSSValue::Length((1.0f32, Unit::Rem)),
                    CSSValue::Length((2.0f32, Unit::Rem)),
                    CSSValue::Length((3.0f32, Unit::Rem)),
                    CSSValue::Length((4.0f32, Unit::Rem)),
                ]),
                ""
            ))
        );
    }

    #[test]
    fn test_declaration() {
        assert_eq!(
            declaration().parse("width: 100px;"),
            Ok((
                Declaration {
                    name: "width".to_string(),
                    value: CSSValue::Length((100.0f32, Unit::Px))
                },
                ";"
            ))
        );
    }

    #[test]
    fn test_declarations() {
        assert_eq!(
            declarations().parse("foo: bar; piyo: piyopiyo;"),
            Ok((
                vec![
                    Declaration {
                        name: "foo".to_string(),
                        value: CSSValue::Keyword("bar".to_string())
                    },
                    Declaration {
                        name: "piyo".to_string(),
                        value: CSSValue::Keyword("piyopiyo".to_string())
                    }
                ],
                ""
            ))
        );

        assert_eq!(
            declarations().parse("width: 1024px; font-size: 12px;"),
            Ok((
                vec![
                    Declaration {
                        name: "width".to_string(),
                        value: CSSValue::Length((1024.0f32, Unit::Px))
                    },
                    Declaration {
                        name: "font-size".to_string(),
                        value: CSSValue::Length((12.0f32, Unit::Px))
                    }
                ],
                ""
            ))
        );
    }

    #[test]
    fn test_parse_inline_style() {
        assert_eq!(
            parse_inline_style("color: #fff; margin: 0 8px;"),
            Ok(vec![
                Declaration {
                    name: "color".to_string(),
                    value: CSSValue::Color("#fff".to_string()),
                },
                Declaration {
                    name: "margin".to_string(),
                    value: CSSValue::List(vec![
                        CSSValue::Number(0.0f32),
                        CSSValue::Length((8.0f32, Unit::Px)),
                    ]),
                },
            ])
        );
    }
}
