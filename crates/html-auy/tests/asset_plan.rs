//! Plano de assets: ordem canônica, erro estruturado e metadados derivados (ADR 0018).

#![expect(
    clippy::expect_used,
    reason = "auxiliares e testes com entradas fixas e válidas"
)]

use html_auy::{
    Asset, AssetKey, AssetOrder, AssetPlan, AssetPolicy, CrossOrigin, CrossOriginMode,
    FetchPriority, Integrity, Media, MediaMode, SriMode,
};

const SRI: &str = "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

const fn key(value: &'static str) -> AssetKey<'static> {
    AssetKey::new(value).expect("chave dot-separated válida")
}

fn style(href: &'static str) -> Asset {
    Asset::style(href).expect("caminho interno válido")
}

fn integrity() -> Integrity<'static> {
    Integrity::parse(SRI).expect("SRI válido")
}

fn external(href: &'static str) -> Asset {
    Asset::external_style(href, integrity(), CrossOrigin::Anonymous).expect("URL absoluta válida")
}

#[test]
fn canonical_order_is_independent_of_insertion_order() {
    let a = style("/assets/a.css");
    let m = style("/assets/m.css");
    let z = style("/assets/z.css");

    let first = AssetPlan::new()
        .insert_strict(key("app.z"), z)
        .expect("z")
        .insert_strict(key("app.a"), a)
        .expect("a")
        .insert_strict(key("app.m"), m)
        .expect("m");
    let second = AssetPlan::new()
        .insert_strict(key("app.m"), m)
        .expect("m")
        .insert_strict(key("app.z"), z)
        .expect("z")
        .insert_strict(key("app.a"), a)
        .expect("a");

    let resolved_first = first.resolve().expect("plano estrito resolve");
    let resolved_second = second.resolve().expect("plano estrito resolve");
    assert_eq!(resolved_first, resolved_second);

    let keys: Vec<&str> = resolved_first
        .iter()
        .map(|item| item.key().as_str())
        .collect();
    assert_eq!(keys, ["app.a", "app.m", "app.z"]);
    assert_eq!(
        resolved_first
            .assets()
            .iter()
            .map(Asset::href)
            .collect::<Vec<_>>(),
        ["/assets/a.css", "/assets/m.css", "/assets/z.css"]
    );
}

#[test]
fn merge_is_deterministic_for_the_same_set() {
    let left = AssetPlan::new()
        .insert_strict(key("app.b"), style("/assets/b.css"))
        .expect("b")
        .insert_strict(key("app.d"), style("/assets/d.css"))
        .expect("d");
    let right = AssetPlan::new()
        .insert_strict(key("app.a"), style("/assets/a.css"))
        .expect("a")
        .insert_strict(key("app.c"), style("/assets/c.css"))
        .expect("c");

    let left_first = left
        .clone()
        .merge(right.clone())
        .expect("merge sem conflito")
        .resolve()
        .expect("resolve");
    let right_first = right
        .merge(left)
        .expect("merge sem conflito")
        .resolve()
        .expect("resolve");
    assert_eq!(left_first, right_first);
    assert_eq!(
        left_first
            .iter()
            .map(|item| item.key().as_str())
            .collect::<Vec<_>>(),
        ["app.a", "app.b", "app.c", "app.d"]
    );
}

#[test]
fn duplicate_key_fails_with_structured_error() {
    let error = AssetPlan::new()
        .insert_strict(key("app.secret.token"), style("/assets/a.css"))
        .expect("primeira chave")
        .insert_strict(key("app.secret.token"), style("/assets/b.css"))
        .expect_err("chave repetida com outro asset");

    assert_eq!(error.code(), "asset.plan.duplicate_key");
    assert!(!error.message().contains("secret"));
    assert!(!error.hint().contains("secret"));
    assert_eq!(error.reproduce(), "repo verify module=html-auy --strict");
    assert!(!error.retryable());
}

#[test]
fn same_asset_under_same_key_is_deduplicated() {
    let plan = AssetPlan::new()
        .insert_strict(key("app.a"), style("/assets/a.css"))
        .expect("primeira inserção")
        .insert_strict(key("app.a"), style("/assets/a.css"))
        .expect("reinserção idempotente");
    assert_eq!(plan.len(), 1);
    assert_eq!(plan.resolve().expect("resolve").len(), 1);
}

