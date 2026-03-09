use crate::render::dom::node::{Node, NodeType};

#[derive(Debug, PartialEq)]
pub struct Stylesheet {
    pub rules: Vec<Rule>,
}
impl Stylesheet {
    pub fn new(rules: Vec<Rule>) -> Self {
        Stylesheet { rules }
    }
}

#[derive(Debug, PartialEq)]
pub struct Rule {
    pub selectors: Vec<Selector>, // a comma-separated list of selectors
    pub declarations: Vec<Declaration>,
}
impl Rule {
    pub fn specificity_for(&self, node: &Node, ancestors: &[&Node]) -> Option<Specificity> {
        self.selectors
            .iter()
            .filter(|selector| selector.matches(node, ancestors))
            .map(|selector| selector.specificity())
            .max()
    }
}

#[derive(Debug, PartialEq)]
pub struct Selector {
    pub segments: Vec<SelectorSegment>,
}
impl Selector {
    pub fn new(simple_selectors: Vec<SimpleSelector>) -> Self {
        Selector {
            segments: vec![SelectorSegment::new(
                None,
                CompoundSelector::new(simple_selectors),
            )],
        }
    }

    pub fn from_segments(segments: Vec<SelectorSegment>) -> Self {
        Selector { segments }
    }

    pub fn matches(&self, node: &Node, ancestors: &[&Node]) -> bool {
        let current_segment = match self.segments.last() {
            Some(segment) => segment,
            None => return false,
        };
        if !current_segment.compound.matches(node) {
            return false;
        }

        let mut ancestor_limit = ancestors.len();
        for index in (1..self.segments.len()).rev() {
            let current_segment = &self.segments[index];
            let target_segment = &self.segments[index - 1];

            match current_segment.combinator {
                Some(Combinator::Child) => {
                    let parent_index = match ancestor_limit.checked_sub(1) {
                        Some(parent_index) => parent_index,
                        None => return false,
                    };
                    if !target_segment.compound.matches(ancestors[parent_index]) {
                        return false;
                    }
                    ancestor_limit = parent_index;
                }
                Some(Combinator::Descendant) => {
                    let matched_index = ancestors[..ancestor_limit]
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, ancestor)| target_segment.compound.matches(ancestor))
                        .map(|(index, _)| index);
                    match matched_index {
                        Some(matched_index) => ancestor_limit = matched_index,
                        None => return false,
                    }
                }
                None => return false,
            }
        }

        true
    }

    pub fn specificity(&self) -> Specificity {
        self.segments
            .iter()
            .fold(Specificity::default(), |acc, segment| {
                acc + segment.compound.specificity()
            })
    }
}

