# Changelog

All notable changes to `html-auy` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the policy in
[`docs/design/11-estabilidade.md`](docs/design/11-estabilidade.md).

## [0.4.0] - 2026-12-22

### Added

- `FieldState` builders `inputmode(InputMode)`, `enterkeyhint(EnterKeyHint)`, `spellcheck(bool)`,
  `autocapitalize(Autocapitalize)`, `autocorrect(Autocorrect)` and `autofocus(bool)` with closed
  enums; `inputmode`/`enterkeyhint` are emitted only on text-like inputs (`Text`, `Email`, `Tel`,
  `Url`, `Search`, `Password`), and group `autofocus` targets the first enabled option.
- `html!` accepts the global attributes `autocapitalize`, `autocorrect` and `autofocus` (presence)
  with typed validation; public exports include `Autocapitalize`, `Autocorrect`, `EnterKeyHint` and
  `InputMode`.
- `audit` rule `autofocus_unique` behind `feature = "audit"`: at most one `autofocus` in the final
  document (14 rules; 9 `output` invariants).
- `ShellData::status_id(Id)` moves the persistent live-region id; the default is now
  `id="status"` on the emitted `<div role="status" aria-atomic="true"></div>`.
- Spec `2.3.0`: adds the global attributes above and output invariant `autofocus_unique`; 112
  elements and 72 invariants (59 `block`, 4 `type`, 9 `output`).

### Changed

- `Field::input(..., InputType::Password, ...)` never emits `value`, even when the state carries a
  value; use `Autocomplete` for `current-password`/`new-password`/`username webauthn`.
- `Page` emits the live region with `id="status"` by default (previous bytes had no id); use
  `ShellData::status_id(Id)` to choose another id.

## [0.3.0] - 2026-12-22

### Added

- `UploadMethod::{Post, Put, Patch}(CsrfToken)` and `UploadMethod::new(Method)` for multipart
  uploads; `Form::upload_with_class`, `Form::upload_with_submit`, `ToolForm::upload` and
  `ToolForm::upload_with_submit`. `UploadMethod::new` returns `None` for `Get` and `Delete`.
- `Accept::ALL` with the complete user-content allowlist (images, video, audio, PDF and zip).
- `MediaSource` (`src` + typed `Mime` + optional `media`) and `Video::from_sources` /
  `Audio::from_sources` for ordered `<source>` alternatives; empty source lists return `None`.
- Typed `Mime::VIDEO_MP4`, `Mime::VIDEO_WEBM`, `Mime::AUDIO_MPEG` and `Mime::AUDIO_OGG`, accepted by
  `Mime::new` and emitted in `MediaSource`.
- `Img::crossorigin`, `Img::referrerpolicy`, `Video::crossorigin` and `Audio::crossorigin` using the
  closed `CrossOrigin`/`ReferrerPolicy` types.
- Spec `2.2.0` adds optional `crossorigin` on `img`, `video` and `audio`, with literal enum
  validation in `html!`; existing markup keeps compiling.

### Changed

- **Breaking (0.x):** `Form::upload` and `ToolForm::upload` now take `UploadMethod` instead of
  `Method`; `Method::Get` and `Method::Delete` are no longer accepted for multipart uploads. This
  prevents a file form from being rendered as a query-string GET or a non-upload DELETE. Migration:
  replace `Method::Post(token)`/`Put`/`Patch` with `UploadMethod::Post(token)`/`Put`/`Patch`.
- `Field::file` keeps its typed `Accept` argument (documentation and examples corrected from the
  obsolete `Option<AttrVal>` signature).

## [0.2.4] - 2026-12-21

### Added

- Shell composable sem concatenação: `View::with_own_heading`/`View::owns_heading` (o `Page` deixa
  de emitir o `h1` do shell), `ShellData::main_id` (move skip link e `<main id>` juntos),
  `ShellData::body_assets`/`replace_body_assets` (assets depois de modais, antes de `</body>`) e
  leitura das regiões (`Regions::get_*`, `ShellData::get_regions`). Registrado na ADR 0030.