#[test]
fn duplicate_asset_under_distinct_keys_keeps_the_canonical_key() {
    let asset = style("/assets/a.css");
    let resolved = AssetPlan::new()
        .insert_strict(key("app.z"), asset)
        .expect("z")
        .insert_strict(key("app.a"), asset)
        .expect("a")
        .resolve()
        .expect("resolve");

    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved.iter().next().expect("único").key(), key("app.a"));
}

#[test]
fn policy_requires_sri_and_crossorigin() {
    let missing_sri = AssetPlan::new()
        .insert_policy(
            key("app.local"),
            style("/assets/a.css"),
            AssetPolicy::new("local", "team").expect("política válida"),
        )
        .expect("política inserida")
        .resolve()
        .expect_err("SRI ausente");
    assert_eq!(missing_sri.code(), "asset.plan.sri_required");

    let missing_crossorigin = AssetPlan::new()
        .insert_policy(
            key("app.local"),
            style("/assets/a.css"),
            AssetPolicy::new("local", "team")
                .expect("política válida")
                .sri(SriMode::Optional),
        )
        .expect("política inserida")
        .resolve()
        .expect_err("crossorigin ausente");
    assert_eq!(
        missing_crossorigin.code(),
        "asset.plan.crossorigin_required"
    );

    let with_both = style("/assets/a.css").with_integrity(integrity(), CrossOrigin::Anonymous);
    let resolved = AssetPlan::new()
        .insert_policy(
            key("app.local"),
            with_both,
            AssetPolicy::new("local", "team").expect("política válida"),
        )
        .expect("política inserida")
        .resolve()
        .expect("SRI e CORS presentes");
    assert_eq!(resolved.len(), 1);
}

#[test]
fn policy_resolves_to_assets_in_canonical_order() {
    let plan = AssetPlan::new()
        .insert_policy(
            key("app.z"),
            style("/assets/z.css"),
            AssetPolicy::new("late", "team")
                .expect("política válida")
                .sri(SriMode::Optional)
                .crossorigin(CrossOriginMode::Optional)
                .order(AssetOrder::Last),
        )
        .expect("política late")
        .insert_policy(
            key("app.a"),
            style("/assets/a.css"),
            AssetPolicy::new("early", "team")
                .expect("política válida")
                .sri(SriMode::Optional)
                .crossorigin(CrossOriginMode::Optional)
                .order(AssetOrder::First),
        )
        .expect("política early");

    let resolved = plan.resolve().expect("plano aberto resolve");
    assert_eq!(
        resolved
            .iter()
            .map(|item| item.key().as_str())
            .collect::<Vec<_>>(),
        ["app.a", "app.z"]
    );
    assert_eq!(
        resolved
            .assets()
            .iter()
            .map(Asset::href)
            .collect::<Vec<_>>(),
        ["/assets/a.css", "/assets/z.css"]
    );
}

#[test]
fn policy_and_dynamic_reduce_to_the_same_strict_output() {
    let asset = style("/assets/a.css").with_integrity(integrity(), CrossOrigin::Anonymous);
    let strict = AssetPlan::new()
        .insert_strict(key("app.a"), asset)
        .expect("estrito")
        .resolve()
        .expect("resolve");

    let policy = AssetPlan::new()
        .insert_policy(
            key("app.a"),
            asset,
            AssetPolicy::new("a", "team").expect("política válida"),
        )
        .expect("política")
        .resolve()
        .expect("resolve");

    let dynamic = AssetPlan::new()
        .insert_policy(
            key("app.seed"),
            asset,
            AssetPolicy::new("seed", "team").expect("política válida"),
        )
        .expect("abre o plano")
        .insert_dynamic(
            key("app.a"),
            asset,
            AssetPolicy::dynamic("a", "team").expect("dinâmica válida"),
        )
        .expect("dinâmica inserida")
        .resolve()
        .expect("resolve");

    assert_eq!(strict, policy);
    assert_eq!(strict.assets(), dynamic.assets());
}

#[test]
fn strict_rejects_policy_brought_by_merge_at_runtime() {
    let open = AssetPlan::new()
        .insert_policy(
            key("app.p"),
            style("/assets/p.css"),
            AssetPolicy::new("p", "team")
                .expect("política válida")
                .sri(SriMode::Optional)
                .crossorigin(CrossOriginMode::Optional),
        )
        .expect("política inserida");
    let merged = AssetPlan::new()
        .insert_strict(key("app.s"), style("/assets/s.css"))
        .expect("estrito")
        .merge(open)
        .expect("merge preserva o estado estrito");

    assert_eq!(
        merged.strict().expect_err("política no plano").code(),
        "asset.plan.not_strict"
    );
    assert_eq!(merged.resolve().expect("resolve ainda funciona").len(), 2);
}

