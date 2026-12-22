//! `<form>`: o único elemento que `html!` recusa, porque exige CSRF por tipo.

use crate::agent::{ToolDescription, ToolId};
use crate::escape;
use crate::markup::Markup;
use crate::value::{Class, LUrl};
use alloc::string::String;

/// Ação do formulário (`action`): caminho interno já validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action<'a>(LUrl<'a>);

impl<'a> Action<'a> {
    /// Envolve a URL de destino.
    #[must_use]
    pub const fn new(url: LUrl<'a>) -> Self {
        Self(url)
    }

    /// A URL emitida.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Método HTTP do formulário. O token mora **no método**: `Post`/`Put`/`Patch`/`Delete` não
/// existem sem `CsrfToken`, e `Get` não pede um (formulário de busca não inventa token).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method<'a> {
    /// `get`: tudo na query string, sem token.
    Get,
    /// `post`.
    Post(CsrfToken<'a>),
    /// `post` + `_method=put`.
    Put(CsrfToken<'a>),
    /// `post` + `_method=patch`.
    Patch(CsrfToken<'a>),
    /// `post` + `_method=delete`.
    Delete(CsrfToken<'a>),
}

impl<'a> Method<'a> {
    /// O valor de `method` no elemento.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Post(_) | Self::Put(_) | Self::Patch(_) | Self::Delete(_) => "post",
        }
    }

    /// O valor de `_method`, quando o método não é `get` nem `post`.
    #[must_use]
    pub const fn hidden(&self) -> Option<&'static str> {
        match self {
            Self::Get | Self::Post(_) => None,
            Self::Put(_) => Some("put"),
            Self::Patch(_) => Some("patch"),
            Self::Delete(_) => Some("delete"),
        }
    }

    /// O token exigido pelo método (`None` em `get`).
    const fn token(self) -> Option<CsrfToken<'a>> {
        match self {
            Self::Get => None,
            Self::Post(token) | Self::Put(token) | Self::Patch(token) | Self::Delete(token) => {
                Some(token)
            }
        }
    }
}

