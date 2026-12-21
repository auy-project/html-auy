//! Regras de relação entre pai e filho, conteúdo proibido e atributos obrigatórios.

use super::Ctx;
use crate::ast::{Block, Element, IfNode, Item, Otherwise};
use crate::diagnostic::Diag;
use crate::table;

/// Categorias que são conteúdo de fluxo: um pai com `children = ["flow"]` as aceita todas
/// (os elementos declaram só a categoria mais específica; `phrasing` e `media` também são fluxo).
const FLOW_ABSORBS: [&str; 5] = ["sectioning", "heading", "form", "phrasing", "interactive"];

pub(super) fn check_parent(
    element: &Element,
    spec: &'static table::Element,
    ancestors: &[&'static table::Element],
    ctx: &mut Ctx,
) {
    let Some(parent) = ancestors.last().copied() else {
        if spec.name == "img" {
            ctx.error(
                Diag::new(element.span, "`<img>` só é permitido dentro de `<picture>`")
                    .rule("conteúdo-modelo (spec:element.img)")
                    .hint("envolva a imagem em `picture { source …; img …; }`"),
            );
        }
        return;
    };
    // Nome de elemento em `forbidden_children` é sempre direto (`ul > ul` é inválido, mas
    // `ul > li > ul` não é). Categoria é recursiva e fica em `check_forbidden_descendants`.
    let forbidden = parent
        .forbidden_children
        .iter()
        .any(|entry| table::element(entry).is_some() && *entry == spec.name);

    // `<a>` é transparente: herda o content model do ancestral não transparente mais próximo.
    let container = ancestors
        .iter()
        .rev()
        .copied()
        .find(|ancestor| !ancestor.transparent);
    let allowed = container.map_or_else(
        || {
            spec.categories
                .iter()
                .any(|category| *category == "flow" || FLOW_ABSORBS.contains(category))
        },
        |container| child_allowed(container, spec),
    );
    if !forbidden && allowed {
        return;
    }

    let (message, hint, rule) = if spec.name == "img" && parent.name != "picture" {
        (
            format!("`<img>` não é permitido dentro de `<{}>`", parent.tag),
            String::from("envolva a imagem em `picture { source …; img …; }`"),
            String::from("conteúdo-modelo (spec:element.img)"),
        )
    } else if forbidden {
        (
            format!(
                "`<{}>` não é permitido dentro de `<{}>`",
                spec.tag, parent.tag
            ),
            format!(
                "use `<span>` (phrasing) ou mova o `<{}>` para fora do `<{}>`",
                spec.tag, parent.tag
            ),
            format!("conteúdo-modelo (spec:element.{})", parent.name),
        )
    } else if parent.transparent {
        let inherited = container.map_or("raiz", |container| container.tag);
        (
            format!(
                "`<{}>` não é permitido aqui: `<{}>` herda o conteúdo de `<{inherited}>`",
                spec.tag, parent.tag
            ),
            format!("use um filho que caiba em `<{inherited}>`"),
            format!("conteúdo-modelo (spec:element.{})", parent.name),
        )
    } else {
        let hint = if parent.children.contains(&"phrasing") {
            format!(
                "use `<span>` (phrasing) ou mova o `<{}>` para fora do `<{}>`",
                spec.tag, parent.tag
            )
        } else {
            format!(
                "filhos permitidos em `<{}>`: {}",
                parent.tag,
                child_list(parent)
            )
        };
        (
            format!(
                "`<{}>` não é permitido dentro de `<{}>`",
                spec.tag, parent.tag
            ),
            hint,
            format!("conteúdo-modelo (spec:element.{})", parent.name),
        )
    };
    ctx.error(Diag::new(element.span, message).rule(rule).hint(hint));
}

/// Categorias proibidas valem em qualquer profundidade (`<a><div><button>` não é um link válido).
pub(super) fn check_forbidden_descendants(
    element: &Element,
    spec: &'static table::Element,
    ctx: &mut Ctx,
) {
    let Some(body) = &element.body else {
        return;
    };
    let mut found: Vec<&Element> = Vec::new();
    collect_descendants(body, &mut found);
    for entry in spec.forbidden_children {
        if table::element(entry).is_some() {
            continue;
        }
        for descendant in found.iter().copied() {
            let Some(descendant_spec) = table::element(&descendant.name) else {
                continue;
            };
            if descendant_spec.categories.contains(entry) {
                ctx.error(
                    Diag::new(
                        descendant.span,
                        format!(
                            "`<{}>` não pode estar dentro de `<{}>`",
                            descendant.name, spec.tag
                        ),
                    )
                    .rule(format!("conteúdo-modelo (spec:element.{})", spec.name))
                    .hint(format!(
                        "remova o `<{}>` de dentro do `<{}>`",
                        descendant.name, spec.tag
                    )),
                );
            }
        }
    }
}

fn collect_descendants<'a>(body: &'a Block, found: &mut Vec<&'a Element>) {
    for item in &body.items {
        match item {
            Item::Element(element) => {
                found.push(element);
                if let Some(body) = &element.body {
                    collect_descendants(body, found);
                }
            }
            Item::If(node) => {
                collect_descendants(&node.then, found);
                match &node.otherwise {
                    Some(Otherwise::Block(block)) => collect_descendants(block, found),
                    Some(Otherwise::If(inner)) => collect_descendants_if(inner, found),
                    None => {}
                }
            }
            Item::For(node) => collect_descendants(&node.body, found),
            Item::Primitive(primitive) => collect_descendants(&primitive.children, found),
            Item::Message(_) | Item::Child(_) => {}
        }
    }
}

