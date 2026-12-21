//! Tabela de dados com estrutura semântica garantida pelo tipo.
//!
//! O desenho segue a spec do `html-auy` e o guia de HTML moderno: `caption` obrigatório,
//! `th` sempre com `scope`, células com span sempre associadas por `headers`, `aria-sort`
//! tipado e região rolável opcional para tabelas largas.
//!
//! ```
//! use html_auy::{DataCell, HeaderCell, Phrasing, Render, Row, Table, TableBody, TableHead, Text};
//!
//! let head = TableHead::new(Row::new(HeaderCell::column(Phrasing::text(Text::new("Mês"))).into()));
//! let body = TableBody::new().row(Row::new(DataCell::new(Text::new("Janeiro").render()).into()));
//! let table = Table::new(
//!     html_auy::table::Caption::new(Phrasing::text(Text::new("Vendas"))).expect("caption"),
//!     head,
//!     body,
//! );
//! assert!(table.render().expect("tabela válida").as_str().starts_with("<table><caption>Vendas</caption>"));
//! ```

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::{self, Write};

use crate::escape;
use crate::markup::Markup;
use crate::value::{Id, Label};

mod cells;
pub use cells::*;

/// Falha de associação entre células de cabeçalho e dados.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TableError {
    /// Dois cabeçalhos usam o mesmo id.
    DuplicateHeader {
        /// Id repetido.
        id: String,
    },
    /// Uma célula referencia um id que não existe em nenhum cabeçalho.
    UnknownHeader {
        /// Id ausente.
        id: String,
    },
}

impl TableError {
    /// Código estável do erro.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::DuplicateHeader { .. } => "table.header.duplicate",
            Self::UnknownHeader { .. } => "table.header.unknown",
        }
    }

    /// Este erro depende do dado da tabela e não é recuperável por retry.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        false
    }

    /// Id envolvido.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::DuplicateHeader { id } | Self::UnknownHeader { id } => id,
        }
    }

    fn duplicate(id: &str) -> Self {
        Self::DuplicateHeader {
            id: String::from(id),
        }
    }

    fn unknown(id: &str) -> Self {
        Self::UnknownHeader {
            id: String::from(id),
        }
    }
}

impl fmt::Display for TableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code(), self.id())
    }
}

/// Seção de cabeçalho (`thead`) com ao menos uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableHead<'a> {
    rows: Vec<Row<'a>>,
}

impl<'a> TableHead<'a> {
    /// Cabeçalho com a primeira linha.
    #[must_use]
    pub fn new(row: Row<'a>) -> Self {
        Self { rows: vec![row] }
    }

    /// Acrescenta uma linha.
    #[must_use]
    pub fn row(mut self, row: Row<'a>) -> Self {
        self.rows.push(row);
        self
    }
}

/// Seção de corpo (`tbody`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TableBody<'a> {
    rows: Vec<Row<'a>>,
}

impl<'a> TableBody<'a> {
    /// Corpo vazio; use [`TableBody::row`] para adicionar linhas.
    #[must_use]
    pub const fn new() -> Self {
        Self { rows: Vec::new() }
    }

    /// Acrescenta uma linha.
    #[must_use]
    pub fn row(mut self, row: Row<'a>) -> Self {
        self.rows.push(row);
        self
    }

    /// `true` quando não há linhas.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Seção de rodapé (`tfoot`) com ao menos uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableFoot<'a> {
    rows: Vec<Row<'a>>,
}

impl<'a> TableFoot<'a> {
    /// Rodapé com a primeira linha.
    #[must_use]
    pub fn new(row: Row<'a>) -> Self {
        Self { rows: vec![row] }
    }

    /// Acrescenta uma linha.
    #[must_use]
    pub fn row(mut self, row: Row<'a>) -> Self {
        self.rows.push(row);
        self
    }
}

/// Tabela semântica completa: caption, thead e tbody obrigatórios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table<'a> {
    caption: Caption,
    head: TableHead<'a>,
    body: TableBody<'a>,
    foot: Option<TableFoot<'a>>,
    scroll: Option<Label<'a>>,
}

