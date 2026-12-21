//! Validação do bloco contra a tabela do spec.
//!
//! A maior parte das regras é **data-driven**: allowlist, obrigatórios, conteúdo-modelo, enums e
//! booleanos vêm de `spec/elements.toml`. O que exige olhar o bloco inteiro (símbolos de `id`,
//! referências acessíveis, estrutura de tabela e mídia) mora em [`crate::rules`].

use crate::ast::{Block, Element, IfNode, Item, Otherwise};
use crate::diagnostic::Diag;
use crate::rules;
use crate::table::{self, Only};
use proc_macro2::Span;

mod attr;
mod children;
mod parent;
mod util;

use self::attr::{check_allowed, check_attr_value, check_duplicates};
use self::children::check_children;
use self::parent::{check_forbidden_descendants, check_parent, check_required};
use self::util::control_hint;

pub(crate) use self::util::{input_base_attr, nearest};

/// Controle de formulário que precisa de nome acessível resolvido no bloco (E20).
pub(crate) struct Control {
    /// Nome do elemento.
    pub(crate) name: String,
    /// Onde apontar.
    pub(crate) span: Span,
    /// `type` de isenção já reconhecida.
    pub(crate) exempt: bool,
    /// Nome já garantido (label envolvendo ou `aria-labelledby`).
    pub(crate) named: bool,
    /// `id` literal, quando houver.
    pub(crate) id: Option<String>,
}

/// Estado da validação de um bloco.
pub(crate) struct Ctx {
    /// Erros encontrados, na ordem do fonte.
    pub(crate) diags: Vec<Diag>,
    /// `id` literais do bloco (valor, span).
    pub(crate) ids: Vec<(String, Span)>,
    /// Referências literais a id (alvo, span, atributo).
    pub(crate) refs: Vec<(String, Span, String, String)>,
    /// Controles cujo nome acessível depende de outro elemento do bloco.
    pub(crate) controls: Vec<Control>,
}

impl Ctx {
    const fn new() -> Self {
        Self {
            diags: Vec::new(),
            ids: Vec::new(),
            refs: Vec::new(),
            controls: Vec::new(),
        }
    }

    /// Registra um erro.
    pub(crate) fn error(&mut self, diag: Diag) {
        self.diags.push(diag);
    }
}

/// Valida o bloco inteiro. A ordem é a de pré-ordem do fonte; os diagnósticos de escopo de bloco
/// (ids duplicados, referências órfãs, controles sem nome) fecham a lista.
pub(crate) fn check(block: &Block) -> Vec<Diag> {
    let mut ctx = Ctx::new();
    let mut ancestors: Vec<&'static table::Element> = Vec::new();
    check_block(block, &mut ancestors, &mut ctx);
    finish(ctx)
}

fn check_block(block: &Block, ancestors: &mut Vec<&'static table::Element>, ctx: &mut Ctx) {
    for item in &block.items {
        match item {
            Item::Element(element) => check_element(element, ancestors, ctx),
            Item::If(node) => check_if(node, ancestors, ctx),
            Item::For(node) => check_block(&node.body, ancestors, ctx),
            // Os filhos de um primitivo (`Form::open(…) { … }`) viram markup do bloco: passam
            // pela mesma validação, senão `Comp() { script { … } }` fura o vocabulário fechado.
            Item::Primitive(primitive) => check_block(&primitive.children, ancestors, ctx),
            Item::Message(_) | Item::Child(_) => {}
        }
    }
}

fn check_if(node: &IfNode, ancestors: &mut Vec<&'static table::Element>, ctx: &mut Ctx) {
    check_block(&node.then, ancestors, ctx);
    match &node.otherwise {
        None => {}
        Some(Otherwise::Block(block)) => check_block(block, ancestors, ctx),
        Some(Otherwise::If(inner)) => check_if(inner, ancestors, ctx),
    }
}

