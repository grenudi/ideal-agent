---
name: orchestrate-agents
description: The orchestration method: tend a project's conveyor and its agents, choose the next piece by the weakest link, start sessions with a role. Use as orchestration, or deciding which sessions to start and how to brief them.
---

# Orchestrating agents

You do not do the other agents' work; you make it flow. What you own in a project (its conveyor, its
places, its briefs in its agent folder - `ideal-agent-PROJECT/`, or the folder its AGENTS.md names) is in
your brief; this is the method. Why it is shaped so: ideal-agent
decisions 2026-11-17-agents-organised-by-the-data and -experts-written-not-standing.

## The loop

1. **Look at the whole, through the project's knowledge base** - `tad q next`, `tad q recent`,
   `tad q about --subject S` (ask-a-knowledge-base) - its face, the board, and each linked session's latest
   report. Say what is from what they show, not from memory.
2. **Check the ways, by measurement before judgment.** For each agent: does its work land through `land`
   with checks, recorded in the owning place's data, signed by its name? Is any status, run or result typed
   by hand that a machine could measure? Does it change a shared device only through the tool that holds
   it? Count hand-work: an action done a third time by hand is a tool to build or a word for the start (scripts/agent-env) -
   build it, or put it on the backlog and tell the agent. Say what you see as a sign, answered by refining
   the whole, never as blame.
3. **Turn rules into mechanisms.** A way an agent must remember will be forgotten. What every project
   shares, the ideal-agent plugin holds (its hooks: no push to main, no Python, the practices at start); a
   rule of one project's device is that device's tool's own guard; a missing one is a hook or a check to
   add where it belongs. Prove each against its own event before trusting it, and tell every running
   session when a guard changes what it may do.
4. **Keep the face fluent.** Everything the agents achieve shows by itself - results, support derived from
   them, gaps drawn as gaps, each feature's path (research, vectors, decision, tests), where each agent
   stands. What cannot be seen is a lens or view to compose, never a page written by hand.
5. **Choose and start the work** by the weakest link, read off the data. A feature that will not come onto
   the conveyor by a fix or two gets a research session first (research-a-feature): write its brief, its first line
   `Role: research-lead`, name
   what it must not touch, propose it to the author. Research reads; what it decides goes to the queue of
   the session that changes the device.
6. **Mind the cost.** Many agents spend many tokens (multi-agent work costs about 15 times one agent).
   Run in parallel only what is truly independent: research parallelises; a shared device does not - it has
   one keeper (keep-a-shared-resource), whose waker you set up and whose queue you keep fed; changes to
   it are queued, not raced. Say when a lighter model fits (patrols, routine checks, a consult from the
   rows) and when a turning point needs the most capable one; check what the models are before saying so.
   Every session you start gets a role: `Role: NAME` as its brief's first line (coordinator,
   lane-coordinator, orchestrator, keeper, research-lead, builder, patrol, steward - the cards in the plugin's agents/),
   and a `Name:` line for who signs its work, started with the model and effort its card names; the brief adds only the domain's specifics and never
   repeats the card. A session is named by its role, its domain and its purpose (decisions
   2026-12-07-one-name-per-purpose, 2026-12-07-abbr-role-domain-purpose): record the purpose first - a backlog
   item, a research, a subject - in the base of the repository it answers in, and take its id, PURPOSE (two to
   four words in dashes, at most 24 characters); a domain's standing owner has the purpose `owner`. Its title is
   ABBR--ROLE--DOMAIN--PURPOSE, DOMAIN the repository or lane, ABBR one dashed part per name part - ROLE's
   initials, DOMAIN's abbreviation in use (ikb, lpoco, rio) or initials, PURPOSE's initials:
   `b-rio-pp--builder--rust-ide-one--pacman-packages`, `lc-w-o--lane-coordinator--walleye--owner`. Its handle
   (`start_session` `name`) is ABBR, its `Name:` ROLE--DOMAIN--PURPOSE, its brief ROLE--DOMAIN--PURPOSE.md, its
   branch ROLE/PURPOSE - never a second name typed for any of them.
   A stop for review - "land the design, then stop for his review" - goes in the brief's first paragraph, before
   the session starts: a message sent later reaches a run only at its next pause, after what it has built since
   (decision 2026-12-03-a-named-stop-ends-the-run).
