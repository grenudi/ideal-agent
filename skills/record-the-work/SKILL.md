---
name: record-the-work
description: Where and how thinking, decisions, research, backlog, hand-overs and the author's words are recorded - the project's tad base, through ikb. Use whenever you decide, learn, start or finish something, or hand over.
---

# Recording the work

Nothing may depend on anyone remembering: it goes into the owning project's own knowledge base, in the same
change as the work. General know-how - how agents work - goes to grenudi/ideal-agent; what is one project's
domain goes to that project (for every linux-phone place: linux-phone-oco/docs, each record naming its
place with `--project`).

A base is kept by tad and follows grenudi/ideal-knowledge-base (ask-a-knowledge-base). Record with
`ikb` (grenudi/ideal-knowledge-base; `sh bin/install-ikb.sh` in the base installs it): `ikb --help` lists the base's records
(one line each), `ikb help RECORD` gives the one you need - its options, written from its `records/*.sql` - then
`ikb RECORD --option value` (`ikb page` prints the whole on one page, for people). Text goes in from a file or stdin, never inside double quotes on the command line: there
the shell runs a backtick or `$(...)` before ikb sees it (a recorded command once ran and changed the author's
editor, 2026-12-03). `--found @- <<'EOF'`, its lines, `EOF` - the quoted `'EOF'` keeps the text as written - or
`--found @FILE`; one `@-` per call, the other texts in files. A plain word or id may stay inline. The id is made from the
brief, canon and render run after; never SQL, never by hand. What to say in each:

- **Decisions** - always with what was rejected and why; a decision and a research carry a one-line `--brief`
  (at most 200 characters; answers read briefs first). A choice made in the middle of a run is one too: a research row is
  enough only for what was seen. So is taking a guard out, or letting one more thing through a check: say what is
  not measured. Who carries out a choice that came by message asks for its row, or writes it, or sends its words to
  whoever lands there; a backlog row says what to do and is not the decision.
- **Research** - its finding is the row; its own material, if more than fits a row, in a dated folder:
  `--material auto` makes `research/SUBJECT/YYYY-MM-DD/`. Redone, a new row `--supersedes` the old.
- **Backlog** - one row per piece of work, its note saying where it stands and the next step; done only when
  what landed is read back from main.
- **Session log** and **sources** - what was done, considered, rejected; each source a row.
- **What it is about**: every record names its subject in `--about` (`tad q about` lists them), so that
  `tad q about --subject S` gives the subject's whole knowledge.
- **A summary**: when `tad q about` says one is due for a subject you recorded into, renew it in the same
  change - `ikb summary --about S --says ...`, how it stands now, naming the records that carry it.
- **A lesson about how a role must act** goes where that role reads at its start, in the same change as the
  log entry that records it: the role's brief when it is the domain's, or - when it holds for any domain - an
  upstream item to ideal-agent for its card or skill. A lesson only in a session log never reaches a
  launched run, which reads its card and brief, not logs (a surya keeper defused the watchdog on an
  unattended try, 2026-11-17, though docs #272 had logged the lesson).
- **An item or a decision names what to achieve, not the route**: "run the reader so it outlives you", not
  the tool, host or job runner of the day - the route is looked up when the work is done (the harness's
  subject, the domain's tools). A route named in an item outlives the route (walleye lost two tries to a
  retired job route, 2026-11-18); `scripts/route-check` flags a retired one.
- **A decision is superseded, never edited**: a new one with `ikb decision ... --supersedes ID` (or `--amends ID`
  for a part of it; `--scope` for whom it binds, `--tracked-by` for the item that carries it out); where
  decisions stand - in force, carried out, superseded - is `tad q decided` (bases following idealkb 0.14 on;
  ideal-knowledge-base decision 2026-11-18-decisions-are-superseded-not-edited).
- **A change to a row no record covers** (a status, a wait, a field of a decision, a source taken away):
  `ikb set TABLE --key K --field NAME=VALUE`, `ikb remove TABLE --key K` - checked; never `tad sql`, which the
  guard refuses for writes.
- **A missing record or query** is a new file in the base's `records/` or `queries/`, in the same change.
- **Work for others** - a patch, a finding, a correction or a question for a project, a list, a wiki, a standard, a
  person or another base (an improvement made in a domain base that is general goes to idealkb the same way) is an
  upstream item. Find and choose where first: `tad q upstreams` lists the places this base knows; for a new one
  look at how the place takes contributions (its contributing page, list rules, maintainers file), record what
  you found as research the dated way (`ikb research --material auto`, each source `ikb source`) and the place
  `ikb upstream` with its `--how`. Then `ikb upstream-item --upstream U --from-work ID --form F` - a patch or long
  message in its `--file auto` folder - and `ikb upstream-state` as it moves. A draft becomes `ready` only on the
  person's word; sending in their name is theirs to say. `tad q upstream` shows what waits.

Then land (land-a-change): the commit and its pull request are the record of
the work, signed by your AGENT_NAME. Hand-work done a third time asks for a tool: record it on the backlog.

A place still kept the older way (oco/ tables, glimpses - ocoeco, retired) is another project's legacy:
follow its own AGENTS.md there.

**The author's words** (practice 34): every turn of his, as said, with its moment, in the tad base of the
project whose question it answers, tied (`--about`) to the decision, research or item it led to:
`ikb turn --at "$(date -Is)" --text @- --about ID [--after TURN] <<'EOF'`, his words, `EOF` (idealkb 0.28.0 lays it in every
base; a base names what `turns.about` may point to in its `[[rules.references]]`). A turn spanning projects
goes where its question is owned; the others point to it. While he only experiments (in a
talk he leads), his words need not be kept: record what was learned, and his words where a decision rests on them.
marshall-oco/conversation is retired, kept as history (decision 2026-12-02-the-authors-words-live-with-the-work).

## Hand-over

An expert is a domain written down, not a session kept alive (ideal-agent decision
2026-11-17-experts-written-not-standing). A session started for one piece hands over when its piece lands; a
project's owner (titled `ABBR--ROLE--DOMAIN--owner`) stays and hands over when its context passes its size,
or when the project goes quiet and it is archived (decision 2026-12-09-one-lasting-owner-per-project;
keep-the-start-light, "Renew a long-lived role"). Either way, before your context is compacted:

1. Add to the domain's `DOMAIN-how-it-stands` research row, item by item, never rewriting it whole: where
   it stands, the dead ends, where experiments live (patches, switches, logs), what must never be done again.
2. Put the next step on its backlog item, and renew the domain's summary if `tad q about` says one is due:
   the short how-it-stands the next session reads first.
3. Close what you opened, as its owner: a process or a background shell, a window (an editor such as
   `rust-ide-zed`, opened for a step, is closed when the step ends), a timer or a unit you installed, a loop device or a mount, a tool version
   you installed beside the pinned one, a worktree, your `$AGENT_BUILD` but for what a record names. What must outlive you is handed on by name in the row of step 1 -
   what it is, who owns it now, when it ends (practice 48; decision 2026-12-03-cleanup-is-the-runs).
4. Then end the session; the next one starts fresh from the rows - an owner's under the same title. Notes
   outside a repository (a side session's notes folder) are a pointer at most, never the only copy.

A question about a domain: read its rows first; if they do not answer, message its owner directly (the
title its AGENTS.md `**Owner**` line gives, found in the session list); with none live, a short read-only consult from the rows - and every answer is written back as a row.
