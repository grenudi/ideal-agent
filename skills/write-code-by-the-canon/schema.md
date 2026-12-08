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

The schema is committed at `schema/NAME.schema.json`, and one test holds it to the types through
[grenudi/schema-from-types](https://github.com/grenudi/schema-from-types) (draft-07; `UPDATE_SCHEMAS=1 cargo
test` renews it). Its dependency, `schema-from-types = { git = "https://github.com/grenudi/schema-from-types",
tag = "v0.1.1" }` beside `schemars = "1"`, and the test:

```rust
#[test]
fn the_schema_is_fresh() {
    schema_from_types::hold::<Conf>("schema/conf.schema.json"); // relative to the package
}
```

A tool that prints its schema (`osfact schema --kind K`, `argenv schema`) prints `schema_from_types::generate::<T>()`,
the same text. tad-engine's `tad/src/lib.rs` and `base.rs` (tad 0.10.0) show it whole.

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
writes the line too, with its own tag: `schema_from_types::named(Format::Toml, &text, &schema_from_types::raw_url(
env!("CARGO_PKG_REPOSITORY"), &format!("v{}", env!("CARGO_PKG_VERSION")), "schema/NAME.schema.json"))` - the
tag as the producer's releases spell it (tad's is `tad-v0.10.0`); it keeps the rest of the text, and naming
twice changes nothing.

## The check
`ideal-agent schemas` lists each data file that names no schema or is off it; `--changed-from origin/main` asks
only what a branch changed, and the guard runs that before `land`. A URL into the repository being checked is
read from its working tree (the committed file is the local copy), one into another from its clone under
~/Projects at that tag, then the network. Not asked: a tool's own file (Cargo.toml, package.json, a dot-folder's)
and a tad base's `data/*.json` rows, whose schema is the base's tables.toml.
