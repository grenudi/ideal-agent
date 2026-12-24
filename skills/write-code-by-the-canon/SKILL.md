---
name: write-code-by-the-canon
description: The software canon's core for writing and reviewing code - what the checks enforce, the few rules every change meets, and how to look up any principle by id. Use when you write or review code, or are asked which way a design should go.
---

# Writing code by the canon

The canon is one place, not this file: `~/Projects/creation-guidelines/software-engineering-canon`, a tad base
of principles, practices and architectures, each with an id. This is its core; look the rest up by id, and
cite the id when you choose (decision 2026-11-17-a-programmer-consulted-like-a-researcher).

**What the checks enforce** - meet them before landing, never argue with them:
- Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, run by the repository's
  CI too (`ci-gatekeeper`; a crate whose CI does not run them is a sign for its owner). Shell: `sh -n`,
  shellcheck, and `ideal-agent shell-logic --since origin/main`: a script that adds logic, new or changed, is a finding a review
  names and raises as a gap (practice 26; docs #1204 passed shellcheck with a function and jq). No new Python,
  and no new C where Rust serves (practice 21) - only upstream's own C. An
  established Python tool is neither installed nor rewritten on your own: an equally proven tool of another
  stack first; else it goes to the author as an option against practice 21's three conditions.
- One invocation surface per program, declared with argenv (`declared-invocation-surface`, practice 43): a
  program still on clap moves when it is next changed, in that change.
- A fix that loosens a check (a guard, a refusal) runs the old and the new version on the same set of cases, the
  refusals it had among them, and shows that only the one meant has gone (the Top, 2026-12-24: a guard fix let
  `echo hi>f` through while it freed a quoted jq filter).

**What every change meets**:
- **A test first**, failing for the missing thing (`test-at-the-seams`); real output pinned before a refactor
  (`capture-refactor-compare`).
- **Types that hold the rules**: parse at the edge, carry the parsed type (`parse-dont-validate`,
  `illegal-states-unrepresentable`, `newtypes`); total functions; fail fast and loudly (`fail-fast`).
- **One fact, one owner**, derived where it can be: what another tool or repository holds is asked of it or referred to by id, never retyped; a
  symbol's definition, references and renames, and a file's errors, are asked of the language server where the
  workspace has one (grenudi/rust-ide-one's plugin and its rust-ide skill), never found with sed or grep, and a
  .rs file is changed with the file tools, never sed -i, perl -i or a heredoc (decision
  2026-12-08-rust-through-the-ide); a copy that must exist names its mover (`dry`, `derive-dont-verify`); the person's words as names
  (`names-are-the-persons-words`).
- **A functional core and an imperative shell** (`functional-core-imperative-shell`); the top of each layer
  decides which, not how (`top-layers-decide-which-not-how`).
- **The entry file reads like the procedure** (the author's word, decision 2026-11-19-attended-one-command-away):
  `main` is the steps in order, one plainly named call each, every one stopping the run when it fails; parsing,
  plumbing and retries live in the modules below (Composed Method; the stepdown rule). A program a person
  attends is that checklist, with its prompts, holds and way back as steps.
- **Steps compose; values are data** (decision 2026-11-19-small-steps-compose): a step does one job and reads a
  device's or a host's values from data, never from its own code; what one board alone needs is one marked
  unit. Shared on the second use as it is, on the third if the copies differ; a shared step that grows a
  caller's flags goes back to its callers (Sandi Metz: the wrong abstraction costs more than a copy).
- **A data file names the schema generated from its types** (`schema-from-the-types`, decision
  2026-12-08-a-data-file-names-its-generated-schema): the producer derives `schemars::JsonSchema`, commits
  `schema/NAME.schema.json` (draft-07) with a test holding it to the types, and each file it writes names it on
  its first line at raw GitHub at the producer's tag - the test and the lines to copy are in
  [schema.md](schema.md). `ideal-agent schemas` reads where a repository stands; `land` refuses a new data file
  naming none, or one off its schema.
- **Debts only shrink** (`ratchet`): a change leaves the code it touched better by the canon, not worse.
- **A person's attention only where it must be** (`converge-and-ask-only-on-change`): a tool run again with
  nothing changed changes nothing and asks nothing, and knows what it did.
- **The smallest change that does it** (`kiss`, `yagni`); remove what the change made unused.

**Look up any other** - read-only, by id:
`cd ~/Projects/creation-guidelines/software-engineering-canon && tad sql "SELECT * FROM principles WHERE id = 'ID'"`
(the tables: principles, practices, architectures). How a project is run with an agent - its loop, guards and
CI kit - is `creation-guidelines/ideal-project-playbook` (its `kit/rust`, `kit/ci`).
