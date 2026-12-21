//! Campos de formulário: um controle, seu rótulo e o `aria-*` que a acessibilidade exige.

use crate::agent::ToolParamDescription;
use crate::escape;
use crate::markup::Markup;
use crate::msg::{Msg, Text};
use crate::semantic::{
    SemanticError, SemanticNature, SemanticNode, SemanticNodeInput, SemanticStatus,
};
use crate::value::{AttrVal, Autocomplete, ColorValue, FieldName, RangeValue};
use alloc::string::String;

mod helpers;
mod types;
use helpers::{
    GroupKind, autocomplete_attr, choice_group, described, identifier, open_block, state_attributes,
};
pub use types::*;

/// Estado do campo: valor, obrigatoriedade, erro e ajuda.
#[derive(Debug, Clone)]
pub struct FieldState<'a> {
    pub(super) value: AttrVal<'a>,
    pub(super) required: bool,
    pub(super) checked: bool,
    pub(super) error: Option<Text<'a>>,
    pub(super) help: Option<Text<'a>>,
    pub(super) autocomplete: Option<Autocomplete<'a>>,
    pub(super) tool_param: Option<ToolParamDescription<'a>>,
}

impl<'a> FieldState<'a> {
    /// Campo com o valor atual (vazio quando não há).
    #[must_use]
    pub const fn new(value: AttrVal<'a>) -> Self {
        Self {
            value,
            required: false,
            checked: false,
            error: None,
            help: None,
            autocomplete: None,
            tool_param: None,
        }
    }

    /// Marca o campo como obrigatório (`required` + `*` fora do rótulo).
    #[must_use]
    pub const fn required(mut self, yes: bool) -> Self {
        self.required = yes;
        self
    }

    /// Estado de `checkbox`/`radio` (`checked`).
    #[must_use]
    pub const fn checked(mut self, yes: bool) -> Self {
        self.checked = yes;
        self
    }

    /// Token de `autocomplete` validado.
    #[must_use]
    pub const fn autocomplete(mut self, value: Autocomplete<'a>) -> Self {
        self.autocomplete = Some(value);
        self
    }

    /// Mensagem de erro (liga `aria-invalid` e `aria-describedby`).
    #[must_use]
    pub const fn error(mut self, text: Text<'a>) -> Self {
        self.error = Some(text);
        self
    }

    /// Texto de ajuda ligado por `aria-describedby`.
    #[must_use]
    pub const fn help(mut self, text: Text<'a>) -> Self {
        self.help = Some(text);
        self
    }

    /// Descrição do parâmetro `WebMCP` emitida no controle.
    #[must_use]
    pub const fn tool_param(mut self, description: ToolParamDescription<'a>) -> Self {
        self.tool_param = Some(description);
        self
    }

    /// Nó semântico do campo: a mesma identidade que o markup emite.
    ///
    /// O valor do nó é um vocabulário fixo que nunca expõe o dado do usuário:
    /// `marcado`/`desmarcado` para [`SemanticNature::Boolean`] e `preenchido`/`vazio`
    /// para o resto. Erro do campo vira [`SemanticStatus::Error`].
    ///
    /// # Errors
    ///
    /// Devolve `semantic.contract` quando `id`, `name`, `value` ou `lang` falham.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "mesmo contrato dos outros campos: o nome é consumido na construção do id"
    )]
    pub fn semantic(
        &self,
        name: FieldName<'_>,
        label: Text<'_>,
        nature: SemanticNature,
        lang: &str,
    ) -> Result<SemanticNode, SemanticError> {
        let value = match nature {
            SemanticNature::Boolean => {
                if self.checked {
                    "marcado"
                } else {
                    "desmarcado"
                }
            }
            _ if self.value.as_str().is_empty() => "vazio",
            _ => "preenchido",
        };
        let mut input =
            SemanticNodeInput::new(identifier(&name), label.as_str(), nature, value, lang);
        if self.error.is_some() {
            input = input.status(SemanticStatus::Error);
        }
        SemanticNode::try_new(input)
    }
}

/// Campos do crate: `label` + `id` + `aria-*` decididos juntos, nunca à mão.
pub struct Field;

impl Field {
    /// `<input type="text">` com rótulo, ajuda e erro ligados.
    #[must_use]
    pub fn text<M: Msg>(name: FieldName<'_>, label: M, state: &FieldState<'_>) -> Markup {
        Self::input(name, label, InputType::Text, state)
    }

