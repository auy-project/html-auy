//! Validação de atributos: allowlist, duplicatas, valores e enums.

use super::Ctx;
use super::util::nearest;
use crate::ast::{Attr, AttrValue, Element};
use crate::attrs::{is_boolean, is_typed, literal_fragment, literal_path};
use crate::diagnostic::Diag;
use crate::table::{self, ValueKind};
use proc_macro2::Span;

/// Atributos que nenhum elemento aceita (docs/design/03 §5, docs/design/08 §2).
const FORBIDDEN_ATTRS: [&str; 12] = [
    "srcdoc",
    "formaction",
    "ping",
    "slot",
    "part",
    "exportparts",
    "shadowrootmode",
    "is",
    "xlink:href",
    "accesskey",
    "draggable",
    "novalidate",
];

// ─────────────────────────────── atributos ───────────────────────────────

pub(super) fn check_allowed(element: &Element, spec: &'static table::Element, ctx: &mut Ctx) {
    for attr in &element.attrs {
        let key = attr.key();
        if key == "role" {
            check_role(spec, attr, ctx);
        } else if is_forbidden(&key) {
            let hint = if key == "accesskey" {
                "atalhos de teclado não são portáveis entre navegador/leitor de tela; use o skip link e `Tab`"
            } else {
                "estilo é token e comportamento é asset declarado"
            };
            ctx.error(
                Diag::new(
                    attr.span,
                    format!("atributo proibido `{key}` em `{}`", spec.name),
                )
                .rule(format!("spec:element.{}", spec.name))
                .hint(hint),
            );
        } else if key.starts_with("data-") {
            if !valid_data_name(&key) {
                ctx.error(
                    Diag::new(attr.span, format!("`data` inválido: `{key}`"))
                        .rule("spec:data")
                        .hint("use `data-*` minúsculo com segmentos `[a-z0-9]`"),
                );
            }
        } else if !allowed_key(spec, &key) {
            let names = allowed_names(spec);
            let mut message = format!("atributo desconhecido `{key}` em `{}`", spec.name);
            if let Some(candidate) = nearest(&key, names.iter().copied()) {
                message.push_str("; você quis dizer `");
                message.push_str(candidate);
                message.push_str("`?");
            }
            ctx.error(Diag::new(attr.span, message).hint(format!(
                "atributos válidos em `{}`: {}",
                spec.name,
                names.join(", ")
            )));
        }
    }
}

fn check_role(spec: &'static table::Element, attr: &Attr, ctx: &mut Ctx) {
    if spec.roles.is_empty() {
        ctx.error(
            Diag::new(attr.span, format!("`role` não existe em `{}`", spec.name))
                .rule("D4")
                .hint("use o papel nativo do elemento"),
        );
        return;
    }
    match &attr.value {
        AttrValue::Literal { text, span } if spec.roles.contains(&text.as_str()) => {}
        AttrValue::Literal { text, span } => ctx.error(
            Diag::new(
                *span,
                format!("`role=\"{text}\"` não é válido em `{}`", spec.name),
            )
            .rule(format!("spec:element.{}", spec.name))
            .hint(format!("papéis aceitos: {}", spec.roles.join(", "))),
        ),
        AttrValue::Computed { span, .. } => ctx.error(
            Diag::new(*span, "`role` não aceita expressão; use um literal")
                .rule("D4")
                .hint("o papel é uma decisão de projeto, não um dado"),
        ),
    }
}

fn is_forbidden(key: &str) -> bool {
    FORBIDDEN_ATTRS.contains(&key) || key.starts_with("on")
}

fn allowed_key(spec: &'static table::Element, key: &str) -> bool {
    if spec.required.contains(&key) || spec.allowed.contains(&key) {
        return true;
    }
    if key.starts_with("data-") {
        return spec.allowed.contains(&"data-*");
    }
    // `aria-*` é allowlist POR ELEMENTO: os nomes aparecem em `GLOBALS` (para o tipo do valor),
    // mas o elemento só os aceita se declarar `aria-*` em `allowed`.
    if key.starts_with("aria-") {
        return spec.allowed.contains(&"aria-*")
            && table::ARIA_VALUES.iter().any(|aria| aria.name == key);
    }
    table::GLOBALS.iter().any(|global| global.name == key)
}

/// Allowlist efetiva impressa na ajuda de E2: `required ++ allowed`, sem curingas.
fn allowed_names(spec: &'static table::Element) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for name in spec.required.iter().chain(spec.allowed) {
        if name.ends_with('*') || names.contains(name) {
            continue;
        }
        names.push(name);
    }
    names
}

pub(super) fn check_duplicates(element: &Element, ctx: &mut Ctx) {
    let mut seen: Vec<String> = Vec::new();
    for attr in &element.attrs {
        let key = attr.key();
        if seen.contains(&key) {
            ctx.error(
                Diag::new(
                    attr.span,
                    format!("atributo `{key}` repetido em `{}`", element.name),
                )
                .rule(format!("spec:element.{}", element.name))
                .hint("remova a duplicata"),
            );
            continue;
        }
        seen.push(key);
    }
}

