//! img outside picture: a imagem só entra como fallback de `picture`.

use html_auy::html;

fn main() {
    let _ = html! { img src=(s) alt=(a) width=(w) height=(h); };
}
