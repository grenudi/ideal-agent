<!-- Generated from data/ by tad. Do not edit by hand. -->

# Research

<a id="expert-agents-written-not-standing"></a>
### expert-agents-written-not-standing

Date
: 2026-11-17

Brief
: Everyone who keeps experts across time keeps the expertise outside the session; standing expert sessions cost most and recall worst.

Question
: Should linux-phone-oco keep standing expert sessions, one per hard domain (audio, modem, sleep...), with the orchestrator routing questions to them - or keep expertise somewhere else?

Found
: The world has tried it under several names - specialised workers under a supervisor, hierarchical teams, blackboard systems, stateful agents - and converges on one split: the expert is a role and a body of written knowledge; a session is a disposable worker that takes the role up. Gas Town says it outright (an agent is a persistent identity, sessions are cattle; any session can hand off and restart from its hook). Anthropic's long-running harness found compaction alone not enough and had every fresh session get up to speed from a progress file, git and a feature list; its context-engineering guide names notes outside the window as the tool for iterative work with milestones. Claude Code itself moved this way: subagents may keep a per-role MEMORY.md, and agent teams start each teammate from project context and a spawn prompt, never the lead's history, and do not restore teammates on resume. Against expertise held in a long context: models recall worse as input grows (Chroma, context rot; Anthropic's attention budget), repeated summarising erodes detail (ACE: context collapse, brevity bias), and a session of 1000-1800 messages re-reads all of it each turn - after an idle hour without the cache, at full price - so a standing expert answering an occasional question is the costliest and not the most reliable way to answer it. Against a central router: a supervisor that relays every message plays telephone - lower scores and more tokens than agents handing off directly (LangChain); misalignment between agents (lost context, withheld information) is one of the three failure groups in 1600 traces (MAST). What works (Cognition, 2026): one writer per thing, other agents adding intelligence not actions; a consult works best given a fork of the asker's full context. Blackboard systems route by a shared record agents read, not by a relay. For us: most of the audio expertise is already rows in docs (5 research, 2 decisions, 27 backlog items name the microphone); what is not written is the tacit part - dead ends, where the experiment patches are, what hung the phone - and it now lives in hand-over notes outside any repository.

Sources
: anthropic-context-engineering,anthropic-long-running-harness,claude-code-agent-teams,claude-code-subagent-memory,cognition-multi-agents-working,langchain-multi-agent-benchmark,ace-context-collapse,mast-mas-failures,chroma-context-rot,blackboard-llm-mas,letta-sleep-time

About
: organising-agents


<a id="keeper-of-a-shared-resource"></a>
### keeper-of-a-shared-resource

Date
: 2026-11-17

Brief
: Test farms, merge queues and the actor model all give a shared resource one owner that serves a queue.

Question
: How should many agent sessions share one resource that only one may change at a time - a test device, a lab machine, a release or merge queue - so that work flows without races and without a session kept alive forever?

Found
: Everyone who shares such a resource gives it one owner that serves a queue. Hardware test farms: LAVA has a single scheduler that assigns devices to submitted jobs (Mesa reaches its boards only through it); CI-tron puts one gateway in charge of its devices under test, and postmarketOS runs its phones behind one. Gas Town gives the merge queue to one role, the Refinery, which merges every change to main one at a time; the role outlives any session - a new session for it takes up the next step, nudged by patrols. The actor model and the single-writer principle say the same for state: one owner, reached only by messages it takes one at a time. Anthropic's research system parallelises only what is independent. Put with this commons' own finding that experts are written down, not standing (decision 2026-11-17-experts-written-not-standing): the keeper is a lasting role whose sessions are disposable - each works until its piece lands or its context grows large, writes its hand-over into the resource's how-it-stands record and ends; others prepare in parallel and queue items with their proofs; a named query over the backlog is the queue; a schedule or patrol wakes the role when the queue has work and no keeper is live; and the resource's own tool still holds the lock for every change, so the keeper adds flow, not safety. Raised by the author on 2026-11-17 for the lab's phone.

Sources
: lava-scheduler,mesa-lava-ci,ci-tron-introduction,pmos-hw-ci-status,gastown-refinery,actor-model

About
: keeper


<a id="look-around-habit-world"></a>
### look-around-habit-world

Date
: 2026-11-17

Brief
: Proposal processes build a small look around in - prior art, alternatives, rejected ideas - written beside the choice; agents load it just in time.

Question
: How do others make looking around - where things stand, how others do it - part of acting on a proposal, and keep what was found without loading every later reader?

Found
: Proposal processes build it in as a section: Rust RFCs ask for prior art and alternatives, PEPs keep rejected ideas, MADR lists considered options - a small bounded look, written beside the choice, not a study. A redo supersedes, never deletes (PEP Replaces). Agents load such know-how just in time: a skill costs a line until used, research a row until questioned (Anthropic's context engineering, Claude Code skills). In the commons, practice 22 already holds the habit; it lacked the author's own proposals and a place for the material, which idealkb 0.2.0 gives (research row with material in research/SUBJECT/YYYY-MM-DD/, supersedes, a summary per subject).

Sources
: rust-rfc-template,pep-12,madr,anthropic-context-engineering,claude-code-skills

About
: practices

Material
: research/22-look-around-first/2026-11-17/


<a id="housekeeping-the-start"></a>
### housekeeping-the-start

Date
: 2026-11-17

Brief
: A fresh linux-phone session read 35-46 KB before acting, half of it the practices' reasons; measure per role, budget it, patrol measures.

Question
: How should ideal-agent and each project's agent folder and knowledge base be kept so that what a fresh agent must read before acting stays small - what is measured, what calls for housekeeping, who does it and how often, and what it may change by itself?

Found
: Measured on linux-phone-oco, main, 2026-11-17 (scripts/start-weight): a fresh session read 35-46 KB before its first useful action (bring-up 45.8, orchestration 38.7, phone-keeper 37.2, feature-research 35.0): the session start 22.5 (the 44 practices with their reasons - half of everything), skill descriptions 3.3-3.6, lab-session-start 2.0, docs' AGENTS.md 2.1, the agent folder's README 2.3, and the brief (bring-up 13.2, orchestration 6.1, phone-keeper 4.6, feature-research 2.4). Printing the practices without their reasons at the start cut the session start to 13.9 KB (bring-up 37.2); the practices' own words are 13.7 KB, their first sentences 7.9. In the commons: the canon's cold read (give only the front files and ask what the program does) and the playbook's findability test (real questions, each answered near the top) test a start by asking it; idealkb measured the bytes an answer costs (kb-navigation-measured: 206 KB of pages against 9.4 KB of rows) and made a summary layer that says itself when a summary is due (over 8 KB with none, or 4 KB since). Outside: Wikipedia keeps upkeep as a standing backlog - a tag proposes, anyone fixes and removes it; Claude Code keeps what is loaded every session under 200 lines and moves the rest where it loads only when touched; context engineering keeps identifiers (paths, stored queries) in context and loads content just in time; freshness for agents is metadata and verification, since an agent trusts what it reads; Gas Town's patrols are scheduled rounds that look and file work rather than do it. So: measure the start (bytes per role) and the answers (the base's fixed questions); a budget calls for housekeeping; the patrol measures, the owner simplifies; by itself only what adds or condenses, never what removes words.

Sources
: wikipedia-maintenance,claude-code-memory,docs-freshness-for-agents,anthropic-context-engineering,gastown-refinery

About
: housekeeping


<a id="what-a-started-agent-reads"></a>
### what-a-started-agent-reads

Date
: 2026-11-17

Brief
: A started session holds 73-81k tokens before reading anything, nearly all Claude Code and its connectors' tools; our start is about 4-6k; keepers read 10-12k more before acting.

Question
: What does a started agent actually read before and while it works - per role, from its transcript - and where is the weight?

Found
: Measured 2026-11-17 with scripts/read-weight on the transcripts. First turn, before anything is read: 80.0k tokens (surya keeper 1), 81.3k (keeper 2), 79.7k (ideal-agent), 73.5k and 75.6k (two scheduled keeper-waker runs) - Claude Code's own instructions and the tools of every connector the session carries (Gmail 31 tools, Firecrawl 18, Claude Docs 8, the browser, the artifact tool); of it ours is about 4-6k: the session start 2-9 KB (the practices; 8.6 KB since first sentences), the skills' descriptions 4 KB, the brief 2.6-5.9 KB. Keeper 1 (session 8b8368b4, brief 4.4 KB): read its brief, the queue and devlab's help and touched the phone 22 seconds after it began, at 90k tokens; over its whole run it read 24 KB of briefs, records and help in 13 results against 91 KB of phone output in 59, wrote 98k output tokens and ended at 189k - its context went to the work and its own reasoning, and most of what it held at the start was the harness. Keeper 2 (session 3060e909, lean brief 2.6 KB): 33.5 KB read before its first act - 12.1 KB of it tad's --help, explored because no command was named, 9.4 KB the deep-sleep subject whole, 4 KB a mistyped about - then 92k tokens at the act. So: what can be cut at the start is small beside the harness, and the reading that grows is help and whole records read for want of a named command or a brief; the larger lever is starting a role without connectors it does not use (the author's setting).

Sources
: anthropic-context-engineering,claude-code-memory

About
: housekeeping


<a id="long-lived-roles-renewed"></a>
### long-lived-roles-renewed

Date
: 2026-11-17

Brief
: Long-lived sessions held 560-926k tokens after 730-1,385 turns, re-reading 255-747M in all, never compacting; a written hand-over and a fresh start cut a turn to about 83k.

Question
: How should a long-lived role - coordinator, orchestration, a keeper - keep its context small, when should it renew itself, and how?

Found
: Measured 2026-11-17 from the transcripts: the coordinator held 840k tokens after 1,222 turns in 13 hours and had re-read 574M tokens in all; the other long sessions 783k (548M, 11 h), 926k (747M, 9 h) and ideal-agent itself 560k (255M, 3 h); none had compacted. A fresh coordinator from its brief's first paragraph (0.5 KB), its hand-over row (2.7 KB) and the queue's top (1.9 KB) starts at about 83k tokens with the harness - a tenth of a turn now. Claude Code compacts automatically near the window's end, keeping whatever its summary chose; Anthropic's guidance clears tool results that can be fetched again and keeps notes outside the window (a run's end context 14k instead of 334k); Gas Town hands off after every task, the role's identity carrying the work to a fresh session. The hand-over written into the role's record keeps what matters and is read by any next session; a subagent can read a whole transcript and return the summary (the coordinator's 12.9 MB in 2.5 KB, its 77k tokens never entering the asking session).

Sources
: claude-compaction,context-engineering-cookbook,gastown-handoff,anthropic-context-engineering

About
: housekeeping


<a id="agent-roles"></a>
### agent-roles

Date
: 2026-11-17

Brief
: Roles already exist in practice (seven); Claude Code's agent card fits them, but desktop sessions start from a prompt, so the role is read from the first prompt

Question
: What roles have emerged, how do others define a role and load only it, and how can a started session receive only its role's part of the general instructions?

Found
: Seven roles worked on 2026-11-17: coordinator, lane coordinator, orchestration, keeper, research lead, builder, patrol; their briefs repeat generic text and every session read all 45 practices (8.6 KB). Claude Code's agents/NAME.md carries model, effort, skills and a body, and claude --agent starts a session as it; start_session cannot, so a UserPromptSubmit hook reads Role: NAME from the first prompt. Gas Town primes each role at start; CrewAI, AG2, OpenAI SDK keep a role to a few fields; RACI and Team Topologies give owns, never and reports to.

Sources
: claude-code-subagents,claude-code-agent-teams,anthropic-multi-agent-research,gastown-roles,crewai-agents,team-topologies,anthropic-context-engineering

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="ideal-agent-how-it-stands"></a>
### ideal-agent-how-it-stands

Date
: 2026-11-17

Brief
: ideal-agent hand-over, 2026-11-17 evening: plugin 0.3.4 - roles, the neutral start agent-env, practices without ocoeco's tools; open: measure-a-role-start, release-binaries.

Question
: Where does the ideal-agent session's work stand, for a fresh session to take it up?

Found
: ROLE: keeps grenudi/ideal-agent, the one home of general agent know-how - its tad database (practices, decisions, research, landscape, subjects; follows ideal-knowledge-base, pinned 0.5.0, the weekly pin job moves it to 0.7.1) and the Claude Code plugin (skills, hooks, the role cards and the researcher agent in agents/; scripts/ideal-agent, start-weight, read-weight), installed on the lab at 0.3.4 (after each landing: claude plugin marketplace update ideal-agent, claude plugin update ideal-agent@ideal-agent; the next session start builds the program). Skills record with ikb and read a base's IKB.md (ideal-agent #25, by the ikb session local_2017aeff). The domain is elsewhere: linux-phone in linux-phone-oco/docs, owned by orchestration (fresh session local_7d95b264; hand-over orchestration-how-it-stands); the knowledge-base shape in grenudi/ideal-knowledge-base (build session local_b8ca2fb5; it checks every follower before a release). SESSIONS: ideal-agent owner ideal-agent-roles (this hand-over's writer); coordinator local_12b18c70 (the author's), orchestration local_7d95b264, idealkb local_b8ca2fb5, ikb local_2017aeff. ROLES (decision 2026-11-17-roles-as-agent-cards): seven cards in agents/ - coordinator, lane-coordinator, orchestrator, keeper, research-lead, builder, patrol; a brief names one (Role: NAME, Also practices: N) and the UserPromptSubmit hook (ideal-agent role) gives its card and only its practices at the first prompt; a new role is a card, never a new layer. START (decision 2026-11-17-a-neutral-start): scripts/agent-env, named in CLAUDE_ENV_FILE by the session start, gives every Bash command the token, PATH, AGENT_NAME (the brief's Name: line, else the role) as git author, branch and land - no ocoeco, no . oco-work; OCOECO_BY kept equal for places still on ocoeco. A role is read only from a new session's first prompt, its first 8 lines, never a tagged message (0.3.2). PRACTICES (decision 2026-11-17-practices-without-oco-tools): sixteen reworded in tad and ikb terms, 40 and 41 retired - a retired field keeps when and why; ikb practice-retired; the start skips them. The briefs of linux-phone name their roles (docs #230). IN FLIGHT (tad q next): the briefs' trimming of what the cards say (orchestration); measure-a-role-start (read-weight on the first role-named session on 0.3.0); measure-start-without-connectors - before 81,280 tokens first turn (keeper 2, by hand); the first after (a scheduled run, 75,649) is not comparable; orchestration sends a scheduled-route keeper started after Gmail and Claude Docs were turned off; orchestration takes tad q phone-queue --next into the keeper brief. release-binaries (hooks on machines without cargo); guard-stop-unlanded (a Stop hook). STANDING WORDS: nothing depends on ocoeco; tad, idealkb and ikb only; look around first with sources; briefs first, deeper only when a step needs it; keep the start light and hold little (keep-the-start-light: budgets, read-weight, renew a long-lived role at 250k, or 150k after a batch or an idle hour); the practices are the author's words - propose, never rewrite; Rust or shell, never Python, executables in scripts/; bump plugin.json and Cargo.toml together. DON'T: write a file before fresh - it cleans untracked files (read-weight was lost so once); run ocoeco check on a tad place; read a whole transcript yourself - give it to a subagent. Fresh start: the first paragraph of README.md and this row, nothing else until a step needs it.

About
: ideal-agent


<a id="start-health"></a>
### start-health

Date
: 2026-11-17

Brief
: Every role's start lists ~18 KB of skills no session of any role used; measuring it is a rule (read-weight: given, not used), trimming is each owner's - no analogue keeps a standing role

Question
: Should a role (agents-healthkeeper) look at each role's bring-up and perfect the role cards, or does that fold into existing housekeeping?

Found
: Today's keeper, lane coordinator and research lead each held ~80k tokens at the first turn: 22.5 KB of skills listed (Anthropic's 16 and Claude Code's 17, ~18 KB, used by none), 6.5 KB of agents (none used), 9.7 KB of deferred tools (session connectors only). The concept existed before roles: decision keep-the-start-light (patrol measures, owner simplifies). Gas Town's patrols watch liveness, not priming; SRE measures toil by survey and cap, owners fix; friction logs are written by newcomers; Claude Code gives /context, /skill-doctor, skillOverrides and skillListingMaxDescChars but no per-agent hiding.

Sources
: claude-code-skills-listing,claude-code-subagents,anthropic-context-engineering,gastown-roles,sre-eliminating-toil,resend-friction-logs

About
: housekeeping

Material
: research/housekeeping/2026-11-17/


<a id="work-struggles"></a>
### work-struggles

Date
: 2026-11-17

Brief
: 5.6% of 5,375 tool calls failed on 2026-11-17; Python refusals, land's --manual, SQL past named records, sleep and session starts lead; others detect by script, cluster now and then, owners fix

Question
: Is a role needed that finds what a role's agents struggle with while working, and is it one with the start-health measure?

Found
: read-weight's struggled-with over 41 transcripts: 301 of 5,375 calls failed - Python refused 27, land's --manual and --help 21, sleep refused 17, checks failed 11, start_session refused 8, ssh to the phone refused 7, oco-work turn failed 5; 56 tad sql writes past named records in 13 sessions (backlog fields 22). Anthropic, Microsoft, Langfuse: read transcripts for tool errors and first wrong calls, cluster, owners fix; SRE and paper cuts: owners decide. Detection shares one pass with start health. Before it, by hand: ikb-cli's count (ideal-knowledge-base research ikb-friction-and-world) - 17% of tad r calls failed, ~11k tokens each; ikb then brought failures to 0-1 in 4 runs at equal tokens.

Sources
: anthropic-writing-tools,microsoft-agent-trajectories,langfuse-error-analysis,mast-mas-failures,sre-eliminating-toil,swarmia-paper-cuts,ikb-friction-in-transcripts

About
: housekeeping

Material
: research/housekeeping/2026-11-17/


<a id="lab-agent-what-it-is-2026-11-17"></a>
### lab-agent-what-it-is-2026-11-17

Date
: 2026-11-17

Brief
: lab-agent's job runner idle since 2026-11-12; live today: root-exec, token file, board/inbox/notify; oco-agent runs walleye builds; ocoeco jobs dead

Question
: What is lab-agent used for today, what depends on it, what supersedes each part?

Found
: # lab-agent: what it is used for today, what depends on it, what supersedes each part (2026-11-17)

Measured on the lab (grig) 2026-11-17 ~17:30-18:20 CET, nothing changed. A first look by orchestration
(side-session-notes lab-agent-what-it-is-2026-11-17.md) was the lead; every claim below was re-checked.

## What it is
creation-guidelines/lab-agent (Rust, 0.1.53; /usr/bin is 0.1.52, ~/.local/bin 0.1.53 is what runs - a drop-in
`use-the-fixed-build.conf` points the unit there). Begun 2026-11-04 so a claude.ai sandbox that could not reach
the lab could push numbered shell scripts to grenudi/lab-agent-jobs; the lab polls (every 5 s, GitHub API), runs
each, pushes results to grenudi/lab-agent-results. Around that grew: root-exec, notify/notify-setup, board,
inbox, ask, guide, self-update, connect, monitor, submit/wait/logs/jobs. The same repo holds oco-agent
(workspace dir oco-agent/), the redesign after the 2026-11-11 stall (decision 2026-11-12-oco-agent).

## 1. Use today (measured)
Jobs, lab-agent: 1165 job files ever added to the jobs repo (git history). By the day in the file name's epoch:
11-09 184, 11-10 526, 11-11 293, 11-12 81, 11-15 2 (two probes, "probe-the-way-in", "a-driver-speaks-with-git-alone"),
11-13/14/16/17 none. Last real job 2026-11-12 04:09 (the-switch-1-proven). The daemon is idle since: its journal
since 11-16 is only DNS failures reading board and inbox, two self-switches (10:58, 13:03 today) and a
"1137 jobs already have results" line. Real work (phones, builds, landing) runs in Claude sessions on the lab.
Jobs, oco-agent (same jobs repo, oco-agent/jobs): 956 files 11-12..11-16 (133, 135, 188, 203, 305 per day), 228 of
them "window" (`. oco-work; said ...` - ocoeco speaking), 62 of the 400 newest carry `by=claude`; last 11-16 23:50.
That traffic is ocoeco's own. TODAY, one non-ocoeco use: walleye-builder (session 04b24088) submitted
walleye-kernel-build-2..4, walleye-busybox-1, walleye-images-1, walleye-sleep-test through `oco-agent submit/run/wait/log`;
`oco-agent standing`: kernel-build-1 failed, -2 and -3 "parked: the agent restarted while doing it", -4, busybox, images,
sleep-test finished. That is the only job runner use measured today, and it is a long build that must outlive a session.
root-exec: used today by three sessions (220b014f fastboot devices; 7007ce97 dmesg, /proc/PID/stack, `pacman -S`
perl-io-socket-ssl; 8b91886a only my own greps) and by lab-machine setup (nix.sh, locale.sh) and devlab. In use.
board: board.json has 42 tasks; 40 last touched 2026-11-10/11 (surya-audio, oco, ocoeco, "rust-toolset": stale). Live: `sim`
(touched 11-16 23:52 by a session) and health-xiaomi-surya (set/done by `devlab watch` 11-17 09:35/14:50). Each change
is pushed to the author's phone on the ntfy info topic: 10 pushes today (cache window ~12 h), titled "lab-agent:
what I'm doing", body "You received a file: attachment.txt".
inbox: runs at every session start (the plugin hook; 33 times in today's transcripts, always empty at the start of this one).
The ntfy inbox topic holds nothing in its cache window (~12 h); older traffic is NOT KNOWN. 4 `inbox --ack` today.
guide: 33 calls today = the session-start hook's neighbours, plus the plugin's own start prints practices; the plugin's
`scripts/ideal-agent practices` is the same table. notify: one `notify --urgent` today (220b014f). ask: none today. self-update:
lab-agent-update.timer daily (last 11-17 00:58). Shadow timer (10 min), oco-ask-to-observe (15 min, ~44 GitHub requests each)
and oco-say-what-is-new (5 min): ocoeco-era timers, all running.
Units active: lab-agent.service (inhibits idle), oco-agent.service (`run --listen grenudi/lab-agent-jobs`, inhibits sleep),
devlab-watch@surya-lab, 4 oco timers + lab-agent-update.timer.

## 2. Dependents (grep of ~/Projects, ~/.local/bin, the plugin, units)
- Token file ~/.config/lab-agent/token: lab-machine/bin/land:31; ideal-agent scripts/agent-env:19 (GH_TOKEN for every session);
  lab-machine/systemd tad-update-pins.service:10, idealkb-update-pins.service:12; oco-agent command-line/src/main.rs:31-40
  (falls back to it). ~/.config/lab-agent/env holds a second token (LAB_AGENT_GITHUB_TOKEN) for the daemon. Only the FILE.
- root-exec: sudoers /etc/sudoers.d/lab-agent (written by `lab-agent connect`, connect.rs:127-): `mll ALL=(root) NOPASSWD:
  /usr/bin/lab-agent` (`sudo -n -l` confirms; /usr/bin/lab-agent is root-owned; ~/.local/bin copy is NOT granted). root_exec
  (main.rs:119) runs ANY argv as root: root for anything, by design. Callers: devlab flash.rs:12, provision.rs:57,95
  (DEVLAB_ROOT overrides), guard.rs:179 (a rule's text); lab-machine setup/nix.sh:15, locale.sh:6; sessions ad hoc.
- board: devlab watch.rs:22-24 (LAB_AGENT overrides; unit devlab-watch@.service sets LAB_AGENT=/usr/bin/lab-agent).
- inbox/guide: plugin src/main.rs:198 runs `lab-agent inbox` at session start; skill lab-session-start names it; practice 04
  says "lab-agent inbox"; practices.rs:92 and tables.toml:18 name `lab-agent guide`. (Practice 06 now says "through a lab job", not oco-agent.)
- self-update: lab-machine/systemd/lab-agent-update.{service,timer}.
- units: lab-agent.service, stay-awake.conf, use-the-fixed-build.conf, oco-agent.service (+ shadow, observe, say timers).
- oco-agent: walleye-builder's jobs (today); marshall-oco/tad-engine oco/ tables and ocoeco (`. oco-work`) - legacy.
- Not found: any cloud/sandbox driver submitting after 11-15; any caller of `ask`, `submit`, `wait` outside the jobs themselves.

## 3. Parts, what supersedes, what would be lost, cost
See the decision 2026-11-17-lab-agent-retires-by-parts for the table and the order.

## Sources
repo creation-guidelines/lab-agent (src/main.rs, connect.rs, notify.rs, oco-agent/README.md, oco/decisions.json),
grenudi/lab-agent-jobs (git history, board.json, oco-agent/jobs), lab journal (journalctl --user -u lab-agent),
`sudo -n -l`, `systemctl --user list-units/list-timers`, ntfy topic caches, ~/.claude/projects transcripts of 2026-11-17.

Sources
: lab-agent-repo,lab-agent-jobs-repo

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="harness-specifics-where"></a>
### harness-specifics-where

Date
: 2026-11-17

Brief
: Others keep the method in open formats (AGENTS.md, SKILL.md, md roles) and a thin dated layer per harness; our base already has dated, sourced, superseded research per subject

Question
: Where do harness and model specifics live, so the practices, roles and skills stay agent-agnostic and each specific is dated, sourced and superseded, without tracking the model industry?

Found
: AGENTS.md (most harnesses), SKILL.md under the Agent Skills spec (Claude Code, Codex, Gemini CLI, Cursor, ~40 more) and markdown roles converge; each harness adds its own keys, paths and manifest. ruler and rulesync generate one source into ~20 harnesses and keep an end-of-life list. Dated last-reviewed records and staleness checks (Optimism, Microsoft hve-core). ideal-agent's skills use only name and description; its base has research with date, sources and supersedes, and a summary per subject.

Sources
: agent-skills-spec,agents-md,rulesync,claude-code-skills-listing

About
: practices

Material
: research/claude-code/2026-11-17/


<a id="claude-code-skill-overrides"></a>
### claude-code-skill-overrides

Date
: 2026-11-17

Brief
: 2026-11-17: the 33 skills no role used are name-only in the author's settings; before, every start listed 44 skills in 22,455 B; the after is measured on the next fresh session

Question
: How much of every session's start does skillOverrides name-only take away, for the skills no role uses?

Found
: The author chose it (his words, through the coordinator, and his yes in ideal-agent-roles' session): ~/.claude/settings.json skillOverrides name-only for Anthropic's 16 skills and Claude Code's 17 built-ins - documents, slides, spreadsheets, PDF, Google Workspace, browsers, computer use, morning, deep research, dataviz, artifacts, code review, the Claude API, schedule, loop and the rest - all still callable by name; ideal-agent's 11 untouched. Before: 44 skills listed in 22,455 B at every start (read-weight, 2026-11-17). After: not known yet - the next fresh session's read-weight.

Sources
: claude-code-skills-listing

About
: claude-code

Material
: research/claude-code/2026-11-17/


<a id="decision-routing"></a>
### decision-routing

Date
: 2026-11-17

Brief
: Others decide at the lowest level holding the information: reversible decisions fast, the worker escalates and goes on, research bounded, recorded first; a small set of classes reaches the human

Question
: Who should decide a question a keeper cannot, so that a reversible choice does not wait on the author, and what must still reach him?

Found
: The walleye lane waited on the author three times on 2026-11-17 (a boot go, a session start, keeper-1's set_active a, a reversible flag change); no card named a decider for a lane's question. Bezos: two-way doors fast, escalate at once; RAPID: one decider; SRE: the commander holds what is not delegated; Anthropic: the lead decides on more research, bound it; Gas Town: escalate, do not wait, keep working, track every escalation; auto mode and LangGraph: humans for irreversible, outward, money, security. Reversible holds only where the way back is shown.

Sources
: bezos-2016-letter,bain-rapid,sre-managing-incidents,anthropic-multi-agent-research,gastown-escalation,claude-code-auto-mode

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="lane-starts"></a>
### lane-starts

Date
: 2026-11-17

Brief
: Seven lane pauses on 2026-11-17 waited 4-40 min for the author's click; run_scheduled_task starts a session on a message's turn where start_session is refused

Question
: How can a lane coordinator start its keeper, research and builder sessions on its own, so the author is stopped only by his bounds?

Found
: Seven start refusals on the surya and walleye lanes (13:08-16:58) became cards that waited about 4 to 40 minutes for the author's click; a lane coordinator wakes on its keepers' reports, so nearly every turn of its is a message's, where start_session is refused. A probe showed run_scheduled_task starts a new session from such a turn; it runs once at a time per task, keeps a permission mode only when the author created the task, and wraps the prompt in <scheduled-task>. SendMessage to a standing session works but its renewal (clear_session) asks the author; subagents work within the turn; a headless run is not logged in and not seen.

Sources
: gastown-escalation,claude-code-skills-listing

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="reading-is-not-acting"></a>
### reading-is-not-acting

Date
: 2026-11-17

Brief
: Two official, checksummed image downloads reached the author on 2026-11-17 as 'outward'; others gate what is done with bytes, not reading them

Question
: Which technical asks reach the author though they need not, and how should the bounds be worded so reading from the world is the lane's?

Found
: Today's asks to the author were mostly his by right (design, hands and witness, acting in his name, his settings, a key); the technical ones were device writes and session starts, now settled, and two downloads of LineageOS's official walleye images the lane read as 'anything outward'. Claude Code auto mode passes reads and does not block downloads, only running external code and sending data out; Copilot's firewall allows official sources; SLSA verifies against a separately published hash.

Sources
: claude-code-auto-mode,copilot-agent-firewall,slsa-verifying-artifacts

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="research-on-own-initiative"></a>
### research-on-own-initiative

Date
: 2026-11-17

Brief
: Research starts only when a keeper asks; practice 22 is on 4 of 7 cards and in no domain brief; docs has upstream records but not ideal-agent as an upstream

Question
: Should coordinators start research on their own when a method is missing, how should a general finding flow back into ideal-agent, and should every role treat the author's words as a starting point?

Found
: Inside: decision decisions-go-to-the-lane starts research only when a keeper cannot decide; the walleye lane researched walleye but not the general method of bringing a phone up from nothing; practice 22 and look-around-first ('a proposal is a starting point, the author's too') are on the coordinator, orchestrator, research-lead and builder cards, not keeper, lane coordinator or patrol, and no linux-phone brief points to them; docs keeps upstreams and upstream_items, without grenudi/ideal-agent. Outside: Anthropic's lead decides itself whether more research is needed; SRE postmortems turn findings into owned action items in the owner's system; Argyris's double loop revises the rules from what was found; Gas Town tracks every escalation.

Sources
: anthropic-multi-agent-research,sre-postmortem-culture,argyris-double-loop,gastown-escalation

About
: organising-agents


<a id="device-from-nothing"></a>
### device-from-nothing

Date
: 2026-11-17

Brief
: linux-phone's walleye lane: a device is brought up feedback channel first, then a known-good boot, then mainline; and stock-vs-ours is bisected one part at a time

Question
: Is there a general order for bringing a device up from nothing, before its first part, that bring-up-a-part should carry?

Found
: Upstream item from linux-phone-oco/docs (walleye-coordinator, research walleye-bootstrap-method-how-it-stands, decision 2026-11-17-walleye-vendor-kernel-first, docs #307; 14 sources: postmarketOS porting and mainlining guides, Qualcomm mainline porting, Halium early-init, MSM8998 ports, ramoops, the debug cable): every sibling port had a channel or a known-good first; walleye went straight to mainline images the bootloader accepted and that never started, and learned nothing until the accepted stock image was repacked with only the ramdisk swapped.

Sources
: pmos-porting-new-device,pmos-mainlining-guide

About
: skills


<a id="domain-layer"></a>
### domain-layer

Date
: 2026-11-17

Brief
: linux-phone's agent folder: 49% restates ideal-agent (mostly paraphrase), two briefs contradict it; others pin a base and hold deltas, and none checks restating

Question
: Where should a domain's layer over ideal-agent live, how does it mirror ideal-agent without copying it, and how does it pin, follow and send back?

Found
: docs' ideal-agent-linux-phone-oco: 26 KB, 49% general, 36% domain, 15% one lane; phone-keeper and surya-coordinator contradict the current cards; overlay-check flags feature-research 27%, orchestration 22%, README 17% (6-word runs). No device repository has a base or an agent folder yet. Others: plugin dependencies by semver range, Helm library charts, Kustomize overlays, Debian Standards-Version - a pinned base, an overlay of deltas; nobody checks restating.

Sources
: claude-code-plugin-dependencies,helm-library-charts,agents-md,claude-code-subagents

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="claude-code-how-we-use-it"></a>
### claude-code-how-we-use-it

Date
: 2026-11-17

Brief
: Claude Code 2.1.321 (2026-11-17): the hooks, env file, role cards, session starts, waits, transcripts and skill-listing settings our method uses - nothing else

Question
: What of Claude Code does ideal-agent's method use, and how, as of now?

Found
: SessionStart and UserPromptSubmit hooks carry the role and practices (stdout is context; agent_type with --agent; no env file for UserPromptSubmit); CLAUDE_ENV_FILE is evaluated before each Bash command (agent-env); started sessions' first prompt begins with the app's reminder and the starter's Background...Task:; agents/NAME.md cards (model, effort, skills preload only); start_session is refused on a message's or event's turn; sleep before a command is refused (background, Monitor); transcripts in ~/.claude/projects; skillOverrides and skillListingMaxDescChars trim the listing, no per-agent hiding; connectors per session from the + menu; plugin updates need a restart. A lane's research within its turn: the Agent tool, subagent_type ideal-agent:researcher, model sonnet (Sonnet 5.5). A launcher run's end wakes its lane coordinator through update_scheduled_task notifyOnCompletion true, one subscriber per task. notifyOnCompletion's wake was not seen by either lane on the night of 2026-11-17; a run still closing refuses a new run; a background wait (run_in_background) re-invokes the session.

Sources
: claude-code-subagents,claude-code-skills-listing

About
: claude-code

Material
: research/claude-code/2026-11-17/


<a id="programmer-role"></a>
### programmer-role

Date
: 2026-11-17

Brief
: The author's canon is three sources that overlap and that ideal-agent never names; today's builders slipped on argenv, C and CI; others split tools, a writer's core, a fresh reviewer

Question
: Should ideal-agent have a dedicated programmer that applies the author's software canon, so other roles need not carry it - and in what shape?

Found
: software-engineering-canon (tad base, 44 ids), ideal-project-playbook (37 concepts, an agent kit), design-canon (one README, likely its earlier version) overlap in about ten rules; ideal-agent cites none. Today: devlab and tone changed and still on clap; a C helper added then replaced by Rust but left in the tree; walleye's lab CI runs no cargo. Others: tools enforce the checkable, the writer carries a short core, a separate reviewer in a fresh context judges the rest (Claude Code subagents, Google's review standard, ChatDev); no study isolates a reviewer against a guide.

Sources
: claude-code-subagents,google-eng-practices-review,chatdev

About
: organising-agents

Material
: research/organising-agents/2026-11-17/


<a id="stored-starts"></a>
### stored-starts

Date
: 2026-11-17

Brief
: Seven stored starts hold 17 KB of prompts that restate domain rules; the patrol's ran an old copy on 2026-11-17; the patrol card lacked lanes and host

Question
: How should scheduled roles (the patrol) and on-demand ones (launchers) start, so a change to a card or a brief reaches every start with no hand edit?

Found
: Stored tasks on 2026-11-17/18: linux-phone-patrol 5,201 B, lab-tools-builder 2,330, walleye-keeper 2,333, walleye-builder 1,887, walleye-research 1,813, surya-research 1,747, surya-keeper 1,658 - each a Role head then restated work queries, worktree routine and allowed writes; the patrol's ran an old copy using ocoeco and filing everything in docs, and was stopped. docs has no patrol brief. A scheduled run's wrapper says to make only the writes its task asks for. The patrol card had role health but not idle lanes, stale waits or the host.

Sources
: claude-code-subagents

About
: organising-agents


<a id="after-a-fix"></a>
### after-a-fix

Date
: 2026-11-18

Brief
: Three of the author's asks on 2026-11-17/18 were the same missing step: after a local fix, nobody asked what class it was, where else it bites, and what at the root would prevent it

Question
: How can roles notice that a fixed incident points at a wider gap, and propose or start the research themselves, without a flood?

Found
: Cases: surya's suspend loop ran a hand-copied devlab-usb-awake for a week after main changed (surya-lab #195-207) - the author asked whether the fix reaches other phones and upstream; device declarations as typed Rust rather than drifting config; coordinators researching on their own and a patrol. ideal-agent had research on a missing method, not after an incident. Others: SRE postmortems on triggers (on-call intervention, a monitoring failure, data loss, a repeat), shared and reviewed; jidoka stops at the first abnormality to fix the root; vendors: a light note for minor incidents, one review per recurring class, the exposed team not waiving its own.

Sources
: sre-postmortem-culture,lean-jidoka,postmortem-trigger-criteria,rootly-postmortem-template

About
: organising-agents


<a id="2026-11-18-lab-agent-still-involved"></a>
### 2026-11-18-lab-agent-still-involved

Date
: 2026-11-18

Brief
: linux-phone-oco names lab-agent in 5 code lines (the root prefix); the job route is replaceable by systemd-run; every other part waits on the author

Question
: How is lab-agent still involved, what is each use for, where should it live, why did the retirement stall, should the job route exist, what replaces root-exec, and is the 401 fix worth it?

Found
: Counts corrected for 83 worktree clones: root-exec 90 lines/78 files but 5 code lines; guide 54 (briefs); runs 18 (prose); inbox 0. Plan at step 1 of 6 because the five others wait on the author's words. systemd-run --user works from a session on the lab (probe run, Linger=yes), so the job route is not needed; walleye's builds are its only use. root-exec: wrapper first, per-command grants later (author's decision). Others (GitHub runners, buildbot, LAVA) all exist because the controller is remote; take their short-lived credentials and visible bad state. The 401 fix was worth its cost; extend nothing.

About
: organising-agents

Material
: research/organising-agents/2026-11-18/


<a id="2026-11-18-lpoco-root-from-one-roof"></a>
### 2026-11-18-lpoco-root-from-one-roof

Date
: 2026-11-18

Brief
: From lpoco's roof root is three fixed kinds of need (etc files, image bake, phone network); best shape: no standing passwordless root, a RootNeed enum declared once

Question
: What root do lpoco-host, lpoco-lab and lpoco-bringup actually need, how should lpoco declare it once, and what grant shape follows?

Found
: Read from lab-tools source: lpoco-host asks root for udev/modules-load files, udevadm, modprobe, link config (rare, author-present); devlab flash for a loop-mount image bake (losetup, mount, cp, install, ln, umount); devlab provision for host networking (sysctl, nft table, ufw route); bringup, health, tone none. Declare as one RootNeed enum in the manifest crate with typed params, read by plan, the sudoers fragment and the check. Shapes: 1 no standing grant (sudo prepare by the author, a udev-started root unit for the phone network, rootfs built without mount); 2 one root-owned helper restricted to the enum; 3 per-command sudoers rejected (install/mount cannot be narrowed); 4 general wrapper rejected by the author. Two probes still to run; sudoers untouched.

About
: organising-agents

Material
: research/organising-agents/2026-11-18/


<a id="instructions-drift"></a>
### instructions-drift

Date
: 2026-11-18

Brief
: Retired routes are named at every layer a start reads - skills, practices, briefs, items, stored prompts, memory; walleye followed one for 15 hours

Question
: How does a fresh agent get an up-to-date chain of instructions, without hardcoded routes that outlive themselves?

Found
: The chain: the session start, the role card and its practices, the brief (from main since 0.3.28), the item's text, the harness's memory. Retired names on 2026-11-18: ideal-agent record-the-work (ocoeco, oco-work), practices 17 and 22, docs briefs (15 lines), 2 open items, the lanes-waker prompt, the machine's memory (source oco-work, fresh, landit). walleye's coordinator wrote 'run the tty reader as a lab-agent job' into an item; keepers followed it 15 hours after its token answered 401 and lost z3 and z5b. Others: a deprecation list as data and a check that fails CI with the replacement (pluto, conftest, semgrep); instructions name intents and link to one mechanism; stored prompts and item text checked when read. scripts/lab-agent-route-free (#69) checks the host side - whether the route still runs.

Sources
: sre-postmortem-culture

About
: organising-agents


<a id="run-names"></a>
### run-names

Date
: 2026-11-18

Brief
: Who landed is already on main as Co-authored-by trailers from the branch author; names lacked a run id and the owner was a session's title

Question
: How should a session name itself so its work is collision-free, stable in a run and counted against a repository's owner by role, with the owner's account and mailbox kept?

Found
: Every squash commit on main is authored by the token's account (grenudi) and committed by GitHub, but carries the branch author as 'Co-authored-by: NAME <agent@creation-guidelines>' - 38 ideal-agent-roles, 5 lab-agent-token-path, 4 ikb-cli, 1 research-lab-agent, 1 ideal-agent in ideal-agent since 2026-11-17. Names had no run id; AGENTS.md named a session, not a role; the email was not the owner's. Others: the kernel forbids an agent's Signed-off-by and names the tool in a trailer; GitHub links co-authors only through an account's email; Gerrit keeps the uploader apart from author and committer; no convention for run ids was found.

Sources
: kernel-coding-assistants,github-co-authors,claude-code-subagents

About
: organising-agents


<a id="attention-spent-only-where-it-must"></a>
### attention-spent-only-where-it-must

Date
: 2026-11-18

Brief
: The idea - a tool converges, knows what it did and asks a person only on a change - is in neither canon nor the skills; so it never reached lpoco-host's design

Question
: Is 'a tool spends the human's attention only where it must' already carried by the software canon, the programmer card or the skills, and if not, what is the smallest place that makes it stay?

Found
: lpoco-host's plan would have asked the author's sudo password on every prepare to rewrite a root file it had installed itself; the fix records a hash of what it installed and treats an unreadable root file as current when the staged content is unchanged and the share check passes. software-engineering-canon has no idempotency, convergence or ask-only-on-change principle (least-astonishment is another idea); ideal-project-playbook has none; write-code-by-the-canon, the programmer card and the skills had none; decision 2026-11-17-decisions-go-to-the-lane covers agents asking the author, not tools. lpoco-host was designed before the programmer role existed. Others: Ansible's changed/ok, Nix and Puppet convergence to a declared state, the UNIX rule of silence, SRE toil.

Sources
: ansible-idempotency,unix-rule-of-silence,sre-eliminating-toil

About
: practices


<a id="shared-clones"></a>
### shared-clones

Date
: 2026-11-18

Brief
: Four times on 2026-11-18 a session wrote in, reset or left behind a shared clone; at 15:30, 9 of 13 commons clones were off main (docs detached 41 behind)

Question
: What is the smallest lasting fix for sessions writing in the shared clones under ~/Projects instead of a worktree of their own?

Found
: Cases: lab-tools #165 and #170 committed from a tree out of step with HEAD and reverted other landings (0.15-0.17 shipped an old share helper); the lab-agent session lost work to git reset --hard in the shared lab-tools clone; walleye's coordinator left google-walleye-lab detached 153 back; a detached docs clone gave launchers stale reads. land-a-change and practice 18 said worktrees, remembered not measured; agent-env's branch switched the shared clone itself. clones-check at 15:30: docs detached 41 behind, surya-lab 34, google-walleye-lab 16, device-template 17, ideal-knowledge-base detached. Others: CI checks out a fresh tree per job (actions/checkout); git worktree gives each branch its own checkout over one repository.

Sources
: git-worktree,actions-checkout

About
: organising-agents


<a id="fork-or-workaround"></a>
### fork-or-workaround

Date
: 2026-11-18

Brief
: Workarounds for upstream faults stood in our tools with no tie to an upstream item; others fix upstream first and tie each carried patch or hack to its item

Question
: When a role meets an upstream fault, how does it choose between a local workaround and a fix in our fork sent upstream, and how is a workaround tied to its item so it goes when the fix lands?

Found
: Cases on 2026-11-18: lpoco-health's keep-awake and the try scripts worked around sxmo's autosuspend loop and its 3-year rtcwake before the sxmo fork existed; fw_devlink=permissive on walleye works around a missing supplier link; lpoco-health awake holds a wake lock against sxmo. docs' upstream_items already carries DEP-3's shape (forwarded, bug, applied_upstream, carried_in) - 17 drafts, 2 landed - but no workaround names its item. Others: upstream first (Fedora, Debian, kernel, Chromium); DEP-3 fields on every carried patch; Android and Chromium subject tags (UPSTREAM, BACKPORT, FROMGIT, FROMLIST, ANDROID) say how far a patch travelled; the kernel takes a quirk with a comment, not a driver-wide hack; todocheck fails when a TODO's issue closes.

Sources
: debian-dep3,todocheck,sre-postmortem-culture

About
: practices


<a id="where-not-what"></a>
### where-not-what

Date
: 2026-11-18

Brief
: Verbatim, ideal-agent's text repeats the bases in few places - ask-a-knowledge-base 33% (idealkb's lookup table), record-the-work 10%, the rest under 6%

Question
: How much of ideal-agent's cards and skills restates what a knowledge base holds, what must stay inline, and what does an agent do when a pointer cannot be followed?

Found
: Six-word runs of ideal-agent's 13 skills and cards against the canon's principles and practices and idealkb's AGENTS.md and README (13.9 KB): ask-a-knowledge-base 33% (idealkb's 'Finding what is known' table copied), record-the-work 10% (pointers to ikb help - intended), researcher 6%, all others 0-3%; write-code-by-the-canon 0% - it names canon ids. Paraphrase is not counted, so this is a floor. Must stay inline: the bootstrap (how to look up), safety rules that hold when a lookup fails (the guard enforces them anyway), and what keeps the start light. Others: Diátaxis keeps reference apart from how-to; DITA conref pulls content from one source; context engineering loads just in time; agents.md is the nearest instructions file.

Sources
: diataxis,dita-conref,anthropic-context-engineering,agents-md

About
: practices


<a id="languages-for-scripts"></a>
### languages-for-scripts

Date
: 2026-11-19

Brief
: For our scripts and phone tools Rust (rust-script) leads; Mojo is open but unstable and has no static aarch64 binary; C# has the best IDE but a hard musl cross

Question
: The author: how do Mojo, Rust, Python, C# and F# (and Nim, Zig, Go, Kotlin script, Deno+TS) hold for our scripts - reliability, single-file ergonomics, aarch64 phone binaries, IDE intelligence against Visual Studio + C#?

Found
: Mojo 1.2 (Qualcomm-owned): compiler Apache-2.0 since Aug 2026, but 1.1 and 1.2 broke code, no static linking, cross-compile stops at objects, runtime partly non-OSI, IDE without rename: not now, re-check 2027. Rust+rust-script: 5 reliability, warm 4 ms, static musl ~0.3-0.5 MB, IDE 4 (2-3 in script files; cargo -Zscript still unstable). C#: IDE 5, types 5, file-based apps cold 7 s/warm 0.19 s, NativeAOT 1.27 MB but musl-arm64 needs a cross toolchain, no cross-OS. F# fsx 1.1 s each run, IDE 3. Go: trivial cross, IDE 4, weaker errors. Deno and Kotlin: no musl phone target. Python 2 on reliability. Our shell: ~10,500 lines across five repositories, much past glue.

About
: practices

Material
: research/practices/2026-11-19/


<a id="attended-steps"></a>
### attended-steps

Date
: 2026-11-19

Brief
: Others rehearse a procedure before the person is asked, run it with one action, bind an approval to one run, and hold on failure - never improvise

Question
: How do others organise a step a person must attend - HIL rigs, launch countdowns and checklists, runbooks as code, human-gated pipeline steps, procedures as code that read like a checklist - and what let ours waste the author's presence?

Found
: Ours: the program was built and the keeper started at his arrival; the go went to whichever keeper was alive; fixes were typed live. Others: HIL runs are scripted from a known state; countdowns have built-in holds and a go/no-go poll, then the sequencer runs the terminal count; checklists use pause points (do-verify); SRE playbooks give ~3x faster recovery than improvising; do-nothing scripts are steps as functions; GitHub, Jenkins, Spinnaker and GitLab bind an approval to one run; Composed Method and the stepdown rule make main read as the procedure.

About
: keeper

Material
: research/keeper/2026-11-19/


<a id="steps-that-compose"></a>
### steps-that-compose

Date
: 2026-11-19

Brief
: LAVA, pytest, Ansible and labgrid keep steps in code and device values in layered data; share a step on its second use as is, or its third copy

Question
: The author: are test procedures small so they can be chained and extracted into general tools for any device - and is that in our structures? How do LAVA, pytest, Ansible, labgrid split steps from device values, and when do they share a step?

Found
: All split steps (templates, fixtures, roles, drivers and strategies) from device values (device dictionaries, parametrisation, host_vars, environment YAML) layered over family defaults; board-specific code sits in one marked unit (a labgrid strategy, a LAVA device-type template). Share on the third copy (rule of three), or on a second identical one; a shared step growing flags goes back to its callers (Metz). ideal-agent had only pieces: practice 20, bring-up-a-part, the attended decision.

About
: keeper

Material
: research/keeper/2026-11-19/


<a id="messages-between-sessions-carry-work"></a>
### messages-between-sessions-carry-work

Date
: 2026-11-23

Brief
: Between sessions an ack-only reply buys nothing the transport and main do not already give, and costs the app's ~20-message brake; others piggyback acks and take silence as assent

Question
: How should sessions answer each other so the desktop app's outbound pause (about 20 messages in a row with no user turn, lifted only by the author typing there) stops stalling work, while nothing said is lost?

Found
: What is: practice 4 said answer every message, if only with 'got it'; the app pauses a session's sends to other sessions after about 20 in a row with no user message, a deliberate safety brake with no setting (Top Coordinator, 2026-11-23); on 2026-11-23 it paused walleye, the steward and others repeatedly until the author typed '.'. In this builder session since the rhizoid request: 10 sends, 1 of them ack-only, and 1 ack of an ack left unsent; the walleye and steward pauses came from lanes with longer chains. The transport already gives a receipt: each send's result says delivered, or queued while the reader is busy, and list_events shows a session's turns. What others do: Apache's lazy consensus takes silence as assent and discourages +1-only mail; TCP (RFC 1122 4.2.3.2) delays an ACK so it rides on the next data instead of costing a segment; 'no hello' asks that a message carry its substance, not a ping. Async teams answer a request with its result in the shared record, not a reply. Ways it could go: (a) no ack-only replies between sessions, the answer is the work or the record on main; (b) one message per finished piece; (c) a sender who must know checks the delivery, list_events or main; (d) a fallback to the shared notes folder when paused; (e) a guard that refuses ack-only sends (a countermeasure, and SendMessage is not a tool the hook sees); (f) a budget counter in the start (state to keep true, practice 28).

Sources
: apache-lazy-consensus,rfc1122-delayed-ack,nohello

About
: practices


<a id="a-stop-read-before-the-fix"></a>
### a-stop-read-before-the-fix

Date
: 2026-11-23

Brief
: Looking first fails at the stop because the look comes after the fix; others put it before: expectations sourced, runs that discriminate, instruments proven on a known case, the source read

Question
: Practices 22, 25, 26, 27 and 32 already say look around first and read a hindrance as a sign; why do they not bite at the moment a run stops or a check fails, and how do others make that hold by construction?

Found
: What is (linux-phone-oco, 2026-11-23, per the Top Coordinator and google-walleye-lab PRs 833, 834, 836, 862, 872): stage 2 runs 1, 2, 3 and 5 stopped on checks that assumed bootloader slot behaviour AOSP's A/B documentation states otherwise; each fix narrowed the check after the run (836, 862) instead of reading the source before it (833 found it afterwards). Stage 1 runs 3 and 4 were lost to fixtures typed from memory, not captured phone text. Run 7 read pstore without first proving pstore survives a watchdog reset, so its empty result could not tell the causes apart (872). A reboot-to-bootloader failure was blamed on the kernel's reboot reason when busybox's source shows it drops the argument. A count of 2,138 branches came from an unchecked measure where GitHub had 68. Why the practices do not bite: they are read at a start, and the stop meets a session mid-run with a fix in reach; ideal-agent's only structured moment at a failure is 'after a fix - the class question', which runs once the fix is made and only on listed triggers. Nothing asks for the source before a check is written, for a run's outcomes before its go, or for the instrument to be proven first. What others do: preregistration writes the prediction and what each outcome means before the data (Nosek 2018); strong inference designs the experiment so its outcomes exclude hypotheses (Platt 1964); lab science calibrates the apparatus on a known case first (Feynman 1974); 'use the source' reads open source instead of guessing; blameless postmortems ask what in the system let it happen (Google SRE); phone bring-up reads the vendor kernel and Android's documentation as the reference for what the device does (postmarketOS porting, AOSP A/B). Ways it could go: (1) a stop answered first with three questions, the fix only after and citing what was read; (2) every expectation a check encodes names its source, enforced by the project's procedure tests; (3) a run's go names its outcomes and what each proves, no go for a run that cannot tell them apart; (4) the instrument proven on a known case first; (5) findings marked measured, sourced or inferred, an inferred one opening no go; (6) a new practice restating 22/27/32 (would not bite either); (7) a guard or a hook at a failed command (cannot see a device run's meaning; a countermeasure).

Sources
: platt-strong-inference,nosek-preregistration,feynman-cargo-cult-science,utsl,google-sre-postmortem,pmos-porting,aosp-ab-updates

About
: practices


<a id="agents-route-around-the-model"></a>
### agents-route-around-the-model

Date
: 2026-12-02

Brief
: Agents wrote logic in shell around osfact's model because the folder, the decisions' 'readings' and an unseen library steered them, and no doing role carried a route to raise the gap

Question
: How did linux-phone-oco's agents come to write host tests as logic in shell that re-derive from text what osfact models in Rust, and why did none raise the gap to its coordinator?

Found
: Practice 21 reached every doing role at its start and was clear; it lost to what was nearer. (1) Imitation: walleye tests/host is 177 shell files, its AGENTS.md teaches sh tests/host/*.sh, the Debian test (#1774, a research lead) is the twin of the Alpine one (#1518, walleye-builder). (2) The docs decisions read as a carve-out: 2026-11-17 'shell for readings', 2026-11-18 workarounds point 4 naming tests/host as the scripts' home; practice 21's 'existing shell stays' let a twin pass. (3) osfact's model was a public Rust library (part, tree, compose, initsys) nobody pointed to, and no command answers which files a composition writes or which init reads them. (4) research-a-feature's failing test had no form. (5) Practices 26/27/32 were on none of builder, keeper, research-lead, programmer, lane-coordinator, and no card named a route for 'what we have does not fit' - the keeper's route was for questions it cannot decide. (6) Nothing measured it. Measured (ideal-agent shell-logic): walleye 109 of 125 .sh added since 2026-11-19 carry logic (61 of 67 in the last week), surya 3 of 3, lab-tools 1 of 2, docs 2 of 2; surya-builder's brief says 'no shell logic', walleye-builder's only 'any program in Rust'. Others: jidoka (stop and call), golden paths (the right way nearest to copy), ArchUnit (rules as tests), Beck (make the change easy first).

Sources
: walleye-osfact-debian-profile-sh,osfact-lib-rs,lpoco-builder-brief,toyota-jidoka,spotify-golden-paths,archunit,beck-make-the-change-easy

About
: practices

Material
: research/practices/2026-12-02/


<a id="how-agents-write-rust-now"></a>
### how-agents-write-rust-now

Date
: 2026-12-02

Brief
: Agents edit Rust as text and rename by pattern: in 400 transcripts 447 sed -i and 287 Edits on .rs, 1075 cargo runs, 0 language-server calls

Question
: How do our agents write and rename Rust now, and what is there to build on (the author's rust-boilerplate)?

Found
: Counted from the last 400 Claude Code transcripts on the lab machine (2026-12-02, tool calls read with jq): 287 Edit/Write calls on .rs files, 447 `sed -i` on .rs files, 1075 cargo check/build/clippy/test runs, 1505 grep/rg over Rust, 2 Grep-tool calls, 1 ast-grep call, 0 language-server calls. Agents edit Rust as text (more by sed than by Edit), find errors by running cargo, and rename by pattern. rust-analyzer was not installed; it is now fetched without root from lab-tools' own nixpkgs pin (rust-analyzer 2026-06-01, a nix store path, no system change). The author's rust-boilerplate is grenudi/rustnix: nix + direnv give rust-analyzer, nixd and an isolated VSCodium with declared extensions, per project - the seed of a composition, but project-bound and VSCodium-based.

Sources
: rustnix

About
: rust-ide

Material
: research/rust-ide/2026-12-02/


<a id="2026-12-03-a-stop-for-review-met-late"></a>
### 2026-12-03-a-stop-for-review-met-late

Date
: 2026-12-03

Brief
: The rust-ide-one builder got 'land the design, stop for review' by message after it had built the first row; it parked that code unpushed and landed only the design

Question
: Why did the rust-ide-one builder build past 'land the design and stop for review', and what in the ways lets a named stop lose to a brief's row list?

Found
: Read off the rust-ide-one builder's transcript (session 10ae7dc4, 2026-12-03). Its brief listed rows to build (rust-ide-repository, then agent-bridge), no stop. It built and staged the first row and started the programmer's review; at 00:21:31 it said it would land after the review. The Top's message - the author's 'wait, before building, do we have the design, is it research is solid ?', with 'land the design note and stop for his review' - reached it at 00:21:37, at its next pause. It then changed course: left the code staged and uncommitted on builder/ide-repository (no push, no PR), wrote the design on a fresh branch, landed it (#9), and was reading main back when the Top stopped it at 00:23:40. So the stop was honoured; what failed is timing: a message sent later reaches a run only at a pause, after what it has built since. Missing in the ways: no card or skill said a named stop outweighs the brief's list, and orchestrate-agents did not say a stop for review belongs in the brief before the start.

About
: organising-agents


<a id="where-names-are-made"></a>
### where-names-are-made

Date
: 2026-12-07

Brief
: One purpose carried three or four names: ikb makes record ids as composed words; Name, branch and brief file are retyped by hand; the app cuts the title to 24

Question
: Where are names made today and by whom - ikb, tad, ideal-agent's briefs, branches, the app - and where does one composed name per purpose fit best?

Found
: ikb's text::slug makes every record id from its brief (lowercase words in dashes, cut at 48); idealkb's generic records call it 'a-short-name' with no length or purpose. A one-purpose run's Name, its branch ROLE/WHAT and its brief file ROLE-brief-WHAT.md are typed again by hand; the app's session handle is [a-z0-9-] at most 24, cut from the title when not given (builder-rust-ide-one-as). Others carry one key made where the work is recorded (a ticket key in branch and commit, a kernel topic name, a Kubernetes object name). 24 characters, two to four words, is the tightest carrier and fits a-programs-surface.

About
: organising-agents

Material
: research/organising-agents/2026-12-07/


<a id="ide-use-measured"></a>
### ide-use-measured

Date
: 2026-12-08

Brief
: Of 134 sessions that worked on Rust in the 7 days to 2026-12-08, 3 called the IDE and 86 changed .rs files by shell (sed or perl in place, a heredoc); 2 renames through the bridge, both by the Top

Question
: Do agents read and change Rust through rust-ide-one's language servers, or through sed and grep?

Found
: Counted 2026-12-08 ~15:30 CET by ideal-agent ide-use over ~/.claude/projects (transcripts and their subagents written to in the last 7 days): 473 sessions read, 134 worked on Rust (a .rs file edited, searched or asked of the IDE), 3 called the bridge or the LSP tool (the rust-analyzer fork builder 2c391f74 with 17 calls, the Top 91fa02a1 with 3 calls and the only 2 renames, this builder), 86 changed a .rs file by shell. The last day alone: 33 read, 30 on Rust, 3 through the IDE, 20 by shell. The four sessions the Top counted: lens editor core builder 35932b2b ide=0, 25 shell edits of .rs (4 sed -i, the rest perl -0pi and cat > X.rs <<EOF), 18 searches; the fork builder 2c391f74 ide=17, 5 shell edits; lens research 46d739c7 ide=0, 8 shell edits; altering-lowering-chain research afa0035b ide=0, 24 shell edits. The Top counted only sed -i on .rs; perl in place and heredocs are the larger share. The plugin is enabled for every session in ~/.claude/settings.json (seen 2026-12-08; who enabled it is not recorded), so the tools were offered: what lacked was a way of working that says to use them, read at the start. The count is a floor: a search over a folder of Rust that names no .rs file is not counted. The per-session lines are in this research's material.

About
: rust-ide

Material
: research/rust-ide/2026-12-08/


<a id="ide-skipped-why"></a>
### ide-skipped-why

Date
: 2026-12-08

Brief
: The rule was read at the start and absent at the search; the tools are deferred and nothing named the load step; most searches were outlines and dependency APIs the cards never mapped

Question
: Why did 4 of 5 sessions started after 0.3.98, each with the IDE rule on its card, make no IDE call?

Found
: From the transcripts (material README): every session that called the IDE first fetched the tools by ToolSearch; none of the four that did not ever did, and none mentioned the IDE in its reasoning - the card line, read at the first prompt, was not present when the session reached for grep, sometimes hours later. The IDE tools are deferred: the first call costs a ToolSearch step grep does not, and neither the cards nor rust-ide-one's rust-ide skill named that step or the tools' full names (the argenv builder loaded the skill and still fetched no tool). Of the 32 text searches on Rust, 14 read a dependency's API in ~/.cargo/registry or a checkout - which the bridge's definition by name does not reach (measured: serde_json::from_str not found) while LSP goToDefinition at a use site does; 8 a file's outline - LSP documentSymbol, named nowhere; the rest a workspace name. The researcher subagent had no IDE tool at all. The two sessions that used the IDE had it as their deliverable. The bridge's readiness gap played no part: no call was made to fail.

About
: rust-ide

Material
: research/rust-ide/2026-12-08-why-skipped/


<a id="use-claude-fully"></a>
### use-claude-fully

Date
: 2026-12-08

Brief
: Claude Code has an event for nearly every moment a way matters; ideal-agent uses four. A start's words fade and are summarised away; hook output over ~10 KB is cut; PreCompact is unused

Question
: A rule read at a session's start had faded by the moment it mattered (ide-skipped-why). What does Claude Code (2.1.335) and Anthropic's platform offer, beyond text briefs, to put the right knowledge before an agent when it decides and to renew it when its context is rebuilt - and which of ideal-agent's ways is the port and which Claude lever its adapter? (The author named it fully-utilize-anthropic-claude; the purpose's name is cut at 24 characters.)

Found
: From Anthropic's docs (2026-12-08) and this machine's transcripts (14 days, 2,565 files). Loading: the system prompt, CLAUDE.md (or AGENTS.md, read natively since 2.1.277 when no CLAUDE.md is above), unscoped rules, the first 200 lines of auto memory's MEMORY.md and the skill listing load at start and are re-injected after a compaction; an invoked skill's body comes back capped (5,000 tokens each); context a hook added earlier - our role card at the first prompt, the ide-hint notes - is only summarised, and the summary "keeps your requests and key code snippets" while "detailed instructions from early in the conversation may be lost". Here 75 of 75 compactions were automatic at a median 366,751 tokens (autoCompactWindow 1M); in the three read whole the summary held no role card, and the card came back only through ideal-agent start on SessionStart:compact. The brief's Name, Brief path and branch come back only as far as the summariser keeps them: a PreCompact hook's stdout becomes the summary's instructions, and none is set. Acting at the moment: PreToolUse can refuse, rewrite or add context; PostToolUse, PostToolUseFailure and PostToolBatch add context with the result; Stop can keep a turn going with a reason (8 in a row at most); hooks also live in a skill's frontmatter while it is in use, but not in a plugin's agents. Skills: the listing is every turn (17.6 KB here), a body loads once and is never re-read; `paths` makes a skill active by file. MCP tools are deferred behind ToolSearch unless a server sets alwaysLoad - the step the IDE rule needed. A hook's output over ~10,000 characters is cut to a 2 KB preview: 258 role outputs were cut 2026-11-17..12-06, and patrol's start is 10,871 B today. A start here loads 77-84k tokens. The PostToolUse ide-hint reached this session at its own grep on a .rs file and it loaded the IDE next - a way bound to its moment, working. Auto memory is model-written, unreviewed, shared by a repository's worktrees, with only a timestamp against staleness; the grenudi projects' memory is empty. Beyond Claude Code: the API's memory tool, context editing and server compaction need our own tool loop; the Agent SDK is TypeScript or Python. Anthropic's own advice: context is a budget, references just in time, notes outside the window, and what must hold is a hook, not an instruction. The ports, the adapter and what is unused: the material's README.

Sources
: claude-code-hooks,claude-code-context-window,claude-code-memory,claude-code-skills,claude-code-subagents,claude-code-mcp,claude-code-plugins-reference,claude-code-settings,claude-code-model-config,claude-api-memory-tool,claude-api-context-editing,claude-api-compaction,anthropic-context-engineering,anthropic-long-running-harness,agents-md

About
: claude-code

Material
: research/claude-code/2026-12-08/


<a id="claude-code-how-it-stands"></a>
### claude-code-how-it-stands

Date
: 2026-12-08

Brief
: use-claude-fully hand-over: ways bound to moments decided; five builds wait on the author's word, the two failing tests in tests/claude_adapter.rs; composed pages wait on ikb's owner

Question
: Where does ideal-agent's use of Claude Code stand after research use-claude-fully?

Found
: Decision 2026-12-08-ways-bound-to-moments. In use: SessionStart start (orients; gives the role again after every compaction), UserPromptSubmit role, PreToolUse guard, PostToolUse ide-hint. Next builds, each waiting on the author's word on changing hooks: hook-output-under-cut (patrol's start 10,871 B over the ~10 KB cut; test every_roles_first_prompt_fits_under_the_cut), precompact-keeps-task (test a_compaction_is_told_to_keep_the_role_and_the_task), guard-stop-unlanded, ways-at-their-moment, ide-tools-always-loaded (rust-ide-one's owner). Research left: compact-window-effect. Docs: docs-composed waits on ikb's owner and a structure review; until then the page is research/claude-code/2026-12-08/README.md.

Sources
: claude-code-hooks,claude-code-context-window

About
: claude-code


<a id="adapter-from-the-idea"></a>
### adapter-from-the-idea

Date
: 2026-12-08

Brief
: An idea row is pinned in code by its id and a stamp of its idea fields; src/ideas.rs generated and checked fresh; Claude's adapter rendered from typed hooks and committed

Question
: How can Claude's levers (plugin manifest, hooks, skills, agents, settings) be generated from the Rust program that realises ideal-agent's ideas, keeping a transparent link from each idea to its code without copying it, so a changed idea is noticed while coding or compiling (the author, 2026-12-08)?

Found
: Measured on main 5961577: Claude's adapter is 28 hand-written files, 1,452 lines, none generated; adapter files and code cite 48 decision ids (7 in other bases, 2 superseded - src/roles.rs:483 cites 2026-12-07-abbr-role-purpose, replaced) and practices by number 46 times, none checked. Others: Doorstop pins a link by the parent's content stamp and marks it suspect when it moves; rust-analyzer checks generated files in and a test regenerates and diffs them; Nix fails with both hashes; OpenFastTrack's hand-raised revisions rely on memory; proc macros reading files are not tracked on stable. Claude installs a git marketplace by copying it, no build step, so generated files must be committed. The design: a stamp (sha256, 16 hex) per idea row over the fields that carry the idea (not bookkeeping); src/ideas.rs generated by ideal-agent ideas --write, one const per row with its brief as doc and deprecated when superseded, checked fresh by a test; realises!(IDEA, stamp) beside the item, a compile error when the stamp moved; ideal-agent ideas --check and --diff; the idea-to-code view computed from the realises! lines; Claude's hooks.json and plugin.json rendered from a typed hook list and Cargo's version by ideal-agent adapter claude --write, committed, checked by a test. Skills and card bodies stay prose files with checked citations; card frontmatter waits on roles as rows.

Sources
: doorstop-suspect-links,ra-codegen-check,claude-plugins-reference

About
: idea-to-code

Material
: research/idea-to-code/2026-12-08/


<a id="data-schemas"></a>
### data-schemas

Date
: 2026-12-08

Brief
: Schemas generated from the types and held by a test work (Cargo, osfact, argenv); here 35 of 772 own data files name one, 2 of 42 repos generate one; raw GitHub at a tag serves them

Question
: The author's turn 2026-12-08-213154: is 'every data file our projects write names a schema generated from its types, used by every editor and check' a good practice, how is it generated, named, served and kept from drifting with zero friction, how does the world do it, and how far are we?

Found
: Good and proven: Cargo (cargo-util-schemas: manifest.schema.json from TomlManifest, a snapbox test in CI), rust-analyzer, osfact and argenv generate from their types and hold the committed file equal by a test; Zed generates at run time. The failure seen in the world is the hand-kept schema that drifts (SchemaStore's cargo.json). schemars 1.2.3 emits 2020-12 by default, draft-07 on request; Taplo checks draft 4-7 (built without 2020-12), VS Code 2020-12 only in part, Tombi 07-2020-12 and strict by default, the YAML server 04-2020-12. Files name a schema: TOML #:schema, JSON $schema, YAML the yaml-language-server modeline; EDN has no convention and no Rust malli/spec writer. raw.githubusercontent.com serves text/plain with max-age 300 and CORS, which no editor minds (600 of SchemaStore's 1653 schemas); tags move unless the release is immutable; most catalogue URLs follow a branch. jsonschema-cli exits 3 on a JSON naming no schema; nothing requires the line for TOML/YAML/EDN. Measured on the lab machine (42 of our repos): 772 own data files, 35 name a schema (all osfact/device TOML, raw URLs, 31 at main, 4 at tags); 9 schema files; generators with freshness tests only in lab-tools and argenv; rhizoid derives one and commits none; 544 tad rows have tables.toml as schema; no EDN tracked. Whether the committed schemas match their types today is not known yet (no generator on PATH). Not known yet: whether Tombi and Zed's JSON server resolve ./ in a schema line or fall back to a local copy offline.

Sources
: schemars,cargo-util-schemas,tombi-json-schema,taplo-directives,vscode-json,zed-json,yaml-language-server,jsonschema-rs,github-raw-limits,github-immutable-releases,schemastore-catalog,kubeconform,malli

About
: data-schemas

Material
: research/data-schemas/2026-12-08/


<a id="practices-home"></a>
### practices-home

Date
: 2026-12-08

Brief
: Software practices are stated once in the software-engineering canon and applied by ideal-agent at the act (moment, land check, skill); ikb stays a user, by its owner's word

Question
: The author's turn 2026-12-08-213154: where should specific software practices accumulate and be applied for sure - ideal-agent, ikb or the software-engineering canon - and how does a practice reach Claude at the right moment through ideal-agent's tooling?

Found
: The canon already holds general software practices (its practices table: id, name, description, shown_in; e.g. enforce-boundaries, adr, test-at-the-seams) and principles (parse-dont-validate), reached by the skill write-code-by-the-canon by id. ideal-agent's practices table is how agents work, read whole at every start (start weight 77-84k tokens measured), so a software practice there would cost every role. ikb's owner (2026-12-08, through the Top): ikb stays out - no schema record or table, no compose page; a record would copy a fact the canon owns; ikb is a user and owns idealkb.toml's format. Claude's auto memory holds no facts (decision 2026-12-08-ways-bound-to-moments). ideal-agent applies a way at its act: data/moments.json rows said by the after-tool hook (tools, a Bash command, one path substring - no alternatives yet), the guard before a tool, the Stop hook, land, skills; the adapter's hooks.json is rendered from src/adapter.rs and ideas are pinned by realises!. Missing for this practice: a check program (schemas --check), path alternatives in a moment, land running the check, the canon's row and the skill's pointer.

About
: data-schemas


<a id="data-schemas-how-it-stands"></a>
### data-schemas-how-it-stands

Date
: 2026-12-08

Brief
: Decided (proposed): practices in the canon, applied by ideal-agent; data files name a draft-07 schema generated from their types at raw GitHub at a tag; check, moment, land wait for the author's go

Question
: How the data-schemas question stands, for whoever takes it next

Found
: Research data-schemas and practices-home; decisions 2026-12-08-software-practices-stated-in-the-canon and 2026-12-08-a-data-file-names-its-generated-schema, both PROPOSED for the author. First step: data-schema-check (ideal-agent schemas --check), whose four failing tests are in tests/data_schemas.rs (ignored); moment-path-alternatives has the fifth. Then land-runs-schema-check and data-schema-moment. Outside this base: canon-schema-practice for the canon's owner, data-schemas-owners for each producer (tad-engine, ideal-knowledge-base, lab-tools, rhizoid, snapall), data-schema-editor-probe for rust-ide-one. Page for the author: research/data-schemas/2026-12-08/README.md. Not known yet: whether the committed schemas of lab-tools and argenv match their types today; whether Tombi and Zed's JSON server take ./ and fall back offline.

About
: data-schemas


<a id="schema-crate"></a>
### schema-crate

Date
: 2026-12-08

Brief
: Nothing does schema, freshness test and first line together: expect-test binds the file to the caller, insta keeps .snap files, rmcp and pathlint each hand-roll it

Question
: What already generates a data file's schema from Rust types, holds the committed file to them in a test, and writes the line naming it - so producers need not each write it?

Found
: schemars 1.x generates draft-07 (SchemaSettings::draft07). expect-test 1.5's expect_file! compares and rewrites (UPDATE_EXPECT=1), but its path is bound to the source file calling the macro, so a library cannot hold a file for its caller; it knows no schema. insta keeps its own .snap files, not the file the data names. rmcp (UPDATE_SCHEMA env) and pathlint (a gen_schema binary) each hand-roll the same ten lines with their own draft and variable. No crate writes the #:schema / $schema / yaml-language-server line at a tag. So the missing part is small: hold::<T>(path) under CARGO_MANIFEST_DIR with UPDATE_SCHEMAS=1, named() for the line in TOML, JSON, YAML and EDN, raw_url() at the tag - built as grenudi/schema-from-types (v0.1.0, v0.1.1 after review: CRLF, BOM, naming twice the same). Proven in tad-engine 0.10.0: tables.schema.json and tad.schema.json held by one test each; the 14 tables.toml under ~/Projects keep to it, a table without fields is refused.

About
: data-schemas


<a id="land-protected-main-status"></a>
### land-protected-main-status

Date
: 2026-12-08

Brief
: A main protected by a ruleset or branch protection requiring land/check from any source takes land's local route, and refuses a commit without the status

Question
: Do GitHub's rulesets and branch protection accept a push of a commit that already carries our own status, and refuse one without it?

Found
: Probed 2026-12-09 on a throwaway repository made and removed for it. Private on the free plan: neither rulesets nor protection can be set (403). Public: a ruleset requiring land/check (any source, strict) accepted land --route local's push of the checked commit, the PR showed MERGED with our commit as its merge commit; an unchecked commit moved by the API was refused (422 'Required status check land/check is expected') and accepted once the status was posted. Classic protection (strict, admins enforced) accepted the same. A check pinned to an app (argenv's, app 15368) is not met by our status.

About
: land

Material
: research/land/2026-12-09/


<a id="land-how-it-stands"></a>
### land-how-it-stands

Date
: 2026-12-09

Brief
: land is ideal-agent land 0.3.111, installed as every session's land; Rust tests in tests/land; owns ~/.cache/land; open: manual-repeats, completed-run-at-once

Question
: How does land stand - what it is, where it is installed, how it is tested, what it owns, and what is open?

Found
: What it is: ideal-agent land (src/land.rs and src/land/), declared with argenv in src/contract.rs; `land --help` lists every input. Two routes: github (GitHub's checks and squash merge, the shell land's behaviour) and local (the squash checked here with make land-check, in a fresh worktree, with the toolchain the tree pins, fetched when the host's rustc is another one; then GitHub's main moved to it). The route comes from --route, else `git config land.route`, else github.
Where it is installed: lab-machine's lab.toml [tools.land] installs scripts/land at 011c626 (v0.3.111) as ~/.local/bin/land, through `lpoco host prepare now`. The shim builds ideal-agent of its version once, into ~/.local/share/ideal-agent/VERSION, about 30 s on the first call. A new land is a release here, then a move of that pin in lab-machine, then prepare. Every session, new or already running, runs ~/.local/bin/land afresh at each call, so the switch reached all of them at once. The shell bin/land, its tests and the land-local name are gone: ~/.local/bin/land-local and its lpoco-host stamp were removed by hand on 2026-12-09, because prepare does not remove a tool that is no longer declared.
How it is tested: tests/land/ is one harness = false program (cargo test --test land [NAME], KEEP=1). It holds the shell land's nine test files case by case, the local route's 17 cases and the cache's 4, 56 cases in all. Its fakes (gh per test file, sleep, rustc, labtool, a git that moves the remote) are the program itself, called by argv[0].
What it owns: ~/.cache/land, holding a folder per clone (a fresh worktree's place and cargo targets) and toolchains/. Each entry is stamped .used when a landing uses it. After each local landing, an entry unused for LAND_CACHE_DAYS (14) is pruned, then the least lately used while the cache is over LAND_CACHE_LIMIT (8G). Nothing the landing used is pruned, nor anything another landing holds: the lock root/.NAME.lock beside a clone's folder, or a toolchain's .KEY.lock held shared while in use. `land --cache` shows the cache. It held 4.8 GiB in 5 entries after ideal-agent#208.
Proven on 2026-12-09: ideal-agent#208 by the local route (pin 1.88.0, fetched); lab-machine#252 by the github route (no checks there); docs#1300 by the installed land, github route, one stuck check re-run and then passed.
Open: land-manual-repeats (waits on argenv's repeatable free-text flag); land-sees-a-completed-run-at-once (linux-phone-oco/docs, project lab-tools: a completed run is re-run only after the limit, and land does not say each minute what it waits on); `--skip` of the test program matches by substring.
Never again: bending the stale-tree guard instead of naming the files taken out (Takes-out:).

Sources
: grenudi/ideal-agent#208; grenudi/lab-machine#252; linux-phone-oco/docs#1300

About
: land


<a id="names-reach-the-adapter"></a>
### names-reach-the-adapter

Date
: 2026-12-09

Brief
: The title rule is said once at the first prompt and missing from the lane-coordinator's loads; the link rule is in no way of ours; no hook meets start_session

Question
: How do the agreed session names (ABBR--ROLE--DOMAIN--PURPOSE) and naming a session by its linked title reach the agents through Claude's adapter, and why do they fade (the author, 2026-12-09)?

Found
: Where the rule lives (main 49f6f1b): the title ABBR--ROLE--DOMAIN--PURPOSE is in decision 2026-12-07-abbr-role-domain-purpose, practice 31 (its last sentence), orchestrate-agents step 6 and AGENTS.md's Recording (ikb name prints it). Referring to a session by its title as a link, [title](#local_ID), lives nowhere in ideal-agent: only in the Claude app's own system prompt, which says it for sessions it lists. No hook touches start_session, set_session_title or SendMessage: the guard's PreToolUse matcher is Bash|Read|Grep|Glob|Write|Edit|MultiEdit|NotebookEdit, and no moment row names a session tool.
Why it fades: (1) practice 31 is said once, at the first prompt, and its title rule is its last sentence under a lookup rule - by the act (start_session, a message naming a peer) it is gone; research ide-skipped-why saw the same with the IDE rule, and the note at the act worked the first day. (2) The lane-coordinator card carries practice 31 but loads only keep-a-shared-resource and keep-the-start-light: orchestrate-agents, where the full title rule is, is loaded by the coordinator and orchestrator only, so lc-gr-o--lane-coordinator--git-rhizoid--owner started "rhizoid builder: follow matches idealkb 0.36.2". (3) The app's short handles (rhizoid-coordinator, ikb-cli, ideal-agent-roles) were given before 2026-12-07; standing owners take the new names when renewed, so old handles stay in the linked-sessions note and agents copy them. (4) Plain-words names ("rhizoid's owner") come from prose habit: no way says a peer is named by its title and linked.
Levers, by cost: a moment row (data/moments.json, data only) after start_session and hand_off_to_session saying the title rule and set_session_title to fix it, and after SendMessage once a session saying name-and-link - lands now, but speaks after the act; the lane-coordinator's Loads gaining orchestrate-agents when it starts a session - lands now; practice 31 gaining the link (the author's text); a guard check before start_session refusing a title not of four double-dash parts (code in src/guard.rs and the adapter's PreToolUse matcher - a new refusal, his choice); a built-in moment that speaks only when an outgoing message names a linked session's handle or role in words without its link (code, fuzzy: names in prose are not reliably told).

Sources
: claude-plugins-reference

About
: organising-agents


<a id="checks-declared-how"></a>
### checks-declared-how

Date
: 2026-12-09

Brief
: No decision weighed Make; the wheel exists (Make, just, mise, xtask, nix flake check, act/wrkflw); cargo script still needs nightly; a data file of our own adds little

Question
: How should a repository declare its checks for land - Make, a tool that runs them alike locally and in CI, Rust (xtask, rust-script, cargo script) or a data file of our own (the author, 2026-12-09; item checks-declared-once in one-research)?

Found
: Why Make today: no decision weighed it. The shell land ran `make land-check` where a Makefile declared one (one-research's research gham-land-today); 2026-12-09-land-and-its-check-are-one-rust-program kept the check "the repository's own, declared once as land-check", and one-research's item checks-declared-once (in progress: ideal-agent, one-research, tad-engine, ideal-knowledge-base declared; rust-ide-one, rhizoid, lab-tools, argenv asked) took the name over. Counted 2026-12-09 under ~/Projects: 29 Makefiles, six with land-check; workflows call make (7 verify, 3 land-check); no justfile, Taskfile, mise.toml, Earthfile or dagger.json; five flake.nix, none with checks; one xtask (grenudi/rust-analyzer, upstream's). Installed here: make, nix, rust-script; not just, task, mise, act, wrkflw, dagger, earthly, forgejo-runner.
1. Tools that declare checks once and run them alike. (a) Run the GitHub workflow itself locally: act (Go, Docker containers standing in for runners) and wrkflw (Rust; Docker, Podman or a sandboxed host emulation; 0.9.0 of 2026-11-26 measures its agreement job by job and still differs on several Rust repositories). The workflow stays the one declaration, but then it is the source, not a thin mirror, and parity is approximate; act needs a container daemon. (b) Container pipelines: Dagger (engine container on BuildKit, root and elevated privileges, SDKs in Go, TypeScript, Python and others; CI only calls dagger) and Earthly (maintenance ended 2025-07-16 - out). Both bring a daemon and container images; Dagger's default SDK paths lean on languages we do not use. (c) Command runners: Make (everywhere, no daemon, recipes are shell lines), just (Rust binary, justfile of shell recipes, no daemon, a new install on every machine and CI), Task (Go, YAML), mise tasks (Rust, TOML, also pins toolchains - overlaps land's own pinned-toolchain fetch). All keep the workflow a thin call; none adds Python; none gives more than Make for a list of commands, beyond nicer syntax and argument handling (just, mise). (d) Hermetic: nix flake check - checks are derivations built in Nix's sandbox, the same command locally and in CI (install-nix-action), strongest parity; costs Nix on every machine and CI, a flake per repository, and a sandbox without network (cargo vendoring through crane or naersk). (e) Forge runners: Forgejo's runner (GitHub-Actions-like YAML) and Woodpecker run CI on our own machine - the own-forge-github-as-mirror direction; they run a workflow file, they do not replace declaring it. argenv: none of them declares its surface with argenv; Make, just and mise take variables from the environment, which argenv can declare in the repository's own program, not in the runner.
2. Make or Rust. cargo script: still unstable - measured 2026-12-09, stable cargo 1.100.1 answers a frontmatter script with "requires -Zscript", and -Z is nightly only; the 2026 project goal is in its stabilization process (front matter passed FCP in January 2026). rust-script: a third-party crate (installed here), caches compiled scripts; one more pinned tool in every CI. cargo xtask: a crate in the workspace and a cargo alias - Rust only, no tool beyond cargo, fits Rust repositories (ideal-agent, rhizoid, argenv, rust-ide-one) and their practice of logic in Rust; not the data-only bases (docs, one-research) and not mixed repositories, and its first run compiles. Make in turn holds shell lines: practice 21 allows them as glue (a few commands in order, no parsing); a recipe with a loop over files (ideal-agent's own land-check runs one over skills and agents) is already past that line.
3. A data file of our own: reinvention as the author suspects for running steps - order, dependencies, environment, parallelism are what Make, just, Task, mise and CI YAML already do. What a data file alone would give: a list land and checks-declared can read without parsing a Makefile (checks-declared today asks Make for land-check's prerequisites), names per check for GitHub's required contexts (item checks-declared-prereqs), and a check our schema validates. Each of those is also reachable with an existing runner: `make -pn`, `just --dump --dump-format json`, `mise tasks --json`, `nix flake show --json` print their task graphs as data.
Ways it could go, none decided: A. keep Make land-check (no new tool, already in progress across four repositories; recipes held to practice 21, logic moved into each repository's program); B. Make outside, xtask inside for Rust repositories (`land-check: ; cargo xtask check`); C. just or mise as the declared runner (one install, JSON dump of tasks; mise also pins tools); D. nix flake check (hermetic parity, the costliest switch); E. the GitHub workflow as the declaration, run locally by wrkflw (reverses github-as-a-mirror); F. wait for cargo script to reach stable, then a check script in Rust per repository.
Read from memory, not fetched today: act, Task, just, mise, xtask and Forgejo runner's properties as stated in their sources.

Sources
: wrkflw-repo,nektos-act,earthly-shutdown,dagger-intro-ogenki,nix-flake-check,casey-just,go-task,mise-tasks,cargo-xtask,cargo-script-goal-2026,forgejo-runner

About
: land
