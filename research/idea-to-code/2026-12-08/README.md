# adapter-from-the-idea: the idea pinned in the program, and Claude's adapter generated from it (2026-12-08)

The material behind research `adapter-from-the-idea`. Its question, from the author's turn of 2026-12-08:
how can Claude's levers be generated from a Rust program that implements ideal-agent's ideas? The levers are
the plugin manifest, hooks, skills, subagents and settings. The program keeps a transparent link from each
idea's source to the code that realises it, without copying the idea, so the two cannot drift. When an idea
changes, the program notices while it is being coded or compiled, because it holds the idea pinned and sees
that the pin moved.

**The answer**, in short:
- **A pin is a stamp.** Each idea row is pinned in code by its id and a stamp, a hash of the fields that carry
  the idea. This is Doorstop's suspect link.
- **A generated module holds the stamps.** `src/ideas.rs` holds each row's current stamp. It is generated,
  checked in, and kept fresh by a test, in the way rust-analyzer keeps its codegen.
- **A citation in code is a `realises!` line.** It fails to compile once its idea's stamp moves. The IDE shows
  that on save; it shows a missing idea at once, and a superseded idea as deprecated.
- **The adapter is generated.** Claude's adapter is generated from the program's typed list of hook commands
  and from Cargo's version by `ideal-agent adapter claude --write`, committed, and checked fresh by a test.
- **The link is written once.** It lives in the code. The view from the idea down to the code is computed from
  those `realises!` lines.

## What is, measured on main 5961577