## [0.2.3] - 2026-12-21

Release that consolidates the current API, contract and documentation state. It includes breaking
API changes accumulated since `0.2.0`; see the migration notes below.

### Added

- `RobotsDirective`/`Robots` and `ShellData::robots` for closed-set `meta name="robots"`.
- Typed PWA metadata: `Pwa`, `PwaIcon`, `IconPurpose`, `IconSize`, `ServiceWorker` and
  `ShellData::pwa`; two `theme-color` metas plus `apple-mobile-web-app-capable`.
- `ImageFormat`, `AudioFormat`, `Mime::OPUS`/`MP4_AAC`, `Source::format` and `Variant::format`.
- `Decoding` (`Img::decoding`) and the structural `table` module (`Table`, `TableHead`,
  `TableBody`, `TableFoot`, `Row`, `HeaderCell`, `DataCell`, `Caption`, `Phrasing`, `Scope`,
  `Sort`, `CellSpan`, `Headers`, `TableError`); the everyday names are also in `prelude`.
- Uniform structured error accessors: `code()` on public error types and `retryable()` where a
  retry decision applies, with `#[non_exhaustive]` where the error or enum can grow (ADR 0026).
- Single root `MODULE.md` contract, derived `docs/ref/boundary-contracts.jsonl` and
  `docs/ref/api.txt`, and `gate-report/1` output for `./repo verify` with `--json` and
  adversarial `--self-test` (ADRs 0022 and 0027).
- Contract and quality tooling: `tools/check_manifest.py`, `tools/check_manifest_identity.py`,
  `tools/check_surface.py`, `tools/check_lint_sync.py`, `tools/gen_boundaries.py`,
  `tools/check-file-length.sh`, `tools/check_instrumentation.sh`, SonarQube configuration, and
  release/CI verification for MSRV, supply chain, feature matrix, Miri and fuzz.

### Changed

- External-asset constructors require `Integrity` and `CrossOrigin`, and `Integrity::parse` is
  stricter (ADR 0013). Migration: pass a validated `Integrity` and explicit `CrossOrigin` to
  `Asset::external_*`; use `Asset::with_integrity` to opt in for internal assets.
- `SemanticNode::try_new`, `Timestamp::try_new` and `CustomControls::accessible` now take grouped
  validated inputs (ADR 0017). Migration: construct the named input/group instead of passing
  separate loose arguments.
- Long-lived cache is only authorized for assets carrying the canonical `AssetVersion`; a hex-like
  filename is no longer treated as a content hash, and unversioned assets stay revalidated with a
  86400 s cap (ADR 0025). Migration: use `Asset::versioned_url()`/`AssetVersion`.
- Extensible public enums and errors are `#[non_exhaustive]`, so downstream `match` expressions
  need a wildcard arm when upgrading (ADR 0026).
- Repository layout and documentation were aligned with the single-manifest contract: crate-level
  `MODULE.md` files were removed, `docs/ref/` and `docs/evidence/` hold the derived/reference and
  evidence artifacts, and usage/security/HTTP docs reflect mandatory SRI/CORS.
- `llms-full.txt` is now the single complete LLM reference; the temporary
  `llms-full-part2.txt` split was removed and all sections §1–§18 live in one file.
- Documentation now reports `not_verified` (not `skip`) for pending human accessibility sampling
  and absent agent measurements; `--strict` deliberately blocks those gates until real evidence
  exists.

## [0.2.0] - 2026-11-10

Minor release for the ergonomics work built on `0.1.1`: new public API, validated literal URLs,
and date-only values. No escape or document-order semantics changed.

### Added

- `prelude` for the everyday vocabulary (`html!`, `Page`, `Text`, `Msg`, `Date`, `Dir`, `Href`, …).
- `Markup::concat` for explicit sibling composition; `(a)(b)` now reports that hint instead of a
  generic type error.
- `#[derive(Msg)]` with `#[msg("…")]`, including compile-time diagnostics for missing or malformed
  messages.
