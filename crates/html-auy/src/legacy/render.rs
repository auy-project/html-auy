//! Renderização explícita de script, estilo e atributo `style` legados.

use super::policy::{LegacyError, LegacyKind, LegacyPolicy, LegacyReport, LegacyWarning};
use crate::{escape, markup::Markup};
use alloc::string::String;

/// `<script>` inline explicitamente legado.
#[derive(Clone, Debug)]
pub struct InlineScript<'a> {
    code: &'a str,
    policy: LegacyPolicy,
}

impl<'a> InlineScript<'a> {
    /// Cria o script; a política é obrigatória.
    #[must_use]
    pub const fn new(code: &'a str, policy: LegacyPolicy) -> Self {
        Self { code, policy }
    }

    /// Renderiza e registra o aviso.
    ///
    /// # Errors
    /// [`LegacyError::code`] `legacy.inline.script_close` quando o código contém `</script`.
    pub fn render(&self, report: &mut LegacyReport) -> Result<Markup, LegacyError> {
        if contains_ascii_case_insensitive(self.code, "</script") {
            return Err(LegacyError::script_close());
        }
        let mut out = String::with_capacity(self.code.len().saturating_add(64));
        out.push_str("<script data-auy-legacy=\"inline\"");
        if let Some(nonce) = self.policy.nonce_value() {
            out.push_str(" nonce=\"");
            escape::attr(&mut out, nonce);
            out.push('"');
        }
        out.push('>');
        out.push_str(self.code);
        out.push_str("</script>");
        report.push(LegacyWarning::from_policy(LegacyKind::Script, &self.policy));
        Ok(Markup(out))
    }
}

/// `<style>` inline explicitamente legado.
#[derive(Clone, Debug)]
pub struct InlineStyle<'a> {
    css: &'a str,
    policy: LegacyPolicy,
}

impl<'a> InlineStyle<'a> {
    /// Cria o estilo; a política é obrigatória.
    #[must_use]
    pub const fn new(css: &'a str, policy: LegacyPolicy) -> Self {
        Self { css, policy }
    }

    /// Renderiza e registra o aviso.
    ///
    /// # Errors
    /// [`LegacyError::code`] `legacy.inline.style_close` quando o CSS contém `</style`.
    pub fn render(&self, report: &mut LegacyReport) -> Result<Markup, LegacyError> {
        if contains_ascii_case_insensitive(self.css, "</style") {
            return Err(LegacyError::style_close());
        }
        let mut out = String::with_capacity(self.css.len().saturating_add(48));
        out.push_str("<style data-auy-legacy=\"inline\"");
        if let Some(nonce) = self.policy.nonce_value() {
            out.push_str(" nonce=\"");
            escape::attr(&mut out, nonce);
            out.push('"');
        }
        out.push('>');
        out.push_str(self.css);
        out.push_str("</style>");
        report.push(LegacyWarning::from_policy(LegacyKind::Style, &self.policy));
        Ok(Markup(out))
    }
}

/// Atributo `style="…"` explicitamente legado, para adaptadores de shell.
#[derive(Clone, Debug)]
pub struct StyleAttribute<'a> {
    declarations: &'a str,
    policy: LegacyPolicy,
}

impl<'a> StyleAttribute<'a> {
    /// Cria o atributo; a política é obrigatória.
    #[must_use]
    pub const fn new(declarations: &'a str, policy: LegacyPolicy) -> Self {
        Self {
            declarations,
            policy,
        }
    }

    /// Política declarada, para o header CSP.
    #[must_use]
    pub const fn policy(&self) -> &LegacyPolicy {
        &self.policy
    }

    /// Renderiza `style="…"` escapado e registra o aviso.
    ///
    /// O retorno é um fragmento de atributo, não um elemento: use apenas no adaptador que
    /// monta o shell legado.
    #[must_use]
    pub fn render(&self, report: &mut LegacyReport) -> String {
        let mut out = String::from("style=\"");
        escape::attr(&mut out, self.declarations);
        out.push('"');
        report.push(LegacyWarning::from_policy(
            LegacyKind::StyleAttribute,
            &self.policy,
        ));
        out
    }
}

impl crate::sealed::Sealed for StyleAttribute<'_> {}
impl crate::value::AttrValue for StyleAttribute<'_> {
    fn write_attr(&self, out: &mut String) {
        escape::attr(out, self.declarations);
    }
}

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let needle = needle.as_bytes();
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}
