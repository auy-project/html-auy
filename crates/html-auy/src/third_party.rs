//! Porta de terceiros: iframe estrito por padrão e markup confiável só por renderer registrado.
//!
//! Conteúdo de terceiros é dado hostil mesmo quando a origem é conhecida. O caminho padrão é
//! [`ExternalFrame`]: um `<iframe>` tipado com `title` obrigatório, `sandbox` mínimo declarado
//! token a token, `referrerpolicy="no-referrer"` sempre presente e altura reservada contra CLS.
//! Não existe `srcdoc`, `allow`, `name`, `allowfullscreen` nem `on*` na superfície.
//!
//! Quando o conteúdo precisa participar do layout, a única saída é [`RenderRegistry`]: o
//! consumidor registra um renderer no composition root, sob uma [`RenderPolicy`] nomeada com dono,
//! versão de allowlist e gatilho de reavaliação, e recebe [`TrustedMarkup`] de volta. Esse tipo é
//! opaco e tem um único produtor; não há `From<String>`, `Raw`, `|safe` ou `PreEscaped`.
//!
//! O crate não faz I/O, não lê ambiente, não usa relógio, sessão, nonce ou tabela hash: a política
//! é dado validado, não autoridade, e a ordem dos renderers é a ordem de registro.

use crate::markup::{Markup, Render};
use crate::media::Loading;
use crate::msg::Text;
use crate::sealed::Sealed;
use crate::value::{ExternalUrl, HeightPx, WidthPx};
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// Comando de reprodução de todo erro deste módulo.
const REPRODUCE: &str = "repo verify module=html-auy --strict";

/// Token da lista de restrições do atributo `sandbox`.
///
/// O conjunto é fechado: a variante é a única forma de escrever o token, e a ordem canônica é a
/// ordem de declaração (a mesma da especificação usada por `spec/elements.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SandboxToken {
    /// `allow-forms`: permite submeter formulários.
    AllowForms,
    /// `allow-modals`: permite abrir modais do navegador.
    AllowModals,
    /// `allow-orientation-lock`: permite travar a orientação da tela.
    AllowOrientationLock,
    /// `allow-pointer-lock`: permite capturar o ponteiro.
    AllowPointerLock,
    /// `allow-popups`: permite abrir popups.
    AllowPopups,
    /// `allow-popups-to-escape-sandbox`: popups abertos não herdam o sandbox.
    AllowPopupsToEscapeSandbox,
    /// `allow-presentation`: permite iniciar sessões de apresentação.
    AllowPresentation,
    /// `allow-same-origin`: mantém a origem em vez de tratar o conteúdo como opaco.
    AllowSameOrigin,
    /// `allow-scripts`: permite executar script no frame.
    AllowScripts,
    /// `allow-top-navigation`: permite navegar o contexto de topo.
    AllowTopNavigation,
    /// `allow-top-navigation-by-user-activation`: navega o topo só por ativação do usuário.
    AllowTopNavigationByUserActivation,
    /// `allow-downloads`: permite iniciar downloads.
    AllowDownloads,
}

impl SandboxToken {
    /// Todos os tokens, na ordem canônica da declaração.
    pub const ALL: [Self; 12] = [
        Self::AllowForms,
        Self::AllowModals,
        Self::AllowOrientationLock,
        Self::AllowPointerLock,
        Self::AllowPopups,
        Self::AllowPopupsToEscapeSandbox,
        Self::AllowPresentation,
        Self::AllowSameOrigin,
        Self::AllowScripts,
        Self::AllowTopNavigation,
        Self::AllowTopNavigationByUserActivation,
        Self::AllowDownloads,
    ];