impl<'a> Table<'a> {
    /// Tabela com legenda, cabeçalho e corpo.
    #[must_use]
    pub const fn new(caption: Caption, head: TableHead<'a>, body: TableBody<'a>) -> Self {
        Self {
            caption,
            head,
            body,
            foot: None,
            scroll: None,
        }
    }

    /// Rodapé opcional.
    #[must_use]
    pub fn foot(mut self, foot: TableFoot<'a>) -> Self {
        self.foot = Some(foot);
        self
    }

    /// Região rolável: adiciona `role="region"`, nome acessível e foco por teclado.
    #[must_use]
    pub const fn scrollable(mut self, label: Label<'a>) -> Self {
        self.scroll = Some(label);
        self
    }

    /// Marcação canônica; falha se `headers` não casar com ids de cabeçalho.
    ///
    /// # Errors
    ///
    /// `table.header.duplicate` para id repetido e `table.header.unknown` para `headers`
    /// apontando um id que nenhum cabeçalho declara.
    pub fn render(&self) -> Result<Markup, TableError> {
        self.validate()?;
        let mut out = String::new();
        if let Some(label) = &self.scroll {
            out.push_str("<div role=\"region\"");
            attr(&mut out, "aria-label", label.as_str());
            out.push_str(" tabindex=\"0\">");
        }
        out.push_str("<table>");
        out.push_str("<caption>");
        out.push_str(self.caption.content.as_str());
        out.push_str("</caption>");
        section(&mut out, "thead", &self.head.rows);
        if !self.body.is_empty() {
            section(&mut out, "tbody", &self.body.rows);
        }
        if let Some(foot) = &self.foot {
            section(&mut out, "tfoot", &foot.rows);
        }
        out.push_str("</table>");
        if self.scroll.is_some() {
            out.push_str("</div>");
        }
        Ok(Markup(out))
    }

    /// Células de todas as seções na ordem do documento.
    fn cells(&self) -> impl Iterator<Item = &Cell<'a>> + '_ {
        self.head
            .rows
            .iter()
            .flat_map(|row| &row.cells)
            .chain(self.body.rows.iter().flat_map(|row| &row.cells))
            .chain(
                self.foot
                    .iter()
                    .flat_map(|foot| foot.rows.iter().flat_map(|row| &row.cells)),
            )
    }

    /// Ids de cabeçalho declarados na tabela.
    fn header_ids(&self) -> Vec<&Id<'a>> {
        self.cells()
            .filter_map(|cell| match cell {
                Cell::Header(header) => header.id.as_ref(),
                Cell::Data(_) => None,
            })
            .collect()
    }

    /// Associação `headers` × ids de cabeçalho, sem duplicata.
    fn validate(&self) -> Result<(), TableError> {
        let ids = self.header_ids();
        for (index, id) in ids.iter().enumerate() {
            if ids
                .iter()
                .take(index)
                .any(|other| other.as_str() == id.as_str())
            {
                return Err(TableError::duplicate(id.as_str()));
            }
        }
        let referenced = self.cells().filter_map(|cell| match cell {
            Cell::Data(data) => data.headers.as_ref(),
            Cell::Header(_) => None,
        });
        for id in referenced.flat_map(|headers| &headers.ids) {
            if !ids.iter().any(|header| header.as_str() == id.as_str()) {
                return Err(TableError::unknown(id.as_str()));
            }
        }
        Ok(())
    }
}

fn section(out: &mut String, name: &str, rows: &[Row<'_>]) {
    out.push('<');
    out.push_str(name);
    out.push('>');
    for row in rows {
        row.render_into(out);
    }
    out.push_str("</");
    out.push_str(name);
    out.push('>');
}

pub(super) fn attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape::attr(out, value);
    out.push('"');
}

fn number_attr(out: &mut String, name: &str, value: u32) {
    write!(out, " {name}=\"{value}\"").unwrap_or(());
}

pub(super) fn span_attrs(out: &mut String, span: CellSpan) {
    if span.colspan.get() > 1 {
        number_attr(out, "colspan", span.colspan.get());
    }
    if span.rowspan.get() > 1 {
        number_attr(out, "rowspan", span.rowspan.get());
    }
}
