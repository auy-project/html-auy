//! Paridade entre `spec/elements.toml` (normativo) e a tabela gerada.
//!
//! Cada teste aqui falha quando alguém edita o TOML e esquece `tools/gen_spec.py`, ou quando a
//! tabela promete algo que a spec não diz. É a prova de que a tabela não está velha — e a razão de
//! não existir `build.rs`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use html_auy::spec::{ELEMENTS, INVARIANT_SCOPES, Only, Scope, element};

/// Categorias de conteúdo-modelo declaradas em `[meta] categories`.
const CATEGORIES: [&str; 14] = [
    "flow",
    "phrasing",
    "sectioning",
    "heading",
    "form",
    "table",
    "media",
    "metadata",
    "interactive",
    "text",
    "ruby_text",
    "svg_shape",
    "json",
    "none",
];

/// Atributos que nenhum elemento pode exigir (docs/design/03 §5, docs/design/08 §2).
const FORBIDDEN_ATTRS: [&str; 13] = [
    "style",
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

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[expect(
    clippy::panic,
    reason = "auxiliar de teste: falha com o caminho do arquivo"
)]
fn read(relative: &str) -> String {
    let path = root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: TOML inválido é falha imediata"
)]
fn spec() -> toml::Table {
    read("spec/elements.toml").parse().expect("TOML inválido")
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: spec sem elementos é falha"
)]
fn spec_elements(doc: &toml::Table) -> &toml::Table {
    doc["element"].as_table().expect("[element.*] ausente")
}

#[expect(
    clippy::expect_used,
    reason = "auxiliar de teste: tipo errado é falha imediata"
)]
fn text_of(value: &toml::Value) -> String {
    value.as_str().expect("esperava string").to_owned()
}

/// Lista declarada: ausente = vazia; string sozinha = lista de um.
fn list(table: &toml::Table, key: &str) -> Vec<String> {
    match table.get(key) {
        None => Vec::new(),
        Some(toml::Value::Array(items)) => items.iter().map(text_of).collect(),
        Some(other) => vec![text_of(other)],
    }
}

fn sorted(mut items: Vec<String>) -> Vec<String> {
    items.sort();
    items
}

fn as_refs(items: &[String]) -> Vec<&str> {
    items.iter().map(String::as_str).collect()
}

fn flag(table: &toml::Table, key: &str) -> bool {
    table
        .get(key)
        .and_then(toml::Value::as_bool)
        .unwrap_or(false)
}

/// Atributos cujo nome coincide com o de um elemento deste vocabulário (`abbr title`
/// convive com `<title>`): a ambiguidade é resolvida pela posição, não pelo nome.
const AMBIGUOUS: [&str; 5] = ["cite", "form", "label", "span", "title"];

fn expected_tag(name: &str) -> &str {
    match name {
        "svg_title" => "title",
        "media_source" => "source",
        other => other,
    }
}

/// O filho casa `children` do pai por nome ou por categoria (é a regra do conteúdo-modelo).
fn child_ok(parent: &html_auy::spec::Element, child: &str) -> bool {
    if parent.children.contains(&child) {
        return true;
    }
    element(child).is_some_and(|target| {
        target
            .categories
            .iter()
            .any(|category| parent.children.contains(category))
    })
}

