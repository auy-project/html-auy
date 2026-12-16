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
use core::num::NonZeroU32;

use crate::escape;
use crate::markup::{Markup, Render};
use crate::msg::Text;
use crate::value::{Id, Label};

/// Falha de associação entre células de cabeçalho e dados.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    content: Markup,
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
    colspan: NonZeroU32,
    rowspan: NonZeroU32,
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
    ids: Vec<Id<'a>>,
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
    id: Option<Id<'a>>,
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
    headers: Option<Headers<'a>>,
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
    cells: Vec<Cell<'a>>,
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

    fn render_into(&self, out: &mut String) {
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

fn attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    escape::attr(out, value);
    out.push('"');
}

fn number_attr(out: &mut String, name: &str, value: u32) {
    write!(out, " {name}=\"{value}\"").unwrap_or(());
}

fn span_attrs(out: &mut String, span: CellSpan) {
    if span.colspan.get() > 1 {
        number_attr(out, "colspan", span.colspan.get());
    }
    if span.rowspan.get() > 1 {
        number_attr(out, "rowspan", span.rowspan.get());
    }
}
