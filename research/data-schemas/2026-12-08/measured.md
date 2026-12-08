# Data files and their schemas on the lab machine (measured 2026-12-08)

This file holds the count behind research `data-schemas`: how many data files our repositories track, how many
name a schema, which schemas exist, and whether a test keeps each equal to its types.

**What was counted.** The 64 git repositories under `~/Projects`, as checked out (no fetch; several are behind
origin/main by 1-91 commits), tracked files only (`git ls-files`). 22 are upstream code or others' projects
(linux trees, zed, rust-analyzer, kmscon and the like: 35,001 data files, 13 with a schema line, all upstream
schemas) and are left out. The split between our own formats and tool-owned files (Cargo.toml, Cargo.lock,
package.json, workflows, REUSE.toml...) is by path pattern, so a borderline file may sit on the wrong side.

## Totals (our 42 repositories)
| | files | with a schema line |
|---|---|---|
| our own formats | 772 | 35 (osfact and device TOML in linux-phone-oco, one fixture in rust-ide-one) |
| tool-owned | 321 | 9 (release-please-config.json) |
| schema files | 9 | - |
| EDN | 0 | - |

Every schema line is a raw.githubusercontent.com URL, none a relative path, and every one resolves:
- at `main`: lab-tools `osfact/schema/part.schema.json` (20 files), `distro` (8), `declaration` (2), `install` (1);
- at a tag: lab-tools `manifest/device.schema.json` at `lpoco-lab-v0.60.0` (same as HEAD), `v0.59.28`,
  `v0.55.16`, `v0.53.2` (each differs from HEAD: a file checked against the schema of the tool that read it).

## Generators and freshness tests
| Repository | Generator | Test holding the committed schema equal to the types | Draft |
|---|---|---|---|
| linux-phone-oco/lab-tools | `osfact schema --kind K` (osfact/src/schema.rs), `lpoco-manifest schema` | `osfact/tests/schema.rs::each_committed_schema_is_the_projection_of_the_types`, `each_fixture_pins_its_schema`; `manifest/tests/schema.rs::schema_is_current` | draft-07 |
| argenv-opencommons/argenv | `argenv schema` (`contract::json_schema()`) | `crates/argenv-cli/tests/cli.rs::the_committed_schema_is_the_one_this_model_produces`, `the_published_api_copy_matches_the_committed_schema` | 2020-12 |
| git-rhizoid/rhizoid | schemars on `ModuleMetadata`, nothing committed, no command | - | - |

Whether the committed schemas match their types today is **not known yet**: no generator binary is on PATH and a
`cargo test` would write `target/`; both repositories run `cargo test --workspace` in CI.

## Our own formats without a schema
| Format | Files | Written by |
|---|---|---|
| tad rows (`data/*.json`) | 544 | tad, from Rust; their schema is the base's `tables.toml`, checked by `tad check` |
| tad `tables.toml` | 19 | by hand |
| `oco.toml` | 28 | ocoeco reads it; writer not known yet |
| `idealkb.toml` | 11 | `version` by idealkb's follow script, the rest by hand |
| `tad.toml`, `devicebase.toml`, `lens.toml` | 3, 3, 5 | by hand as far as found |
| `packaging/conveyor.toml` | 10 | conveyor names it; writer not known yet |
| rhizoid `*.graph.toml`, `rhizoid.lists.toml` | 7 | schemars type exists, schema not committed |
| logik-one `language/*.toml` | 22 | by hand |
| osfact install plans, composition JSON, surya-lab `device.toml` | 18 of 19, 3, 1 unpinned | osfact (`pack.rs`, `distro.rs`), bringup (`propose.rs`) |
| `snapall.argenv.json` | 1 | argenv generates it; no `$schema` though argenv's schema exists |
| others | about 40 | walleye-lab series and topics, docs face JSON, lab.toml, playbook kit |

## Editors
No repository tracks `.taplo.toml`, `taplo.toml` or `tombi.toml`; rust-ide-one's `settings/languages.json` picks
Tombi for TOML and the JSON and YAML servers, with no schema associations of its own (decision
2026-12-03-toml-through-tombi-from-the-owners-schemas in rust-ide-one).

## Repeat
```sh
find ~/Projects -maxdepth 3 -name .git | sed 's#/.git$##' | sort > repos.txt
# per repository: git -C R ls-files, then the first line of a TOML (#:schema), "$schema" in a JSON's first 4 KB,
# the yaml-language-server modeline in a YAML's first 5 lines; git -C R grep -l schemars -- '*Cargo.toml'
```
The one-off scripts were kept outside the repository; the check that replaces them is item data-schema-check.
