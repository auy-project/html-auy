//! Paridade entre `spec/elements.toml` e a tabela gerada (valores, alcance e docs).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use html_auy::spec::{
    ARIA_VALUES, ATTR_VALUES, ELEMENTS, GLOBALS, INPUT_ATTRS, INVARIANT_SCOPES, Scope, ValueKind,
    element,
};

/// Categorias que, em HTML, são conteúdo de fluxo. O spec declara só a categoria mais específica
/// (`main` é `sectioning`, `table` é `table`), então a alcançabilidade a partir de `body` fecha a
/// transitividade aqui — o vocabulário não muda, só a leitura do conteúdo-modelo.
const FLOW_ABSORBS: [&str; 4] = ["sectioning", "heading", "table", "form"];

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

/// Forma dos atributos globais: `required`/`allowed` de um elemento + `GLOBALS` + `aria-*`.
fn effective_attrs(spec_el: &toml::Table) -> Vec<String> {
    let mut attrs = list(spec_el, "required");
    attrs.extend(list(spec_el, "allowed"));
    attrs.extend(GLOBALS.iter().map(|global| global.name.to_owned()));
    attrs.extend(ARIA_VALUES.iter().map(|aria| aria.name.to_owned()));
    attrs
}

#[test]
fn attr_values_reference_real_attributes() {
    let doc = spec();
    let els = spec_elements(&doc);
    for entry in ATTR_VALUES {
        let owners: Vec<&toml::Table> = if entry.element.is_empty() {
            els.values().filter_map(toml::Value::as_table).collect()
        } else {
            let owner = els
                .get(entry.element)
                .unwrap_or_else(|| panic!("attr_values cita `{}`, que não existe", entry.element))
                .as_table()
                .expect("elemento não é tabela");
            vec![owner]
        };
        for owner in owners {
            let attrs = effective_attrs(owner);
            assert!(
                attrs.iter().any(|candidate| candidate == entry.attr),
                "attr_values `{}`: `{}` não está em required ∪ allowed ∪ globals",
                entry.element,
                entry.attr
            );
        }
        if entry.kind == ValueKind::Tokens {
            assert!(
                !entry.values.is_empty(),
                "attr_values `{}`: lista de tokens vazia",
                entry.attr
            );
        }
        for value in entry.values {
            assert!(
                !value.contains(char::is_whitespace) || entry.kind == ValueKind::Tokens,
                "attr_values `{}`: valor `{value}` com espaço fora de lista de tokens",
                entry.attr
            );
        }
    }

    for spec_el in ELEMENTS {
        for attr in spec_el.order {
            let declared = spec_el
                .required
                .iter()
                .chain(spec_el.allowed)
                .any(|c| c == attr);
            assert!(
                declared,
                "`{}`: order contém `{attr}` fora de required ∪ allowed",
                spec_el.name
            );
        }
        assert_eq!(
            spec_el.order.iter().collect::<BTreeSet<_>>().len(),
            spec_el.order.len(),
            "`{}`: order repete um nome",
            spec_el.name
        );
    }
}

#[test]
fn input_attributes_cover_the_input_types() {
    let types = ATTR_VALUES
        .iter()
        .find(|entry| entry.element == "input" && entry.attr == "type")
        .expect("input.type sem enum");
    for input_type in types.values {
        assert!(
            INPUT_ATTRS.iter().any(|(name, _)| name == input_type),
            "`{input_type}` não declara atributos em [input_attributes]"
        );
    }
    assert_eq!(INPUT_ATTRS.len(), types.values.len());
    assert_eq!(INPUT_ATTRS.len(), 22, "os 22 tipos de input");
}