pub(super) fn check_attr_value(
    element: &Element,
    spec: &'static table::Element,
    attr: &Attr,
    ctx: &mut Ctx,
) {
    let key = attr.key();
    if key == "role" || is_forbidden(&key) {
        return;
    }

    if is_boolean(&key) {
        if let AttrValue::Literal { span, .. } = attr.value {
            ctx.error(
                Diag::new(
                    span,
                    format!("`{key}` é booleano; use `{key}=(expr)` com `expr: bool`"),
                )
                .rule("spec:boolean_attributes (D19)")
                .hint("presença = true; `disabled=\"false\"` é verdadeiro em HTML"),
            );
        }
        return;
    }

    if key == "aria-label" {
        if let AttrValue::Literal { span, .. } = attr.value {
            ctx.error(
                Diag::new(span, "`aria-label` não aceita literal")
                    .rule("D31")
                    .hint("use `aria_label=(Label::text(Msg::…))`"),
            );
        }
        return;
    }

    if matches!(key.as_str(), "href" | "src") {
        if let AttrValue::Literal { text, span } = &attr.value
            && let Some(diag) = literal_url_error(&key, text, *span)
        {
            ctx.error(diag);
        }
        return;
    }

    if is_typed(spec.name, &key) {
        if let AttrValue::Literal { span, .. } = attr.value {
            ctx.error(literal_rejected(spec.name, &key, span));
        }
        return;
    }

    if key == "for" || key == "list" {
        if let AttrValue::Literal { text, span } = &attr.value {
            ctx.refs
                .push((text.clone(), *span, key.clone(), element.name.clone()));
        }
        return;
    }

    if key == "pattern" {
        check_pattern(attr, ctx);
    }

    let Some((kind, values)) = value_spec(spec.name, &key) else {
        return;
    };

    match &attr.value {
        AttrValue::Literal { text, span } => {
            check_literal(element, spec, &key, text, *span, kind, values, ctx);
        }
        AttrValue::Computed { span, .. } => {
            if kind == ValueKind::Enum && !runtime_typed(spec.name, &key) {
                ctx.error(
                    Diag::new(
                        *span,
                        format!("`{key}` é enumerado em `{}`; use literal", spec.name),
                    )
                    .rule(format!("spec:element.{}", spec.name))
                    .hint(format!("valores aceitos: {}", values.join(", "))),
                );
            }
        }
    }
}

/// Atributos enumerados que aceitam valor de runtime tipado (`Target`/`ReferrerPolicy`).
fn runtime_typed(element: &str, name: &str) -> bool {
    element == "a" && matches!(name, "target" | "referrerpolicy")
}

fn literal_url_error(key: &str, text: &str, span: Span) -> Option<Diag> {
    let valid = if key == "href" {
        literal_fragment(text) || literal_path(text)
    } else {
        literal_path(text)
    };
    if valid {
        return None;
    }
    let (message, hint) = if key == "href" {
        (
            format!("`href=\"{text}\"` não é um destino interno válido"),
            "use `/caminho`, `#fragmento` ou a forma tipada `href=(Href::internal(…))` / `Href::external(…)`",
        )
    } else {
        (
            format!("`{key}=\"{text}\"` não é um caminho interno válido"),
            "use `/caminho` ou a forma tipada `src=(Src::parse(…))`; literais não aceitam URL externa",
        )
    };
    Some(
        Diag::new(span, message)
            .rule("contexto de escape (D1)")
            .hint(hint),
    )
}

fn literal_rejected(element: &str, key: &str, span: Span) -> Diag {
    let hint = match key {
        "href" => String::from("use `href=(Href::internal(LUrl::…))`"),
        "src" | "poster" => String::from("use `src=(Src::media(&lurl))` / `Src::asset(…)`"),
        "srcset" => String::from("use `srcset=(SrcSet::from_variants(&[…]))`"),
        "sizes" => String::from("use `sizes=(Sizes::new(\"…\"))`"),
        "alt" => String::from("use `alt=(Alt::new(\"…\").expect(\"alt\"))` ou `Alt::decorative()`"),
        "class" => String::from("use `class=(Class::of(&[Token::…]))`"),
        "datetime" => String::from("use `datetime=(Timestamp::new(segundos, fuso))`"),
        "width" | "height" => String::from("use `WidthPx::new(…)` / `HeightPx::new(…)` (CLS 0)"),
        other => format!("use `{other}=(…)` com o tipo do contexto"),
    };
    Diag::new(span, format!("`{key}` não aceita literal em `{element}`"))
        .rule("contexto de escape (D1)")
        .hint(hint)
}