    /// `<input type="{kind}">` com o mesmo contrato de [`Field::text`].
    ///
    /// `InputType` não contém `Color` nem `Range`: esses valores exigem [`Self::color`] e
    /// [`Self::range`]. A ausência do variante é a garantia, não uma convenção documental.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn input<M: Msg>(
        name: FieldName<'_>,
        label: M,
        kind: InputType,
        state: &FieldState<'_>,
    ) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(192);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<input type=\"");
        out.push_str(kind.as_str());
        out.push_str("\" id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push_str("\" value=\"");
        escape::attr(&mut out, state.value.as_str());
        out.push('"');
        autocomplete_attr(&mut out, state);
        state_attributes(&mut out, &id, state);
        out.push('>');
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// `<input type="color">` com valor validado (`#rrggbb` ou `rgb(r, g, b)`).
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn color<M: Msg>(
        name: FieldName<'_>,
        label: M,
        color: ColorValue,
        state: &FieldState<'_>,
    ) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(192);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<input type=\"color\" id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push_str("\" value=\"");
        escape::attr(&mut out, color.as_str());
        out.push('"');
        autocomplete_attr(&mut out, state);
        state_attributes(&mut out, &id, state);
        out.push('>');
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// `<input type="range">` com limites validados (`min <= max`, `step > 0`).
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn range<M: Msg>(
        name: FieldName<'_>,
        label: M,
        range: RangeValue,
        state: &FieldState<'_>,
    ) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(256);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<input type=\"range\" id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push_str("\" value=\"");
        escape::attr(&mut out, state.value.as_str());
        out.push('"');
        range.write_attrs(&mut out);
        autocomplete_attr(&mut out, state);
        state_attributes(&mut out, &id, state);
        out.push('>');
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// `<select>` com opções como dado: valor, rótulo e `selected`/`disabled` por opção.
    ///
    /// Devolve `None` quando não há nenhuma opção selecionável (lista vazia ou todas `disabled`) —
    /// a mesma regra que o macro `html!` cobra via `select_has_selectable_option`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn select<M: Msg>(
        name: FieldName<'_>,
        label: M,
        options: &[SelectOption<'_>],
        state: &FieldState<'_>,
    ) -> Option<Markup> {
        if !options.iter().any(|option| !option.disabled) {
            return None;
        }
        let id = identifier(&name);
        let mut out = String::with_capacity(options.len().saturating_mul(64).saturating_add(192));
        open_block(&mut out, &id, label, state.required);
        out.push_str("<select id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push('"');
        autocomplete_attr(&mut out, state);
        state_attributes(&mut out, &id, state);
        out.push('>');
        for option in options {
            out.push_str("<option value=\"");
            escape::attr(&mut out, option.value.as_str());
            out.push('"');
            if option.selected {
                out.push_str(" selected");
            }
            if option.disabled {
                out.push_str(" disabled");
            }
            out.push('>');
            escape::text(&mut out, option.label.as_str());
            out.push_str("</option>");
        }
        out.push_str("</select>");
        described(&mut out, &id, state);
        out.push_str("</div>");
        Some(Markup(out))
    }

    /// `<textarea>` com o mesmo contrato de `text`.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn textarea<M: Msg>(name: FieldName<'_>, label: M, state: &FieldState<'_>) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(192);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<textarea id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push('"');
        autocomplete_attr(&mut out, state);
        state_attributes(&mut out, &id, state);
        out.push('>');
        escape::text(&mut out, state.value.as_str());
        out.push_str("</textarea>");
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// `<input type="file">`; `value` não é emitido (arquivo não é preenchido pelo servidor).
    ///
    /// `accept` é obrigatório e tipado: o formulário que recebe arquivo deve ser
    /// [`crate::form::Encoding::Multipart`].
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn file<M: Msg>(
        name: FieldName<'_>,
        label: M,
        accept: Accept,
        multiple: bool,
        state: &FieldState<'_>,
    ) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(192);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<input type=\"file\" id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push('"');
        out.push_str(" accept=\"");
        out.push_str(accept.as_str());
        out.push('"');
        if multiple {
            out.push_str(" multiple");
        }
        state_attributes(&mut out, &id, state);
        out.push('>');
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// `<input type="checkbox">` com um único rótulo.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn checkbox<M: Msg>(name: FieldName<'_>, label: M, state: &FieldState<'_>) -> Markup {
        let id = identifier(&name);
        let mut out = String::with_capacity(192);
        open_block(&mut out, &id, label, state.required);
        out.push_str("<input type=\"checkbox\" id=\"");
        escape::attr(&mut out, &id);
        out.push_str("\" name=\"");
        escape::attr(&mut out, name.as_str());
        out.push('"');
        if !state.value.as_str().is_empty() {
            out.push_str(" value=\"");
            escape::attr(&mut out, state.value.as_str());
            out.push('"');
        }
        if state.checked {
            out.push_str(" checked");
        }
        state_attributes(&mut out, &id, state);
        out.push('>');
        described(&mut out, &id, state);
        out.push_str("</div>");
        Markup(out)
    }

    /// Grupo de checkboxes com `fieldset`/`legend`; `None` sem opção selecionável.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn checkbox_group<M: Msg>(
        name: FieldName<'_>,
        legend: M,
        options: &[ChoiceOption<'_>],
        state: &FieldState<'_>,
    ) -> Option<Markup> {
        choice_group(&name, legend, options, GroupKind::Checkbox, state)
    }

    /// Grupo de radios com `fieldset`/`legend`; `None` sem opção selecionável.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "o `FieldName` é consumo: evita clonar o `Cow` do chamador"
    )]
    #[must_use]
    pub fn radio_group<M: Msg>(
        name: FieldName<'_>,
        legend: M,
        options: &[ChoiceOption<'_>],
        state: &FieldState<'_>,
    ) -> Option<Markup> {
        choice_group(&name, legend, options, GroupKind::Radio, state)
    }
}