- Builder methods on `Regions` (`header`, `before_main`, `after_main`, `footer`).
- `Assets` collection from `Option<Asset>` and `Assets::extend_options`.
- Validated literal `href`/`src` for internal paths and fragments; external URLs remain typed.
- `Date` for date-only `<time datetime>` values and `Timestamp::parse_rfc3339`.
- `DateTimeValue` so a single `datetime` attribute accepts both `Date` and `Timestamp`.
- Multilingual government portal example (`pt-BR`, `en`, `es`, `fr`) with a locale-keyed `Msg`
  catalog, explicit `lang`/`dir`, a visible language switcher, per-locale `canonical`/`hreflang`, and
  generated previews.

### Changed

- Documentation examples now use the `0.2.0` concise surface consistently: `prelude`,
  `#[derive(Msg)]`/`Text::msg`, validated literal `href`/`src`, `Markup::concat`, `Regions`/`Assets`
  builders, `Date`/`Timestamp`, and the locale-keyed `Message` pattern. Historical design documents
  are explicitly marked when their numbers or API names describe earlier versions.

## [0.1.1] - 2026-11-07

Lint and supply-chain hardening only. No public API or emitted-byte change.

### Changed

- Workspace lints now enforce `disallowed_names`, `fn_params_excessive_bools`,
  `struct_excessive_bools`, `exit`, `absolute_paths`, `let_underscore_untyped`,
  `await_holding_*`, and enum/array/error size checks.
- `clippy.toml` caps absolute paths at three segments and documents the active test exceptions.
- `deny.toml` bans `tokio`, `reqwest`, `hyper`, and `axum` so the `no_std` crate cannot acquire an
  HTTP runtime by accident.

## [0.1.0] - 2026-11-07

First public release. This release incorporates all work completed through the `0.1.0` preparation:
the typed vocabulary, shell, forms, media, accessibility, audit, documentation, agent context, and
dual licensing.

### Added

- `html!` procedural macro with compile-time element, attribute, content-model, accessibility, and
  form validation.
- Typed escaping values: `Text`, `AttrVal`, `Href`, `Src`, `SrcSet`, `JsonLd`, `Alt`, `Class`, and
  related media/URL types. `Autocomplete` includes `username webauthn` and `webauthn`.
- `Markup`/`Render` with deterministic, canonical bytes.
- Shell types: `Page`, `ShellData`, `View`, `Regions`, `Assets`, `RootAttributes`, hints, and
  Open Graph/alternate metadata.
- `ShellData::help` for a consistent help block between header and `<main>`.
- Shell assets preserve declaration order, deduplicate without moving, and support classic/module
  scripts plus explicit external/CDN URLs.
- Components: `Form`/`CsrfToken`/`Method`, `Field`/`FieldState`, `Img`/`Picture`/`Video`/`Audio`/
  `Track`, and response helpers.
- Media accessibility: `Transcript`, `Audio::transcript`, `Video::transcript`, and
  `Track::descriptions` for textual alternatives and audio description.
- `Class` for static design-system tokens, `ClassList` for opt-in dynamic tokens, and `Tone`/
  `ClassToken` integration.
- Optional `audit` feature backed by `html5ever` for final-document checks, including
  `aria_current_unique_per_nav`.
- Specific `accesskey` diagnostic pointing to the skip link instead of `Alt+1`.
- `popover="hint"` in the global vocabulary.
- Public packages `html-auy`, `html-auy-macros`, and `html-auy-macros-core`.
- Tag-driven release workflow that publishes to crates.io in dependency order and creates a GitHub
  Release without binary artifacts.
- Documentation and agent context: usage wiki, `docs/design/acessibility.md`, `llms.txt`,
  `llms-full.txt`, `SKILL.md`, expanded `AGENTS.md`, and contributor guidance for `0.1.0`.

### Changed

- The project is dual-licensed under `MIT OR Apache-2.0`; both `LICENSE-MIT` and `LICENSE-APACHE`
  are shipped at the workspace root and in each published crate.
- Repository attributes normalize text to LF and classify documentation, generated tables, Cargo
  metadata, and binary assets consistently.
