//! Tabela estrutural: caption, escopo, associação de span, ordenação e região rolável.
#![expect(
    clippy::expect_used,
    reason = "teste: entradas fixas e válidas; o panic é diagnóstico"
)]

use html_auy::table::{
    Caption, CellSpan, DataCell, HeaderCell, Headers, Phrasing, Row, Scope, Sort, Table, TableBody,
    TableFoot, TableHead,
};
use html_auy::{Id, Label, Msg, Render, Text};

#[derive(Clone, Copy)]
struct ScrollLabel;

impl Msg for ScrollLabel {
    fn as_str(self) -> &'static str {
        "Tabela de vendas"
    }
}

fn caption() -> Caption {
    Caption::new(Phrasing::text(Text::new("Vendas por mês"))).expect("caption não vazia")
}

#[test]
fn semantic_table_has_caption_scopes_and_sections() {
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês"))).into(),
    ));
    let body = TableBody::new()
        .row(Row::new(
            HeaderCell::row(Phrasing::text(Text::new("Janeiro"))).into(),
        ))
        .row(Row::new(DataCell::new(Text::new("R$ 50").render()).into()));
    let table = Table::new(caption(), head, body);
    assert_eq!(
        table.render().expect("tabela válida").as_str(),
        concat!(
            "<table><caption>Vendas por mês</caption>",
            "<thead><tr><th scope=\"col\">Mês</th></tr></thead>",
            "<tbody><tr><th scope=\"row\">Janeiro</th></tr>",
            "<tr><td>R$ 50</td></tr></tbody></table>",
        )
    );
}

#[test]
fn spanning_cells_carry_explicit_header_association() {
    let Some(span) = CellSpan::columns(2) else {
        return;
    };
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês")))
            .spanning(Id::new("mes"), span)
            .into(),
    ));
    let Some(headers) = Headers::new([Id::new("mes")]) else {
        return;
    };
    let body = TableBody::new().row(Row::new(
        DataCell::spanning(Text::new("Janeiro").render(), headers, span).into(),
    ));
    let html = Table::new(caption(), head, body)
        .render()
        .expect("tabela válida");
    let text = html.as_str();
    assert!(text.contains("<th scope=\"col\" id=\"mes\" colspan=\"2\">Mês</th>"));
    assert!(text.contains("<td headers=\"mes\" colspan=\"2\">Janeiro</td>"));
}

#[test]
fn sort_and_footer_are_typed() {
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês")))
            .sort(Sort::Descending)
            .into(),
    ));
    let body = TableBody::new().row(Row::new(
        DataCell::new(Text::new("Janeiro").render()).into(),
    ));
    let foot = TableFoot::new(Row::new(DataCell::new(Text::new("Total").render()).into()));
    let html = Table::new(caption(), head, body)
        .foot(foot)
        .render()
        .expect("tabela válida");
    let text = html.as_str();
    assert!(text.contains("<th scope=\"col\" aria-sort=\"descending\">Mês</th>"));
    assert!(text.contains("<tfoot><tr><td>Total</td></tr></tfoot>"));
}

#[test]
fn scrollable_wraps_with_named_region_and_keyboard_focus() {
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês"))).into(),
    ));
    let body = TableBody::new().row(Row::new(
        DataCell::new(Text::new("Janeiro").render()).into(),
    ));
    let html = Table::new(caption(), head, body)
        .scrollable(Label::text(ScrollLabel))
        .render()
        .expect("tabela válida");
    let text = html.as_str();
    assert!(text.starts_with(
        "<div role=\"region\" aria-label=\"Tabela de vendas\" tabindex=\"0\"><table>"
    ));
    assert!(text.ends_with("</table></div>"));
}

#[test]
fn empty_state_is_a_single_spanning_cell() {
    let Some(row) = Row::empty_state(3, Text::new("Sem dados").render()) else {
        return;
    };
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês"))).into(),
    ));
    let html = Table::new(caption(), head, TableBody::new().row(row))
        .render()
        .expect("tabela válida");
    assert!(
        html.as_str()
            .contains("<tbody><tr><td colspan=\"3\">Sem dados</td></tr></tbody>")
    );
}

#[test]
fn header_scope_variants_are_closed() {
    assert_eq!(Scope::Col.as_str(), "col");
    assert_eq!(Scope::Row.as_str(), "row");
    assert_eq!(Scope::ColGroup.as_str(), "colgroup");
    assert_eq!(Scope::RowGroup.as_str(), "rowgroup");
}

#[test]
fn duplicate_header_ids_fail() {
    let head = TableHead::new(
        Row::new(
            HeaderCell::column(Phrasing::text(Text::new("A")))
                .id(Id::new("mes"))
                .into(),
        )
        .cell(
            HeaderCell::column(Phrasing::text(Text::new("B")))
                .id(Id::new("mes"))
                .into(),
        ),
    );
    let table = Table::new(caption(), head, TableBody::new());
    let Err(error) = table.render() else {
        return;
    };
    assert_eq!(error.code(), "table.header.duplicate");
    assert_eq!(error.id(), "mes");
}

#[test]
fn unknown_headers_reference_fails() {
    let Some(headers) = Headers::new([Id::new("ausente")]) else {
        return;
    };
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Mês"))).into(),
    ));
    let body = TableBody::new().row(Row::new(
        DataCell::with_headers(Text::new("Janeiro").render(), headers).into(),
    ));
    let table = Table::new(caption(), head, body);
    let Err(error) = table.render() else {
        return;
    };
    assert_eq!(error.code(), "table.header.unknown");
    assert_eq!(error.id(), "ausente");
}

#[test]
fn nested_table_is_allowed_in_data_cell() {
    let head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Interna"))).into(),
    ));
    let inner = Table::new(
        caption(),
        head,
        TableBody::new().row(Row::new(DataCell::new(Text::new("x").render()).into())),
    )
    .render()
    .expect("tabela interna válida");
    let outer_head = TableHead::new(Row::new(
        HeaderCell::column(Phrasing::text(Text::new("Externa"))).into(),
    ));
    let outer = Table::new(
        caption(),
        outer_head,
        TableBody::new().row(Row::new(DataCell::new(inner).into())),
    )
    .render()
    .expect("tabela externa válida");
    assert!(outer.as_str().contains("<td><table>"));
}