fn collect_descendants_if<'a>(node: &'a IfNode, found: &mut Vec<&'a Element>) {
    collect_descendants(&node.then, found);
    match &node.otherwise {
        Some(Otherwise::Block(block)) => collect_descendants(block, found),
        Some(Otherwise::If(inner)) => collect_descendants_if(inner, found),
        None => {}
    }
}

fn child_allowed(parent: &'static table::Element, child: &'static table::Element) -> bool {
    if parent.children.contains(&child.name) {
        return true;
    }
    if child
        .categories
        .iter()
        .any(|category| parent.children.contains(category))
    {
        return true;
    }
    parent.children.contains(&"flow")
        && child
            .categories
            .iter()
            .any(|category| FLOW_ABSORBS.contains(category))
}

fn child_list(parent: &'static table::Element) -> String {
    let names: Vec<&str> = parent
        .children
        .iter()
        .copied()
        .filter(|entry| *entry != "none")
        .collect();
    names.join(", ")
}

pub(super) fn check_required(element: &Element, spec: &'static table::Element, ctx: &mut Ctx) {
    for required in spec.required {
        if element.attr(required).is_some() {
            continue;
        }
        let (rule, hint) = requirement_hint(spec.name, required);
        ctx.error(
            Diag::new(element.span, format!("`{}` exige `{required}`", spec.name))
                .rule(rule)
                .hint(hint),
        );
    }
}

fn requirement_hint(element: &str, attr: &str) -> (String, String) {
    let hint = match (element, attr) {
        ("img", "alt") => String::from(
            "`Alt::new(\"Descrição objetiva\").expect(\"alt\")` ou `Alt::decorative()`",
        ),
        ("img" | "source", "width" | "height") => {
            String::from("`WidthPx::new(720)` / `HeightPx::new(480)` (CLS 0)")
        }
        ("source", "sizes") => String::from("`Sizes::new(\"(min-width: 48em) 50vw, 100vw\")`"),
        ("a", "href") => String::from("`Href::internal(LUrl::…)` ou `Href::external(…)`"),
        ("iframe", "title") => String::from("nome acessível do frame (WCAG 4.1.2)"),
        ("input", "type" | "name") => {
            String::from("use `Field::text(FieldName::new(\"…\"), Msg::…, &state)`")
        }
        ("button", "type") => String::from("use `type=\"button\"` (nunca o submit implícito)"),
        ("label", "for") => {
            String::from("use `for=\"id\"` ou envolva o controle; melhor: `Field::text(…)`")
        }
        ("th", "scope") => String::from("`scope=\"col\"` em `thead`; `scope=\"row\"` no corpo"),
        ("time", "datetime") => String::from("`datetime=(Timestamp::new(…))` (ISO 8601)"),
        _ => format!("adicione `{attr}=(…)`"),
    };
    let rule = if element == "img" && attr == "alt" {
        String::from("WCAG 1.1.1 / spec:element.img")
    } else {
        format!("spec:element.{element}")
    };
    (rule, hint)
}
