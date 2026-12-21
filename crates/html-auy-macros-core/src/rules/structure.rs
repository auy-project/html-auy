//! Regras de estrutura: input, diálogo, seções, tabelas, rótulos e listas.

use super::LABELABLE;
use super::descendants::{descendant_named, descendants};
use crate::ast::Element;
use crate::diagnostic::Diag;
use crate::table::{self, Element as Spec};
use crate::validate::{Ctx, input_base_attr};

// ─────────────────────────────── input ───────────────────────────────

pub(super) fn check_input_attributes(element: &Element, ctx: &mut Ctx) {
    if element.name != "input" {
        return;
    }
    let Some(kind) = element.literal("type") else {
        return;
    };
    let Some(extras) = table::input_attrs(kind) else {
        return;
    };
    for attr in &element.attrs {
        let key = attr.key();
        let global = table::GLOBALS.iter().any(|global| global.name == key);
        let aria = key.starts_with("aria-");
        let data = key.starts_with("data-");
        let base = input_base_attr(&key);
        let extra = extras.contains(&key.as_str());
        if !(global || aria || data || base || extra) {
            ctx.error(
                Diag::new(
                    attr.span,
                    format!("`{key}` não existe em `input type=\"{kind}\"`"),
                )
                .rule("spec:attribute_by_input_type")
                .hint(format!("remova `{key}` ou use outro `type`")),
            );
        }
    }
}

// ──────────────────────────── diálogo e estrutura ────────────────────────────

pub(super) fn check_dialog(element: &Element, ctx: &mut Ctx) {
    if element.name != "dialog" {
        return;
    }
    if let Some(attr) = element.attr("aria-modal") {
        ctx.error(
            Diag::new(
                attr.span,
                "`aria-modal` é derivado de `showModal()`; remova",
            )
            .rule("spec:no_aria_modal")
            .hint("remova o atributo"),
        );
    }
    let named = element.attr("aria-labelledby").is_some() || element.attr("aria-label").is_some();
    if !named {
        ctx.error(
            Diag::new(element.span, "`dialog` exige nome acessível")
                .rule("spec:dialog_modal_semantics")
                .hint("`aria-labelledby=\"…\"` apontando para o título no bloco"),
        );
    }
}

pub(super) fn check_section(element: &Element, ctx: &mut Ctx) {
    if element.name != "section" {
        return;
    }
    let has_heading = descendants(element).any(|child| is_heading(&child.name));
    let named = element.attr("aria-label").is_some() || element.attr("aria-labelledby").is_some();
    if !has_heading && !named {
        ctx.error(
            Diag::new(element.span, "`section` sem heading e sem nome acessível")
                .rule("spec:section_has_heading_or_name")
                .hint("use `div` ou adicione um heading"),
        );
    }
}

pub(super) fn check_table(element: &Element, ancestors: &[&'static Spec], ctx: &mut Ctx) {
    match element.name.as_str() {
        "caption" => {
            if element
                .body
                .as_ref()
                .is_none_or(|body| body.items.is_empty())
            {
                ctx.error(
                    Diag::new(element.span, "`caption` não pode ser vazio")
                        .rule("spec:caption_not_empty")
                        .hint("escreva o nome acessível da tabela"),
                );
            }
        }
        "summary" => {
            let headings = descendants(element).filter(|child| is_heading(&child.name));
            if headings.count() > 1 {
                ctx.error(
                    Diag::new(element.span, "`summary` aceita no máximo um heading")
                        .rule("spec:summary_single_heading")
                        .hint("remova o heading extra"),
                );
            }
        }
        "legend" => {
            if element
                .body
                .as_ref()
                .is_none_or(|body| body.items.is_empty())
            {
                ctx.error(
                    Diag::new(element.span, "`legend` não pode ser vazio")
                        .rule("spec:legend_not_empty")
                        .hint("escreva o nome do grupo"),
                );
            }
        }
        "select" => {
            let options: Vec<&Element> = descendant_named(element, "option");
            let selectable = options.iter().any(|option| {
                option.literal("disabled") != Some("true") && option.attr("disabled").is_none()
            });
            if !selectable {
                ctx.error(
                    Diag::new(
                        element.span,
                        "`select` exige ao menos uma `option` selecionável",
                    )
                    .rule("spec:select_has_selectable_option")
                    .hint("adicione `option value=\"…\"` sem `disabled`"),
                );
            }
        }
        "th" => check_scope(element, ancestors, ctx),
        _ => {}
    }
}

fn check_scope(element: &Element, ancestors: &[&'static Spec], ctx: &mut Ctx) {
    let Some(scope) = element.literal("scope") else {
        return;
    };
    let section = ancestors
        .iter()
        .rev()
        .find(|ancestor| matches!(ancestor.name, "thead" | "tbody" | "tfoot"))
        .map(|ancestor| ancestor.name);
    let Some(section) = section else {
        return;
    };
    let matches_section = match section {
        "thead" => matches!(scope, "col" | "colgroup"),
        _ => matches!(scope, "row" | "rowgroup"),
    };
    if matches_section {
        return;
    }
    let span = element.attr("scope").map_or(element.span, |attr| attr.span);
    ctx.error(
        Diag::new(
            span,
            format!("`th scope=\"{scope}\"` não corresponde à seção `{section}`"),
        )
        .rule("spec:scope_matches_section")
        .hint(if section == "thead" {
            "use `scope=\"col\"` em `thead`"
        } else {
            "use `scope=\"row\"` no corpo"
        }),
    );
}

pub(super) fn check_label(element: &Element, ctx: &mut Ctx) {
    if element.name != "label" {
        return;
    }
    if element.attr("for").is_some() {
        return;
    }
    let wraps = descendants(element).any(|child| LABELABLE.contains(&child.name.as_str()));
    if !wraps {
        ctx.error(
            Diag::new(element.span, "`label` exige `for` ou um controle envolvido")
                .rule("WCAG 1.3.1")
                .hint(
                    "`Field::text(FieldName::new(\"nome\"), Msg::Name, &state)` gera label+id+aria",
                ),
        );
    }
}

pub(super) fn check_list_item(element: &Element, ancestors: &[&'static Spec], ctx: &mut Ctx) {
    if element.name != "li" {
        return;
    }
    let parent = ancestors.last().map(|ancestor| ancestor.name);
    if matches!(parent, Some("ul" | "ol")) {
        return;
    }
    let message = parent.map_or_else(
        || String::from("`li` só existe dentro de `ul`/`ol`"),
        |name| format!("`<li>` não é permitido dentro de `<{name}>`"),
    );
    ctx.error(
        Diag::new(element.span, message)
            .rule("spec:li_only_in_list")
            .hint("use `<ul>` ou `<ol>`"),
    );
}

// ─────────────────────────────── utilidades ───────────────────────────────

fn is_heading(name: &str) -> bool {
    matches!(name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6")
}
