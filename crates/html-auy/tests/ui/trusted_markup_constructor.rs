use html_auy::{Markup, Text, TrustedMarkup};

fn main() {
    let markup = Markup::from_render(&Text::new("<b>x</b>"));
    let _ = TrustedMarkup(markup);
}