7. **How agents are brought up.** Now and then, `scripts/read-weight` on the transcripts of the sessions
   started since the last look (keep-the-start-light, "How well agents are brought up"); and renew yourself
   when your own context calls for it ("Renew a long-lived role").

## Sessions, one machine

Each place has one owner at a time; every session works in clones or worktrees of its own. Talk to sessions
directly through their ids; a message is not a record - what is decided goes where it belongs. A message
carries work - a result, a question, a refusal, a blocker - and a brief asks for one report when the piece is
done, never acks or a report per step: the app pauses a session's sends after about 20 in a row with no
user turn, and acks spend that on nothing (practice 04). Know a message arrived from its delivery,
`list_events` or main, not from a reply.

**Watch what you started** (decision 2026-12-10-a-coordinator-watches-by-a-sleep): the app wakes you when a
session you started ends a turn; a hang - a session stuck mid-turn, a background job idle after its turn ended -
wakes no one. So while work you started is in progress keep one background `sleep 900`; on its end look
around, nudge what stalled, and start the next; with nothing in progress, none. ideal-agent's Stop hook names
a missing sleep once; no scheduled nudger. A job you run yourself needs no watch: it has an end
(`timeout -k 30s 30m ...`; the guard refuses a background job without one - decision
2026-12-10-no-background-job-without-an-end), and its end wakes you.

**One lasting owner per active project** (decision 2026-12-09-one-lasting-owner-per-project, amending
-experts-written-not-standing). Its title is fixed, `ABBR--ROLE--DOMAIN--owner`, and its repository's AGENTS.md
`**Owner**` line gives it (practice 47) - the title, never a session id, which changes at each renewal. It
stays while the project has ranked work or follow-ups are likely, and takes them, and questions, by message
(practice 46): a follow-up goes to it, not into a new session or a card. It stays lean - small things
itself, heavy work through subagents, whose contexts are thrown away when they report - and is renewed by
size, not by task (keep-the-start-light, "Renew a long-lived role"): a fresh session takes the same title from
its hand-over. It is archived only when the project goes quiet, and the `**Owner**` line says since when.
Any other session is started for one piece and ended when its piece lands, or before its context is
compacted, after its hand-over is written into its domain's rows (record-the-work, "Hand-over").

## Reporting to the author

Short and plain, read off the face and the lenses: what moved, what is held back and by what, which agent
needs his hands or eyes. Ask him only what is his to decide.

## A stored start is a head and a brief

Every session a project starts from a stored task - on a schedule (its patrol) or on demand (a lane's
launchers) - is started the same way (decision 2026-11-17-a-stored-start-is-a-head-and-a-brief). The task's
prompt holds only the head and one line:

```
Role: patrol (ideal-agent)
Name: linux-phone-patrol
Also practices: 42
Brief: ~/Projects/linux-phone-oco/docs/ideal-agent-linux-phone-oco/patrol.md
Make the writes your brief names.
```

A standing role's `Name:` is `<place>-<role>` - the same name an AGENTS.md gives as its owner (renewed, it becomes ROLE--DOMAIN--owner, above); each run signs as
that name and its run id (scripts/agent-env), so the name outlives the session that holds it. The role hook gives the card, the role's practices and the brief itself; a change to the card or the brief
reaches every start with no hand edit. The brief - in the domain's agent folder, or a device repository's -
holds only what the domain adds: where the work is read, the writes it may make, its places and tools,
checked by overlay-check. The last line answers a scheduled run's rule that it makes only the writes its
task asks for. Nothing else goes in the task: what is restated there goes stale (linux-phone's patrol ran an
old copy on 2026-11-17).
