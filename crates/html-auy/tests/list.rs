//! Listas dinâmicas: tags do crate, itens do chamador e atributos tipados.

#![expect(
    clippy::expect_used,
    reason = "teste: entradas fixas e válidas; o panic é diagnóstico"
)]

use html_auy::{ClassList, Id, List, Render, Text, html};
#[test]
fn unordered_list_renders_items_in_order() {
    let list = List::unordered()
        .item(html! { Text::new("a") })
        .item(html! { strong { Text::new("b") } });
    assert_eq!(
        list.render().as_str(),
        "<ul><li>a</li><li><strong>b</strong></li></ul>"
    );
}

#[test]
fn ordered_list_keeps_attributes_and_omits_empty_class() {
    let class = ClassList::try_new(["b", "a"]).expect("classe");
    let list = List::ordered()
        .id(Id::new("lista"))
        .class(class)
        .title(Text::new("Título"))
        .item(html! { Text::new("x") });
    assert_eq!(
        list.render().as_str(),
        "<ol id=\"lista\" class=\"a b\" title=\"Título\"><li>x</li></ol>"
    );
    let empty = List::unordered().class(ClassList::default());
    assert_eq!(empty.render().as_str(), "<ul></ul>");
}

#[test]
fn title_is_escaped_by_the_typed_value() {
    let list = List::unordered()
        .title(Text::new("<x>"))
        .item(html! { Text::new("y") });
    assert_eq!(
        list.render().as_str(),
        "<ul title=\"&lt;x&gt;\"><li>y</li></ul>"
    );
}