    /// O texto do token como aparece no atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AllowForms => "allow-forms",
            Self::AllowModals => "allow-modals",
            Self::AllowOrientationLock => "allow-orientation-lock",
            Self::AllowPointerLock => "allow-pointer-lock",
            Self::AllowPopups => "allow-popups",
            Self::AllowPopupsToEscapeSandbox => "allow-popups-to-escape-sandbox",
            Self::AllowPresentation => "allow-presentation",
            Self::AllowSameOrigin => "allow-same-origin",
            Self::AllowScripts => "allow-scripts",
            Self::AllowTopNavigation => "allow-top-navigation",
            Self::AllowTopNavigationByUserActivation => "allow-top-navigation-by-user-activation",
            Self::AllowDownloads => "allow-downloads",
        }
    }
}

/// Conjunto fechado de tokens de `sandbox`, sem string livre.
///
/// O conjunto vazio é o padrão e o mais restritivo. A inserção deduplica e mantém a ordem
/// canônica de [`SandboxToken`]; `allow-scripts` junto de `allow-same-origin` é recusado porque,
/// nessa combinação, o conteúdo pode remover a própria restrição.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sandbox {
    tokens: Vec<SandboxToken>,
}

impl Sandbox {
    /// Conjunto vazio: todas as restrições do sandbox continuam ativas.
    #[must_use]
    pub const fn empty() -> Self {
        Self { tokens: Vec::new() }
    }

    /// Insere um token, deduplicando e preservando a ordem canônica.
    ///
    /// # Errors
    /// [`ThirdPartyError::code`] `third_party.sandbox.scripts_with_same_origin` quando o conjunto
    /// passaria a conter `allow-scripts` e `allow-same-origin` ao mesmo tempo.
    pub fn insert(mut self, token: SandboxToken) -> Result<Self, ThirdPartyError> {
        if self.tokens.contains(&token) {
            return Ok(self);
        }
        let conflicts = matches!(
            (token, self.tokens.contains(&SandboxToken::AllowScripts)),
            (SandboxToken::AllowSameOrigin, true)
        ) || matches!(
            (token, self.tokens.contains(&SandboxToken::AllowSameOrigin)),
            (SandboxToken::AllowScripts, true)
        );
        if conflicts {
            return Err(ThirdPartyError::sandbox_conflict());
        }
        self.tokens.push(token);
        self.tokens.sort();
        Ok(self)
    }

    /// Tokens declarados, na ordem canônica.
    #[must_use]
    pub fn tokens(&self) -> &[SandboxToken] {
        &self.tokens
    }

    /// Quantidade de tokens declarados.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.tokens.len()
    }

    /// `true` quando nenhum token foi declarado.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
}

/// Frame de terceiro: a porta padrão para conteúdo externo.
///
/// Emite um `<iframe>` tipado com `src`, `title` e `height` obrigatórios, `sandbox` sempre
/// presente, `referrerpolicy="no-referrer"` sempre, e `width`/`loading` opcionais. O atributo
/// `sandbox` vazio é explícito: significa "nenhuma permissão extra".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalFrame {
    src: ExternalUrl<'static>,
    title: Text<'static>,
    height: HeightPx,
    width: Option<WidthPx>,
    sandbox: Sandbox,
    loading: Option<Loading>,
}

impl ExternalFrame {
    /// Frame estrito com origem externa, título descritivo e altura reservada.
    ///
    /// # Errors
    /// [`ThirdPartyError::code`] `third_party.frame.title_empty` quando o título é vazio: o
    /// `title` é o nome acessível do frame e não pode ser herdado de texto externo.
    pub const fn new(
        src: ExternalUrl<'static>,
        title: Text<'static>,
        height: HeightPx,
    ) -> Result<Self, ThirdPartyError> {
        if title.as_str().is_empty() {
            return Err(ThirdPartyError::title_empty());
        }
        Ok(Self {
            src,
            title,
            height,
            width: None,
            sandbox: Sandbox::empty(),
            loading: None,
        })
    }

    /// Declara a largura reservada.
    #[must_use]
    pub const fn width(mut self, width: WidthPx) -> Self {
        self.width = Some(width);
        self
    }

    /// Substitui o conjunto de permissões do sandbox (vazio por padrão).
    #[must_use]
    pub fn sandbox(mut self, sandbox: Sandbox) -> Self {
        self.sandbox = sandbox;
        self
    }