#[expect(
    clippy::too_many_arguments,
    reason = "um argumento por peça do diagnóstico; agrupar criaria struct de uso único"
)]
fn check_literal(
    element: &Element,
    spec: &'static table::Element,
    key: &str,
    text: &str,
    span: Span,
    kind: ValueKind,
    values: &'static [&'static str],
    ctx: &mut Ctx,
) {
    match kind {
        ValueKind::Enum if !values.is_empty() && !values.contains(&text) => {
            ctx.error(enum_error(spec, key, text, span, values));
        }
        ValueKind::Tokens if !values.is_empty() => {
            for token in text.split_whitespace() {
                if token == "opener" {
                    ctx.error(
                        Diag::new(span, "`rel=\"opener\"` é proibido")
                            .rule("spec:a_rel_enum")
                            .hint("remova `opener`"),
                    );
                } else if !values.contains(&token) {
                    ctx.error(enum_error(spec, key, token, span, values));
                }
            }
        }
        ValueKind::Bcp47 if !valid_language(text) => ctx.error(
            Diag::new(span, format!("`{key}=\"{text}\"` não é BCP-47"))
                .rule(format!("spec:element.{}", spec.name))
                .hint("use a etiqueta canônica, como `pt-BR`"),
        ),
        ValueKind::Mime if !valid_mime(text) => ctx.error(
            Diag::new(span, format!("`{key}=\"{text}\"` não é um tipo MIME"))
                .rule(format!("spec:element.{}", spec.name))
                .hint("use `tipo/subtipo`, como `image/avif`"),
        ),
        ValueKind::Id => ctx.ids.push((text.to_owned(), span)),
        ValueKind::IdRef => {
            ctx.refs
                .push((text.to_owned(), span, key.to_owned(), element.name.clone()));
        }
        ValueKind::IdRefList => {
            for target in text.split([',', ' ']).filter(|part| !part.is_empty()) {
                ctx.refs.push((
                    target.to_owned(),
                    span,
                    key.to_owned(),
                    element.name.clone(),
                ));
            }
        }
        _ => {}
    }
}

fn enum_error(
    spec: &'static table::Element,
    key: &str,
    text: &str,
    span: Span,
    values: &'static [&'static str],
) -> Diag {
    // `aria-*` e globais têm invariante própria (`spec:aria-live`); o resto é do elemento.
    let is_aria = key.starts_with("aria-");
    let is_global = table::GLOBALS.iter().any(|global| global.name == key);
    let rule = if is_aria || is_global {
        format!("spec:{key}")
    } else {
        format!("spec:element.{}", spec.name)
    };
    let message = if is_aria {
        format!("`{key}=\"{text}\"` não é válido")
    } else {
        format!("`{key}=\"{text}\"` não é válido em `{}`", spec.name)
    };
    Diag::new(span, message)
        .rule(rule)
        .hint(format!("valores aceitos: {}", values.join(", ")))
}

/// Tipo de valor declarado para `(elemento, atributo)`, considerando globais e `aria-*`.
fn value_spec(element: &str, key: &str) -> Option<(ValueKind, &'static [&'static str])> {
    if let Some(entry) = table::attr_values(element, key) {
        return Some((entry.kind, entry.values));
    }
    if let Some(global) = table::GLOBALS.iter().find(|global| global.name == key) {
        return Some((global.kind, global.values));
    }
    table::ARIA_VALUES
        .iter()
        .find(|aria| aria.name == key)
        .map(|aria| (aria.kind, aria.values))
}

fn check_pattern(attr: &Attr, ctx: &mut Ctx) {
    let AttrValue::Literal { text, span } = &attr.value else {
        return;
    };
    // `/abc/g` (delimitada), `(?i)…` (flag inline) ou `abc/i` (sufixo de flags). Uma `/` dentro
    // da regex (`[a-z/]`) é legal; só o sufixo de flags é recusado.
    let delimited = text.starts_with('/') || text.starts_with("(?");
    let flagged = text.rsplit_once('/').is_some_and(|(_, flags)| {
        !flags.is_empty()
            && flags
                .chars()
                .all(|ch| matches!(ch, 'i' | 'g' | 'm' | 's' | 'u' | 'y'))
    });
    if delimited || flagged {
        ctx.error(
            Diag::new(*span, "`pattern` não aceita delimitadores nem flags")
                .rule("spec:pattern_flags_forbidden")
                .hint("escreva a regex sem `/…/` e sem flags"),
        );
    }
}

fn valid_data_name(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("data-") else {
        return false;
    };
    !rest.is_empty()
        && rest.split('-').all(|segment| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        })
}

/// BCP-47 do crate `html_auy::Lang`, replicado aqui (o macro não depende do crate `html`).
fn valid_language(text: &str) -> bool {
    let mut parts = text.split('-');
    let Some(language) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&language.len()) || !language.chars().all(|ch| ch.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|part| {
        let alpha = part.chars().all(|ch| ch.is_ascii_alphabetic());
        let digit = part.chars().all(|ch| ch.is_ascii_digit());
        let alnum = part.chars().all(|ch| ch.is_ascii_alphanumeric());
        (alpha && (part.len() == 2 || part.len() == 4))
            || (digit && part.len() == 3)
            || (alnum && (5..=8).contains(&part.len()))
    })
}

fn valid_mime(text: &str) -> bool {
    let Some((kind, subtype)) = text.split_once('/') else {
        return false;
    };
    let word = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '.')
    };
    word(kind)
        && !subtype.is_empty()
        && subtype.chars().all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '.' || ch == '+'
        })
}
