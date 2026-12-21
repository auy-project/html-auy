//! Exemplo mínimo: `html!` valida e renderiza um parágrafo estático.

use html_auy::prelude::*;

fn main() {
    let markup = html! {
        p { Text::new("olá") }
    };
    assert_eq!(markup.as_str(), "<p>olá</p>");
}
