//! Travessia de descendentes do bloco para as regras que olham além do elemento.

use crate::ast::{Block, Element, IfNode, Item, Otherwise};

/// Todos os elementos descendentes, atravessando `@if`/`for` e corpos aninhados.
pub(crate) fn descendants(element: &Element) -> impl Iterator<Item = &Element> {
    element.body.iter().flat_map(|body| block_elements(body))
}

fn block_elements(block: &Block) -> Vec<&Element> {
    let mut found = Vec::new();
    collect(block, &mut found);
    found
}

fn collect<'a>(block: &'a Block, found: &mut Vec<&'a Element>) {
    for item in &block.items {
        match item {
            Item::Element(element) => {
                found.push(element);
                if let Some(body) = &element.body {
                    collect(body, found);
                }
            }
            Item::If(node) => {
                collect(&node.then, found);
                if let Some(Otherwise::Block(block)) = &node.otherwise {
                    collect(block, found);
                }
                if let Some(Otherwise::If(inner)) = &node.otherwise {
                    collect_if(inner, found);
                }
            }
            Item::For(node) => collect(&node.body, found),
            Item::Primitive(primitive) => collect(&primitive.children, found),
            Item::Message(_) | Item::Child(_) => {}
        }
    }
}

fn collect_if<'a>(node: &'a IfNode, found: &mut Vec<&'a Element>) {
    collect(&node.then, found);
    match &node.otherwise {
        Some(Otherwise::Block(block)) => collect(block, found),
        Some(Otherwise::If(inner)) => collect_if(inner, found),
        None => {}
    }
}

pub(super) fn descendant_named<'a>(element: &'a Element, name: &str) -> Vec<&'a Element> {
    descendants(element)
        .filter(|child| child.name == name)
        .collect()
}

/// Há texto/interpolação em qualquer profundidade (o nome acessível visível).
pub(super) fn has_visible_text(element: &Element) -> bool {
    let Some(body) = &element.body else {
        return false;
    };
    block_has_text(body)
}

fn block_has_text(block: &Block) -> bool {
    block.items.iter().any(|item| match item {
        Item::Primitive(primitive) => block_has_text(&primitive.children),
        Item::Message(_) | Item::Child(_) => true,
        Item::Element(element) => element.body.as_ref().is_some_and(block_has_text),
        Item::If(node) => {
            block_has_text(&node.then) || node.otherwise.as_ref().is_some_and(block_has_text_if)
        }
        Item::For(node) => block_has_text(&node.body),
    })
}

fn block_has_text_if(node: &Otherwise) -> bool {
    match node {
        Otherwise::Block(block) => block_has_text(block),
        Otherwise::If(inner) => {
            block_has_text(&inner.then) || inner.otherwise.as_ref().is_some_and(block_has_text_if)
        }
    }
}
