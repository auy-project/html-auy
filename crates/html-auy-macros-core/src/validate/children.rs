//! Validação de filhos: texto solto, obrigatórios e ordem.

use super::Ctx;
use crate::ast::{Block, Element, IfNode, Item, Otherwise};
use crate::diagnostic::Diag;
use crate::table;

pub(super) fn check_children(element: &Element, spec: &'static table::Element, ctx: &mut Ctx) {
    let Some(body) = &element.body else {
        if !spec.void {
            ctx.error(
                Diag::new(
                    element.span,
                    format!("`{}` exige corpo: `{} {{ … }}`", spec.name, spec.name),
                )
                .rule(format!("spec:element.{}", spec.name)),
            );
        }
        return;
    };

    if spec.void {
        ctx.error(
            Diag::new(element.span, format!("`{}` não aceita filhos", spec.name))
                .rule(format!("spec:element.{}", spec.name))
                .hint("termine o elemento com `;`"),
        );
        return;
    }

    let accepts_text = spec
        .children
        .iter()
        .any(|entry| matches!(*entry, "text" | "phrasing" | "flow" | "json"));

    let mut children: Vec<&Element> = Vec::new();
    block_elements(body, &mut children);
    let present: Vec<&'static table::Element> = children
        .iter()
        .filter_map(|child| table::element(&child.name))
        .collect();

    let mut text_reported = false;
    for item in &body.items {
        match item {
            Item::Message(_) | Item::Child(_) | Item::Primitive(_)
                if !accepts_text && !text_reported =>
            {
                text_reported = true;
                ctx.error(
                    Diag::new(
                        element.span,
                        format!("texto solto em `{}` não é permitido", spec.name),
                    )
                    .rule(format!("spec:element.{}", spec.name))
                    .hint("o texto vai em `caption`, `th` ou `td`"),
                );
            }
            _ => {}
        }
    }

    for required in spec.required_children {
        if !present
            .iter()
            .any(|child| child.name == *required || child.categories.contains(required))
        {
            let hint = if spec.first_child == *required {
                format!("adicione `{required} {{ … }}` como primeiro filho")
            } else if table::element(required).is_some() {
                format!("adicione `{required} {{ … }}`")
            } else {
                format!("adicione um filho da categoria `{required}`")
            };
            ctx.error(
                Diag::new(element.span, format!("`{}` exige `{required}`", spec.name))
                    .rule(format!("spec:element.{}", spec.name))
                    .hint(hint),
            );
        }
    }

    if !spec.first_child.is_empty()
        && let Some(index) = present
            .iter()
            .position(|child| child.name == spec.first_child)
        && index > 0
    {
        ctx.error(
            Diag::new(
                element.span,
                format!(
                    "`{}` precisa ser o primeiro filho de `{}`",
                    spec.first_child, spec.name
                ),
            )
            .rule(format!("spec:element.{}", spec.name))
            .hint(format!("mova `{}` para o início", spec.first_child)),
        );
    }
}

/// Elementos do nível 0 atravessando `@if`/`@for` (a mesma ordem em que o codegen os emite).
fn block_elements<'a>(block: &'a Block, out: &mut Vec<&'a Element>) {
    for item in &block.items {
        match item {
            Item::Element(element) => out.push(element),
            Item::If(node) => block_elements_if(node, out),
            Item::For(node) => block_elements(&node.body, out),
            Item::Primitive(primitive) => block_elements(&primitive.children, out),
            Item::Message(_) | Item::Child(_) => {}
        }
    }
}

fn block_elements_if<'a>(node: &'a IfNode, out: &mut Vec<&'a Element>) {
    block_elements(&node.then, out);
    match &node.otherwise {
        Some(Otherwise::Block(inner)) => block_elements(inner, out),
        Some(Otherwise::If(inner)) => block_elements_if(inner, out),
        None => {}
    }
}
