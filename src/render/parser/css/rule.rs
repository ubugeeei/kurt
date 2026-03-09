use super::declarations;
use crate::render::{
    cssom::Rule,
    parser::{selectors, utils::whitespaces},
};
use combine::{error::ParseError, many, parser::char::char, Parser, Stream};

pub fn rules<Input>() -> impl Parser<Input, Output = Vec<Rule>>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (whitespaces(), many(rule().skip(whitespaces()))).map(|(_, rules)| rules)
}

fn rule<Input>() -> impl Parser<Input, Output = Rule>
where
    Input: Stream<Token = char>,
    Input::Error: ParseError<Input::Token, Input::Range, Input::Position>,
{
    (
        selectors().skip(whitespaces()),
        char('{').skip(whitespaces()),
        declarations().skip(whitespaces()),
        char('}'),
    )
        .map(|(selectors, _, declarations, _)| Rule {
            selectors,
            declarations,
        })
}

mod tests {
    #[allow(unused_imports)]
    use crate::render::cssom::{
        AttributeSelectorOp, CSSValue, Declaration, Selector, SimpleSelector,
    };

    #[allow(unused_imports)]
    use super::*;

    #[test]
    fn test_rule() {
        assert_eq!(
            rule().parse("test[foo=bar] {}"),
            Ok((
                Rule {
                    selectors: vec![Selector::new(vec![
                        SimpleSelector::TypeSelector {
                            tag_name: "test".to_string(),
                        },
                        SimpleSelector::AttributeSelector {
                            attribute: "foo".to_string(),
                            op: Some(AttributeSelectorOp::Eq),
                            value: Some("bar".to_string())
                        }
                    ])],
                    declarations: vec![]
                },
                ""
            ))
        );

        assert_eq!(
            rule().parse("test[foo=bar], testtest[piyo~=guoo] {}"),
            Ok((
                Rule {
                    selectors: vec![
                        Selector::new(vec![
                            SimpleSelector::TypeSelector {
                                tag_name: "test".to_string(),
                            },
                            SimpleSelector::AttributeSelector {
                                attribute: "foo".to_string(),
                                op: Some(AttributeSelectorOp::Eq),
                                value: Some("bar".to_string())
                            }
                        ]),
                        Selector::new(vec![
                            SimpleSelector::TypeSelector {
                                tag_name: "testtest".to_string(),
                            },
                            SimpleSelector::AttributeSelector {
                                attribute: "piyo".to_string(),
                                op: Some(AttributeSelectorOp::Contain),
                                value: Some("guoo".to_string())
                            }
                        ])
                    ],
                    declarations: vec![]
                },
                ""
            ))
        );

        assert_eq!(
            rule().parse("test[foo=bar] { aa: bb; cc: dd; }"),
            Ok((
                Rule {
                    selectors: vec![Selector::new(vec![
                        SimpleSelector::TypeSelector {
                            tag_name: "test".to_string(),
                        },
                        SimpleSelector::AttributeSelector {
                            attribute: "foo".to_string(),
                            op: Some(AttributeSelectorOp::Eq),
                            value: Some("bar".to_string())
                        }
                    ])],
                    declarations: vec![
                        Declaration {
                            name: "aa".to_string(),
                            value: CSSValue::Keyword("bb".to_string())
                        },
                        Declaration {
                            name: "cc".to_string(),
                            value: CSSValue::Keyword("dd".to_string()),
                        }
                    ]
                },
                ""
            ))
        );
    }
}
