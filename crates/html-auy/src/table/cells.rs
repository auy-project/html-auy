//! Células, linhas, legenda e escopos da tabela.

use super::{attr, span_attrs};
use crate::escape;
use crate::markup::{Markup, Render};
use crate::msg::Text;
use crate::value::{Id, Label};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::num::NonZeroU32;

/// Conteúdo phrasing fechado: legenda e cabeçalho não aceitam flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrasing {
    content: Markup,
}

impl Phrasing {
    /// Texto escapado.
    #[must_use]
    pub fn text(text: Text<'_>) -> Self {
        Self {
            content: text.render(),
        }
    }

    /// Rótulo acessível (visível ou `sr-only`).
    #[must_use]
    pub fn label(label: Label<'_>) -> Self {
        Self {
            content: label.render(),
        }
    }

    /// Concatenação determinística de trechos phrasing.
    #[must_use]
    pub fn concat(parts: impl IntoIterator<Item = Self>) -> Self {
        Self {
            content: Markup::concat(parts.into_iter().map(|part| part.content)),
        }
    }

    /// `true` quando não há conteúdo.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.content.is_empty()
    }
}

/// Legenda obrigatória da tabela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caption {
    pub(super) content: Markup,
}

impl Caption {
    /// `Some` só com conteúdo: tabela de dados nunca fica sem nome acessível.
    #[must_use]
    pub fn new(content: Phrasing) -> Option<Self> {
        if content.is_empty() {
            None
        } else {
            Some(Self {
                content: content.content,
            })
        }
    }
}

/// Escopo de uma célula de cabeçalho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// `scope="col"`.
    Col,
    /// `scope="row"`.
    Row,
    /// `scope="colgroup"`.
    ColGroup,
    /// `scope="rowgroup"`.
    RowGroup,
}

impl Scope {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Col => "col",
            Self::Row => "row",
            Self::ColGroup => "colgroup",
            Self::RowGroup => "rowgroup",
        }
    }
}

/// Estado de ordenação de uma coluna (`aria-sort`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    /// Ordem crescente.
    Ascending,
    /// Ordem decrescente.
    Descending,
    /// Sem ordenação.
    None,
    /// Outro critério.
    Other,
}

impl Sort {
    /// O valor do atributo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
            Self::None => "none",
            Self::Other => "other",
        }
    }
}

/// Span de uma célula: sempre positivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSpan {
    pub(super) colspan: NonZeroU32,
    pub(super) rowspan: NonZeroU32,
}

impl CellSpan {
    /// Span de colunas e linhas; `None` sem eixo positivo ou com `1×1` redundante.
    #[must_use]
    pub fn new(colspan: u32, rowspan: u32) -> Option<Self> {
        let colspan = NonZeroU32::new(colspan)?;
        let rowspan = NonZeroU32::new(rowspan)?;
        if colspan.get() == 1 && rowspan.get() == 1 {
            return None;
        }
        Some(Self { colspan, rowspan })
    }

    /// Span só de colunas (uma linha).
    #[must_use]
    pub fn columns(colspan: u32) -> Option<Self> {
        Self::new(colspan, 1)
    }

    /// Span só de linhas (uma coluna).
    #[must_use]
    pub fn rows(rowspan: u32) -> Option<Self> {
        Self::new(1, rowspan)
    }
}

/// Lista não vazia de ids de cabeçalho que descrevem uma célula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headers<'a> {
    pub(super) ids: Vec<Id<'a>>,
}

impl<'a> Headers<'a> {
    /// `Some` só quando há ao menos um id; a lista é ordenada e deduplicada.
    #[must_use]
    pub fn new(ids: impl IntoIterator<Item = Id<'a>>) -> Option<Self> {
        let mut ids: Vec<Id<'a>> = ids.into_iter().collect();
        ids.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        ids.dedup_by(|left, right| left.as_str() == right.as_str());
        if ids.is_empty() {
            None
        } else {
            Some(Self { ids })
        }
    }
}

/// Célula de cabeçalho (`th`) com escopo obrigatório.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderCell<'a> {
    content: Markup,
    scope: Scope,
    pub(super) id: Option<Id<'a>>,
    abbr: Option<&'a str>,
    span: Option<CellSpan>,
    sort: Option<Sort>,
}

impl<'a> HeaderCell<'a> {
    /// Cabeçalho de coluna (`scope="col"`).
    #[must_use]
    pub fn column(content: Phrasing) -> Self {
        Self::with_scope(content, Scope::Col)
    }

    /// Cabeçalho de linha (`scope="row"`).
    #[must_use]
    pub fn row(content: Phrasing) -> Self {
        Self::with_scope(content, Scope::Row)
    }

    /// Cabeçalho de grupo de colunas (`scope="colgroup"`).
    #[must_use]
    pub fn column_group(content: Phrasing) -> Self {
        Self::with_scope(content, Scope::ColGroup)
    }

    /// Cabeçalho de grupo de linhas (`scope="rowgroup"`).
    #[must_use]
    pub fn row_group(content: Phrasing) -> Self {
        Self::with_scope(content, Scope::RowGroup)
    }