#[test]
fn vocabulary_is_reachable_from_body() {
    let root = element("html").expect("`html` ausente");
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut queue: Vec<&'static html_auy::spec::Element> = vec![root];
    while let Some(current) = queue.pop() {
        if seen.insert(current.name) {
            queue.extend(
                ELEMENTS
                    .iter()
                    .filter(|child| child.name != current.name && reaches(current, child)),
            );
        }
    }

    for needed in ["main", "section", "p", "ul", "table", "form"] {
        assert!(
            seen.contains(needed),
            "`{needed}` não é alcançável a partir de `html` (o `body` deveria alcançá-lo)"
        );
    }
    for spec_el in ELEMENTS {
        assert!(
            seen.contains(spec_el.name),
            "`{}` não é alcançável a partir de `body`",
            spec_el.name
        );
    }
}

/// Um pai alcança o filho se o filho casa `children` por nome ou categoria, e não está em
/// `forbidden_children`.
fn reaches(parent: &html_auy::spec::Element, child: &html_auy::spec::Element) -> bool {
    let forbidden = parent
        .forbidden_children
        .iter()
        .any(|entry| *entry == child.name || child.categories.contains(entry));
    if forbidden {
        return false;
    }
    if parent.children.contains(&child.name) {
        return true;
    }
    let by_category = child
        .categories
        .iter()
        .any(|category| parent.children.contains(category));
    let by_flow = child
        .categories
        .iter()
        .any(|category| FLOW_ABSORBS.contains(category))
        && parent.children.contains(&"flow");
    by_category || by_flow
}

#[test]
fn tags_only_differ_where_documented() {
    for spec_el in ELEMENTS {
        match spec_el.name {
            "svg_title" => assert_eq!(spec_el.tag, "title"),
            "media_source" => assert_eq!(spec_el.tag, "source"),
            name => assert_eq!(spec_el.tag, name, "`{name}` não pode renomear a tag"),
        }
    }
}

#[test]
fn docs_declare_the_same_counts() {
    let vocab: Vec<u32> = read("docs/design/03-vocabulario-de-elementos.md")
        .lines()
        .filter(|line| line.contains("declara **"))
        .filter_map(declared_number)
        .collect();
    assert_eq!(
        vocab.first().copied(),
        Some(112),
        "docs/design/03 declara outro número de elementos"
    );

    let scoped = docs_scope_counts();
    for (scope, real) in [
        ("block", count(Scope::Block)),
        ("type", count(Scope::Type)),
        ("output", count(Scope::Output)),
    ] {
        let declared = scoped
            .iter()
            .find(|(name, _)| *name == scope)
            .map_or(0, |(_, number)| *number);
        assert_eq!(declared, real, "docs/design/04 §4.0: contagem de `{scope}`");
    }
}

/// Contagens de docs/design/04 §4.0: o último número em negrito de cada linha de escopo.
fn docs_scope_counts() -> Vec<(&'static str, u32)> {
    let doc4 = read("docs/design/04-validacao.md");
    let mut scoped = Vec::new();
    for scope in ["block", "type", "output"] {
        let row = doc4
            .lines()
            .find(|line| line.starts_with("| `") && line.contains(&format!("`{scope}`")));
        if let Some(number) = row.and_then(declared_number) {
            scoped.push((scope, number));
        }
    }
    scoped
}

fn count(scope: Scope) -> u32 {
    u32::try_from(
        INVARIANT_SCOPES
            .iter()
            .filter(|(_, candidate)| *candidate == scope)
            .count(),
    )
    .unwrap_or(0)
}

/// Último número entre `**` da linha (`declara **111**` → 111).
fn declared_number(line: &str) -> Option<u32> {
    let mut rest = line;
    let mut found = None;
    while let Some(marker) = rest.find("**") {
        let opened = rest.get(marker..)?.strip_prefix("**")?;
        let close = opened.find("**")?;
        if let Some(number) = opened.get(..close).and_then(|body| body.parse().ok()) {
            found = Some(number);
        }
        rest = opened.get(close..)?.strip_prefix("**")?;
    }
    found
}

#[test]
fn every_used_invariant_is_documented() {
    let doc4 = read("docs/design/04-validacao.md");
    for (name, _) in INVARIANT_SCOPES {
        assert!(
            doc4.contains(&format!("`{name}`")),
            "invariante `{name}` não está documentada em docs/design/04 §4.1"
        );
    }
}