/// Método de formulário com arquivo: `GET` e `DELETE` não são upload.
///
/// `GET` enviaria os campos na query string, fora do corpo multipart; `DELETE` não
/// representa envio de arquivo. `Put` e `Patch` continuam emitindo `POST` + `_method`,
/// porque navegadores só enviam `multipart/form-data` em `POST`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UploadMethod<'a> {
    /// `post` com `multipart/form-data`.
    Post(CsrfToken<'a>),
    /// `post` + `_method=put` com `multipart/form-data`.
    Put(CsrfToken<'a>),
    /// `post` + `_method=patch` com `multipart/form-data`.
    Patch(CsrfToken<'a>),
}

impl<'a> UploadMethod<'a> {
    /// Converte um método geral; `Get` e `Delete` não viram upload.
    #[must_use]
    pub const fn new(method: Method<'a>) -> Option<Self> {
        match method {
            Method::Post(token) => Some(Self::Post(token)),
            Method::Put(token) => Some(Self::Put(token)),
            Method::Patch(token) => Some(Self::Patch(token)),
            Method::Get | Method::Delete(_) => None,
        }
    }

    /// O método de formulário correspondente.
    #[must_use]
    pub const fn method(self) -> Method<'a> {
        match self {
            Self::Post(token) => Method::Post(token),
            Self::Put(token) => Method::Put(token),
            Self::Patch(token) => Method::Patch(token),
        }
    }
}

/// Token CSRF já decidido pelo consumidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CsrfToken<'a>(&'a str);

impl<'a> CsrfToken<'a> {
    /// `None` para token vazio: formulário sem CSRF não compila.
    #[must_use]
    pub const fn new(token: &'a str) -> Option<Self> {
        if token.is_empty() {
            None
        } else {
            Some(Self(token))
        }
    }

    /// O valor do campo `_token`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

/// Chave de submissão idempotente: o servidor a valida e rejeita replay.
///
/// O crate só emite o campo `_submit`; a política de uso único é do handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubmitKey<'a>(&'a str);

impl<'a> SubmitKey<'a> {
    /// `None` para chave vazia.
    #[must_use]
    pub const fn new(key: &'a str) -> Option<Self> {
        if key.is_empty() {
            None
        } else {
            Some(Self(key))
        }
    }

    /// O valor do campo `_submit`.
    #[must_use]
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

/// Codificação do corpo do formulário (`enctype`).
///
/// Formulário com `<input type="file">` exige [`Encoding::Multipart`]: em
/// `urlencoded` o navegador envia só o nome do arquivo, nunca os bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// `application/x-www-form-urlencoded`, o padrão do navegador.
    UrlEncoded,
    /// `multipart/form-data`.
    Multipart,
}

impl Encoding {
    /// O valor de `enctype`, quando precisa ser emitido.
    const fn as_str(self) -> Option<&'static str> {
        match self {
            Self::UrlEncoded => None,
            Self::Multipart => Some("multipart/form-data"),
        }
    }
}

/// O `<form>`: `Form::open(ação, método, filhos)`.
///
/// Só existe por esta porta: o elemento não é do vocabulário de `html!`
/// (invariante `form_requires_csrf`), e o método carrega o token.
pub struct Form;

impl Form {
    /// Emite `<form>` com o token e o `_method` que o método exige.
    #[must_use]
    pub fn open(action: &Action<'_>, method: Method<'_>, children: Markup) -> Markup {
        Self::open_inner(
            action,
            method,
            None,
            children,
            None,
            None,
            Encoding::UrlEncoded,
        )
    }

    /// Como [`Form::open`], com a classe canônica do formulário.
    #[must_use]
    pub fn open_with_class(
        action: &Action<'_>,
        method: Method<'_>,
        class: &Class,
        children: Markup,
    ) -> Markup {
        Self::open_inner(
            action,
            method,
            None,
            children,
            None,
            Some(class),
            Encoding::UrlEncoded,
        )
    }

    /// Como [`Form::open`], mas acrescenta o campo `_submit` para métodos não-GET.
    ///
    /// A chave deve ser única por submissão e validada no servidor; replay com o mesmo corpo
    /// retorna o resultado original (`303`), replay com corpo diferente retorna `409`.
    #[must_use]
    pub fn open_with_submit(
        action: &Action<'_>,
        method: Method<'_>,
        submit: &SubmitKey<'_>,
        children: Markup,
    ) -> Markup {
        Self::open_inner(
            action,
            method,
            Some(submit),
            children,
            None,
            None,
            Encoding::UrlEncoded,
        )
    }

    /// Como [`Form::open`], com `enctype="multipart/form-data"`.
    ///
    /// Obrigatório quando o formulário contém [`crate::field::Field::file`]. Usa
    /// [`UploadMethod`], que exclui `GET` e `DELETE`.
    #[must_use]
    pub fn upload(action: &Action<'_>, method: UploadMethod<'_>, children: Markup) -> Markup {
        Self::open_inner(
            action,
            method.method(),
            None,
            children,
            None,
            None,
            Encoding::Multipart,
        )
    }

    /// Como [`Form::upload`], com a classe canônica do formulário.
    #[must_use]
    pub fn upload_with_class(
        action: &Action<'_>,
        method: UploadMethod<'_>,
        class: &Class,
        children: Markup,
    ) -> Markup {
        Self::open_inner(
            action,
            method.method(),
            None,
            children,
            None,
            Some(class),
            Encoding::Multipart,
        )
    }

    /// Como [`Form::upload`], mas acrescenta o campo `_submit` para submissão única.
    ///
    /// Use em uploads que criam recurso ou consomem URL assinada; o servidor valida replay
    /// (`303` igual / `409` divergente) como em [`Form::open_with_submit`].
    #[must_use]
    pub fn upload_with_submit(
        action: &Action<'_>,
        method: UploadMethod<'_>,
        submit: &SubmitKey<'_>,
        children: Markup,
    ) -> Markup {
        Self::open_inner(
            action,
            method.method(),
            Some(submit),
            children,
            None,
            None,
            Encoding::Multipart,
        )
    }

    /// Ferramenta `WebMCP` declarada: `toolname` e `tooldescription` no formulário.
    ///
    /// A origem exposta (`exposedTo`/`fromOrigins`) é do adaptador/manifesto e não é emitida
    /// aqui; o chamador não a escolhe.
    #[must_use]
    pub const fn tool<'a>(id: ToolId<'a>, description: ToolDescription<'a>) -> ToolForm<'a> {
        ToolForm { id, description }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "espelha os atributos opcionais do `<form>`; agrupar esconderia a ordem fixa"
    )]
    fn open_inner(
        action: &Action<'_>,
        method: Method<'_>,
        submit: Option<&SubmitKey<'_>>,
        children: Markup,
        tool: Option<(&ToolId<'_>, &ToolDescription<'_>)>,
        class: Option<&Class>,
        encoding: Encoding,
    ) -> Markup {
        let children = children.into_string();
        let mut out = String::with_capacity(64usize.saturating_add(children.len()));
        out.push_str("<form method=\"");
        out.push_str(method.as_str());
        out.push_str("\" action=\"");
        escape::attr(&mut out, action.as_str());
        out.push('"');
        if let Some(enctype) = encoding.as_str() {
            out.push_str(" enctype=\"");
            out.push_str(enctype);
            out.push('"');
        }
        if let Some(class) = class
            && !class.is_empty()
        {
            out.push_str(" class=\"");
            for (index, token) in class.tokens().iter().enumerate() {
                if index > 0 {
                    out.push(' ');
                }
                escape::attr(&mut out, token);
            }
            out.push('"');
        }
        if let Some((id, description)) = tool {
            out.push_str(" toolname=\"");
            escape::attr(&mut out, id.as_str());
            out.push_str("\" tooldescription=\"");
            escape::attr(&mut out, description.as_str());
            out.push('"');
        }
        out.push('>');
        if let Some(token) = method.token() {
            out.push_str("<input type=\"hidden\" name=\"_token\" value=\"");
            escape::attr(&mut out, token.as_str());
            out.push_str("\">");
        }
        if let Some(hidden) = method.hidden() {
            out.push_str("<input type=\"hidden\" name=\"_method\" value=\"");
            out.push_str(hidden);
            out.push_str("\">");
        }
        if method.token().is_some()
            && let Some(submit) = submit
        {
            out.push_str("<input type=\"hidden\" name=\"_submit\" value=\"");
            escape::attr(&mut out, submit.as_str());
            out.push_str("\">");
        }
        out.push_str(&children);
        out.push_str("</form>");
        Markup(out)
    }
}
/// Formulário com ferramenta `WebMCP` tipada, criado por [`Form::tool`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolForm<'a> {
    id: ToolId<'a>,
    description: ToolDescription<'a>,
}

