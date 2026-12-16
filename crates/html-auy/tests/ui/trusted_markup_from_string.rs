use html_auy::TrustedMarkup;

fn main() {
    let _ = TrustedMarkup::from(String::from("<b>x</b>"));
}
