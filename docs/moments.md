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


<a id="session-titled-at-start"></a>
### session-titled-at-start

Event
: after-tool

Tools
: mcp__ccd_session__start_session|mcp__ccd_session__hand_off_to_session

Says
: A session is titled ABBR--ROLE--DOMAIN--PURPOSE, as `ikb name --role R --purpose ID [--domain D]` prints it in the base it answers in (b-rio-pp--builder--rust-ide-one--pacman-packages); its handle is the ABBR, its Name: ROLE--DOMAIN--PURPOSE. If the session just started is titled otherwise, set it now (set_session_title), and give its brief the same name.

Practice
: 31-ask-what-fits

Once
: every

Why
: Research names-reach-the-adapter (2026-12-09): practice 31 said once at the first prompt was gone by the start - lc-gr-o--lane-coordinator--git-rhizoid--owner started "rhizoid builder: follow matches idealkb 0.36.2".


<a id="peers-named-by-link"></a>
### peers-named-by-link

Event
: after-tool

Tools
: SendMessage|mcp__ccd_session_mgmt__send_message|mcp__ccd_session__start_session

Says
: Name a session by its title, linked: [ABBR--ROLE--DOMAIN--PURPOSE](#local_ID), the id from the linked-sessions note or list_sessions - in messages, reports and briefs alike; never in plain words ("rhizoid's owner") or by an old short handle the app still shows.

Once
: session

Why
: Research names-reach-the-adapter (2026-12-09): the coordinator named peers in plain words, and agents took up the app's pre-2026-12-07 handles (rhizoid-coordinator, ikb-cli); no way of ours said to link a session.
