//! Listas dinâmicas: o número de itens é de execução, as tags são do crate.
//!
//! `html!` valida o modelo de conteúdo, mas não tem `@for`; este builder é a forma
//! tipada de emitir `<ul>`/`<ol>` com itens calculados sem abrir um sink de strings.

use alloc::string::String;
use alloc::vec::Vec;

use crate::markup::{Markup, Render};
use crate::msg::Text;
use crate::sealed::Sealed;
use crate::value::{AttrValue, ClassList, Id};

/// Tipo de lista.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Unordered,
    Ordered,
}

impl Kind {
    const fn tag(self) -> &'static str {
        match self {
            Self::Unordered => "ul",
            Self::Ordered => "ol",
        }
    }
}

/// Lista com itens já renderizados; cada item vira o conteúdo de um `<li>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct List<'a> {
    kind: Kind,
    id: Option<Id<'a>>,
    class: Option<ClassList>,
    title: Option<Text<'a>>,
    items: Vec<Markup>,
}

impl<'a> List<'a> {
    const fn new(kind: Kind) -> Self {
        Self {
            kind,
            id: None,
            class: None,
            title: None,
            items: Vec::new(),
        }
    }

    /// Lista não ordenada.
    #[must_use]
    pub const fn unordered() -> Self {
        Self::new(Kind::Unordered)
    }

    /// Lista ordenada.
    #[must_use]
    pub const fn ordered() -> Self {
        Self::new(Kind::Ordered)
    }

    /// Define o `id`.
    #[must_use]
    pub fn id(mut self, value: Id<'a>) -> Self {
        self.id = Some(value);
        self
    }

    /// Define a classe; lista vazia não emite o atributo.
    #[must_use]
    pub fn class(mut self, value: ClassList) -> Self {
        self.class = Some(value);
        self
    }

    /// Define o `title`.
    #[must_use]
    pub const fn title(mut self, value: Text<'a>) -> Self {
        self.title = Some(value);
        self
    }

    /// Acrescenta um item: o conteúdo de um `<li>`.
    #[must_use]
    pub fn item(mut self, content: impl Into<Markup>) -> Self {
        self.items.push(content.into());
        self
    }

    /// Quantidade de itens.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.items.len()
    }

    /// `true` sem itens.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl Sealed for List<'_> {}

impl Render for List<'_> {
    fn render_to(&self, out: &mut String) {
        let tag = self.kind.tag();
        out.push('<');
        out.push_str(tag);
        if let Some(id) = &self.id {
            write_attr(out, "id", id);
        }
        if let Some(class) = &self.class {
            write_attr(out, "class", class);
        }
        if let Some(title) = &self.title {
            write_attr(out, "title", title);
        }
        out.push('>');
        for item in &self.items {
            out.push_str("<li>");
            item.render_to(out);
            out.push_str("</li>");
        }
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
    }
}

fn write_attr(out: &mut String, name: &str, value: &impl AttrValue) {
    if value.is_empty_attr() {
        return;
    }
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    value.write_attr(out);
    out.push('"');
}
