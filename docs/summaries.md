<!-- Generated from data/ by tad. Do not edit by hand. -->

# Summaries

### Row 1

About
: organising-agents

Date
: 2026-12-07

Says
: Agents are sessions with a role and a brief; their shared state is the projects' data (2026-11-17-agents-organised-by-the-data). A role is a card in agents/, named by the brief's Role: line, and the start brings the card and only its practices (2026-11-17-roles-as-agent-cards); every stored start is a head and a Brief: line (2026-11-17-a-stored-start-is-a-head-and-a-brief), from the neutral start scripts/agent-env (2026-11-17-a-neutral-start). A run signs as its Name and a run id with the owner's mailbox (2026-11-18-a-run-signs-as-role-and-run) and writes only in its own worktree (2026-11-18-sessions-write-in-their-own-worktree). A purpose has one name, its record's id, at most 24 characters, carried whole by session handle, Name, branch and brief (2026-12-07-one-name-per-purpose; ikb's side sent as ikb-makes-purpose-names). A run closes what it opened (2026-12-03-cleanup-is-the-runs) and a stop named for review ends it there (2026-12-03-a-named-stop-ends-the-run). Lanes start their own sessions through launchers and decide what can be undone (2026-11-17-a-lane-starts-its-own, 2026-11-17-decisions-go-to-the-lane); experts are written down, not kept alive (2026-11-17-experts-written-not-standing); lab-agent retires by parts (2026-11-17-lab-agent-retires-by-parts).

Condenses
: 2026-11-17-a-domain-layer-names-its-base, 2026-11-17-a-lane-retries-a-closing-run, 2026-11-17-a-lane-starts-its-own, 2026-11-17-a-neutral-start, 2026-11-17-a-programmer-consulted-like-a-researcher, 2026-11-17-a-run-end-wakes-the-lane, 2026-11-17-a-stored-start-is-a-head-and-a-brief, 2026-11-17-agents-organised-by-the-data, 2026-11-17-decisions-go-to-the-lane, 2026-11-17-experts-written-not-standing, 2026-11-17-lab-agent-research, 2026-11-17-lab-agent-retires-by-parts, 2026-11-17-lab-agent-step-1-token-to-a-neutral-path, 2026-11-17-lane-next, 2026-11-17-neutral-start, 2026-11-17-overlay-check-extra, 2026-11-17-reading-is-not-acting, 2026-11-17-research-on-own-initiative, 2026-11-17-resume-trusts-only-kept-state, 2026-11-17-role-first-prompt-only, 2026-11-17-role-past-the-reminders, 2026-11-17-roles, 2026-11-17-roles-as-agent-cards, 2026-11-18-a-run-signs-as-role-and-run, 2026-11-18-after-a-fix-the-class-question, 2026-11-18-brief-from-main, 2026-11-18-instructions-name-intents, 2026-11-18-job-route-retires-next, 2026-11-18-lab-agent-how-still-involved-research, 2026-11-18-lab-agent-parts-4-and-5-root-from-the-roof, 2026-11-18-lab-agent-still-involved, 2026-11-18-launched-runs-message-their-report, 2026-11-18-lpoco-root-from-one-roof, 2026-11-18-one-picking-query, 2026-11-18-ready-named, 2026-11-18-route-check-plain-no, 2026-11-18-sessions-write-in-their-own-worktree, 2026-11-18-the-share-check-and-revoke-verb, 2026-11-18-uncommitted-work-reset-away, 2026-11-18-who-lands-reads-landed-by, 2026-11-18-writers-through-the-owner, 2026-12-03-a-named-stop-ends-the-run, 2026-12-03-a-stop-for-review-met-late, 2026-12-03-cleanup-is-the-runs, 2026-12-03-the-first-drift-rounds-signs, 2026-12-07-one-name-per-purpose, after-a-fix, agent-roles, decision-routing, domain-layer, expert-agents-written-not-standing, instructions-drift, lab-agent-what-it-is-2026-11-17, lane-starts, programmer-role, reading-is-not-acting, research-on-own-initiative, run-names, shared-clones, stored-starts, where-names-are-made


### Row 2

About
: rust-ide

Date
: 2026-12-08

Says
: The composed IDE is kept in grenudi/rust-ide-one's own base since 2026-12-02 (decision 2026-12-02-ide-records-move-to-rust-ide-one). Here stays how agents work with it: decision 2026-12-08-rust-through-the-ide put it on the builder, programmer and research-lead cards; measured by ideal-agent ide-use (research ide-use-measured), 4 of 5 sessions after it still made no IDE call - the rule was read at the start and gone at the search, the tools are deferred and no load step was named, and their searches were outlines and dependency APIs the cards did not map (research ide-skipped-why). Decision 2026-12-08-the-ide-at-the-moment answers it: the ide-hint PostToolUse hook names the IDE call and its load line when a session searches Rust past it, and the cards map each question (item ide-at-the-moment, 0.3.99); item rust-ide-use-trend measures what moves. tests/ide_rename.rs stays ignored here (decision 2026-12-03-ide-rename-stays-ignored-here).

Condenses
: 2026-12-02-ide-records-move-to-rust-ide-one, 2026-12-03-ide-rename-stays-ignored-here, 2026-12-03-rust-ide-one-enabled-here, 2026-12-08-rust-through-the-ide, 2026-12-08-the-ide-at-the-moment, how-agents-write-rust-now, ide-skipped-why, ide-use-measured


### Row 3

About
: hooks

Date
: 2026-12-08

Says
: ideal-agent's hooks are Claude Code's adapter of its ways (decision 2026-12-08-ways-bound-to-moments), each a one-line hooks.json entry calling ideal-agent, its logic in Rust. SessionStart (start) and UserPromptSubmit (role) orient: the role's card, its brief and its practices, fitted under 9,500 B (hook-output-under-cut, done 0.3.100; brief before practices 0.3.104). PreToolUse (guard) holds: no push to main, no tad sql that writes, no Python, no reads in a stale shared clone. PostToolUse (moment, 0.3.103) says the ways bound to the act from the moments table - ide-hint, committed-then-land, data-by-record (ways-at-their-moment, done). PreCompact (precompact, 0.3.101) tells the summary to keep the role, Name, Brief and unlanded places (precompact-keeps-task: in progress until one real autocompaction keeps them). Stop (stop, 0.3.102) keeps a turn going once when a place it wrote in holds unlanded work (guard-stop-unlanded, done). Next: moment rows drawn from transcripts where a session broke a practice; the adapter generated from the program (research adapter-from-the-idea).

Condenses
: 2026-11-17-hooks-in-the-plugin, 2026-11-17-the-guard-refuses-tad-sql-writes, 2026-11-18-workarounds-reads-sites-items-and-way-out, 2026-11-19-python-tools-run-not-written, 2026-11-19-roles-act-on-origin-main, 2026-11-23-structure-homes-held-by-ideal-agent, 2026-12-02-agent-env-through-a-stable-link, 2026-12-07-turn-stranded-in-clone


### Row 4

About
: claude-code

Date
: 2026-12-08

Says
: Claude Code is the harness the agents run (2.1.335 on 2026-12-08). Research claude-code-how-we-use-it (2026-11-17) and use-claude-fully (2026-12-08) read every lever and measured this machine: a start is 77-84k tokens, hook output over ~10 KB becomes a 2 KB preview, compactions are automatic near 367k. Decision 2026-12-08-ways-bound-to-moments: a way that must be present at an act is bound to that act's event; ideal-agent's ways are the ports, Claude Code's hooks the adapter; facts stay the base's. Built 2026-12-08 (0.3.100-0.3.104, the author's go in turn 2026-12-08-183739): every hook's output under the cut (hook-output-under-cut), PreCompact keeping the task (precompact-keeps-task, awaiting one real autocompaction), the moments table said after the act (ways-at-their-moment), a Stop hook naming unlanded work (guard-stop-unlanded) - see subject hooks. Open: compact-window-effect, measure-skill-overrides, ide-tools-always-loaded; research adapter-from-the-idea on generating this adapter from the program.

Condenses
: 2026-12-08-ways-bound-to-moments, claude-code-how-it-stands, claude-code-how-we-use-it, claude-code-skill-overrides, use-claude-fully


### Row 5

About
: idea-to-code

Date
: 2026-12-08

Says
: How the base's ideas reach the program and its adapters. Decided (2026-12-08-the-idea-pinned-in-the-code, research adapter-from-the-idea) and built in 0.3.105 (idea-pins, claude-adapter-generated done): every decision, practice and moment has a stamp in src/ideas.rs, generated by ideal-agent ideas --write; code pins the ideas it realises by realises!(ideas::X, STAMP), which fails the build when an idea moves; ideas --check refuses a superseded, retired or unknown idea cited anywhere in the adapter; Claude's hooks.json, plugin.json and marketplace.json are rendered from src/adapter.rs's typed hook list. Open: roles-as-rows (research). Not known yet: whether the IDE shows a moved pin on save.

Condenses
: 2026-12-08-the-idea-pinned-in-the-code, adapter-from-the-idea


### Row 6

About
: data-schemas

Date
: 2026-12-08

Says
: Taken by the author 2026-12-08 (turn 2026-12-08-214820): a software practice is stated once in the canon and applied by ideal-agent (decision 2026-12-08-software-practices-stated-in-the-canon); a data file names the draft-07 schema generated from its types at raw GitHub at the producer's tag (decision 2026-12-08-a-data-file-names-its-generated-schema). The check stays strict (author, turn 2026-12-08-213705): a refused file names its producer, item and owner, read from the producers rows, and the agent escalates there (decision 2026-12-08-a-refused-schema-escalates-to-its-producer; ideal-agent 0.3.107). A producer's part is two lines with grenudi/schema-from-types v0.1.1 (decision 2026-12-08-schema-from-types-its-own-crate, research schema-crate); tad 0.10.0 publishes tables.schema.json and tad.schema.json and tad init names it; ideal-agent's tables.toml names it. Producers' items in data-schemas-owners (idealkb's with its owner); data-schema-editor-probe is rust-ide-one's.

Condenses
: 2026-12-08-a-data-file-names-its-generated-schema, 2026-12-08-a-refused-schema-escalates-to-its-producer, 2026-12-08-schema-from-types-its-own-crate, 2026-12-08-software-practices-stated-in-the-canon, data-schemas, data-schemas-how-it-stands, practices-home, schema-crate


### Row 7

About
: land

Date
: 2026-12-09

Says
: land is ideal-agent land (src/land.rs), and from 0.3.111 the only land: lab-machine installs scripts/land as land (decision 2026-12-09-land-is-the-rust-one-and-owns-its-cache; item land-replaces-the-shell). Two routes: github (checks and squash on GitHub, the shell land's) and local (checked here on the merged tree in a fresh worktree, with the pinned toolchain fetched when the host's is not it - decision 2026-12-09-land-fetches-the-pinned-toolchain - then GitHub's main moved to it), chosen by --route or git config land.route. Its tests are Rust, tests/land/ (the shell land's cases and the local route's). Its cache ~/.cache/land is its own: pruned after each local landing by age (14 days) and size (8G), shown by land --cache. Open: land-manual-repeats (waits on argenv), land-sees-a-completed-run-at-once (linux-phone-oco/docs: a completed run is still re-run only after the limit).

Condenses
: 2026-12-09-land-fetches-the-pinned-toolchain, 2026-12-09-land-is-ideal-agents-verb, 2026-12-09-land-is-the-rust-one-and-owns-its-cache, 2026-12-09-land-s-shell-tests-in-rust-and-its-cache-s-end, land-protected-main-status
