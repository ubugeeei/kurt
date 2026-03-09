use crate::render::{
    cssom::{CSSValue, Declaration, Specificity, Stylesheet},
    dom::{
        document::Document,
        node::{Node, NodeType},
    },
    parser::css::declarations::parse_inline_style,
};

use super::{PropertyMap, StyledDocument, StyledNode};

pub fn create_styled_document<'a>(
    document: &'a Document,
    stylesheet: &Stylesheet,
) -> StyledDocument<'a> {
    let document_element = create_styled_node(
        &document.document_element,
        stylesheet,
        &PropertyMap::new(),
        &[],
    );
    StyledDocument { document_element }
}

fn create_styled_node<'a>(
    node: &'a Box<Node>,
    stylesheet: &Stylesheet,
    inherited_properties: &PropertyMap,
    ancestors: &[&'a Node],
) -> StyledNode<'a> {
    let mut props = inherited_properties.clone();

    let mut matched_rules: Vec<(Specificity, usize, &crate::render::cssom::Rule)> = stylesheet
        .rules
        .iter()
        .enumerate()
        .filter_map(|(index, rule)| {
            rule.specificity_for(node.as_ref(), ancestors)
                .map(|specificity| (specificity, index, rule))
        })
        .collect();
    matched_rules.sort_by_key(|(specificity, index, _)| (*specificity, *index));

    for (_, _, matched_rule) in matched_rules {
        for declaration in &matched_rule.declarations {
            apply_declaration(&mut props, declaration);
        }
    }

    if let NodeType::Element(ref element) = node.node_type {
        if let Some(inline_style) = element.attributes.get("style") {
            if let Ok(declarations) = parse_inline_style(inline_style) {
                for declaration in declarations.iter() {
                    apply_declaration(&mut props, declaration);
                }
            }
        }
    }

    let mut child_ancestors = ancestors.to_vec();
    child_ancestors.push(node.as_ref());
    let children = create_styled_nodes(
        &node.children,
        stylesheet,
        &inherited_properties_for_children(&props),
        &child_ancestors,
    );

    StyledNode {
        node_type: &node.node_type,
        properties: props,
        children,
    }
}

fn create_styled_nodes<'a>(
    nodes: &'a Vec<Box<Node>>,
    stylesheet: &Stylesheet,
    inherited_properties: &PropertyMap,
    ancestors: &[&'a Node],
) -> Vec<StyledNode<'a>> {
    nodes
        .iter()
        .map(|node| create_styled_node(node, stylesheet, inherited_properties, ancestors))
        .collect()
}

fn apply_declaration(properties: &mut PropertyMap, declaration: &Declaration) {
    match declaration.name.as_str() {
        "margin" | "padding" => {
            for expanded_declaration in expand_box_shorthand(declaration) {
                properties.insert(expanded_declaration.name, expanded_declaration.value);
            }
        }
        "border" => {
            for expanded_declaration in expand_border_shorthand(declaration) {
                properties.insert(expanded_declaration.name, expanded_declaration.value);
            }
        }
        _ => {
            properties.insert(declaration.name.clone(), declaration.value.clone());
        }
    }
}

fn expand_box_shorthand(declaration: &Declaration) -> Vec<Declaration> {
    let values = match declaration.value.clone() {
        CSSValue::List(values) => values,
        value => vec![value],
    };

    let expanded = match values.as_slice() {
        [] => return vec![],
        [a] => vec![a.clone(), a.clone(), a.clone(), a.clone()],
        [a, b] => vec![a.clone(), b.clone(), a.clone(), b.clone()],
        [a, b, c] => vec![a.clone(), b.clone(), c.clone(), b.clone()],
        [a, b, c, d, ..] => vec![a.clone(), b.clone(), c.clone(), d.clone()],
    };

    let property_names = [
        format!("{}-top", declaration.name),
        format!("{}-right", declaration.name),
        format!("{}-bottom", declaration.name),
        format!("{}-left", declaration.name),
    ];

    property_names
        .iter()
        .cloned()
        .zip(expanded.into_iter())
        .map(|(name, value)| Declaration { name, value })
        .collect()
}

fn inherited_properties_for_children(properties: &PropertyMap) -> PropertyMap {
    const INHERITED_PROPERTIES: [&str; 7] = [
        "color",
        "font-family",
        "font-size",
        "font-style",
        "font-weight",
        "text-align",
        "white-space",
    ];

    INHERITED_PROPERTIES
        .iter()
        .filter_map(|name| {
            properties
                .get(*name)
                .cloned()
                .map(|value| (name.to_string(), value))
        })
        .collect()
}

fn expand_border_shorthand(declaration: &Declaration) -> Vec<Declaration> {
    let values = match declaration.value.clone() {
        CSSValue::List(values) => values,
        value => vec![value],
    };

    let mut declarations = Vec::new();
    for value in values {
        let name = match value {
            CSSValue::Length(_) | CSSValue::Number(_) => "border-width",
            CSSValue::Color(_) => "border-color",
            CSSValue::Keyword(ref keyword)
                if matches!(
                    keyword.as_str(),
                    "none"
                        | "hidden"
                        | "dotted"
                        | "dashed"
                        | "solid"
                        | "double"
                        | "groove"
                        | "ridge"
                        | "inset"
                        | "outset"
                ) =>
            {
                "border-style"
            }
            CSSValue::Keyword(_) => "border-color",
            CSSValue::String(_) | CSSValue::List(_) => continue,
        };

        declarations.push(Declaration {
            name: name.to_string(),
            value,
        });
    }

    declarations
}