fn check_element(element: &Element, ancestors: &mut Vec<&'static table::Element>, ctx: &mut Ctx) {
    let Some(spec) = table::element(&element.name) else {
        ctx.error(unknown_element(element));
        return;
    };

    if let Some(only) = spec.only {
        ctx.error(document_element(element, spec, only));
        return;
    }

    check_parent(element, spec, ancestors, ctx);
    check_required(element, spec, ctx);
    check_allowed(element, spec, ctx);
    check_duplicates(element, ctx);
    for attr in &element.attrs {
        check_attr_value(element, spec, attr, ctx);
    }
    check_children(element, spec, ctx);
    check_forbidden_descendants(element, spec, ctx);

    ancestors.push(spec);
    if let Some(body) = &element.body {
        check_block(body, ancestors, ctx);
    }
    ancestors.pop();

    rules::check(element, ancestors.as_slice(), ctx);
}

/// Fecha a validação do bloco: ids repetidos e referências órfãs (E14/E15/E16).
fn finish(ctx: Ctx) -> Vec<Diag> {
    let mut diags = ctx.diags;

    for (index, (id, span)) in ctx.ids.iter().enumerate() {
        let repeated = ctx.ids.iter().take(index).any(|(other, _)| other == id);
        if repeated {
            diags.push(
                Diag::new(
                    *span,
                    format!("`id=\"{id}\"` aparece mais de uma vez no bloco"),
                )
                .rule("escopo local (IDs únicos)")
                .hint("use ids distintos; o `audit` cobra o documento inteiro"),
            );
        }
    }

    for (target, span, attr, source) in &ctx.refs {
        if ctx.ids.iter().any(|(id, _)| id == target) {
            continue;
        }
        diags.push(orphan(*span, attr, target, source));
    }

    for control in &ctx.controls {
        if control.exempt || control.named {
            continue;
        }
        let labelled = control.id.as_ref().is_some_and(|id| {
            ctx.refs
                .iter()
                .any(|(target, _, attr, source)| attr == "for" && source == "label" && target == id)
        });
        if labelled {
            continue;
        }
        diags.push(
            Diag::new(
                control.span,
                format!("`{}` não tem nome acessível", control.name),
            )
            .rule("WCAG 4.1.2 / spec:control_has_accessible_name")
            .hint(control_hint(&control.name)),
        );
    }

    diags
}

fn orphan(span: Span, attr: &str, target: &str, source: &str) -> Diag {
    if attr == "for" {
        let message = if source == "label" {
            format!("`label for=\"{target}\"` não tem `id=\"{target}\"` no mesmo bloco")
        } else {
            format!("`{source} for=\"{target}\"` não tem `id=\"{target}\"` no mesmo bloco")
        };
        return Diag::new(span, message).rule("WCAG 1.3.1").hint(
            "use `Field::text(FieldName::new(\"nome\"), Msg::Name, &state)` (gera label+id+aria) \
                 ou envolva o controle",
        );
    }
    Diag::new(
        span,
        format!("`{attr}=\"{target}\"` referencia `{target}`, que não existe no bloco"),
    )
    .rule("WCAG 1.3.1")
    .hint("use um id presente no mesmo bloco")
}

// ─────────────────────────────── elemento ───────────────────────────────

fn unknown_element(element: &Element) -> Diag {
    let suggestion = nearest(&element.name, table::ELEMENTS.iter().map(|spec| spec.name));
    let message = suggestion.map_or_else(
        || format!("elemento desconhecido `{}`", element.name),
        |name| {
            format!(
                "elemento desconhecido `{}`; você quis dizer `{name}`?",
                element.name
            )
        },
    );
    Diag::new(element.span, message)
        .hint("veja `spec/elements.toml` (CONTRIBUTING.md §3) para o vocabulário fechado")
}

fn document_element(element: &Element, spec: &'static table::Element, only: Only) -> Diag {
    if only == Only::Component {
        return Diag::new(element.span, "`<form>` não é elemento de `html!`")
            .rule("spec:form_requires_csrf")
            .hint("use `Form::open(&action, Method::Post(csrf), children)`");
    }
    let message = match spec.name {
        "main" => String::from("`Page` é dono do `<main>`"),
        "html" | "head" | "body" => format!("`<{}>` só existe no `Page`", spec.tag),
        _ => format!("o shell emite `{}`; `html!` não o constrói", spec.tag),
    };
    Diag::new(element.span, message)
        .rule("spec:shell_only_elements")
        .hint(
            "use `ShellData::new(Text::msg(Msg::Title), heading, lang)` — `<title>`, `<html>`, \
             `<head>` e `<main>` são do shell",
        )
}
