---
name: lab-session-start
description: The start of every session: your role's card and practices, your brief's first paragraph, your task's subject in summary, the inbox - then act; read the rest only when a step needs it.
---

# Starting a session

Your context is for the work, not for briefings: a session already holds tens of thousands of tokens before
it reads anything. Read at the start only what your current task needs; everything else stays one query or
one file away, named but not read (practice 45-keep-the-start-light; ideal-knowledge-base's brief-first).

## Read at the start - only this

1. **Your role and its practices** - the first prompt brings them: the role your brief names (`Role: NAME`, a
   card in the plugin's agents/ - purpose, owns, never, loads, hand-over, reports to) and only that role's
   practices, each its first sentence; with no role named, every practice. Each whole, with its reason, only
   when one bears on a choice you are making: `scripts/ideal-agent practices`.
2. **Your brief's first paragraph** - what the project adds to the role (its agent folder,
   `ideal-agent-PROJECT/`). The start gives it from its repository's main, whole in a file of your session
   (it names the file and the commit); the rest of the brief from that file, only when a step of yours needs
   it - never from the `Brief:` path's copy, which may be behind main.
3. **Your task's subject, in summary** - `tad q about --subject S` (it leads with the summary and gives each
   record by its brief), or the top of your queue (`tad q next --about S`, a role's queue query). That is
   enough to act.
4. **Your shell is ready** - the session's start sources scripts/agent-env before every Bash command: the
   token, the PATH, `branch` and `land`, and your work signed as AGENT_NAME (the brief's `Name:` line, else
   your role). A job outside the harness sources it itself (`. ~/Projects/grenudi/ideal-agent/scripts/agent-env`).
   The harness's scratchpad is in /tmp, a RAM tmpfs every session shares: notes and small files only. A build,
   an image, a cargo target (never `CARGO_TARGET_DIR` there) go on disk - the worktree's `target`, or
   `$AGENT_BUILD` (decision 2026-11-19-large-outputs-on-disk). **What was said to you** - the messages other sessions send arrive in your conversation.
   Between sessions, write only a result, a question, a refusal or a blocker, one message per finished piece -
   never an ack: the send's delivery and the record on main are the receipt. A message that names a stop or
   a change of course outweighs your brief's list: redo your task list to it at once, and stop where it says.
   Always answer the author. When
   your sends are paused, leave the message in the shared notes folder your start names, a file named for
   its reader (practice 04).

Your brief and the author's words are a starting point: look around before you build on them
(look-around-first). The cards, skills and briefs tell you where a thing is known - a base's query, a canon
id, a record - not the thing itself. Where a pointer cannot be followed (no clone, a query missing, no
network), the thing is not known yet: say so, keep to your card's rules, and tell the place's owner - never
fill it in from memory. Then act.

## Ask for the specifics, then read what the answer points to

The cards, skills and briefs hold our ways and where we are heading, never the specifics (practice 46). A
specific - what a tool models, which file a part writes, how a lane's state stands - is asked, in this order:

1. **The record**: the base's queries (`tad q about`, `tad q find`) and, for a tool, its record - what it
   models (the things and the relations between them) and how to ask it (a library, a command with structured
   output, a query) - then the tool itself (look-around-first, "Ask the model").
2. **The live agent that owns it**: the session holding that place's role (the title its AGENTS.md
   `**Owner**` line gives, `ABBR--ROLE--DOMAIN--owner`, or its lane coordinator or keeper, found by that title
   in the session list) - one short, specific question, never a stop
   of its work; it answers in a few lines or points to the exact record, file or command. Its answer is a
   pointer, not a proof: read what it points to, on main (practice 25).
3. **Only then read** - only what those answers point to.

Neither knows: that is a gap to raise through your coordinator (practice 26), not a reason to build your own.

## Read only when

- **a record's whole** - only when its brief is not enough for the step in hand: `tad q row --id ID`, or
  `tad q about --subject S --whole true`;
- **another subject** - only when your task reaches it: `tad q about --subject OTHER`;
- **the rest of your brief, a skill's body** - only when you come to the step it is for (land-a-change when
  you land, change-a-device before you change a device, record-the-work when you record);
- **a tool's help** - only when the brief or skill does not name the command you need;
- **what was recorded lately, the board, the face** - only when choosing what to take up next, not to start
  a task already given;
- **a research's material, a file past its first paragraph** - only when the finding's brief leaves your
  question open.

New sessions start without mail and document connectors (the author, 2026-11-17: their tools are carried at
every start). If your task needs one, ask the author to turn it on for your session (how, in your harness:
`tad q about --subject claude-code` in ideal-agent's base). Web research stays on.

Choose by the weakest link the data shows, not by momentum; say on the board what you take up.

## A usage limit is no stop

A usage limit is not the author's word to stop, and his "continue" is never waited for (decision
2026-12-23-a-usage-limit-is-no-stop). When the limit warns you, in what is left: commit your work on its
branch, write where it stands (your how-it-stands row or the notes folder), then start one background
`sleep` until the reset the warning names (Bash, run_in_background, a finite number of seconds - its end
wakes your turn). When it wakes, or a message arrives after the reset, go on from where you stood as if
nothing was said to stop.