    /// Declara a dica de carregamento.
    #[must_use]
    pub const fn loading(mut self, loading: Loading) -> Self {
        self.loading = Some(loading);
        self
    }

    /// O HTML do frame, com atributos na ordem canônica.
    #[must_use]
    pub fn render(&self) -> Markup {
        Markup::from_render(self)
    }
}
impl Sealed for ExternalFrame {}

impl Render for ExternalFrame {
    fn render_to(&self, out: &mut String) {
        out.push_str("<iframe src=\"");
        self.src.write_attr(out);
        out.push_str("\" title=\"");
        crate::escape::attr(out, self.title.as_str());
        out.push('"');
        if let Some(width) = self.width {
            out.push_str(" width=\"");
            crate::numeric::write_u64(out, u64::from(width.get()));
            out.push('"');
        }
        out.push_str(" height=\"");
        crate::numeric::write_u64(out, u64::from(self.height.get()));
        out.push_str("\" sandbox=\"");
        for (position, token) in self.sandbox.tokens().iter().enumerate() {
            if position > 0 {
                out.push(' ');
            }
            out.push_str(token.as_str());
        }
        out.push('"');
        if let Some(loading) = self.loading {
            out.push_str(" loading=\"");
            out.push_str(loading.as_str());
            out.push('"');
        }
        out.push_str(" referrerpolicy=\"no-referrer\"></iframe>");
    }
}

/// Markup confiável já selado por um renderer registrado.
///
/// O campo é privado e não existe conversão a partir de `String`, `&str` ou [`Markup`]: o único
/// produtor é [`RenderRegistry::render`]. O tipo é uma afirmação sobre a origem do bytes, não um
/// sanitizador nem autorização para efeito algum.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrustedMarkup(Markup);

impl TrustedMarkup {
    /// O markup confiável como referência.
    #[must_use]
    pub const fn as_markup(&self) -> &Markup {
        &self.0
    }

    /// Consome e devolve o [`Markup`] interno.
    #[must_use]
    pub fn into_markup(self) -> Markup {
        self.0
    }
}

impl Sealed for TrustedMarkup {}

impl Render for TrustedMarkup {
    fn render_to(&self, out: &mut String) {
        self.0.render_to(out);
    }
}

/// Conteúdo externo cru entregue a um renderer registrado.
///
/// É dado de entrada, não markup confiável: não implementa [`Render`] e não entra na árvore de
/// saída sem passar por [`RenderRegistry::render`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalHtml<'a>(&'a str);

impl<'a> ExternalHtml<'a> {
    /// Envolve os bytes recebidos do terceiro.
    #[must_use]
    pub const fn new(input: &'a str) -> Self {
        Self(input)
    }

    /// O conteúdo como veio.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

/// Política nomeada de um renderer: nome, dono, versão da allowlist e gatilho de reavaliação.
///
/// Os quatro campos são fechados e validados na construção; nome e dono são auditoria, não
/// autorização. A política viaja com o renderer no registro, mas não escolhe verbo, rota, asset,
/// permissão ou cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderPolicy<'a> {
    name: &'a str,
    owner: &'a str,
    allowlist_version: &'a str,
    revalidate_when: &'a str,
}

impl<'a> RenderPolicy<'a> {
    /// Política válida: cada campo tem 1 a 64 bytes do alfabeto `[a-z0-9._-]`, começando por
    /// letra ou dígito.
    ///
    /// # Errors
    /// [`ThirdPartyError::code`] `third_party.policy.invalid` quando algum campo é vazio, longo
    /// demais ou contém caractere fora do alfabeto fechado.
    pub fn new(
        name: &'a str,
        owner: &'a str,
        allowlist_version: &'a str,
        revalidate_when: &'a str,
    ) -> Result<Self, ThirdPartyError> {
        if !valid_policy_value(name)
            || !valid_policy_value(owner)
            || !valid_policy_value(allowlist_version)
            || !valid_policy_value(revalidate_when)
        {
            return Err(ThirdPartyError::invalid_policy());
        }
        Ok(Self {
            name,
            owner,
            allowlist_version,
            revalidate_when,
        })
    }

