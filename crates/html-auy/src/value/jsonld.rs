//! JSON-LD: serialização do consumidor, escape e validação mínima do crate.

use crate::markup::Render;
use crate::sealed::Sealed;
use alloc::string::String;

/// O consumidor serializa o grafo (ele conhece `serde`/`schemars`; o crate não).
pub trait JsonGraph {
    /// Escreve o JSON em `out`; erro quando a serialização falhar.
    ///
    /// O erro é acionável: `code`, `message`, `reproduce`, `hint` e `retryable` no envelope AIOA.
    /// Nunca escreva um JSON parcial em `out` antes de devolver erro — [`JsonLd::try_graph`]
    /// descarta o buffer em caso de falha.
    ///
    /// # Errors
    ///
    /// Devolve `json.serialize` quando a serialização do grafo falhar.
    fn write_json(&self, out: &mut String) -> Result<(), JsonGraphError>;
}

impl<T: JsonGraph + ?Sized> JsonGraph for &T {
    fn write_json(&self, out: &mut String) -> Result<(), JsonGraphError> {
        (*self).write_json(out)
    }
}

/// Erro estruturado na serialização ou validação do grafo (envelope AIOA).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct JsonGraphError {
    code: &'static str,
    message: String,
    reproduce: &'static str,
    hint: &'static str,
    retryable: bool,
}

impl JsonGraphError {
    /// Serialização do consumidor falhou.
    #[must_use]
    pub fn serialization(message: impl Into<String>) -> Self {
        Self {
            code: "json.serialize",
            message: message.into(),
            reproduce: "JsonLd::try_graph com um JsonGraph cujo write_json devolve Err",
            hint: "serialise o grafo com serde_json e inspecione o erro antes de publicar",
            retryable: false,
        }
    }

    /// O JSON serializado não passou na validação mínima.
    #[must_use]
    pub fn invalid(reason: &'static str) -> Self {
        Self {
            code: "json.invalid",
            message: String::from(reason),
            reproduce: "JsonLd::try_graph com write_json que não emitiu objeto JSON válido",
            hint: "emita um objeto JSON com chaves e valores entre aspas; sem texto fora do objeto",
            retryable: false,
        }
    }

    /// Código do erro (`json.serialize` ou `json.invalid`).
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Mensagem acionável.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Como reproduzir.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        self.reproduce
    }

    /// O que fazer.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        self.hint
    }

    /// Sempre `false`: dados inválidos não melhoram com repetição.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        self.retryable
    }
}

/// Bloco JSON-LD já serializado, validado e escapado.
///
/// O escape acontece na construção: `<` vira `\u003c`, então `</script` é impossível mesmo que o
/// dado contenha essa sequência.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JsonLd {
    json: String,
}

impl JsonLd {
    /// Serializa, valida o JSON mínimo e escapa o grafo.
    ///
    /// A validação é estrutural e sem dependência externa: o documento precisa ser um objeto
    /// (`{…}`), com chaves entre aspas, sem texto fora do objeto e sem vírgula à esquerda.
    /// Não é um parser completo: o escape de `</script` é o que o crate garante.
    ///
    /// # Errors
    ///
    /// Devolve o erro do `JsonGraph` ou `json.invalid` se o resultado não for um objeto mínimo;
    /// nada é escapado antes da validação.
    pub fn try_graph<G: JsonGraph>(graph: &G) -> Result<Self, JsonGraphError> {
        let json = escaped_graph(graph)?;
        Ok(Self { json })
    }

    /// O corpo já escapado.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.json
    }
}

impl Sealed for JsonLd {}
impl Render for JsonLd {
    fn render_to(&self, out: &mut String) {
        out.push_str(r#"<script type="application/ld+json">"#);
        out.push_str(&self.json);
        out.push_str("</script>");
    }
}

/// JSON já escapado para um elemento `<script type="application/json">`.
///
/// Mesmo contrato de [`JsonLd`], com tipo de script próprio para configuração de cliente:
/// nenhum `<` sai cru, então `</script` é impossível mesmo vindo de dado.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JsonForScript {
    json: String,
}

impl JsonForScript {
    /// Serializa, valida o objeto mínimo e escapa para script.
    ///
    /// # Errors
    ///
    /// Devolve o erro do `JsonGraph` ou `json.invalid` quando o resultado não é objeto mínimo.
    pub fn try_graph<G: JsonGraph>(graph: &G) -> Result<Self, JsonGraphError> {
        Ok(Self {
            json: escaped_graph(graph)?,
        })
    }

    /// O corpo já escapado, para embutir num script existente.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.json
    }
}

impl Sealed for JsonForScript {}
impl Render for JsonForScript {
    fn render_to(&self, out: &mut String) {
        out.push_str(r#"<script type="application/json">"#);
        out.push_str(&self.json);
        out.push_str("</script>");
    }
}

/// Serializa, valida e escapa um grafo; nada parcial sai em caso de erro.
fn escaped_graph<G: JsonGraph>(graph: &G) -> Result<String, JsonGraphError> {
    let mut raw = String::new();
    graph.write_json(&mut raw)?;
    validate_object(&raw)?;
    if !crate::escape::needs_json_script_escape(&raw) {
        return Ok(raw);
    }
    let mut json = String::with_capacity(raw.len());
    crate::escape::json_script(&mut json, &raw);
    Ok(json)
}

/// Validação mínima: objeto raiz, chaves entre aspas, sem lixo fora do objeto.
fn validate_object(raw: &str) -> Result<(), JsonGraphError> {
    let input = raw.trim();
    if !input.starts_with('{') || !input.ends_with('}') {
        return Err(JsonGraphError::invalid("JSON-LD deve ser um objeto"));
    }
    let inner = input.get(1..input.len().saturating_sub(1)).unwrap_or("");
    if inner.trim().is_empty() {
        return Ok(());
    }
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut expect_key = true;
    for ch in inner.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                expect_key = false;
            }
            '{' | '[' => depth = depth.saturating_add(1),
            '}' | ']' => depth = depth.saturating_sub(1),
            ':' => expect_key = false,
            ',' if depth == 0 => expect_key = true,
            _ if ch.is_whitespace() => {}
            _ if expect_key => return Err(JsonGraphError::invalid("chave JSON sem aspas")),
            _ => {}
        }
    }
    if in_string || escaped || depth != 0 {
        return Err(JsonGraphError::invalid("JSON-LD incompleto"));
    }
    Ok(())
}
