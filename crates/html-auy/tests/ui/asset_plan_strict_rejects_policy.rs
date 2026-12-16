use html_auy::{Asset, AssetKey, AssetPlan, AssetPolicy};

fn main() {
    let key = AssetKey::new("app.entry").expect("chave válida");
    let asset = Asset::style("/assets/app.css").expect("css interno");
    let policy = AssetPolicy::new("app", "team").expect("política válida");
    let _ = AssetPlan::new()
        .insert_policy(key, asset, policy)
        .expect("política inserida")
        .strict();
}