#[derive(Debug, PartialEq)]
pub struct SelectorSegment {
    pub combinator: Option<Combinator>,
    pub compound: CompoundSelector,
}
impl SelectorSegment {
    pub fn new(combinator: Option<Combinator>, compound: CompoundSelector) -> Self {
        SelectorSegment {
            combinator,
            compound,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct CompoundSelector {
    pub simple_selectors: Vec<SimpleSelector>,
}
impl CompoundSelector {
    pub fn new(simple_selectors: Vec<SimpleSelector>) -> Self {
        CompoundSelector { simple_selectors }
    }

    pub fn matches(&self, node: &Node) -> bool {
        self.simple_selectors
            .iter()
            .all(|selector| selector.matches(node))
    }

    pub fn specificity(&self) -> Specificity {
        self.simple_selectors
            .iter()
            .fold(Specificity::default(), |acc, selector| {
                acc + selector.specificity()
            })
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Combinator {
    Descendant,
    Child,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Specificity {
    pub ids: usize,
    pub classes_and_attributes: usize,
    pub types: usize,
}

impl std::ops::Add for Specificity {
    type Output = Specificity;

    fn add(self, rhs: Self) -> Self::Output {
        Specificity {
            ids: self.ids + rhs.ids,
            classes_and_attributes: self.classes_and_attributes + rhs.classes_and_attributes,
            types: self.types + rhs.types,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SimpleSelector {
    UniversalSelector,
    TypeSelector {
        tag_name: String,
    },
    AttributeSelector {
        attribute: String,
        op: Option<AttributeSelectorOp>,
        value: Option<String>,
    },
    ClassSelector {
        class_name: String,
    },
    IdSelector {
        id: String,
    },
}
impl SimpleSelector {
    pub fn matches(&self, node: &Node) -> bool {
        match self {
            SimpleSelector::UniversalSelector => true,

            SimpleSelector::TypeSelector { tag_name } => match node.node_type {
                NodeType::Element(ref element) => element.tag_name.as_str() == tag_name,
                _ => false,
            },

            SimpleSelector::AttributeSelector {
                op,
                attribute,
                value,
            } => match node.node_type {
                NodeType::Element(ref element) => {
                    let attribute_value = match element.attributes.get(attribute) {
                        Some(attribute_value) => attribute_value,
                        None => return false,
                    };

                    match (op, value.as_deref()) {
                        (None, None) => true,
                        (Some(AttributeSelectorOp::Eq), Some(expected)) => {
                            attribute_value == expected
                        }
                        (Some(AttributeSelectorOp::Contain), Some(expected)) => attribute_value
                            .split_ascii_whitespace()
                            .any(|token| token == expected),
                        _ => false,
                    }
                }

                _ => false,
            },

            SimpleSelector::ClassSelector { class_name } => match node.node_type {
                NodeType::Element(ref element) => element
                    .attributes
                    .get("class")
                    .map(|classes| {
                        classes
                            .split_ascii_whitespace()
                            .any(|class| class == class_name)
                    })
                    .unwrap_or(false),
                _ => false,
            },

            SimpleSelector::IdSelector { id } => match node.node_type {
                NodeType::Element(ref element) => element.attributes.get("id") == Some(id),
                _ => false,
            },
        }
    }

    pub fn specificity(&self) -> Specificity {
        match self {
            SimpleSelector::UniversalSelector => Specificity::default(),
            SimpleSelector::TypeSelector { .. } => Specificity {
                types: 1,
                ..Specificity::default()
            },
            SimpleSelector::AttributeSelector { .. } | SimpleSelector::ClassSelector { .. } => {
                Specificity {
                    classes_and_attributes: 1,
                    ..Specificity::default()
                }
            }
            SimpleSelector::IdSelector { .. } => Specificity {
                ids: 1,
                ..Specificity::default()
            },
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum AttributeSelectorOp {
    Eq,      // =
    Contain, // ~=
}

#[derive(Debug, PartialEq)]
pub struct Declaration {
    pub name: String,
    pub value: CSSValue,
    // TODO (enhancement): add a field for `!important`
}

#[derive(Debug, PartialEq, Clone)]
pub enum CSSValue {
    Keyword(String),
    Color(String),
    Length((f32, Unit)),
    Number(f32),
    String(String),
    List(Vec<CSSValue>),
}
#[derive(Debug, PartialEq, Clone)]
pub enum Unit {
    Rem,
    Em,
    Px,
    Percent,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::dom::{element::Element, node::Node};

    #[test]
    fn test_universal_selector_behaviour() {
        let element = &Element::new(
            "p".to_string(),
            [
                ("id".to_string(), "test".to_string()),
                ("class".to_string(), "testclass".to_string()),
            ]
            .iter()
            .cloned()
            .collect(),
            vec![],
        );
        assert!(SimpleSelector::UniversalSelector.matches(element));
    }

    #[test]
    fn test_selector_matches_descendant_and_child() {
        let nav = Element::new("nav".to_string(), Default::default(), vec![]);
        let ul = Element::new("ul".to_string(), Default::default(), vec![]);
        let li = Element::new(
            "li".to_string(),
            [("class".to_string(), "active".to_string())]
                .iter()
                .cloned()
                .collect(),
            vec![],
        );
        let selector = Selector::from_segments(vec![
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
        ]);

        let ancestors: Vec<&Node> = vec![nav.as_ref(), ul.as_ref()];
        assert!(selector.matches(li.as_ref(), &ancestors));
    }
}
