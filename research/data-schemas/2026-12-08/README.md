# Data files and their schemas: the practice, its form, and where software practices live (2026-12-08)

This page answers the author's turn of 2026-12-08 (turn 2026-12-08-213154): where specific software practices
should accumulate and be applied for sure, and the first of them - every data file our projects write names a
schema generated from the types that write it. It holds the design and what was rejected; the look around is
in [world.md](world.md), the count on the lab machine in [measured.md](measured.md). The records are research
`data-schemas` and `practices-home`, decisions `2026-12-08-software-practices-stated-in-the-canon` and
`2026-12-08-a-data-file-names-its-generated-schema`, and the backlog under subject `data-schemas`.

## In short
- **It is a good practice, and it already works here.** Cargo, rust-analyzer, osfact and argenv generate their
  schema from their types and hold it equal by a test; osfact's 35 pinned TOML files show a typo in Zed today.
  The failure the world shows is the opposite one: hand-kept schemas that drift (SchemaStore's own `cargo.json`
  beside the one Cargo generates).
- **It is rare here.** Of 772 data files in our own formats, 35 name a schema; 2 repositories of 42 generate one.
  No tad, idealkb, oco, conveyor or rhizoid file names a schema.
- **The practice is stated once, in the software-engineering canon; it is applied by ideal-agent**: a moment that
  says it when a data file is written, a check that refuses at land a changed data file naming no schema or off
  it, and a skill with the test every producer copies. ikb stays a user (its owner's answer).

## Where a practice lives, and how it reaches the agent

```mermaid
flowchart LR
  canon["software-engineering-canon<br/>practices: schema-from-the-types<br/>(the statement, why, sources)"]
  ia["ideal-agent<br/>(applies it)"]
  moment["moment row<br/>after Edit/Write of .toml .json .yaml .edn"]
  skill["skill write-code-by-the-canon<br/>the producer's test, the line, the URL"]
  check["ideal-agent schemas --check<br/>run by land on the changed files"]
  producer["producing project<br/>types -> schema/NAME.schema.json<br/>+ test: committed == generated"]
  file["data file<br/>#:schema / $schema / modeline<br/>raw.githubusercontent.com at a tag"]
  editor["Zed (Tombi, JSON, YAML servers)<br/>VS Code"]
  canon --> ia
  ia --> moment
  ia --> skill
  ia --> check
  skill --> producer
  producer --> file
  file --> editor
  check --> file
```

| Place | Holds | Reaches an agent | Rejected as the home because |
|---|---|---|---|
| software-engineering-canon `practices` | the statement, its why and sources | through write-code-by-the-canon, by id | - (chosen: it holds software practices already, a table of name and description, shown in decisions) |
| ideal-agent moments, skill, guard, land | how and when it is applied | at the act: a moment's hook, a check at land | its `practices` table holds how agents work and is read whole at every start (start weight); a software practice there would be one more line every role carries |
| ideal-knowledge-base | nothing of it (owner, 2026-12-08) | - | a record there would copy a fact the canon owns; ikb is a user: it owns idealkb.toml's format and gives it a schema |
| Claude's auto memory | nothing | - | facts never in memory (decision 2026-12-08-ways-bound-to-moments): per machine, unreviewed |
| each project's CLAUDE.md or AGENTS.md | at most a pointer | at the start of work in it | a copy per project drifts and is the reinvention asked to end |

## The practice and its form
1. **Generated from the types.** The type that writes or reads the file derives `schemars::JsonSchema` beside
   `Serialize`/`Deserialize`; the schema is generated as **draft-07** (`SchemaSettings::draft07()`: Taplo and
   VS Code check draft-07 fully, 2020-12 partly) with `#[serde(deny_unknown_fields)]` on what is read from a
   file, so the editor (Tombi is strict by default) and the program refuse the same keys.
2. **Committed in the producing project**, at `schema/NAME.schema.json` (or the crate's own `schema/`), printed by
   a `schema` command of its tool (`osfact schema --kind K`, `argenv schema`), and held equal to the types by a
   test that regenerates it and compares - Cargo's `cargo-util-schemas` test, osfact's
   `each_committed_schema_is_the_projection_of_the_types`. Never a separate schema repository: the test is
   what keeps a schema from drifting, and only the producer has the types.
3. **Named by the file**, first line: TOML `#:schema URL`, JSON a first key `"$schema": "URL"`, YAML
   `# yaml-language-server: $schema=URL`, EDN `;; #:schema URL` (no EDN file exists yet; no tool reads that line,
   so the check reads it, converting EDN to JSON with `clojure-reader`).
4. **The URL is raw GitHub at the release tag of the producer the reader is pinned to**:
   `https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json`. A file is checked against the
   schema of the tool that reads it, and an old file is not judged by a newer schema. In the producer's own
   repository its files may name `./schema/NAME.schema.json` (Taplo and the YAML server resolve it from the file;
   Tombi and the JSON server: not known yet, item data-schema-editor-probe).
5. **The local backup is the committed file itself.** The check reads a URL into its own repository from the
   working tree (offline, against this commit's types), and a URL into another repository from its checkout on
   the lab machine at that tag (`git show TAG:PATH`) before the network; editors keep their cache (Tombi, 24 h).
6. **Not asked**: tool-owned files (Cargo.toml, package.json, workflows: their schema is the tool's, through
   SchemaStore) and a tad base's `data/*.json` rows (JSON Lines, which have no place for a line; their schema is
   the base's `tables.toml`, checked by `tad check`).
7. **Debts only shrink.** The check at land asks only the data files a change touches, so 737 unpinned files
   do not stop anyone; each producer's owner gets one item to publish its schema.

## Rejected
- **GitHub Pages** for serving: a site and a build per repository for a file raw already serves, one site per
  default branch (versions need a copy per tag), and a domain to keep. Raw at a tag is what SchemaStore lists
  for 600 of its 1653 schemas; argenv's `$id` points at Pages and whether that is served is not known yet.
- **A URL at `main`**: the schema changes under existing files within five minutes, and an old file is checked
  against a newer tool (osfact's 31 `main` pins are the case to move).
- **A copy of the schema in each consuming repository**: it drifts from the producer and is the reinvention.
- **A separate schema repository**: nothing holds it to the types.
- **2020-12 as the generated draft**: Taplo is built without it and VS Code supports it only in part; argenv's
  2020-12 is a variant its owner may keep (`$defs` only, read by Tombi and the YAML server).
- **Validating in each producer's CI only**: it proves the schema, not that the consumers' files name it.
- **A mapping file per repository or editor (`tombi.toml`, `json.schemas`)**: one more place per repository
  that drifts; the line in the file travels with it.
- **SchemaStore as the catalogue for our formats**: an outside review per format and a `fileMatch` our file names
  do not suit; open once a format is used outside the commons.
- **malli or spec for EDN**: no Rust tool writes them; JSON Schema over EDN read as JSON keeps one schema
  language.

## Backlog (subject data-schemas)
| Item | What | Proof |
|---|---|---|
| data-schema-check | `ideal-agent schemas --check [--changed-from REF]`: each changed data file of our own formats names a schema, and keeps to it (the `jsonschema` crate; a URL into this repository read from the working tree) | tests/data_schemas.rs, 4 tests, ignored today |
| moment-path-alternatives | a moment's `path` takes `\|`-separated alternatives, as `tools` does | tests/data_schemas.rs `the_moment_reaches_every_data_file_extension` |
| data-schema-moment | the moment row `data-file-names-its-schema`, said once per session after a data file is written | the moment's test with the row, blocked by moment-path-alternatives |
| land-runs-schema-check | `land` runs the check on the branch's changed files and refuses on a failure | blocked by data-schema-check |
| schema-in-canon-skill | write-code-by-the-canon names the canon's practice and carries the producer's test to copy | the skill read back |
| canon-schema-practice | the practice `schema-from-the-types` in the canon's `practices` (for the canon's owner) | the row on the canon's main |
| data-schemas-owners | each producer publishes its schema: tad-engine, ideal-knowledge-base, lab-tools (install plans, main pins to tags), rhizoid (commit it), snapall (`$schema` in its argenv JSON); rust-ide-one's items rust-ide-schema-tad, -idealkb, -pins-missing already carry three | per owner, its freshness test |
| data-schema-editor-probe | does Tombi and Zed's JSON server resolve `./` in a schema line, and fall back to a cache offline | a probe in rust-ide-one's lazy front |
