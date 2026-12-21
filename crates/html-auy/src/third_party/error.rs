//! Erro estruturado da porta de terceiros.

use core::fmt;

const REPRODUCE: &str = "repo verify module=html-auy --strict";

/// Erro estruturado da porta de terceiros: código fechado, sem valor do chamador na mensagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThirdPartyError {
    code: &'static str,
    message: &'static str,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl ThirdPartyError {
    const fn new(code: &'static str, message: &'static str, hint: &'static str) -> Self {
        Self {
            code,
            message,
            reproduce: REPRODUCE,
            hint,
            retryable: false,
        }
    }

    pub(super) const fn title_empty() -> Self {
        Self::new(
            "third_party.frame.title_empty",
            "O frame externo não tem título.",
            "Forneça um título descritivo: ele é o nome acessível do frame.",
        )
    }

    pub(super) const fn sandbox_conflict() -> Self {
        Self::new(
            "third_party.sandbox.scripts_with_same_origin",
            "O sandbox combina allow-scripts com allow-same-origin.",
            "Remova um dos dois: juntos, o conteúdo pode desfazer o sandbox.",
        )
    }

    pub(super) const fn invalid_policy() -> Self {
        Self::new(
            "third_party.policy.invalid",
            "A política de renderização tem campo inválido.",
            "Use de 1 a 64 bytes de [a-z0-9._-], começando por letra ou dígito.",
        )
    }

    pub(super) const fn duplicate_name() -> Self {
        Self::new(
            "third_party.registry.duplicate_name",
            "Já existe um renderer com esse nome.",
            "Use um nome único por renderer registrado.",
        )
    }

    pub(super) const fn unknown_name() -> Self {
        Self::new(
            "third_party.registry.unknown_name",
            "Não há renderer registrado com esse nome.",
            "Registre o nome com RenderRegistry::register antes de renderizar.",
        )
    }

    /// Código fechado do erro; nunca contém dado do chamador.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem curta e estável.
    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }

    /// Comando que reproduz a verificação do módulo.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// Próximo passo determinístico, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }

    /// Sempre `false`: o chamador precisa mudar a entrada, não tentar de novo.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

impl fmt::Display for ThirdPartyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}