#[test]
fn priority_and_media_flow_from_policy_to_resolved_asset() {
    let policy = AssetPolicy::new("critical", "team")
        .expect("política válida")
        .sri(SriMode::Optional)
        .crossorigin(CrossOriginMode::Optional)
        .priority(FetchPriority::High)
        .media(MediaMode::Only(Media::print()));
    let resolved = AssetPlan::new()
        .insert_policy(key("app.print"), style("/assets/print.css"), policy)
        .expect("política inserida")
        .resolve()
        .expect("resolve");

    let item = resolved.iter().next().expect("único item");
    assert_eq!(item.order(), AssetOrder::Normal);
    assert_eq!(item.priority(), Some(FetchPriority::High));
    assert_eq!(item.media(), Some(Media::print()));
}

#[test]
fn empty_policy_media_inherits_the_asset_media() {
    let policy = AssetPolicy::new("print", "team")
        .expect("política válida")
        .sri(SriMode::Optional)
        .crossorigin(CrossOriginMode::Optional)
        .media(MediaMode::Only(Media::new("")));
    let resolved = AssetPlan::new()
        .insert_policy(
            key("app.print"),
            Asset::style_media("/assets/print.css", Media::print()).expect("css com media"),
            policy,
        )
        .expect("política inserida")
        .resolve()
        .expect("resolve");

    assert_eq!(
        resolved.iter().next().expect("único").media(),
        Some(Media::print())
    );
}

#[test]
fn same_origin_and_immutable_are_derived_from_href() {
    let resolved = AssetPlan::new()
        .insert_strict(key("app.hashed"), style("/assets/app.a1b2c3.css"))
        .expect("hashed")
        .insert_strict(key("app.plain"), style("/assets/app.css"))
        .expect("plain")
        .insert_strict(key("app.upper"), style("/assets/app.A1B2C3.css"))
        .expect("upper")
        .insert_strict(key("app.short"), style("/assets/app.abc12.css"))
        .expect("short")
        .insert_strict(
            key("app.remote"),
            external("https://cdn.example.org/app.deadbeef.css"),
        )
        .expect("remote")
        .resolve()
        .expect("resolve");

    let get = |name: &str| {
        resolved
            .iter()
            .find(|item| item.key().as_str() == name)
            .expect("item presente")
    };
    assert!(get("app.hashed").same_origin());
    assert!(
        !get("app.hashed").immutable(),
        "nome com hex não é AssetVersion canônico"
    );
    assert!(get("app.plain").same_origin());
    assert!(!get("app.plain").immutable());
    assert!(!get("app.upper").immutable());
    assert!(!get("app.short").immutable());
    assert!(!get("app.remote").same_origin());
    assert!(!get("app.remote").immutable());
}

#[test]
fn invalid_key_and_policy_identity_are_rejected() {
    for bad in [
        "",
        "App.entry",
        "app..entry",
        "app.entry.",
        "app/entry",
        "app entry",
        ".app",
        "1app.entry",
        "app.a-very-long-segment-that-exceeds-the-thirty-two-byte-limit",
    ] {
        assert!(AssetKey::new(bad).is_none(), "{bad} deveria ser recusado");
        assert!(!AssetKey::is_valid(bad), "{bad} deveria ser recusado");
    }
    assert!(AssetPolicy::new("", "team").is_none());
    assert!(AssetPolicy::new("App", "team").is_none());
    assert!(AssetPolicy::dynamic("app", "").is_none());
    assert!(AssetPolicy::dynamic("app", "team!").is_none());
}

const CONST_KEY: AssetKey<'static> = match AssetKey::new("app.entry") {
    Some(key) => key,
    None => panic!("chave válida"),
};

#[test]
fn key_construction_is_const() {
    assert_eq!(CONST_KEY.as_str(), "app.entry");
    assert!(AssetKey::is_valid("app.entry"));
}

#[test]
fn mode_mismatch_is_reported_with_a_structured_error() {
    let wrong = AssetPlan::new()
        .insert_policy(
            key("app.a"),
            style("/assets/a.css"),
            AssetPolicy::dynamic("a", "team").expect("dinâmica válida"),
        )
        .expect_err("insert_policy exige modo Policy");
    assert_eq!(wrong.code(), "asset.plan.mode_mismatch");
    assert_eq!(wrong.reproduce(), "repo verify module=html-auy --strict");
}
