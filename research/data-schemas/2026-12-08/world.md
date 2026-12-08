# How the world gives a data file its schema (looked at 2026-12-08)

This file holds the look around behind the research row `data-schemas`: the tools that generate schemas from
Rust types, how a file names its schema, how a schema is served, what others do, and what fails.

## Generating from Rust types
- **schemars 1.2.3** (2026-10-12) emits JSON Schema **2020-12** by default; `SchemaSettings::draft07()` gives
  draft-07. The derive reads `#[serde(...)]`; `schema_for!(T)` makes the schema. <https://graham.cool/schemars/>
- **Cargo** commits `crates/cargo-util-schemas/manifest.schema.json` (2020-12, plus lockfile, index and other
  schemas) and holds it fresh with a test: `schema_for!(TomlManifest)` compared by `snapbox::assert_data_eq!`
  with the committed file, run in CI's `schema` job (`-F unstable-schema`).
  <https://github.com/rust-lang/cargo/blob/master/crates/cargo-util-schemas/src/manifest/mod.rs>.
  SchemaStore still lists its own hand-kept `cargo.json`, not Cargo's file: the drift the practice avoids.
- **rust-analyzer** regenerates its config schema in a test (`ensure_file_contents`), which fails when the
  committed file is stale (crates/rust-analyzer/src/config.rs).
- **Zed** generates its settings schemas at run time with schemars and serves them to its JSON server; nothing
  committed (crates/json_schema_store).
- Peers: typeshare and ts-rs make types, not JSON Schema. Validating: `jsonschema` 0.65.0 (2026-12-07; drafts
  4-2020-12; <https://github.com/Stranger6667/jsonschema>), `boon` 0.6.1 (last release 2025-01).
- **EDN**: no Rust tool emits malli or spec forms; malli converts malli -> JSON Schema only
  (<https://github.com/metosin/malli>). Rust EDN readers: `clojure-reader` 0.7.2 (active), `edn-rs` (deprecated),
  `serde_edn` (2019). No convention for an EDN file naming its schema was found.

## How a file names its schema, and who reads it
| Format | Line | Read by | Drafts |
|---|---|---|---|
| TOML | `#:schema URL-or-path` in the top comment | Taplo (relative path from the document), Tombi 1.11.4 | Taplo: draft 4 (its jsonschema built without 2020-12); Tombi: 07, 2019-09, 2020-12 |
| JSON | top-level `"$schema"` | VS Code, Zed's json-language-server, jsonschema-cli | VS Code: 4-7 full, 2019-09/2020-12 limited |
| YAML | `# yaml-language-server: $schema=...` | yaml-language-server (VS Code, Zed) | 04, 07, 2019-09, 2020-12 |
| EDN | none in use | - | - |

Tombi resolves the directive, then `tombi.toml [[schemas]]`, then SchemaStore; caches 24 h; `--offline`; is
**strict by default** (an omitted `additionalProperties` is taken as false; `#:tombi schema.strict = false`).
<https://tombi-toml.github.io/tombi/main/docs/json-schema/>, <https://taplo.tamasfe.dev/configuration/directives.html>,
<https://code.visualstudio.com/docs/languages/json>, <https://zed.dev/docs/languages/json>,
<https://github.com/redhat-developer/yaml-language-server>.

## Serving
- **raw.githubusercontent.com**: `cache-control: max-age=300`, `content-type: text/plain`, CORS `*`, etag.
  text/plain breaks no editor: 600 of SchemaStore's 1653 entries point there. Since 2025-05 unauthenticated raw
  downloads have tighter, unpublished limits (429s reported from shared IPs).
  <https://github.blog/changelog/2025-05-08-updated-rate-limits-for-unauthenticated-requests/>
- **Tags can be moved** unless the release is immutable (GA 2025-10-28); only a commit-SHA URL is immutable in
  every case. <https://github.blog/changelog/2025-10-28-immutable-releases-are-now-generally-available/>
- **GitHub Pages** adds a build and a site per repository for a file raw already serves; it gives a stable
  domain but no versioning of its own (one site per default branch), so a pinned version still needs a path
  per tag.
- **SchemaStore** (catalog, counted today): 1653 schemas, 932 hosted by their projects and only catalogued; 557
  point at `main`/`master`, ~18 at a tag; 195 carry a `versions` map.
  <https://www.schemastore.org/api/json/catalog.json>

## What fails in practice
- A hand-kept schema drifts from the code (SchemaStore's cargo.json beside Cargo's generated one).
- Draft mismatch: schemars writes 2020-12; Taplo checks draft 4, VS Code partly 2020-12.
- Strictness differs: Tombi refuses unknown keys unless told; schemars writes `additionalProperties: false` only
  under `deny_unknown_fields`.
- A branch URL changes the schema under existing files within 5 minutes; an old file is checked against a
  newer schema.
- Offline: Tombi relies on its cache, VS Code warns, jsonschema-cli refuses to fetch under `--offline`.
- Kubernetes: per-version generated schemas, strict ones separate (kubeconform `-strict`), with false positives
  (<https://github.com/yannh/kubeconform>).

## Checks in Rust
- `jsonschema-cli` 0.65.0 validates each instance against its own `$schema` and **exits 3** when an instance
  names none: a ready check for JSON.
- `tombi lint --error-on-warnings [--offline]`; `taplo check` (taplo-cli 0.10.0, 2025-05).
- No tool requires the schema line for TOML, YAML or EDN.

## Not known yet
- Whether Zed, VS Code, Taplo or Tombi fall back from a remote schema to a local copy, or take `file://`.
- How Tombi resolves a relative `#:schema` path.
- GitHub's numeric limit for unauthenticated raw downloads.
- Which schemars 2020-12 keywords a draft-07-era validator mishandles for our types.
