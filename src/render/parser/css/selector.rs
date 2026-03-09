use crate::render::cssom::{
    AttributeSelectorOp, Combinator, CompoundSelector, Selector, SelectorSegment, SimpleSelector,
};
use crate::render::parser::utils::whitespaces;
use combine::{
    attempt, between, choice, many, many1, optional,
    parser::char::{char, string},
    satisfy, sep_by, ParseError, Parser, Stream,
};

pub fn selectors<Input>() -> impl Parser<Input, Output = Vec<Selector>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    sep_by(
        selector().skip(whitespaces()),
        char(',').skip(whitespaces()),
    )
}

fn selector<Input>() -> impl Parser<Input, Output = Selector>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        compound_selector(),
        many(attempt((combinator(), compound_selector()))),
    )
        .map(
            |(head, tail): (CompoundSelector, Vec<(Combinator, CompoundSelector)>)| {
                let mut segments = vec![SelectorSegment::new(None, head)];
                for (combinator, compound) in tail {
                    segments.push(SelectorSegment::new(Some(combinator), compound));
                }
                Selector::from_segments(segments)
            },
        )
        .skip(whitespaces())
}

fn combinator<Input>() -> impl Parser<Input, Output = Combinator>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    attempt(
        whitespaces()
            .with(char('>'))
            .skip(whitespaces())
            .map(|_| Combinator::Child),
    )
    .or(required_whitespace().map(|_| Combinator::Descendant))
}

fn compound_selector<Input>() -> impl Parser<Input, Output = CompoundSelector>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1(simple_selector()).map(CompoundSelector::new)
}

fn simple_selector<Input>() -> impl Parser<Input, Output = SimpleSelector>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    let universal_selector = char('*').map(|_| SimpleSelector::UniversalSelector);

    let class_selector = (char('.'), identifier())
        .map(|(_, class_name)| SimpleSelector::ClassSelector { class_name });

    let id_selector = (char('#'), identifier()).map(|(_, id)| SimpleSelector::IdSelector { id });

    let attribute_selector = between(
        char('[').skip(whitespaces()),
        char(']'),
        (
            identifier().skip(whitespaces()),
            optional((
                choice((attempt(string("~=")), string("="))).skip(whitespaces()),
                attribute_value(),
            )),
        ),
    )
    .map(|(attribute, opts)| match opts {
        Some((op, value)) => SimpleSelector::AttributeSelector {
            attribute,
            op: Some(match op {
                "~=" => AttributeSelectorOp::Contain,
                "=" => AttributeSelectorOp::Eq,
                _ => unreachable!(),
            }),
            value: Some(value),
        },
        None => SimpleSelector::AttributeSelector {
            attribute,
            op: None,
            value: None,
        },
    });

    let type_selector = identifier().map(|tag_name| SimpleSelector::TypeSelector { tag_name });

    choice((
        attempt(universal_selector),
        attempt(class_selector),
        attempt(id_selector),
        attempt(attribute_selector),
        type_selector,
    ))
}

fn attribute_value<Input>() -> impl Parser<Input, Output = String>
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
        identifier(),
    ))
}

fn identifier<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1::<String, _, _>(satisfy(is_identifier_char))
}

fn required_whitespace<Input>() -> impl Parser<Input, Output = String>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    many1::<String, _, _>(satisfy(|c: char| c.is_whitespace()))
}

fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selectors() {
        assert_eq!(
            selectors().parse("test[aa=bb], .feature#hero[data-kind~=dd] {"),
            Ok((
                vec![
                    Selector::new(vec![
                        SimpleSelector::TypeSelector {
                            tag_name: "test".to_string(),
                        },
                        SimpleSelector::AttributeSelector {
                            attribute: "aa".to_string(),
                            op: Some(AttributeSelectorOp::Eq),
                            value: Some("bb".to_string()),
                        },
                    ]),
                    Selector::new(vec![
                        SimpleSelector::ClassSelector {
                            class_name: "feature".to_string(),
                        },
                        SimpleSelector::IdSelector {
                            id: "hero".to_string(),
                        },
                        SimpleSelector::AttributeSelector {
                            attribute: "data-kind".to_string(),
                            op: Some(AttributeSelectorOp::Contain),
                            value: Some("dd".to_string()),
                        },
                    ]),
                ],
                "{"
            ))
        );
    }

    #[test]
    fn test_selector_with_combinators() {
        assert_eq!(
            selector().parse("nav > ul li.active {"),
            Ok((
                Selector::from_segments(vec![
                    SelectorSegment::new(
                        None,
                        CompoundSelector::new(vec![SimpleSelector::TypeSelector {
                            tag_name: "nav".to_string(),
                        }]),
                    ),
                    SelectorSegment::new(
                        Some(Combinator::Child),
                        CompoundSelector::new(vec![SimpleSelector::TypeSelector {
                            tag_name: "ul".to_string(),
                        }]),
                    ),
                    SelectorSegment::new(
                        Some(Combinator::Descendant),
                        CompoundSelector::new(vec![
                            SimpleSelector::TypeSelector {
                                tag_name: "li".to_string(),
                            },
                            SimpleSelector::ClassSelector {
                                class_name: "active".to_string(),
                            },
                        ]),
                    ),
                ]),
                "{"
            ))
        );
    }

    #[test]
    fn test_simple_selector() {
        assert_eq!(
            simple_selector().parse("* {"),
            Ok((SimpleSelector::UniversalSelector, " {"))
        );

        assert_eq!(
            compound_selector().parse("test.card#hero{"),
            Ok((
                CompoundSelector::new(vec![
                    SimpleSelector::TypeSelector {
                        tag_name: "test".to_string(),
                    },
                    SimpleSelector::ClassSelector {
                        class_name: "card".to_string(),
                    },
                    SimpleSelector::IdSelector {
                        id: "hero".to_string(),
                    },
                ]),
                "{"
            ))
        );

        assert_eq!(
            simple_selector().parse("[foo] "),
            Ok((
                SimpleSelector::AttributeSelector {
                    attribute: "foo".to_string(),
                    op: None,
                    value: None,
                },
                " "
            ))
        );

        assert_eq!(
            simple_selector().parse("[foo~=bar]{"),
            Ok((
                SimpleSelector::AttributeSelector {
                    attribute: "foo".to_string(),
                    op: Some(AttributeSelectorOp::Contain),
                    value: Some("bar".to_string())
                },
                "{"
            ))
        );
    }
}
