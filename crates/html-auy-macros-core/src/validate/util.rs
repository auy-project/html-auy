//! Utilidades de diagnósticos e sugestões.

use core::mem;

/// Atributos que todo controle de formulário aceita além dos do próprio `type` (E21).
const INPUT_BASE_ATTRS: [&str; 7] = [
    "autocomplete",
    "disabled",
    "name",
    "readonly",
    "required",
    "type",
    "value",
];

/// Sugestão por distância de edição (≤ 2) para nomes de elemento e atributo.
pub(crate) fn nearest<'a>(
    name: &str,
    candidates: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    let mut best: Option<(&str, usize)> = None;
    for candidate in candidates {
        let distance = edit_distance(name, candidate);
        if distance > 2 {
            continue;
        }
        if best.is_none_or(|(_, current)| distance < current) {
            best = Some((candidate, distance));
        }
    }
    best.map(|(candidate, _)| candidate)
}

fn edit_distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current: Vec<usize> = vec![0; right.len().saturating_add(1)];
    for (row, left_char) in left.chars().enumerate() {
        if let Some(slot) = current.first_mut() {
            *slot = row.saturating_add(1);
        }
        for (column, right_char) in right.iter().enumerate() {
            let deletion = previous
                .get(column.saturating_add(1))
                .copied()
                .unwrap_or(0)
                .saturating_add(1);
            let insertion = current.get(column).copied().unwrap_or(0).saturating_add(1);
            let substitution = previous
                .get(column)
                .copied()
                .unwrap_or(0)
                .saturating_add(usize::from(left_char != *right_char));
            let value = deletion.min(insertion).min(substitution);
            if let Some(slot) = current.get_mut(column.saturating_add(1)) {
                *slot = value;
            }
        }
        mem::swap(&mut previous, &mut current);
    }
    previous.get(right.len()).copied().unwrap_or(0)
}

/// Ajuda de E20 por espécie de controle: campo de formulário tem construtor próprio.
pub(super) fn control_hint(name: &str) -> &'static str {
    match name {
        "input" | "select" | "textarea" => {
            "use `Field::text(FieldName::new(\"…\"), Msg::…, &state)` ou `aria-labelledby`"
        }
        _ => "use texto, `Label::text(Msg::…)` ou `aria-labelledby`",
    }
}

/// `true` se o atributo é universal em qualquer `input` (base de `attribute_by_input_type`).
pub(crate) fn input_base_attr(key: &str) -> bool {
    INPUT_BASE_ATTRS.contains(&key) || matches!(key, "class" | "id")
}