#[test]
fn elements_match_toml_field_by_field() {
    let doc = spec();
    let els = spec_elements(&doc);
    assert_eq!(els.len(), ELEMENTS.len(), "quantidade de elementos");
    assert_eq!(els.len(), 112, "o vocabulário declarado é de 112 elementos");

    for (name, value) in els {
        let spec_el = value.as_table().expect("elemento não é tabela");
        let got = element(name).unwrap_or_else(|| panic!("`{name}` não está em ELEMENTS"));

        assert_eq!(got.name, name);
        assert_eq!(got.tag, expected_tag(name), "tag de `{name}`");
        assert_eq!(got.categories, as_refs(&sorted(list(spec_el, "category"))));
        // Ordem declarada é ordem de emissão (docs/design/09 §1): a paridade é sensível a ela.
        assert_eq!(got.required, as_refs(&list(spec_el, "required")));
        assert_eq!(got.allowed, as_refs(&list(spec_el, "allowed")));
        assert_eq!(
            got.order,
            as_refs(&list(spec_el, "order")),
            "order de `{name}`"
        );
        assert_eq!(got.children, as_refs(&sorted(list(spec_el, "children"))));
        assert_eq!(
            got.required_children,
            as_refs(&sorted(list(spec_el, "required_children")))
        );
        let first_child = spec_el
            .get("first_child")
            .map_or("", |value| value.as_str().expect("first_child string"));
        assert_eq!(got.first_child, first_child);
        assert_eq!(
            got.forbidden_children,
            as_refs(&sorted(list(spec_el, "forbidden_children")))
        );
        let only = spec_el.get("only").map(text_of);
        let expected_only = match only.as_deref() {
            None => None,
            Some("shell") => Some(Only::Shell),
            Some("component") => Some(Only::Component),
            Some(other) => panic!("only = {other:?} é inválido"),
        };
        assert_eq!(got.only, expected_only, "only de `{name}`");
        assert_eq!(got.void, flag(spec_el, "void"), "void de `{name}`");
        assert_eq!(
            got.accessible_name,
            spec_el.get("accessible_name").map_or("none", |value| value
                .as_str()
                .expect("accessible_name string"))
        );
        assert_eq!(got.roles, as_refs(&sorted(list(spec_el, "roles"))));
        assert_eq!(
            got.invariants,
            as_refs(&sorted(list(spec_el, "invariants")))
        );
    }
}

#[test]
fn invariant_scopes_match_toml() {
    let doc = spec();
    let declared = doc["invariants"].as_table().expect("[invariants] ausente");
    assert_eq!(
        declared.len(),
        INVARIANT_SCOPES.len(),
        "quantidade de invariantes"
    );

    for (name, scope) in declared {
        let scope = text_of(scope);
        let expected = match scope.as_str() {
            "block" => Scope::Block,
            "type" => Scope::Type,
            "output" => Scope::Output,
            other => panic!("escopo `{other}` inválido"),
        };
        let got = INVARIANT_SCOPES
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .unwrap_or_else(|| panic!("`{name}` não está em INVARIANT_SCOPES"))
            .1;
        assert_eq!(got, expected, "escopo de `{name}`");
    }

    for spec_el in spec_elements(&doc).values() {
        let table = spec_el.as_table().expect("elemento não é tabela");
        for invariant in list(table, "invariants") {
            assert!(
                INVARIANT_SCOPES.iter().any(|(name, _)| *name == invariant),
                "`{invariant}` é usada e não declara escopo em [invariants]"
            );
        }
    }
}

#[test]
fn only_implies_its_invariant() {
    for spec_el in ELEMENTS {
        let Some(only) = spec_el.only else { continue };
        let needed = match only {
            Only::Shell => "shell_only_elements",
            Only::Component => "form_requires_csrf",
        };
        assert!(
            spec_el.invariants.contains(&needed),
            "`{}` é `{only:?}` sem a invariante `{needed}`",
            spec_el.name
        );
    }
}

#[test]
fn structural_shapes_hold() {
    let mut names = BTreeSet::new();
    for spec_el in ELEMENTS {
        assert!(names.insert(spec_el.name), "`{}` duplicado", spec_el.name);
        assert!(
            !spec_el.name.contains('-'),
            "`{}` tem hífen (custom element é proibido)",
            spec_el.name
        );
        assert_eq!(spec_el.name, spec_el.name.to_lowercase(), "nome maiúsculo");
        assert!(
            !spec_el.categories.is_empty(),
            "`{}` sem categoria",
            spec_el.name
        );
        for category in spec_el.categories {
            assert!(
                CATEGORIES.contains(category),
                "`{}`: categoria `{category}` desconhecida",
                spec_el.name
            );
        }
        if spec_el.void {
            assert_eq!(
                spec_el.children,
                ["none"],
                "`{}` é void e declara filhos",
                spec_el.name
            );
            assert!(
                spec_el.required_children.is_empty(),
                "`{}` é void e exige filho",
                spec_el.name
            );
            assert_eq!(spec_el.first_child, "");
        } else {
            assert_ne!(
                spec_el.children,
                ["none"],
                "`{}` não é void e declara children = [\"none\"]",
                spec_el.name
            );
        }
    }
}

