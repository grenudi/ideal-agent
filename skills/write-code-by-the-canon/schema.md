# A data file names the schema generated from its types - what to copy

This page holds what a producer copies to keep the canon's practice `schema-from-the-types` (decision
2026-12-08-a-data-file-names-its-generated-schema, in grenudi/ideal-agent): the derive, the test that keeps the
committed schema equal to the types, and the line each format names it by. The why and the sources are the
canon's row; the research behind it is grenudi/ideal-agent's `research/data-schemas/2026-12-08/`.

## In the producer
The type that writes or reads the file derives the schema beside serde, and refuses unknown keys on read:

```rust
#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Conf { pub name: String }
```

The schema is committed at `schema/NAME.schema.json`, and a test regenerates it and compares (Cargo's
cargo-util-schemas and osfact keep theirs this way). `SCHEMA_WRITE=1 cargo test` renews it:

```rust
#[test]
fn the_committed_schema_is_the_types() {
    let schema = schemars::generate::SchemaSettings::draft07()
        .into_generator()
        .into_root_schema_for::<Conf>();
    let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/schema/conf.schema.json");
    if std::env::var_os("SCHEMA_WRITE").is_some() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap(), text, "SCHEMA_WRITE=1 cargo test renews it");
}
```

A tool that prints its schema (`osfact schema --kind K`, `argenv schema`) prints this same text.

## In each file it writes
The first line names the schema at raw GitHub at the release tag of the producer that reads the file - never
`main`, never a copy in the consuming repository:

| Format | First line |
|---|---|
| TOML | `#:schema https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json` |
| JSON | `{ "$schema": "https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json", ... }` |
| YAML | `# yaml-language-server: $schema=https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json` |
| EDN | `;; #:schema https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json` |

In the producer's own repository a file may name `./schema/NAME.schema.json`. A program that writes the file
writes the line too, with its own tag (`env!("CARGO_PKG_VERSION")`).

## The check
`ideal-agent schemas` lists each data file that names no schema or is off it; `--changed-from origin/main` asks
only what a branch changed, and the guard runs that before `land`. A URL into the repository being checked is
read from its working tree (the committed file is the local copy), one into another from its clone under
~/Projects at that tag, then the network. Not asked: a tool's own file (Cargo.toml, package.json, a dot-folder's)
and a tad base's `data/*.json` rows, whose schema is the base's tables.toml.