| what | count |
|---|---|
| Claude adapter files (`.claude-plugin/`, `hooks/hooks.json`, `agents/*.md`, `skills/*/SKILL.md`) | 28 files, 1,452 lines |
| of them generated | 0, all hand-written |
| what the program reads from the base at run time | `data/practices.json` (live from main, else the plugin's copy, else `include_str!`), `data/routes.json` |
| distinct decision ids cited in `agents/ skills/ hooks/ src/ scripts/ .claude-plugin/` | 48 |
| of them in this base | 41 |
| of them in another base (idealkb, one-research and others), unresolvable here | 7 |
| of them already superseded | 2: `src/roles.rs:483` cites `2026-12-07-abbr-role-purpose`, superseded by `2026-12-07-abbr-role-domain-purpose`. `scripts/workarounds:2` names `2026-11-18-fork-first-workarounds-named` as "after", knowingly. |
| "practice N" citations in cards, skills and code | 46, none checked: a renumbered or retired practice goes unseen |
| what checks the plugin's version against Cargo.toml | a `jq`/`sed` step in CI |

The drift the author fears is already present, in one place: a comment in the code cites a decision that has
since been replaced, and nothing noticed. Each of the 48 ids and 46 numbers is a link with no pin.

## How others pin a source of truth (look-around)

| who | where the pin lives | what notices a move | what we take |
|---|---|---|---|
| **Doorstop** (`doorstop/core/item.py`) | in the child's link: `{PARENT-UID: stamp}`, where the stamp is SHA-256 of the parent's uid, text and refs | `uid.stamp != item.stamp()` marks the link suspect; `doorstop clear` re-stamps it once a person has looked | the model: a link carries the id and the stamp of what it rests on, and a person re-stamps it |
| **rust-analyzer codegen** (`xtask/src/codegen.rs` `ensure_file_contents`, CI `cargo codegen --check`) | generated files checked in | a test regenerates them and diffs; check mode panics with the command that updates them | `src/ideas.rs` is kept fresh the same way |
| **Nix fixed-output derivations** | `outputHash` | a hash mismatch fails, printing what was specified and what was got | the error message: the old stamp, the new one, and the command |
| **sqlx offline** | `.sqlx/query-HASH.json` checked in | a compile error when the file for a hash is missing | a pin can be a compile error |
| **OpenFastTrack** | `req~name~2`, a revision raised by hand | coverage of an old revision shows as uncovered | rejected: it relies on people remembering to raise it |
| **Lean blueprints** (one-research decision `2026-12-07-an-idea-is-held-as-typed-rows-realised-by-code-checked`) | the idea names its declarations | the blueprint checks they exist and have no `sorry` | done-ness is read from the code; LeanArchitect learned that what is written twice drifts |
| prost, OpenAPI, typify | generated into `OUT_DIR` at build time, or committed | a compile error, or a diff in CI | generate at build time when nobody reads the output; commit it when people review it |
| expect_test, insta | inline `expect![[..]]` or a `.snap` file | a test; `UPDATE_EXPECT=1` rewrites it | the update step is one command |

**Claude Code's plugin surface** (code.claude.com/docs, plugins reference and loading):
- A git marketplace is copied into `~/.claude/plugins/cache/MKT/PLUGIN/VERSION/` at install or update, and sessions load that copy. There is no build step, so **generated files must be committed**.
- The cache is keyed by `version`.
- Hooks may be inline in `plugin.json` or in `hooks/hooks.json`.
- In `agents/*.md` frontmatter, `hooks`, `mcpServers` and `permissionMode` are ignored.
- Anthropic publishes no JSON Schema. SchemaStore has the manifest and marketplace schemas, and `claude plugin validate --strict` is the check.

## The design

```mermaid
flowchart LR
  subgraph base["the idea: ideal-agent's base (data/)"]
    P["practices"]
    D["decisions"]
    M["moments (ways bound to events)"]
  end
  subgraph prog["the program (src/)"]
    I["src/ideas.rs<br/>generated: one const per row,<br/>id, stamp, brief as doc"]
    C["code: realises!(IDEA, stamp)<br/>next to the item"]
    H["typed hook list<br/>event, matcher, command, realises"]
  end
  subgraph claude["Claude's adapter (generated, committed)"]
    J["hooks/hooks.json"]
    PJ[".claude-plugin/plugin.json<br/>marketplace.json"]
  end
  P --> I
  D --> I
  M --> I
  I -- "stamp compared at compile time" --> C
  C --> H
  H -- "ideal-agent adapter claude --write" --> J
  H --> PJ
  T{{"cargo test: ideas and adapter fresh"}} -. checks .-> I
  T -. checks .-> J
```

**The pin.**
- Each idea row has a stamp: the first 16 hex digits of SHA-256 over its id and the fields that carry the idea.
- For a decision those fields are brief, decision, why, rejected and scope; for a practice, its text and why; for a moment, its event, condition and saying.
- Status and bookkeeping fields (`tracked_by`, `shown_in`) are left out, so recording progress does not move a pin. This is Doorstop's rule of leaving a parent's own links out of its stamp.
- The program names the field set per table, so a new table is one line.

**Where the stamps live.**
- `src/ideas.rs` is generated by `ideal-agent ideas --write` from `data/*.json`, and is never written by hand.
- Each row becomes one const: `pub const D_2026_12_08_WAYS_BOUND_TO_MOMENTS: Idea = Idea { id, table, stamp }`.
- Its doc comment is the row's brief, followed by `tad q row --id ID` for the rest. A hover in the IDE therefore shows the idea in one line, and the brief is a generated cache, never written twice.
- A superseded row gets `#[deprecated(note = "superseded by ...")]`, which rust-analyzer strikes through and `clippy -D warnings` refuses.
- A retired practice's const is removed, so citing it no longer resolves.
- `tests/idea_pins.rs` regenerates the module and diffs it, as rust-analyzer's codegen check does. A change to an idea therefore cannot land without the regenerated module in the same pull request, and that diff shows the moved stamp to the reviewer.

**How a link reads in the code.** It is one line next to the item that realises the idea:

```rust
realises!(ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS, "3f9a0c1e7b2d4a55");
pub fn moment(event: &Event) -> Saying { ... }
```

- The line expands to `const _: () = assert!(same(IDEA.stamp, "3f9a..."), concat!("idea ... moved since pinned ..."));`.
- If the stamps differ, compilation fails: `cargo check` on save shows it in the IDE, and the build and CI refuse it.
- `ideal-agent ideas --check` prints the old stamp, the new one, and `ideal-agent ideas --diff ID`, which shows the row as pinned (found in git history by its stamp) beside the row as it is now.
- A person reads that diff, changes the code if the idea's change requires it, and writes the new stamp. That is the re-stamp, Doorstop's `clear`.
- Citations in Markdown (cards, skills) stay text, but the same check reads their ids and practice numbers and refuses an unknown, superseded or retired one.

**From the idea down to the code** is computed, never written: an idea's realisations are the `realises!` lines that cite its const. These are its references in rust-analyzer, and a listing in `ideal-agent ideas --realised`. Done-ness comes from the items' bodies (no `todo!`), as the one-research blueprint asks.

**Claude's adapter.**
- `src/adapter/claude.rs` holds the hooks as a typed list. Each entry holds:
  - the event, matcher and timeout;
  - the `ideal-agent` subcommand, from the argenv contract;
  - the idea it realises.
- `ideal-agent adapter claude --write` renders that list into `hooks/hooks.json`. The hooks' description is made from the briefs of the ideas they realise.
- The same command renders `.claude-plugin/plugin.json` and `marketplace.json` with `version` taken from `CARGO_PKG_VERSION`, which removes CI's separate bump check.
- `--check` diffs those files, and a test runs it.
- The files stay committed, because Claude installs from git without a build.
- Skills and role cards stay hand-written prose files for now; see below.

**Which levers are generated, and when:**

| lever | generated from | when |
|---|---|---|
| `hooks/hooks.json` | the typed hook list in `src/adapter/claude.rs` | first: the four hook builds made every entry one line calling `ideal-agent SUBCOMMAND`, so the generator only renders them |
| `plugin.json`, `marketplace.json` | `Cargo.toml` (version), the decision `2026-11-17-one-home-for-agent-know-how` (description) | first |
| `agents/*.md` frontmatter (name, description, model, effort, skills) | a `roles` table, which does not exist yet | later, after roles-as-rows |
| `agents/*.md` body, `skills/*/SKILL.md` | stay prose files: the idea itself, read once in order (AGENTS.md: prose read once is a file), in a format other agents read too (agentskills) | never generated; their citations are checked |
| settings, `.mcp.json` | not used by this plugin | not known yet |

## Rejected

- **A pin on the base's release or a git commit.** It moves on every landing, so every unrelated change raises an alarm, and it does not say which idea moved. A per-row stamp says exactly which one.
- **A hash of the whole `data/*.json` file.** It is as coarse as a commit.
- **A revision a person raises by hand (OpenFastTrack).** It relies on memory, and its omission is the drift this research is meant to stop.
- **`build.rs` generating the ideas module into `OUT_DIR`.**
  - It would notice a move without a regenerate step.
  - But nothing would be left in git to review, so a moved idea would not show in the pull request that moved it.
  - The build would depend on the whole base, and rust-analyzer reruns build scripts erratically.
  - The checked-in module plus a freshness test shows the moved stamp in the diff.
- **A proc-macro `#[realises(...)]` reading `data/` at expansion.**
  - Nicer to read than the macro line.
  - But it needs a second crate.
  - File reads in proc macros are not tracked on stable (`proc_macro::tracked_path` is unstable), so rust-analyzer and Cargo cache stale expansions: a move would go unseen, which is exactly the failure to avoid.
- **A test that greps the source for ids, and nothing more.** It notices only in `cargo test`, never while coding, and a typo in an id would still compile.
- **The idea row naming its Rust items** (one-research decision `2026-12-07-an-idea-is-held-as-typed-rows-realised-by-code-checked`, point 3).
  - For a pin, the code must hold the idea's stamp. Writing the link on the idea's side as well would write it twice.
  - Here the link lives in the code, and the idea-to-code view is computed from it.
  - This is proposed back to one-research, and the decision is not changed here.
- **Generating at install, or a marketplace `command` source.** A git marketplace has no build step. Hooks are needed before the program is built. The installed adapter would differ from what was reviewed.
- **Copying each idea's whole text into the code or the adapter.** That is the drift itself. A brief as a generated doc comment is a cache that a test keeps fresh.
- **Generating skills and role-card bodies now.** They are the idea's own prose, not its implementation. Rendering them from rows would need the rows first, and no measure shows the files drift. Their citations are checked instead.

## Not known yet

- Whether `cargo check`'s const-eval error reaches the IDE in this setup (flycheck on save in Zed through rust-ide-one) or only at build time. Unresolved and deprecated names are rust-analyzer's own diagnostics and reach it at once.
- Ideas held in other bases: one-research's decisions, idealkb's ways. The same module could be generated from another base pinned at a release. That would be a proposal for tad, as one-research's realised-by-rust-checked is.
- Whether settings or `.mcp.json` would be needed by another adapter.