impl ToolForm<'_> {
    /// Emite o formulário com `toolname`/`tooldescription`, CSRF e `_method`.
    #[must_use]
    pub fn open(&self, action: &Action<'_>, method: Method<'_>, children: Markup) -> Markup {
        Form::open_inner(
            action,
            method,
            None,
            children,
            Some((&self.id, &self.description)),
            None,
            Encoding::UrlEncoded,
        )
    }

    /// Como [`ToolForm::open`], com `_submit` para métodos não-GET.
    #[must_use]
    pub fn open_with_submit(
        &self,
        action: &Action<'_>,
        method: Method<'_>,
        submit: &SubmitKey<'_>,
        children: Markup,
    ) -> Markup {
        Form::open_inner(
            action,
            method,
            Some(submit),
            children,
            Some((&self.id, &self.description)),
            None,
            Encoding::UrlEncoded,
        )
    }

    /// Formulário de ferramenta com `multipart/form-data`; `GET`/`DELETE` não compilam.
    #[must_use]
    pub fn upload(
        &self,
        action: &Action<'_>,
        method: UploadMethod<'_>,
        children: Markup,
    ) -> Markup {
        Form::open_inner(
            action,
            method.method(),
            None,
            children,
            Some((&self.id, &self.description)),
            None,
            Encoding::Multipart,
        )
    }

    /// Como [`ToolForm::upload`], com `_submit` para submissão única.
    #[must_use]
    pub fn upload_with_submit(
        &self,
        action: &Action<'_>,
        method: UploadMethod<'_>,
        submit: &SubmitKey<'_>,
        children: Markup,
    ) -> Markup {
        Form::open_inner(
            action,
            method.method(),
            Some(submit),
            children,
            Some((&self.id, &self.description)),
            None,
            Encoding::Multipart,
        )
    }
}
