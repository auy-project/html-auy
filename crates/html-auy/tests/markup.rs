//! `Markup`/`Render`: um buffer, duas portas, nenhuma conversão implícita.

use html_auy::{Markup, Text, html};

#[test]
fn render_escapes_text() {
    let markup = html! { p { (Text::new("<x>")) } };
    assert_eq!(markup.as_str(), "<p>&lt;x&gt;</p>");
}

#[test]
fn markup_is_render_and_from_render() {
    let markup = Markup::from_render(&html! { p { (Text::new("oi")) } });
    assert_eq!(markup.as_str(), "<p>oi</p>");
    assert_eq!(markup.len(), 9);
    assert!(!markup.is_empty());

    let again = Markup::from_render(&markup);
    assert_eq!(again, markup);
    assert_eq!(markup.clone().into_string(), "<p>oi</p>");
    assert_eq!(Markup::from_render(&markup), markup);
}

#[test]
fn references_render_without_copy() {
    let markup = html! { p { (Text::new("x")) } };
    let reference = &markup;
    assert_eq!(Markup::from_render(&reference).as_str(), "<p>x</p>");
    assert_eq!(Markup::from_render(&&markup).as_str(), "<p>x</p>");
}

#[test]
fn empty_markup() {
    let empty = Markup::from_render(&html! {});
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.as_str(), "");
}