    fn with_scope(content: Phrasing, scope: Scope) -> Self {
        Self {
            content: content.content,
            scope,
            id: None,
            abbr: None,
            span: None,
            sort: None,
        }
    }

    /// Id que as células de dados referenciam em `headers`.
    #[must_use]
    pub fn id(mut self, id: Id<'a>) -> Self {
        self.id = Some(id);
        self
    }

    /// Abreviação acessível do cabeçalho.
    #[must_use]
    pub const fn abbr(mut self, abbr: &'a str) -> Self {
        self.abbr = Some(abbr);
        self
    }

    /// Estado de ordenação (`aria-sort`).
    #[must_use]
    pub const fn sort(mut self, sort: Sort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Span exige id: sem ele nenhuma célula de dados consegue se associar.
    #[must_use]
    pub fn spanning(mut self, id: Id<'a>, span: CellSpan) -> Self {
        self.id = Some(id);
        self.span = Some(span);
        self
    }

    fn render_into(&self, out: &mut String) {
        out.push_str("<th");
        attr(out, "scope", self.scope.as_str());
        if let Some(id) = &self.id {
            attr(out, "id", id.as_str());
        }
        if let Some(abbr) = self.abbr {
            attr(out, "abbr", abbr);
        }
        if let Some(span) = self.span {
            span_attrs(out, span);
        }
        if let Some(sort) = self.sort {
            attr(out, "aria-sort", sort.as_str());
        }
        out.push('>');
        out.push_str(self.content.as_str());
        out.push_str("</th>");
    }
}

/// Célula de dados (`td`); span só existe com associação por `headers`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataCell<'a> {
    content: Markup,
    pub(super) headers: Option<Headers<'a>>,
    span: Option<CellSpan>,
}

impl<'a> DataCell<'a> {
    /// Célula simples.
    #[must_use]
    pub const fn new(content: Markup) -> Self {
        Self {
            content,
            headers: None,
            span: None,
        }
    }

    /// Célula associada a cabeçalhos por `headers`.
    #[must_use]
    pub const fn with_headers(content: Markup, headers: Headers<'a>) -> Self {
        Self {
            content,
            headers: Some(headers),
            span: None,
        }
    }

    /// Célula com span e associação explícita: a única forma de criar span em `td`.
    #[must_use]
    pub const fn spanning(content: Markup, headers: Headers<'a>, span: CellSpan) -> Self {
        Self {
            content,
            headers: Some(headers),
            span: Some(span),
        }
    }

    fn render_into(&self, out: &mut String) {
        out.push_str("<td");
        if let Some(headers) = &self.headers {
            out.push_str(" headers=\"");
            for (index, id) in headers.ids.iter().enumerate() {
                if index != 0 {
                    out.push(' ');
                }
                escape::attr(out, id.as_str());
            }
            out.push('"');
        }
        if let Some(span) = self.span {
            span_attrs(out, span);
        }
        out.push('>');
        out.push_str(self.content.as_str());
        out.push_str("</td>");
    }
}

/// Célula de uma linha: cabeçalho ou dado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell<'a> {
    /// Célula `th`.
    Header(HeaderCell<'a>),
    /// Célula `td`.
    Data(DataCell<'a>),
}

impl<'a> From<HeaderCell<'a>> for Cell<'a> {
    fn from(cell: HeaderCell<'a>) -> Self {
        Self::Header(cell)
    }
}

impl<'a> From<DataCell<'a>> for Cell<'a> {
    fn from(cell: DataCell<'a>) -> Self {
        Self::Data(cell)
    }
}

/// Linha (`tr`) com ao menos uma célula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<'a> {
    pub(super) cells: Vec<Cell<'a>>,
}

impl<'a> Row<'a> {
    /// Linha com a primeira célula.
    #[must_use]
    pub fn new(cell: Cell<'a>) -> Self {
        Self { cells: vec![cell] }
    }

    /// Acrescenta uma célula.
    #[must_use]
    pub fn cell(mut self, cell: Cell<'a>) -> Self {
        self.cells.push(cell);
        self
    }

    /// Linha a partir de um iterador; `None` quando vazio.
    #[must_use]
    pub fn from_cells(cells: impl IntoIterator<Item = Cell<'a>>) -> Option<Self> {
        let cells: Vec<Cell<'a>> = cells.into_iter().collect();
        if cells.is_empty() {
            None
        } else {
            Some(Self { cells })
        }
    }

    /// Estado vazio: uma célula de dados com span, sem cabeçalho associado.
    #[must_use]
    pub fn empty_state(columns: u32, content: Markup) -> Option<Self> {
        let span = CellSpan::columns(columns)?;
        Some(Self {
            cells: vec![Cell::Data(DataCell {
                content,
                headers: None,
                span: Some(span),
            })],
        })
    }

    pub(super) fn render_into(&self, out: &mut String) {
        out.push_str("<tr>");
        for cell in &self.cells {
            match cell {
                Cell::Header(header) => header.render_into(out),
                Cell::Data(data) => data.render_into(out),
            }
        }
        out.push_str("</tr>");
    }
}
