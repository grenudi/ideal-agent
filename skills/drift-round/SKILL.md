---
name: drift-round
description: The patrol's daily drift round - what agents landed in the past 24 hours read against the ways, and a sample of the day's turns read for purpose; changes nothing, reports examples and counts. Use as the patrol, once a day.
---

# The daily drift round

A round of its own once a day, narrower than the health round (decision 2026-12-02-drift-round-is-a-patrol-round), held by the patrol card.

## The landings

What agents landed in
  the past 24 hours against the ways - practices, role cards, skills, recorded decisions (the author, 2026-12-02;
  decision 2026-12-02-drift-round-is-a-patrol-round). In a worktree of each place's main, REF the last commit
  before the day (`git rev-list -1 --before='24 hours ago' origin/main`), one row per place of counts:
  landings (`git rev-list --count REF..origin/main`), logic added to scripts, new or changed (`ideal-agent shell-logic --since REF`),
  new .py (`git diff --name-only --diff-filter=A REF origin/main -- '*.py'`), landings by another role
  (`scripts/who-lands PLACE '24 hours ago'`), and changed instructions that copy a base or name a retired route
  (`scripts/overlay-check` on an agent folder and `scripts/route-check` on the AGENTS.md, briefs and skills the day
  changed). A count that is not zero is read: a read-only `researcher` subagent reads each flagged file and the
  day's new tests and tools against the tools' models (look-around-first, "Ask the model") and the decisions, and
  what the day made against the eleven questions (know-the-thing: an owner of its facts, a way to ask it, an end,
  an origin), and
  names the line and the practice or decision it drifts from - a relation re-derived from strings that a tool
  models is drift.
  Each drift goes, with its counts and lines, to the top coordinator and to ideal-agent's builder (the session
  that keeps the roles), and on the backlog of its owner; a drift that shows a way not reaching the agents is
  ideal-agent's. A day with none sends nothing; the rows go in the round's entry, so the trend reads day by day.

## A sample of the day's turns, read for purpose

about three per lane (never a talk the author leads), and
  reports examples, not counts - a question to him that was not his, a rule followed against its purpose, a purpose
  lost after a compaction (its purpose file against what it did after) (decision 2026-12-24-purpose-before-rules).