#[test]
fn child_references_resolve() {
    for spec_el in ELEMENTS {
        for child in spec_el
            .children
            .iter()
            .chain(spec_el.required_children)
            .chain(core::iter::once(&spec_el.first_child).filter(|name| !name.is_empty()))
        {
            let child: &str = child;
            assert!(
                CATEGORIES.contains(&child) || element(child).is_some(),
                "`{}` referencia `{child}`, que não é categoria nem elemento",
                spec_el.name
            );
            assert!(
                element(child)
                    .is_none_or(|target| target.only.is_none() || target.only == spec_el.only),
                "`{}` permite o elemento de documento `{child}` como filho",
                spec_el.name
            );
        }
        for child in spec_el.forbidden_children {
            assert!(
                CATEGORIES.contains(child) || element(child).is_some(),
                "`{}` proíbe `{child}`, que não é categoria nem elemento",
                spec_el.name
            );
        }
        if !spec_el.first_child.is_empty() {
            assert!(
                child_ok(spec_el, spec_el.first_child),
                "`{}`: first_child `{}` não casa com children {:?}",
                spec_el.name,
                spec_el.first_child,
                spec_el.children
            );
        }
        for child in spec_el.required_children {
            assert!(
                CATEGORIES.contains(child) || element(child).is_some(),
                "`{}`: required_children `{child}` não é categoria nem elemento",
                spec_el.name
            );
            assert!(
                child_ok(spec_el, child),
                "`{}`: required_children `{child}` não casa com children {:?}",
                spec_el.name,
                spec_el.children
            );
        }
    }
}

#[test]
fn required_attributes_are_attributes() {
    for spec_el in ELEMENTS {
        for attr in spec_el.required {
            assert!(
                !ELEMENTS.iter().any(|candidate| candidate.name == *attr)
                    || AMBIGUOUS.contains(attr),
                "`{}`: required contém o ELEMENTO `{attr}` (use required_children)",
                spec_el.name
            );
            assert!(
                !FORBIDDEN_ATTRS.contains(attr),
                "`{}`: required contém atributo proibido `{attr}`",
                spec_el.name
            );
        }
        for attr in spec_el.allowed {
            assert!(
                !FORBIDDEN_ATTRS.contains(attr),
                "`{}`: allowed contém atributo proibido `{attr}`",
                spec_el.name
            );
            assert!(
                !attr.starts_with("on"),
                "`{}`: allowed contém handler `{attr}`",
                spec_el.name
            );
            assert_ne!(
                attr, &"role",
                "`{}`: `role` livre (use roles = [...])",
                spec_el.name
            );
        }
    }
}

#[test]
fn roles_are_closed_and_typed() {
    for spec_el in ELEMENTS {
        if spec_el.roles.is_empty() {
            assert_ne!(
                spec_el.name, "div",
                "`div` precisa declarar os papéis de região viva"
            );
            continue;
        }
        assert!(
            matches!(spec_el.name, "button" | "div" | "dialog" | "form"),
            "`{}` declara roles fora dos donos fechados (D4)",
            spec_el.name
        );
        for role in spec_el.roles {
            let mut chars = role.chars();
            let first = chars.next().expect("papel vazio");
            assert!(first.is_ascii_lowercase(), "papel `{role}` inválido");
            assert!(
                chars.all(|c| c.is_ascii_lowercase() || c == '-'),
                "papel `{role}` inválido"
            );
        }
    }
}

#[test]
fn boolean_attributes_are_exactly_the_used_ones() {
    let doc = spec();
    let meta = doc["meta"].as_table().expect("[meta] ausente");
    let declared: BTreeSet<String> = list(meta, "boolean_attributes").into_iter().collect();
    assert_eq!(declared.len(), 15, "os 15 booleanos de [meta]");

    let used: BTreeSet<String> = ELEMENTS
        .iter()
        .flat_map(|spec_el| spec_el.required.iter().chain(spec_el.allowed))
        .filter(|attr| declared.iter().any(|name| name == *attr))
        .map(|attr| (*attr).to_owned())
        .collect();
    assert_eq!(
        used, declared,
        "booleanos declarados e não usados (ou vice-versa)"
    );
}
