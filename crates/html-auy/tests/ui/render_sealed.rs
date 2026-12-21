use html_auy::Render;

struct External;

impl Render for External {
    fn render_to(&self, out: &mut String) {
        out.push_str("<b>externo</b>");
    }
}

fn main() {}
