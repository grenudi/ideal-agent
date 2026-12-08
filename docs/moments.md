<!-- Generated from data/ by tad. Do not edit by hand. -->

# Moments

<a id="ide-hint"></a>
### ide-hint

Event
: after-tool

Tools
: Bash|Grep|LSP|mcp__plugin_rust-ide-one_*

Once
: every

Built in
: ide-hint

Why
: Research ide-skipped-why (2026-12-08): the IDE rule read at the first prompt was gone by the search; the note at the search worked the first day. Its condition - a text search on Rust with no IDE call yet, a .rs changed by shell - and its marks are in src/ide_hint.rs.


<a id="committed-then-land"></a>
### committed-then-land

Event
: after-tool

Tools
: Bash

Command
: git commit

Says
: Committed, not landed: a change reaches main only through `land`, and what landed is read back from main.

Practice
: 07-land

Once
: session

Why
: Backlog item guard-stop-unlanded (2026-11-17): sessions ended with work committed on a branch and never landed.


<a id="data-by-record"></a>
### data-by-record

Event
: after-tool

Tools
: Edit|Write|MultiEdit

Path
: /data/

Says
: A knowledge base's data/ is written through its records (ikb RECORD, ikb set), never by hand: if this file is a tad base's table, undo the edit and record it.

Practice
: 01-record-in-tad

Once
: session

Why
: AGENTS.md, Recording: records through ikb, never SQL or by hand - a hand edit skips the base's checks, canon and render.


<a id="data-file-names-its-schema"></a>
### data-file-names-its-schema

Event
: after-tool

Tools
: Edit|Write|MultiEdit

Path
: .toml|.json|.yaml|.yml|.edn

Says
: A data file our program writes names, on its first line, the schema generated from the types that write it - TOML `#:schema URL`, JSON a first key `$schema`, YAML `# yaml-language-server: $schema=URL`, EDN `;; #:schema URL` - at raw GitHub at the producer's tag; the producer commits schema/NAME.schema.json with a test holding it to its types (the canon's practice schema-from-the-types; how, in the skill write-code-by-the-canon). A tool's own file (Cargo.toml, a dot-folder's) and a tad base's data rows are not asked; `land` refuses a new data file naming none (ideal-agent schemas --changed-from origin/main).

Once
: session

Why
: Research data-schemas (2026-12-08): 35 of 772 of our data files named a schema; the practice was nowhere at the act, so each project reinvented it or skipped it.