    /// Nome curto do renderer, único no registro.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// Dono da política; dado de auditoria.
    #[must_use]
    pub const fn owner(&self) -> &'a str {
        self.owner
    }

    /// Versão da allowlist usada pelo renderer.
    #[must_use]
    pub const fn allowlist_version(&self) -> &'a str {
        self.allowlist_version
    }

    /// Condição que obriga reavaliar a política.
    #[must_use]
    pub const fn revalidate_when(&self) -> &'a str {
        self.revalidate_when
    }
}

/// Registro de renderers de terceiros do composition root.
///
/// É a única porta que produz [`TrustedMarkup`]. A busca é linear e determinística, na ordem de
/// registro; não há tabela hash nem resolução por origem, domínio ou HTTPS.
#[derive(Debug)]
pub struct RenderRegistry<'a> {
    entries: Vec<RegistryEntry<'a>>,
}

#[derive(Debug)]
struct RegistryEntry<'a> {
    policy: RenderPolicy<'a>,
    renderer: fn(ExternalHtml<'_>) -> Result<Markup, ThirdPartyError>,
}

impl<'a> RenderRegistry<'a> {
    /// Registro vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Registra um renderer sob uma política nomeada.
    ///
    /// # Errors
    /// [`ThirdPartyError::code`] `third_party.registry.duplicate_name` quando o nome já está
    /// registrado; o registro existente não é substituído.
    pub fn register(
        mut self,
        policy: RenderPolicy<'a>,
        renderer: fn(ExternalHtml<'_>) -> Result<Markup, ThirdPartyError>,
    ) -> Result<Self, ThirdPartyError> {
        if self
            .entries
            .iter()
            .any(|entry| entry.policy.name() == policy.name())
        {
            return Err(ThirdPartyError::duplicate_name());
        }
        self.entries.push(RegistryEntry { policy, renderer });
        Ok(self)
    }

    /// Executa o renderer registrado sob `name` e sela o resultado.
    ///
    /// # Errors
    /// [`ThirdPartyError::code`] `third_party.registry.unknown_name` quando `name` não está no
    /// registro; o erro do renderer é propagado sem alteração.
    pub fn render(
        &self,
        name: &str,
        input: ExternalHtml<'_>,
    ) -> Result<TrustedMarkup, ThirdPartyError> {
        let Some(entry) = self
            .entries
            .iter()
            .find(|entry| entry.policy.name() == name)
        else {
            return Err(ThirdPartyError::unknown_name());
        };
        (entry.renderer)(input).map(TrustedMarkup)
    }

    /// Nomes registrados, na ordem de registro.
    pub fn names(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.entries.iter().map(|entry| entry.policy.name())
    }
}

impl Default for RenderRegistry<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Erro estruturado da porta de terceiros: código fechado, sem valor do chamador na mensagem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    const fn title_empty() -> Self {
        Self::new(
            "third_party.frame.title_empty",
            "O frame externo não tem título.",
            "Forneça um título descritivo: ele é o nome acessível do frame.",
        )
    }

    const fn sandbox_conflict() -> Self {
        Self::new(
            "third_party.sandbox.scripts_with_same_origin",
            "O sandbox combina allow-scripts com allow-same-origin.",
            "Remova um dos dois: juntos, o conteúdo pode desfazer o sandbox.",
        )
    }

    const fn invalid_policy() -> Self {
        Self::new(
            "third_party.policy.invalid",
            "A política de renderização tem campo inválido.",
            "Use de 1 a 64 bytes de [a-z0-9._-], começando por letra ou dígito.",
        )
    }

    const fn duplicate_name() -> Self {
        Self::new(
            "third_party.registry.duplicate_name",
            "Já existe um renderer com esse nome.",
            "Use um nome único por renderer registrado.",
        )
    }

    const fn unknown_name() -> Self {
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

fn valid_policy_value(value: &str) -> bool {
    if value.is_empty() || value.len() > 64 {
        return false;
    }
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}
