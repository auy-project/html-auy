//! Construção interna de ids, atributos e grupos de campos.

use super::{ChoiceOption, FieldState};
use crate::msg::Msg;
use crate::value::FieldName;
use crate::{Markup, escape};
use alloc::format;
use alloc::string::String;

pub(super) fn identifier(name: &FieldName<'_>) -> String {
    let mut id = String::with_capacity(name.as_str().len().saturating_add(2));
    name.id_into(&mut id);
    id
}

/// `autocomplete` quando o chamador declarou um token válido.
pub(super) fn autocomplete_attr(out: &mut String, state: &FieldState<'_>) {
    if let Some(token) = state.autocomplete {
        out.push_str(" autocomplete=\"");
        escape::attr(out, token.as_str());
        out.push('"');
    }
}

/// `inputmode` e `enterkeyhint` quando declarados para `<input>` de texto.
pub(super) fn input_hint_attrs(out: &mut String, state: &FieldState<'_>) {
    if let Some(mode) = state.inputmode {
        out.push_str(" inputmode=\"");
        out.push_str(mode.as_str());
        out.push('"');
    }
    if let Some(hint) = state.enterkeyhint {
        out.push_str(" enterkeyhint=\"");
        out.push_str(hint.as_str());
        out.push('"');
    }
}

/// `<fieldset>` com `legend` e os `aria-*` do grupo.
fn open_group(out: &mut String, id: &str, legend: impl Msg, state: &FieldState<'_>) {
    out.push_str("<fieldset id=\"");
    escape::attr(out, id);
    out.push('"');
    if state.help.is_some() || state.error.is_some() {
        out.push_str(" aria-describedby=\"");
        if state.help.is_some() {
            escape::attr(out, id);
            out.push_str("-help");
        }
        if state.help.is_some() && state.error.is_some() {
            out.push(' ');
        }
        if state.error.is_some() {
            escape::attr(out, id);
            out.push_str("-error");
        }
        out.push('"');
    }
    if state.error.is_some() {
        out.push_str(" aria-invalid=\"true\"");
    }
    if state.required {
        out.push_str(" aria-required=\"true\"");
    }
    out.push_str("><legend>");
    escape::text(out, legend.as_str());
    out.push_str("</legend>");
}

#[derive(Clone, Copy)]
pub(super) enum GroupKind {
    Checkbox,
    Radio,
}

impl GroupKind {
    const fn tag(self) -> &'static str {
        match self {
            Self::Checkbox => "checkbox",
            Self::Radio => "radio",
        }
    }

    const fn brackets(self) -> bool {
        matches!(self, Self::Checkbox)
    }

    const fn required_on_input() -> bool {
        true
    }
}

pub(super) fn choice_group<M: Msg>(
    name: &FieldName<'_>,
    legend: M,
    options: &[ChoiceOption<'_>],
    kind: GroupKind,
    state: &FieldState<'_>,
) -> Option<Markup> {
    if !options.iter().any(|option| !option.disabled) {
        return None;
    }
    let id = identifier(name);
    let mut out = String::with_capacity(options.len().saturating_mul(96).saturating_add(192));
    open_group(&mut out, &id, legend, state);
    let mut autofocus_pending = state.autofocus;
    for (index, option) in options.iter().enumerate() {
        let option_id = format!("{id}-{index}");
        out.push_str("<label for=\"");
        escape::attr(&mut out, &option_id);
        out.push_str("\"><input type=\"");
        out.push_str(kind.tag());
        out.push_str("\" id=\"");
        escape::attr(&mut out, &option_id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        if kind.brackets() {
            out.push_str("[]");
        }
        out.push_str("\" value=\"");
        escape::attr(&mut out, option.value.as_str());
        out.push('"');
        if option.checked {
            out.push_str(" checked");
        }
        if option.disabled {
            out.push_str(" disabled");
        }
        if GroupKind::required_on_input() && state.required {
            out.push_str(" required");
        }
        if autofocus_pending && !option.disabled {
            out.push_str(" autofocus");
            autofocus_pending = false;
        }
        out.push('>');
        escape::text(&mut out, option.label.as_str());
        out.push_str("</label>");
    }
    described(&mut out, &id, state);
    out.push_str("</fieldset>");
    Some(Markup(out))
}

/// `<div><label for=…>{rótulo}</label>`, com o `*` **fora** do rótulo (não entra no nome acessível).
pub(super) fn open_block(out: &mut String, id: &str, label: impl Msg, required: bool) {
    out.push_str("<div><label for=\"");
    escape::attr(out, id);
    out.push_str("\">");
    escape::text(out, label.as_str());
    out.push_str("</label>");
    if required {
        out.push_str("<span aria-hidden=\"true\">*</span>");
    }
}

/// `required`, atributos globais de edição, `aria-describedby` (ajuda → erro) e `aria-invalid`.
pub(super) fn state_attributes(out: &mut String, id: &str, state: &FieldState<'_>) {
    if let Some(value) = state.spellcheck {
        out.push_str(" spellcheck=\"");
        out.push_str(if value { "true" } else { "false" });
        out.push('"');
    }
    if let Some(value) = state.autocapitalize {
        out.push_str(" autocapitalize=\"");
        out.push_str(value.as_str());
        out.push('"');
    }
    if let Some(value) = state.autocorrect {
        out.push_str(" autocorrect=\"");
        out.push_str(value.as_str());
        out.push('"');
    }
    if state.autofocus {
        out.push_str(" autofocus");
    }
    if state.required {
        out.push_str(" required");
    }
    if state.help.is_some() || state.error.is_some() {
        out.push_str(" aria-describedby=\"");
        if state.help.is_some() {
            escape::attr(out, id);
            out.push_str("-help");
        }
        if state.help.is_some() && state.error.is_some() {
            out.push(' ');
        }
        if state.error.is_some() {
            escape::attr(out, id);
            out.push_str("-error");
        }
        out.push('"');
    }
    if state.error.is_some() {
        out.push_str(" aria-invalid=\"true\"");
    }
    if let Some(description) = state.tool_param {
        out.push_str(" toolparamdescription=\"");
        escape::attr(out, description.as_str());
        out.push('"');
    }
}

/// Os `span` que os ids de `aria-describedby` prometem: ajuda, depois erro.
pub(super) fn described(out: &mut String, id: &str, state: &FieldState<'_>) {
    for (suffix, text) in [("-help", &state.help), ("-error", &state.error)] {
        let Some(text) = text else {
            continue;
        };
        out.push_str("<span id=\"");
        escape::attr(out, id);
        out.push_str(suffix);
        out.push('"');
        if suffix == "-error" {
            out.push_str(" role=\"alert\"");
        }
        out.push('>');
        escape::text(out, text.as_str());
        out.push_str("</span>");
    }
}
