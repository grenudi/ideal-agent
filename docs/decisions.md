<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-11-17-one-home-for-agent-know-how"></a>
### 2026-11-17-one-home-for-agent-know-how

Date
: 2026-11-17

Brief
: grenudi/ideal-agent is the one home of general agent know-how, a tad database and one Claude Code plugin; each project keeps its domain.

Decision
: grenudi/ideal-agent is the one home of general agent know-how in the open commons: the practices (moved from the observatory), the shared skills (from creation-guidelines/lab-agent oco-agent/skills), the general hooks (from linux-phone-oco/lab-tools' devlab guard), the general role methods (from linux-phone-oco/docs prompts/) and the research and decisions on how agents are organised. It keeps them in its own tad database and ships them as one Claude Code plugin and marketplace, so one install gives any machine, project or cloud session the same agent. Each old place is retired with a pointer here once the new one behaves the same; what is one project's domain (a device's tool, a project's records, its how-it-stands rows) stays in that project's own data, so both improve in their own place.

Why
: The author, 2026-11-17: general agent know-how was scattered over four places - live practices in the observatory, skills symlinked from lab-agent only on the lab, general hook rules inside devlab's guard, role briefs written for linux-phone - and he asked for one repository under his own account, with its own tad database and the oco mark. Research (expert-agents-written-not-standing) found expertise is best written down and read by fresh sessions; Claude Code plugins are the standard way to package skills, hooks and agents for every machine.

Rejected
: A fifth place beside the four (one nature under five names: each would drift from the others - the move is done only when every old place points here). Keeping it under creation-guidelines (the author chose his own account, grenudi: the know-how is his way of working with agents, not one guideline among others). Skills and hooks kept only on the lab (symlinks into ~/.claude/skills and hooks in ~/.claude/settings.json reach no other machine, project or cloud session, and are versioned nowhere). Domain knowledge moved here too (it would rot away from the data it is about: linux-phone's records stay in its docs database).

About
: ideal-agent

Research
: expert-agents-written-not-standing


<a id="2026-11-17-agents-organised-by-the-data"></a>
### 2026-11-17-agents-organised-by-the-data

Date
: 2026-11-17

Brief
: Agents are named sessions with briefs; their shared state is the projects' data, not a tracker; research runs in parallel, a shared device is queued.

Decision
: Agents are sessions with a name, a brief and places they own; their shared state is the data the projects already keep - backlog, decisions, research, session logs, measured results - read through ocoeco's lenses, not a tracker of their own. An orchestration session tends the conveyor and the agents: it checks the ways by measuring hand-work, turns every rule it can into a mechanism (a tool's hold on a device, Claude Code command hooks, CI), keeps the face fluent, and starts a research session per hard feature. Research parallelises; changes to one shared device are queued through one session. (First decided for linux-phone-oco in its docs, decision of the same id; its linux-phone parts stay there.)

Why
: The author, 2026-11-17, asked for an orchestrating agent, per-feature agents, and the most efficient organisation found by research. Read: the Craft apps' fleet (ownership by subsystem, rules kept once, an oracle gating progress), Gas Town (work state in git, agents as identities), Anthropic (few well-bounded workers, parallel only when independent, about 15 times the tokens), Claude Code (hooks enforce, sessions and schedules run) - the landscape rows photocraft-fleet, gas-town, anthropic-multi-agent, claude-code-agents. The ecosystem already held most of it; what was missing was roles, briefs and enforcement.

Rejected
: A tracker beside ocoeco such as Beads (two records of one work); an always-on watching agent (tokens without end - patrols on a schedule and hooks do it cheaper); one agent per feature implementing in parallel on one device (changes race); an agents-orchestration repository beside lab-agent then (one nature under three names - superseded by ideal-agent, the one home: 2026-11-17-one-home-for-agent-know-how).

About
: organising-agents


<a id="2026-11-17-experts-written-not-standing"></a>
### 2026-11-17-experts-written-not-standing

Date
: 2026-11-17

Brief
: An expert is a domain written down in its records, not a session kept alive: sessions read the rows, hand over into them, and end.

Decision
: An expert is a domain written down in its project's data, not a session kept alive. Each hard domain is its rows - research, decisions, backlog, tests, sources - plus one research row per domain, DOMAIN-how-it-stands, that holds the tacit part (dead ends, where experiments live, what never to do again), added to item by item, never rewritten whole. A session takes up a domain by its brief and that domain's rows, and becomes its expert by reading them; it is ended when its part lands, or before its context is compacted, after writing its hand-over into those rows (not into notes outside the repository); the next starts fresh from them. Questions route by the record first: read the domain's rows; if they do not answer, message the domain's live session directly, not through orchestration; with no live session, start a short read-only consult from the rows on a lighter model, and write every answer back as a row. One writer per domain and one hand on a shared device. (First decided for linux-phone-oco in its docs, decision of the same id.)

Why
: Measured on the lab: sessions grow to 1000-1800 messages and re-read them every turn; multi-agent work costs about 15 times one agent; one device serialises all bring-up. Outside: compaction loses what only later proves to matter and summaries collapse; long contexts recall worse; relayed questions play telephone; every system that keeps experts across time (Gas Town, Anthropic's harness, Claude Code's agent memory, Letta) keeps the expertise outside the session. The author's aim - knowledge that does not depend on anyone remembering - is the first practice.

Rejected
: Standing expert sessions per domain (idle hours lose the cache, so each question re-reads a thousand-message context at full price; the expertise still vanishes at compaction; their context rots with length). Orchestration as the router of every question (a bottleneck and a game of telephone, and it fills orchestration's own context). Claude Code subagent memory or agent teams as the home (a second store beside the project's database; teams do not survive a resume). A Markdown expert-notes file per domain (a second place for what rows already hold). A vector or memory service such as Letta (outside the commons and opaque to the face). Forking a finished expert's whole session to consult it (kept as an exception for a session a few hours old whose tacit context is not yet written).

About
: organising-agents

Research
: expert-agents-written-not-standing


<a id="2026-11-17-skills-in-the-plugin"></a>
### 2026-11-17-skills-in-the-plugin

Date
: 2026-11-17

Brief
: The shared procedures and the methods of the roles are skills in the plugin; a project's brief keeps only its domain and names the skill.

Decision
: The procedures every agent follows are kept once, as Claude Code skills in this plugin (skills/): lab-session-start, land-a-change, record-the-work, change-a-device - and the general methods of the roles that were briefs for one project: orchestrate-agents, research-a-feature, bring-up-a-part. A project's brief (linux-phone-oco/docs prompts/) keeps only its domain part - what it owns, its device's tool, its places - and names the skill for the method. The skills replace creation-guidelines/lab-agent's oco-agent/skills, which were linked into the lab's ~/.claude/skills; that folder now points here. (lab-agent's decision 2026-11-17-skills-shared-by-every-agent, carried here: procedures shared as agent skills, discoverable rather than remembered.)

Why
: Read in ArtCraft's organisation (craft-skills, landscape photocraft-fleet). On 2026-11-17 four sessions worked on the lab at once and the same traps cost time more than once (a clone reset by fresh took unlanded files; rendered pages lagged a row entered after rendering; land merged a release PR from a shell without oco-work). Linked into one machine's ~/.claude/skills they reached no other machine and no cloud session; a plugin installs the same set anywhere, versioned with the know-how it carries.

Rejected
: Each brief repeating the procedures (copies drift, and a brief is read once at the start). Symlinks from a clone on the lab (one machine only). Role methods as subagents in agents/ (a role is a session of its own that lives for hours and owns places; a subagent works inside one session and returns - kept for the read-only researcher). Role briefs as template files to copy (a copy drifts; a skill is read where it is kept).

About
: skills


<a id="2026-11-17-hooks-in-the-plugin"></a>
### 2026-11-17-hooks-in-the-plugin

Date
: 2026-11-17

Brief
: The general hooks are the plugin's: no push to main, no Python, the practices at start - a Rust program built by the plugin; devlab keeps the phone's rule.

Decision
: The general ways Claude Code can hold are the plugin's hooks (hooks/hooks.json): PreToolUse on Bash refuses git push that reaches main and python/pip (exit 2, the reason given to the agent); SessionStart prints the practices and, where lab-agent is installed, the unread messages. They call ideal-agent, a small Rust program in this repository, declared with argenv; the plugin builds it once per version from the source it carries (scripts/ideal-agent, cargo) into the plugin's own data folder. The command reader and both rules are taken whole, with their tests, from devlab's guard (linux-phone-oco/lab-tools), which keeps only what is its device's: ssh, scp, rsync to a phone outside devlab.

Why
: linux-phone-oco/lab-tools #36 (2026-11-17) proved the rules live as hooks on the lab, but the push and Python rules are the commons' ways (practices 07 and 21), not a phone's: held in devlab they held only on the lab, and only where devlab was installed. Hooks are the deterministic way to hold a rule (landscape claude-code-agents); a plugin carries them to every machine.

Rejected
: The rules written in shell (a shell line read by shell is the fragile thing the Rust reader exists to avoid: quotes, sh -c, substitutions, sudo and env wrappers). Python (refused by the very rule). A prebuilt binary downloaded at install, first (needs a release pipeline; kept on the backlog as release-binaries for machines without cargo). Leaving devlab's copy of the rules in place beside the plugin's (two guards saying the same thing, drifting apart; devlab keeps only the phone's rule).

About
: hooks


<a id="2026-11-17-practices-kept-here"></a>
### 2026-11-17-practices-kept-here

Date
: 2026-11-17

Brief
: The practices are a table of ideal-agent's database; guide and the session start read them here; the observatory's copy is retired.

Decision
: The practices are a table of this database (data/practices.json), entered with tad r practice and exported in the mark, so the observatory gathers and shows them as ideal-agent's rows. lab-agent guide and ideal-agent start read them live from this repository's main; the observatory no longer keeps its own copy (its design/data/practices.json is retired with a pointer here).

Why
: The practices are the first thing an agent reads; kept in the observatory's design data they sat beside the observatory's own design, read by a URL hard-coded in lab-agent. In the one home of agent know-how they are kept, checked and rendered like every other row, and still seen in the observatory - which shows what places hold rather than holding it.

Rejected
: Leaving them in the observatory and pointing to them (the one home would not hold the one thing every session reads). Copying them (two lists drift - the copy was taken from the observatory's main on the day of the move, and the observatory's file is retired, not kept).

About
: practices


<a id="2026-11-17-one-database-no-glimpses"></a>
### 2026-11-17-one-database-no-glimpses

Date
: 2026-11-17

Brief
: ideal-agent's records live in its own tad database; the commit is the record of the work, no glimpses.

Decision
: ideal-agent keeps its records in its own tad database: data through tad (tad r NAME), landing through land; the commit and its pull request are the record of the work, signed by the name the session works under. No glimpses and no oco/ tables: the mark exports data/ directly.

Why
: The author asked for its own tad database. linux-phone-oco found the same way simpler on 2026-11-17 (its docs decision 2026-11-17-one-database): one tool writes the rows, git records the work.

Rejected
: ocoeco's oco/ tables beside a tad database (two tools writing rows in one place); glimpses (a second record of what the commit already says).

About
: records


<a id="2026-11-17-one-keeper-per-shared-resource"></a>
### 2026-11-17-one-keeper-per-shared-resource

Date
: 2026-11-17

Brief
: A resource only one may change has one keeper: a lasting role with disposable sessions, serving a queue others prepare; its tool holds the lock.

Decision
: The general pattern of a keeper of a shared resource is ideal-agent's: practice 44-one-keeper-per-shared-resource and the role skill keep-a-shared-resource. One owner per resource; a lasting role whose sessions are disposable (hand-over into the resource's how-it-stands record, then end); others prepare and queue items with their proofs, the keeper executes by the weakest link; the queue is a named query over the project's backlog, shown on its face; a scheduled run or the patrol starts the next keeper session when the queue has work and no keeper is live, and a lease keeps two keepers from running; the resource's own tool still holds the lock. A project keeps only its specifics - the resource, its tool, its queue's query, its lease, its schedule (linux-phone-oco: surya's phone keeper, in docs' ideal-agent-linux-phone-oco/, extending this).

Why
: The author, 2026-11-17: the general part goes upstream to ideal-agent, the linux-phone part to its orchestration session, which references it. Precedents: LAVA, CI-tron (postmarketOS's hardware CI), Gas Town's Refinery, the actor model (research keeper-of-a-shared-resource).

Rejected
: A standing keeper session kept alive (its context rots and is re-read at full price; the knowledge vanishes at compaction - decision 2026-11-17-experts-written-not-standing). Every session changing the resource when it needs to, guarded only by the tool's lock (safe but not flowing: changes race for the device and nobody chooses by the weakest link). A queue kept as its own list or tracker (a second record beside the backlog; a named query reads it off the backlog). The keeper as the lock (the tool already holds it; a keeper that crashes must not strand the resource).

About
: keeper

Research
: keeper-of-a-shared-resource


<a id="2026-11-17-follows-ideal-knowledge-base"></a>
### 2026-11-17-follows-ideal-knowledge-base

Date
: 2026-11-17

Brief
: ideal-agent follows ideal-knowledge-base by pin; every record names its subject in about, a row of subjects or a backlog item.

Decision
: ideal-agent follows grenudi/ideal-knowledge-base at 0.1.0, its second follower after linux-phone-oco/docs: idealkb's generic queries (about, next, find, row, recent), records (decision, research, backlog, session-log, source) and the generic parts of AGENTS.md and tables.toml, pinned in idealkb.toml. Every record of the standing tables names its subject in about - a row of the new subjects table (ideal-agent, practices, skills, hooks, organising-agents, keeper, knowledge-base, records) or a backlog item - checked by references rules. ideal-agent's own tables (practices, landscape, subjects, about) and records (practice, practice-shown-in, landscape, backlog-status) stay its own. queries/backlog.sql gives way to next. ocoeco's reasoning lens lets a decision be about a subject (ocoeco #458).

Why
: The author, 2026-11-17: yes to following it here, offered after idealkb asked (its backlog second-follower). ideal-agent is a single-place tad base, the closest fit to the generic shape; following makes an agent answer here the way it answers in any base (skill ask-a-knowledge-base).

Rejected
: Keeping its own records and naming them own in idealkb.toml (they differed only by lacking about: following is the point). Keeping the sources' by field (the generic sources table has none; the three values were folded into takes as Made by ...). Subjects as practice ids (44 numbered ids are a poor list of what the know-how is about; a short subjects table says it).

About
: knowledge-base


<a id="2026-11-17-nothing-of-ocoeco"></a>
### 2026-11-17-nothing-of-ocoeco

Date
: 2026-11-17

Brief
: ideal-agent depends on and teaches nothing of ocoeco; landit checks tad places with tad; what remains is passive or the author's words.

Decision
: ideal-agent depends on nothing of ocoeco and teaches nothing of it: its skills and its researcher look and record through the project's tad knowledge base and idealkb's queries and records only (about, next, find, row, recent, the named records); a place still kept with ocoeco is mentioned in one line as another project's legacy. landit checks a tad place with tad check and make verify, never ocoeco check, and makes no glimpse there (lab-agent #219). What remains is passive: the mark (oco.toml) and gather.yml, by which the author's observatory reads these tables; OCOECO_BY, the name oco-work signs commits with; and the practices' own text, in which 10 of 44 practices name ocoeco (14 counting its lenses and glimpses: 03, 05, 20, 22, 26, 29, 30, 31, 33, 37, 39, 40, 41, 42) - the author's words, reported to him, not rewritten here.

Why
: The author, 2026-11-17, sharply: our systems must not depend on ocoeco. Measured on main: orchestrate-agents and lab-session-start taught ocoeco focus, record-the-work taught ocoeco note, the researcher ocoeco focus; landit ran ocoeco check in every place, so ocoeco's reasoning lens decided what ideal-agent's about may name (ocoeco #458 was landed only to pass it).

Rejected
: Rewriting the practices that name ocoeco here, on the agent's own reading (they are the author's practices: what replaces each is his to say). Removing gather.yml and the mark (the author's observatory reads them; his to remove). Reverting ocoeco #458 (harmless to ocoeco, and nothing here needs it any more).

About
: ideal-agent


<a id="2026-11-17-look-around-first-skill"></a>
### 2026-11-17-look-around-first-skill

Date
: 2026-11-17

Brief
: Practice 22 is extended, not doubled: a proposal, the author's too, is met by a small look around, kept as a research row with dated material.

Decision
: Practice 22 is extended, not doubled: a proposal - the author's too - is met by looking at where things stand and how others do it and reconsidering it before acting; the finding is a research row with its sources and its material in a dated folder, and a subject's summary is renewed when due. The how is a skill, look-around-first: where things stand by the base's queries, how others do it (the researcher agent may take it), reconsider, keep the finding as a row plus a dated folder, renew the summary. ask-a-knowledge-base and record-the-work say the summary and the material. ideal-agent's pin moves to idealkb 0.3.0, so its own know-how follows the same layers.

Why
: The author, 2026-11-17: before acting on a proposal, his own included, look around, research a little, reconsider, and record the condensed finding with its research kept out of the way. Proposal processes elsewhere build the look in (research look-around-habit-world); idealkb 0.2.0 gave the place (its decisions 2026-11-17-summary-layer and 2026-11-17-research-aside).

Rejected
: A new practice beside 22: one nature under two names. A hook forcing a look before every edit: most edits need none, and a hook cannot tell a proposal from a typo. Folding the method into research-a-feature: that is a session's whole method for a hard feature; this is minutes before any change.

About
: practices

Research
: look-around-habit-world


<a id="2026-11-17-keep-the-start-light"></a>
### 2026-11-17-keep-the-start-light

Date
: 2026-11-17

Brief
: Housekeeping measures what a fresh agent reads per role, against a budget; the patrol measures, the owner simplifies, cutting words is only proposed.

Decision
: Housekeeping of the start is practice 45-keep-the-start-light and the skill keep-the-start-light, the upkeep of idealkb's summary and dated-research layers. Measured: the start weight per role (scripts/start-weight: the session start, skill descriptions, lab-session-start, AGENTS.md, the agent folder's README, the brief) and the base's fixed questions (idealkb's the-measure). Budget: 32 KB a role or a fifth more than last time; 3 KB a front file; 8 KB a brief; a summary due by idealkb's rule. Who: measuring is a duty of each project's patrol, every run (linux-phone: the linux-phone-patrol scheduled task); over budget it files one backlog item; the owner of the file simplifies. By itself: measure, record, file, write a due summary, mark research superseded; only proposed: removing words from a brief, a front file, a skill or the start, moving files, and any change to a practice. Applied first to ideal-agent's own part: the session start prints the practices without their reasons (22.5 KB to 13.9 KB), the reasons one command away.

Why
: The author, 2026-11-17, asked for it, built on what exists: the canon's cold read, the playbook's findability test, idealkb's kb-navigation-measured and its summary layer, the backlog item session-start-size. Measured on linux-phone-oco (research housekeeping-the-start): 35-46 KB before acting, half of it the practices' reasons.

Rejected
: A scheduled task of its own (a second waker looking at the same project beside the patrol: one look, two names - measuring is cheap and fits the patrol's round). Housekeeping writing its own digests of a subject (a second way of making summaries beside idealkb's summary record). Letting it cut text by itself (a cut hides what comes after it, practice 03; words are taken out only by their owner, the practices only by the author). Tokens as the measure (they depend on the model; bytes are what the files are, about four to a token). A budget per file for every file (only what every session reads is paid every time; a skill's body or a record is read when needed).

About
: housekeeping

Research
: housekeeping-the-start


<a id="2026-11-17-the-start-reads-first-sentences"></a>
### 2026-11-17-the-start-reads-first-sentences

Date
: 2026-11-17

Brief
: The session start prints each practice's first sentence, numbered by its id; the whole is one command away.

Decision
: The session start prints each practice's first sentence alone, numbered by its id and in the order of the ids; each practice whole, with why it holds and for whom, is one command away (lab-agent guide, scripts/ideal-agent practices). Practice 45's opening was split so that its first sentence says the practice.

Why
: The author chose it on 2026-11-17 (backlog practices-short-at-the-start, proposed by housekeeping): the practices' own words were 13.7 KB of the 14.4 KB session start; their first sentences are 7.9 KB. Numbering by position had shown practice 22, written last into the file, as the 44th.

Rejected
: The author shortening each long practice by hand (his choice was the first sentence; the whole stays as he wrote it). A summary line written for each practice (a second text of each practice to keep in step with the first).

About
: housekeeping

Research
: housekeeping-the-start


<a id="2026-11-17-briefs-first"></a>
### 2026-11-17-briefs-first

Date
: 2026-11-17

Brief
: ideal-agent follows idealkb 0.4.0: every decision and research has a brief, answers give briefs, the whole on demand.

Decision
: ideal-agent follows ideal-knowledge-base 0.4.0, whose concept brief-first gives every record a one-line brief and every answer briefs, the whole read only when the task needs it. Its 13 decisions and 4 research rows were given briefs by hand; ask-a-knowledge-base and record-the-work say to read briefs first and to record with --brief; a file opens with its brief, its first paragraph.

Why
: The author, 2026-11-17: records - tables and files - should all have a brief summary to begin with, read by default; deeper only when the task needs it - reflected in idealkb, referenced by ideal-agent as its implementation. Measured here: the about answer for housekeeping 1.4 KB by briefs against 5.3 KB whole.

Rejected
: Leaving the old rows to the first-sentence stand-in (they are few and ours; a written brief says what matters, a first sentence only what came first). A practice of its own (the skills every session uses already carry it; the start stays light).

About
: knowledge-base


<a id="2026-11-17-read-only-when"></a>
### 2026-11-17-read-only-when

Date
: 2026-11-17

Brief
: A session reads at its start only the practices' first sentences, its role's purpose and its task's summary; everything else only when a step needs it.

Decision
: lab-session-start says what to read at the start - the practices' first sentences, the first paragraph of the role's brief, the task's subject in summary (tad q about, or the queue's top) - and then 'read only when' for everything else: a record whole when its brief is not enough, another subject when the task reaches it, a skill's body when its step comes, a tool's help only when no command is named, the board and recent only when choosing. research-a-feature, bring-up-a-part and keep-a-shared-resource begin from the summary. keep-the-start-light measures what a started session read from its transcript (scripts/read-weight), not only the front files. Proposed to the author, not done: start roles that need no mail, web search or documents without those connectors.

Why
: The author, 2026-11-17, after the first surya keeper: an agent reads only summaries and goes into detail only when its current task needs it. Measured (what-a-started-agent-reads): 73-81k tokens before anything is read, nearly all harness and connectors' tools; the keepers' own reading before acting was 10-12k tokens, the largest part tool help and a subject read whole.

Rejected
: Cutting the briefs further first (they are 1-2k tokens of an 80k start). Turning the connectors off from here (a user setting that also becomes the default for new sessions: the author's). Measuring only the front files (the help and whole records a session reads for want of a named command are the part that grows).

About
: housekeeping

Research
: what-a-started-agent-reads


<a id="2026-11-17-connectors-off-by-default"></a>
### 2026-11-17-connectors-off-by-default

Date
: 2026-11-17

Brief
: Gmail and Claude Docs are off by default for new sessions; Firecrawl stays on for research; a session that needs one asks the author.

Decision
: The author turned Gmail and Claude Docs off by default for new sessions; Firecrawl stays on. The skills lab-session-start and keep-the-start-light say so: a session whose task needs Gmail or Claude Docs asks the author, who turns it on for that session from the composer's + menu, Connectors. The next keeper's start is measured with scripts/read-weight to confirm the saving.

Why
: The author, 2026-11-17. Measured (what-a-started-agent-reads): every session held 73-81k tokens before reading anything, nearly all Claude Code and the tools of every connector it carries - Gmail 31 tools, Claude Docs 8 - while the project's own start was 4-6k; a keeper or a research session uses neither.

Rejected
: Switching connectors per session from outside, by role (the app offers no such switch: it applies to one session and sets the default for new ones). Turning Firecrawl off too (research sessions need it to look outside the commons). Leaving all on (every session pays for tools it never calls).

About
: housekeeping

Research
: what-a-started-agent-reads


<a id="2026-11-17-hold-little-and-renew"></a>
### 2026-11-17-hold-little-and-renew

Date
: 2026-11-17

Brief
: Every role minds what it holds: small outputs, subagents for heavy reading; long-lived roles hand over and restart fresh at 250k, at 150k after a batch or an idle hour.

Decision
: keep-the-start-light extends to the whole of an agent's context. Hold little while working: name the exact command and limit its output, never a bare --help or a whole table; heavy reading goes to a subagent that returns a summary; skills and connectors only when needed; model and effort by role. Orchestration and the coordinator check how agents are brought up with read-weight on recent transcripts. A long-lived role renews itself: when its context passes 250k tokens, or a batch has landed with over 150k, or before resuming after an idle hour with over 150k, it writes ROLE-how-it-stands in its base (superseding the last), lands it, and says how the fresh session starts - the role brief's first paragraph and that row; the author starts it and archives the old. Applied first to the linux-phone coordinator (docs #195: coordinator.md and coordinator-how-it-stands).

Why
: The author, 2026-11-17: snappy bring-ups and every role aware of its own context; long-lived roles compact what they no longer need into summaries and restart fresh. Measured (long-lived-roles-renewed): the coordinator at 840k tokens after 1,222 turns, re-reading 574M; a fresh one starts at about 83k.

Rejected
: Relying on Claude Code's automatic compaction (it keeps the session and whatever its summary chose, written nowhere another session reads; none of today's sessions had compacted even at 926k). A new skill or practice beside keep-the-start-light (the same nature - what an agent holds - extended in its place, as the author asked). Renewing on a fixed timer (an idle session costs nothing until it resumes; the cold cache at resumption is what costs). A hand-over in a notes folder outside the base (not read by a fresh session; the role's record is).

About
: housekeeping

Research
: long-lived-roles-renewed


<a id="2026-11-17-roles-as-agent-cards"></a>
### 2026-11-17-roles-as-agent-cards

Date
: 2026-11-17

Brief
: A role is a card in ideal-agent's agents/; a brief names it (Role: NAME); the first prompt brings the card and only its practices

Decision
: Seven generic roles - coordinator, lane-coordinator, orchestrator, keeper, research-lead, builder, patrol - each a Claude Code agent card in ideal-agent's agents/: frontmatter model, effort, skills; a body of purpose, owns, never, loads, hands over, reports to; a Practices line. A project's brief names its role under its title (Role: keeper (ideal-agent), Also practices: 42 for a domain's own) and keeps only the domain; the prompt that starts a session begins with that line. A UserPromptSubmit hook (ideal-agent role) gives the card and only those practices at the first prompt, every practice when none is named, and remembers it for a resume or compaction; the SessionStart no longer prints the practices. claude --agent ideal-agent:ROLE starts a session as the role too. What replaces what: the card replaces a brief's generic part and the whole practice list; the role skills stay the methods the cards load; briefs stay the domain.

Why
: The author's task of 2026-11-17: a session gets a role and loads only what it needs. Claude Code's native card is the shape others already read (Gas Town primes a role at start; RACI and Team Topologies give owns and reports to); start_session cannot pass --agent, so the role is read from the prompt. Measured: start-weight on docs' main falls 1.4-3.6 KB per role with the Role line alone; the session start from 8.6 KB to 0.5 KB plus a 3.5-5.7 KB role.

Rejected
: A role table in tad with ideal-agent start --role (a parallel layer beside the agent cards Claude Code already loads, and the start cannot see the prompt); role-filtered practices by their for field (it says agents or people, not roles); new role skills such as coordinate-a-lane (would add to the skill descriptions every session reads, and repeat keep-a-shared-resource); agent teams (experimental, skills not applied, the lead not handed over); generated .claude/agents per project for connectors and hooks (a second copy to keep in sync; connectors stay off by default already); renaming the researcher subagent (in use; the session role is research-lead, Anthropic's word for the one holding a research).

About
: organising-agents

Research
: agent-roles


<a id="2026-11-17-a-neutral-start"></a>
### 2026-11-17-a-neutral-start

Date
: 2026-11-17

Brief
: ideal-agent owns a neutral start, scripts/agent-env: token, PATH, AGENT_NAME signing, branch and land - sourced before every Bash command; nothing of ocoeco

Decision
: scripts/agent-env (sh, sourced) gives GH_TOKEN from the lab-agent token, ~/.local/bin and ~/.cargo/bin on PATH, AGENT_NAME as the commits' author and committer (given; else the brief's Name: line, kept by the role hook; else the role; else OCOECO_BY; else agent), LAND_RELEASE=0, OCOECO_BY set to the same name for places still on ocoeco, and branch NAME (fetch, a new branch from origin/main, refused on uncommitted work, nothing cleaned). The SessionStart hook names it in CLAUDE_ENV_FILE, which Claude Code evaluates before every Bash command, so no brief or skill says . oco-work; a job outside Claude Code sources it from the clone. land stays lab-agent's command, reached on PATH.

Why
: The author (relayed by the coordinator, 2026-11-17): oco-work is used only for its environment, landit and fresh; its ocoeco helpers and the OCOECO_BY name are leftovers he does not want; a small neutral start owned by ideal-agent, keeping places on ocoeco working until they move. Claude Code's hooks docs: CLAUDE_ENV_FILE is given to SessionStart and evaluated before each Bash command; the session id reaches Bash as CLAUDE_CODE_SESSION_ID, so the start reads the session's role state.

Rejected
: Keeping . oco-work in every brief (it carries ocoeco and must be repeated in every shell, since an export does not outlive one Bash call); a copy of oco-work without ocoeco installed into ~/.local/bin by the hook (a second copy to keep, written outside the plugin); fresh's reset and clean (it loses files written before it - the hand-over warned of it); landit (its checks are the place's own CI, which land waits for; a commit and land --no-manual suffice); setting AGENT_NAME from the UserPromptSubmit hook's environment (that hook gets no CLAUDE_ENV_FILE); moving land into ideal-agent now (it is lab-agent's and used by everyone; left as a follow-up).

About
: organising-agents

Research
: agent-roles


<a id="2026-11-17-practices-without-oco-tools"></a>
### 2026-11-17-practices-without-oco-tools

Date
: 2026-11-17

Brief
: The practices keep OCO's ideas in tad and ikb terms; those that existed only for ocoeco's tools retire, their reasons kept in the row

Decision
: Sixteen practices are reworded without ocoeco's tools, their idea and reason kept: 02 (the owning project's backlog), 03 (the role's practices and how-it-stands at the start), 04 (lab-agent inbox and session messages), 05 (the board read off tad q next and about), 06 (work on the lab, in a session there or a lab job - not only through oco-agent), 16, 20 (the weakest link read from the data; hand-work counted on the backlog), 26 (refining recorded in the owning data), 29 (a named query, not a lens), 30 (--about names where work was made), 31 (look the id up with tad q), 33 (a query is seen, not tested), 34 (the author's turns in the place that keeps his words), 37 (ikb practice-shown-in), 38 (ideal-agent's start and skills are the shared words), 39 (what followed read off tad q recent and the landed pull requests). 40 (the window) and 41 (a lens changed in place) retire: a new field retired keeps when and why in the row, the start and the practices query skip it. The role cards take up 03, 05, 29, 31, 34, 37, 38 and 39 where they fit.

Why
: The author, 2026-11-17 (relayed by the coordinator): everything related to oco tools (not oco as a concept) became too bloated and here we are developing ways to detach from that and make better autonomous, independent tools. Keep the OCO concept - an open commons, knowledge kept as data, everything recorded, looked at before acting; retire what exists only for ocoeco's lenses, window, glimpses, focus, fits, fulldome and oco-agent jobs.

Rejected
: Deleting 40 and 41 (their reasons - why the inside was wanted - would be lost: Chesterton's fence); rewriting the why of each (the why is what happened; a note that it was reworded is added instead); retiring 05, 29, 30, 31, 39 with their tools (their ideas - read off, not typed; never an id from memory - hold in tad); retiring 06 (the lab as the one place where state lives still holds; only oco-agent as the sole way goes); renumbering (a practice is called by its number everywhere).

About
: practices

Research
: agent-roles


<a id="2026-11-17-start-health-folds-into-housekeeping"></a>
### 2026-11-17-start-health-folds-into-housekeeping

Date
: 2026-11-17

Brief
: No agents-healthkeeper role: read-weight measures what each role was given and never used, the patrol runs it per role, each owner trims - cards, briefs, the author's settings

Decision
: Start health folds into housekeeping. read-weight prints 'given, not used' (skills, agents, deferred tools and connectors listed and never used; the first prompt's role and practices). The patrol runs start-weight and read-weight on each role's latest session and files, naming the role, what is over budget or never used. Trimming stays with the owner: ideal-agent's owner for the role cards and what the plugin lists (its 11 skill descriptions cut from 4,080 to 2,287 B now); a project's owner for its briefs; the author for his settings (the skills and connectors every session lists - proposed, not changed). keep-the-start-light and the patrol card say so by reference.

Why
: The author, 2026-11-17: an agents-healthkeeper that looks at each role's bring-up and perfects the cards; research first, design only if research says so. Measured: ~18 KB of skills listed and unused by every role. Others: no analogue keeps a standing role - Gas Town's patrols watch liveness, SRE measures by rule and owners fix, friction logs are the newcomer's. Context engineering: smallest high-signal set.

Rejected
: A standing agents-healthkeeper role (it would add a card to every session's listing and a start of its own to do what a script and the patrol already do; it would trim what others own); a subagent the patrol spawns (the same read-weight run, with a start of ~80k tokens); per-role skill hiding through the role card (Claude Code has none for app-started sessions; the skills field only preloads); changing the author's skill settings here (his, like connectors: proposed); moving the role cards out of agents/ to save their 1.1 KB listing (kept for claude --agent until a measure shows no use).

About
: housekeeping

Research
: start-health


<a id="2026-11-17-role-health-is-the-patrols"></a>
### 2026-11-17-role-health-is-the-patrols

Date
: 2026-11-17

Brief
: One shape, no new role: role health - at start (given, not used) and at work (struggled with) - is read-weight per role, run by the patrol, sent to the top coordinator as a short list

Decision
: agents-healthkeeper and role-work-simplification are one method - reading a role's transcripts - and become one duty of the patrol, not one or two roles. read-weight prints both sections; the patrol runs it on each role's sessions since its last round and, where a cluster needs reading, gives those transcripts to a read-only researcher subagent; it sends the top coordinator a short list, each item with its evidence, its owner and a proposed fix; the author and the owners decide. What ideal-agent owns from today's list is fixed now: the guard names jq, awk, sed or tad for what Python was reached for; change-a-device says how to wait without sleep; the lane-coordinator card starts sessions on its own turn.

Why
: The author, 2026-11-17: a role that finds where agents waste time and tokens, weighed with agents-healthkeeper, one shape if they share a method. Measured: 301 of 5,375 calls failed and 56 writes by hand went past named records on one day; ikb-cli's one-off reading of 31 transcripts led to ikb. Others: detection is a script, clustering recurs now and then, owners fix (Anthropic, Microsoft, Langfuse, SRE, paper cuts); no source keeps a standing role.

Rejected
: Two roles, healthkeeper and work-simplification (one method under two names, two cards in every listing); one standing role-health session (holds ~80k tokens to run a script; no analogue keeps one); /insights per role (per user and machine, no split by role); PostToolUseFailure hooks as the measure (they miss schema and permission failures, which the transcript holds); the patrol fixing what it finds (fixes are the owners').

About
: housekeeping

Research
: work-struggles


<a id="2026-11-17-lab-agent-retires-by-parts"></a>
### 2026-11-17-lab-agent-retires-by-parts

Date
: 2026-11-17

Brief
: lab-agent retires by parts (token, timers, jobs, board/notify, inbox, root-exec, daemon); oco-agent is not its successor; notify and root-exec become shell

Decision
: lab-agent retires part by part, in this order, and oco-agent does not become its successor. Every part has an owner today that is not lab-agent, except two things nothing else gives: a phone push from an unattended unit (notify) and passwordless root for devlab (root-exec); those two move to a few lines of shell each, not to a program.
1 token: the token file moves to a neutral path (~/.config/ideal-agent/token, mode 600), the old path a symlink until land, agent-env, tad/idealkb-update-pins and oco-agent read the new one; cost ~1 h, lost nothing.
2 timers: oco-ask-to-observe (about 44 GitHub requests per 15 min), oco-say-what-is-new, oco-agent-shadow stop with ocoeco's legacy; cost minutes; lost: ocoeco's lenses of the lab (declared dead).
3 jobs: a long build that must outlive a session is `systemd-run --user --unit=NAME COMMAND` (journal is its log, a unit name is claimed once, `systemctl --user status/stop` is standing/stop); walleye-builder's six jobs today are the only use; lab-agent run, oco-agent run and the lab-agent-jobs polling every 5 s retire after one walleye build is proven this way; cost ~2 h; lost: submission from a sandbox that cannot reach the lab (no such driver since 2026-11-15), the replay measure of the 2026-11-11 stall (kept as a concept), and the two inhibit-idle units (the lab sleeps unless a session asks for keep-awake - the author decides).
4 board and notify: devlab watch pushes its alert with `curl` to the ntfy topic from a mode-600 file (notify, 3 lines) and files the standing alert as a backlog row; the board's 40 stale items go to their projects' backlogs or are closed; cost ~3 h; lost: the 5-minute board push on the phone.
5 inbox/guide: the plugin's session start stops running `lab-agent inbox`; practice 04 names the app's session messages; guide is `scripts/ideal-agent practices`. Needs the author's word first: does he still write to the lab from the ntfy app (older traffic NOT KNOWN; empty over the last 12 h)? cost ~1 h.
6 root-exec: devlab and the setup scripts call a root-owned wrapper in lab-machine (`lab-root`, exec argv) granted by one sudoers line - the same power as today, renamed - or, as the author may prefer, a narrower grant per command (fastboot, ufw, nix, pacman) which ends ad hoc root for sessions; the grant is the author's and root's to write, never mine; cost ~3 h plus the author's sudo.
7 self-update, then the daemon and its units, the sudoers line and the package go; cost minutes once 1-6 are done.
Check: `scripts/lab-agent-free` (shows 34 live uses now, must reach 0).
Resolving 2026-11-12-oco-agent ("oco-agent replaces lab-agent, tied to ocoeco by design"): it was decided when ocoeco was the system; 2026-11-17-nothing-of-ocoeco and the author's direction of the same day remove its premise, so it is superseded, not reinterpreted: oco-agent's ideas (the journal as the only truth, a job claimed once, leases, replay as a measure) stay as concepts in its own repository; its program is not extended, and its half-built switch steps 2, 3 and 5 are dropped. A row in that repository's own decisions says so when its owner lands part 3.

Why
: Measured 2026-11-17: no job through lab-agent since 2026-11-12 (1165 ever, 2 probes since); oco-agent's traffic was ocoeco speaking and walleye-builder's six builds today; live uses left are the token file, root-exec, board/notify for devlab watch, and the inbox call in the plugin's session start. Sessions on the lab, the plugin, ikb and land already do the rest. The author, 2026-11-17: tools of oco became too bloated, make better autonomous independent tools.

Rejected
: Keep lab-agent as is (a polling daemon, two inhibit units and 44 requests per 15 min for no job); finish oco-agent as the successor (its own premise, ocoeco, is retired; a second runner beside systemd); one big removal now (root-exec and the token are live: devlab flash and every land would break); rewrite lab-agent smaller in Rust (a new program for what systemd-run, curl and a sudoers line do); a Python or Claude-scheduled-task runner (no new Python; sessions end).

About
: organising-agents

Research
: lab-agent-what-it-is-2026-11-17


<a id="2026-11-17-a-harness-is-a-subject"></a>
### 2026-11-17-a-harness-is-a-subject

Date
: 2026-11-17

Brief
: The method stays agnostic; each harness we run is a subject whose how-to is dated, sourced research, superseded when it moves; nothing is kept for a harness we do not run

Decision
: Practices, role cards' bodies and skills speak of the method only, and skills keep to the open SKILL.md fields (name, description). Each harness the agents run is a subject of ideal-agent's base (claude-code today; records/subject.sql adds one); what the method uses of it is a research row about that subject - dated, with its sources and the version checked - and one summary on top; when the harness moves, a new row supersedes the old, which leaves the subject's answer and stays findable. A skill points to the harness's subject instead of naming its features. A role card's frontmatter (model, effort, skills) is the harness's reading of the card, its body the method. Only what a skill, role or script uses is kept; a harness we do not run, or a model's ranking, is not tracked. Moved now: the waiting, connector, transcript and session-start specifics out of change-a-device, keep-the-start-light and lab-session-start into claude-code-how-we-use-it.

Why
: The author, 2026-11-17: ideal-agent stays agent agnostic, so Claude or GPT or Qwen or whatever comes are just specifics on how to do it for the model; a small research on how ideal-agent's base is organised, so that latest records supersede old info or show they are old, point to where it was taken, and we do not housekeep records on the ever-changing LLM industry. Others: open formats for the method, a thin layer per harness, dated reviews.

Rejected
: A new table for harness notes (research with date, sources and supersedes already does it); a last-reviewed field and a staleness script now (the row's date and the subject's summary-due show age; added if a second harness comes); ruler or rulesync as a generator (Node, ~20 harnesses we do not run); our own generator to AGENTS.md and .agents/skills now (only one harness runs; when a second does, the skills are already portable); tracking models and their rankings (practice 35 says to check what the models are when choosing, not to keep a list).

About
: practices

Research
: harness-specifics-where


<a id="2026-11-17-decisions-go-to-the-lane"></a>
### 2026-11-17-decisions-go-to-the-lane

Date
: 2026-11-17

Brief
: A keeper's open question goes to its lane coordinator, who decides what can be undone (research first if needed), records it, tells the keeper, sends two lines up; only named classes reach the author

Decision
: The lane coordinator is the one decider for its lane. A keeper that cannot decide leaves the resource known-working, files the question in the lane's base, sends it to its lane coordinator and takes the next queue item. The lane coordinator decides a two-way door once the records show the way back; where they do not, one round of a read-only researcher subagent on a lighter model (a second only for what the first left open; a long question is a research-lead session on its own turn); it records research and decision before anyone acts, tells the keeper with the id, sends the top coordinator two lines with the id. Through the top coordinator to the author go only: his hands or witness; writes that cannot be undone or risk the resource's recovery; money; outward actions; permissions, security and agents' settings. The top coordinator does not re-decide a lane's decision unless the author does. Written into keep-a-shared-resource and the keeper, lane-coordinator and coordinator cards.

Why
: The author, 2026-11-17: decisions like walleye keeper-1's should not pop up and block work, but go to the lane coordinator, who, if he does not know, spawns research, records findings and decision as in our ways, sends a small summary to the top coordinator and tells the asking role; a change to roles after research. Others decide at the lowest level holding the information and escalate early (Bezos, RAPID, SRE, Gas Town); humans keep irreversible, outward, money and security (auto mode, LangGraph).

Rejected
: Keepers asking the author directly (the lane stalled three times in an afternoon); the top coordinator deciding lane questions (it lacks the lane's records and holds the author's conversation); a research-lead session by default (refused on a message's turn, and long for a flag); treating every device write as the author's (most are two-way doors once the way back is shown); unbounded research (endless searching, Anthropic); acting on a spoken answer before the record (the next session cannot see it).

About
: organising-agents

Research
: decision-routing


<a id="2026-11-17-a-lane-starts-its-own"></a>
### 2026-11-17-a-lane-starts-its-own

Date
: 2026-11-17

Brief
: A lane starts its own sessions through launchers - on-demand tasks the author sets up once - run on any turn, its work written into the base first; subagents stay for short questions

Decision
: Each lane has launchers: one on-demand stored task per role it starts (keeper, research lead, builder), created once by the author so it keeps his permission mode, with a fixed prompt - the role's head, the brief's path, where its work is read (the queue's top, the lane's open question) and the writes it may make. The lane coordinator writes the work into the base and runs the launcher, on any turn; a launcher runs once at a time, so one keeper per lane holds by itself. Short questions and read-only looks stay subagents within the turn. The role hook reads a role past a scheduled run's wrapper. Written into keep-a-shared-resource ('Starting the lane's sessions') and the lane-coordinator card; the harness's how-to into claude-code-how-we-use-it.

Why
: The author, 2026-11-17: research and do something about these pauses, so they do not occur in areas he is not competent in and can be done with proper research instead. Measured: seven cards, 4-40 minutes each, all start refusals on a message's turn. Probed: run_scheduled_task starts a session on such a turn.

Rejected
: A standing keeper per lane fed by messages (it grows without end, and renewing it with clear_session asks the author each time); the keeper starting its successor (its turns are messages' turns too, and a stranded keeper starts none); a cron waker as the starter (a scheduled run's own start_session is refused the same way; it stays a nudge); a headless run under systemd-run (not logged in on the lab; not seen, steered or archived); launchers created by a session (no permission mode saved, so runs stop to ask); a new launcher per question (prompts vary; one fixed prompt reading its work from the base keeps the board read off the work).

About
: organising-agents

Research
: lane-starts


<a id="2026-11-17-reading-is-not-acting"></a>
### 2026-11-17-reading-is-not-acting

Date
: 2026-11-17

Brief
: The author's bounds name acting on the world in his name, not reading it: a checked official download is the lane's; a mirror, a host binary, terms or money are not

Decision
: keep-a-shared-resource's bounds now say 'acting on the world in his name' - sending a message or mail, posting, publishing, a call, a pull request or patch to someone else's project, an account, terms accepted, anything bought or paid - instead of 'anything outward'; and a fourth point says what is the lane's asking no one: everything technical not on that list. A public file from a project's own release site, its checksum or signature checked against what the site publishes, kept in the work's own folder with its source and checksum recorded, used without being run on the lab host (a device may boot it from memory), needs no one's word. A file without a published checksum or signature, from a mirror, or a program to run on the host is the lane coordinator's decision, research first if needed. The coordinator card says the same.

Why
: The author, 2026-11-17: no need to ask his permission for downloads; roles should prevent this for the future; work should depend on him in such decisions as little as possible - it is a technical question, and roles' expertise handles it. Measured: two download asks in two minutes, from 'anything outward' in decision 2026-11-17-decisions-go-to-the-lane. Others gate the use of bytes, not reading them (auto mode, Copilot firewall, SLSA).

Rejected
: A list of allowed sites (it ages, and a project's own release site is already the test); every download through the lane coordinator (a checked official file needs no judgment); dropping the checksum check (a file from a hijacked link would be booted); counting licence acceptance as technical (it binds the author: his).

About
: organising-agents

Research
: reading-is-not-acting


<a id="2026-11-17-the-guard-refuses-tad-sql-writes"></a>
### 2026-11-17-the-guard-refuses-tad-sql-writes

Date
: 2026-11-17

Brief
: The guard refuses tad sql that writes and names ikb set and ikb remove; record-the-work says so; a one-time migration says TAD_SQL_WRITE_OK=1

Decision
: ideal-agent's PreToolUse guard refuses a Bash command whose tad sql holds an INSERT, UPDATE, DELETE, ALTER, DROP, CREATE, REPLACE or TRUNCATE statement, wherever it runs (sh -c included), and answers with ikb set and ikb remove (ikb 0.5.1, ideal-knowledge-base decision 2026-11-17-ikb-set-and-remove); reads pass; TAD_SQL_WRITE_OK=1 in the command lets a one-time migration through, recorded with it. record-the-work names ikb set and ikb remove for a row no record covers.

Why
: 56 tad sql writes by hand in 13 sessions on 2026-11-17 (research work-struggles), past the named records; ikb now covers them with a checked set and remove; the ikb session proposed the guard (its backlog tad-sql-guard).

Rejected
: A skill line alone (the writes happened with record-the-work already saying named records); refusing every tad sql (reads are how agents look); no override (a schema change needs a one-time fill, as docs #260 did).

About
: hooks

Research
: work-struggles


<a id="2026-11-17-research-on-own-initiative"></a>
### 2026-11-17-research-on-own-initiative

Date
: 2026-11-17

Brief
: Coordinators research on their own when a method is missing, bounded; what is general goes to ideal-agent as an upstream item its owner decides; every card carries practice 22

Decision
: look-around-first gains 'When a method is missing': a coordinator (top, lane, orchestration) starts research itself on a sign - work no record or skill covers, a question asked twice, a struggle cluster - bounded: the commons first, then one researcher-subagent round, a research-lead launcher only for a long question; one research per sign, recorded, two lines up. A finding about how agents work or how any device is brought up flows back to its owner: an upstream item naming grenudi/ideal-agent in the domain's base and a message to ideal-agent's owner, who looks around, decides, lands and reads back; no domain changes a general practice, skill or card. Every card carries practice 22; the coordinator, lane-coordinator and orchestrator cards point to the section; lab-session-start says the brief and the author's words are a starting point. The linux-phone briefs and ideal-agent as docs' upstream go through orchestration.

Why
: The author, 2026-11-17: a coordinator should decide to start research on its own and adjust ideal-agent from the results - not take his word for it, but research, look around and decide. The walleye lane lacked the general bring-up method nobody had asked for. Others: the lead decides on more research (Anthropic); findings become owned items in the owner's system (SRE postmortems); the rules themselves are revised (double loop).

Rejected
: Research only on a keeper's ask (the missing method was nobody's question); a domain session editing ideal-agent directly (two writers collided on 2026-11-17; the owner keeps one home and one judgment); unbounded initiative (a research per thought; one per sign, the commons first); a new role for it (the coordinators see the signs; a role adds a card to every listing).

About
: organising-agents

Research
: research-on-own-initiative


<a id="2026-11-17-a-run-end-wakes-the-lane"></a>
### 2026-11-17-a-run-end-wakes-the-lane

Date
: 2026-11-17

Brief
: A lane coordinator subscribes to its launchers' completion at its start and re-runs on the wake; a launched session's last act is two lines to it

Decision
: keep-a-shared-resource ('Starting the lane's sessions') and the lane-coordinator card: at the lane's start and after its renewal, the lane coordinator subscribes itself to each launcher's completion and re-runs on the wake; the keeper card: its last act, after the hand-over and the lease released, is two lines to its lane coordinator - a backstop where a subscription was lost (one subscriber per task, the newest replacing).

Why
: Surya's lane sat idle from 18:16 on 2026-11-17 until the author asked why: a launched run is not its coordinator's child, so its end sent no note. Both lane coordinators subscribed (surya 2, walleye 3 launchers) and the app accepted every one on a message's turn; the first wake is still to be seen.

Rejected
: Polling the runs (a turn spent per look); a cron nudge alone (up to an hour idle); the keeper's last message alone (a keeper that ends abruptly sends none); the subscription alone (a renewed coordinator or another subscriber replaces it).

About
: organising-agents

Research
: lane-starts


<a id="2026-11-17-a-device-from-nothing"></a>
### 2026-11-17-a-device-from-nothing

Date
: 2026-11-17

Brief
: bring-up-a-part gains 'A device from nothing': a way back, a feedback channel, a known-good boot, then mainline; and the one-part-at-a-time swap from an accepted stock image

Decision
: Taken from linux-phone's upstream item, changed to speak of any device: the order a way back, a feedback channel, a known-good boot (the vendor kernel, or the accepted stock image itself, with our initramfs, read-only), then mainline from the nearest sibling; and when stock is accepted and ours is not, swap one part of ours into the accepted image at a time. The walleye specifics stay in docs.

Why
: Its research (14 sources) and the walleye lane's afternoon: mainline images accepted and silent taught nothing; one swap into the stock image found the difference. Every sibling port had a channel or a known-good first.

Rejected
: The vendor kernel as the only known-good (no MSM8998 sibling had one; the stock image serves); phone words in the general skill (UART stays an example among channels); leaving it in docs (it holds for every device the commons brings up).

About
: skills

Research
: device-from-nothing


<a id="2026-11-17-a-domain-layer-names-its-base"></a>
### 2026-11-17-a-domain-layer-names-its-base

Date
: 2026-11-17

Brief
: A domain's layer stays where its knowledge is - docs' agent folder, lanes in their device repos - one brief per role it uses, deltas only, checked by overlay-check

Decision
: No separate repository: the domain layer is the agent folder of the domain's commons base (linux-phone-oco/docs, ideal-agent-linux-phone-oco/), mirroring ideal-agent's roles - one brief per role card it uses, named for it, beginning with the Role, Name and Also lines - and holding only what the domain adds: its devices, tools, places, queries, order of work. Anything general is named (the card, the skill and its section, the practice's number), never said again. A lane's brief (a device's coordinator, its keeper's device part) moves into that device repository's agent folder with its rows (move-device-rows), from a skeleton device-template ships. The folder's README names the ideal-agent version it was last checked against; scripts/overlay-check (6-word runs, 15%) is run by the patrol and by whoever changes a brief; a general finding goes back as an upstream item to ideal-agent (docs' upstream, as #56 did).

Why
: The author, 2026-11-17: the domain version keeps ideal-agent's structure, references it for general behaviour and adds only specifics, never copying. Measured: half the folder restates ideal-agent and two briefs now contradict it - a copy goes stale. Others pin a base and hold deltas (plugin dependencies, Helm, Kustomize, Debian); nobody checks restating, so the check is ours.

Rejected
: A separate ideal-agent-linux-phone repository with its own base (a third place to keep in step; the domain's knowledge is docs' and the devices'); a linux-phone Claude plugin depending on ideal-agent (later, if the domain grows skills of its own - today briefs are read by path, and a plugin adds a listing to every session); copying ideal-agent's tree into the domain (it is what went stale); waiting for the device move before trimming (the contradictions act now).

About
: organising-agents

Research
: domain-layer


<a id="2026-11-17-a-lane-retries-a-closing-run"></a>
### 2026-11-17-a-lane-retries-a-closing-run

Date
: 2026-11-17

Brief
: When a launcher refuses because its run is still closing, the lane coordinator waits a bounded minute or two itself and runs again, at most three times, then tells the top coordinator

Decision
: keep-a-shared-resource ('A run's end wakes the lane') and the lane-coordinator card: neither the keeper's last message nor the subscription is trusted alone; on a refusal for a run in progress, a bounded wait the coordinator's own harness wakes it from, then run again, at most three tries, then two lines to the top coordinator. How, in Claude Code: claude-code-how-we-use-it.

Why
: The night of 2026-11-17: the walleye keeper's last message came while its run was still closing; the re-run was refused; the completion wake never came though the run shows succeeded; the lane sat idle about 15 minutes until the top coordinator nudged it, and surya's lane waited the same way.

Rejected
: Polling the runs every few minutes (turns spent on nothing); trusting the subscription (seen to miss); the keeper ending its own run before messaging (its last message is its run's last act; the app closes the run after it); a longer cron nudge (up to an hour idle).

About
: organising-agents

Research
: lane-starts


<a id="2026-11-17-a-programmer-consulted-like-a-researcher"></a>
### 2026-11-17-a-programmer-consulted-like-a-researcher

Date
: 2026-11-17

Brief
: A programmer subagent, consulted like the researcher, writes or reviews code by the canon; a short canon skill preloads into it and the builder; the canon stays one source, named by id

Decision
: agents/programmer.md: a subagent any role calls (subagent_type ideal-agent:programmer) to write a change to the canon or to review another's branch in a fresh context, citing canon ids; it never changes a shared resource or lands unasked. skills/write-code-by-the-canon: the canon's core in about 2.4 KB - what the checks enforce, what every change meets, and how to look any principle up by id in software-engineering-canon - preloaded into the programmer and the builder; the builder has its branch reviewed by the programmer before landing; the keeper and orchestration send code to it. The canon is not copied: software-engineering-canon for code, ideal-project-playbook for running a project with an agent.

Why
: The author, 2026-11-17: a dedicated programmer using the canon scattered across his orgs, so the code is top notch without teaching every agent, used by coordinators and orchestration like the researchers. Measured: three overlapping canons that ideal-agent never names; three slips today despite practice 43. Others: a writer with a short core and a separate fresh reviewer (Claude Code subagents, Google, ChatDev).

Rejected
: A standing programmer session per lane (it holds context for nothing between changes, and a message's turn cannot start it; a subagent returns within the caller's turn); the canon in every card (every agent would carry it); only guards (the checkable rules are already CI's - the slips were judgment and follow-through); copying the canon into ideal-agent (three sources already overlap; one more makes four); one agent both writing and reviewing its own change (shared blind spots).

About
: organising-agents

Research
: programmer-role


<a id="2026-11-17-a-stored-start-is-a-head-and-a-brief"></a>
### 2026-11-17-a-stored-start-is-a-head-and-a-brief

Date
: 2026-11-17

Brief
: Every stored start - patrol or launcher - is the role head, a Brief: line and 'Make the writes your brief names'; the hook prints card, practices and brief

Decision
: A stored task's prompt holds only Role, Name, Also practices, Brief: PATH and the line 'Make the writes your brief names.'; the role hook reads the Brief line from the head and prints the brief after the card and the role's practices (and again on a resume), or says it could not be read. Scheduled and on-demand starts are one structure. The domain brief, in its agent folder, holds only what the domain adds and passes overlay-check. The patrol card adds watching the lanes (a queue with work and no run, a missed wake, a stale wait) and the host (read-only, as its brief names) and never restarts, takes a lease, edits a task or brief, or notifies outside the author's bounds. Written into orchestrate-agents ('A stored start is a head and a brief').

Why
: The author, 2026-11-18: research the patrol role, add it to general ideal-agent, propagate it to the domain version by reference, so the patrol is spawned with domain specifics, in sync with the roles. Measured: 17 KB of restated stored prompts; the patrol ran a stale copy.

Rejected
: Restating the domain in each stored prompt (what went stale); a separate structure for scheduled roles (a patrol is a role like any, only its start is timed); the agent reading the brief by path on its own (a step skipped is a brief unread - the hook prints it); a brief per stored task when two share it (a lane's two research launchers can share one brief).

About
: organising-agents

Research
: stored-starts


<a id="2026-11-18-a-lesson-goes-where-the-role-reads"></a>
### 2026-11-18-a-lesson-goes-where-the-role-reads

Date
: 2026-11-18

Brief
: A lesson about how a role must act goes into its brief (domain) or, via an upstream item, its card or skill (general), in the same change as the log entry

Decision
: record-the-work says: a lesson about how a role must act goes where that role reads at its start - its brief when it is the domain's, an upstream item to ideal-agent for its card or skill when it holds for any domain - in the same change as the session-log entry. change-a-device adds the general lesson: never the device's own fallback (its watchdog, its boot counting) disabled on an unattended try.

Why
: The coordinator's sign, 2026-11-18: a surya keeper defused the phone's watchdog on an unattended try and the phone hung until the author's hands, though docs #272 had logged the lesson - only in a session log, which a launched run never reads.

Rejected
: A line in each card (record-the-work is where every role records, so one line reaches all); leaving lessons in logs (a run reads its card and brief, not logs); a guard on devlab commands here (the device's tool is its owner's; the skill names the rule for every device).

About
: practices


<a id="2026-11-18-after-a-fix-the-class-question"></a>
### 2026-11-18-after-a-fix-the-class-question

Date
: 2026-11-18

Brief
: After a fix that met a trigger, its role writes three lines - the class, where else, the root; the lane coordinator files them and researches only an unknown root, once per class

Decision
: look-around-first gains 'After a fix - the class question'. Triggers: unplanned hands or witness, a resource left not known-working or a fallback that did not catch it, a copy drifted from its source, the same sign twice, a part fixed in one place that others share. In the same change as the fix: the class, where else (looked up: also here, not here, not known yet), the root (a tool, a check, a source of truth, upstream). The keeper sends them to its lane coordinator, which files where-else and root items for their owners and researches only an unknown root, one research per class (a new instance joins the open one); spanning lanes, orchestration; any domain, upstream to ideal-agent. The patrol files the question where a fix met a trigger and no one asked it. The keeper, lane-coordinator, orchestrator and patrol cards point to it; a test keeps them so.

Why
: The author, 2026-11-18: roles should suggest such researches themselves instead of him. Three of his asks were the same missing step. Others: postmortems on triggers, not every incident (SRE); stop at the first abnormality and fix the root (jidoka); one review per recurring class; the exposed team does not waive its own review (the patrol checks).

Rejected
: A review after every fix (a flood; most fixes are the class already known); a standing postmortem role (the fixer knows the incident, the coordinator the lane, the patrol the whole); research for every class (filing where-else and root items is enough when the root is known); five whys verbatim (three questions fit one log entry).

About
: organising-agents

Research
: after-a-fix


<a id="2026-11-18-job-route-retires-next"></a>
### 2026-11-18-job-route-retires-next

Date
: 2026-11-18

Brief
: The job route (lab-agent and oco-agent daemons) retires next, by systemd-run --user; no more built on it; root-exec stays until the author picks the grant

Decision
: Amends the order of 2026-11-17-lab-agent-retires-by-parts: step 3 (jobs) goes first. Long jobs are 'systemd-run --user --unit=NAME COMMAND' (lingering user, journal as log, systemctl status/stop); walleye-builder's builds move to it; then lab-agent.service and oco-agent.service stop. Proof: scripts/lab-agent-route-free passes. Nothing more is added to the route: the 401 reread (0.1.54) stays, no board state, no new ntfy plumbing. The other parts wait together on one list of five words from the author (oco lenses, keep-awake in builds, ntfy and the board, inbox through ntfy, the root grant), put to him once. Root: option A first (a root-owned wrapper in lab-machine, one sudoers line, same power as today, no lab-agent), option B (a grant per fixed command) later, one command at a time - the author's decision, sudoers untouched here. linux-phone-oco's live dependence is the root prefix constant in devlab and lpoco-host (5 code lines); the briefs' 'lab-agent guide' and 'lab-agent runs' are reworded; records stay as history.

Why
: Measured 2026-11-18: the only job-route user is walleye-builder; a transient unit started from a session on the lab ran, logged and outlives it (Linger=yes); the route cost 15 h of silent 401s; GitHub runners, buildbot and LAVA exist because their controller is remote, here a session is on the machine; the other five parts each wait on an author word, so the one that needs a single word (keep-awake) goes first.

Rejected
: Keeping the route and hardening it (board state, ntfy on every failure, token rotation hooks): builds on a daemon for a driver that no longer exists. Retiring everything at once: five parts wait on the author. Narrow per-command root grants first: more lines for the author to keep before the first proof. A new Rust job runner: a unit already does it.

About
: organising-agents

Research
: 2026-11-18-lab-agent-still-involved

Amends
: 2026-11-17-lab-agent-retires-by-parts

Scope
: walleye-builder, lab-agent, oco-agent, lab-machine, devlab and lpoco-host root prefix, briefs of ideal-agent-linux-phone-oco

Tracked by
: lab-agent-3-jobs-by-systemd-run


<a id="2026-11-18-instructions-name-intents"></a>
### 2026-11-18-instructions-name-intents

Date
: 2026-11-18

Brief
: Instructions name intents; retired routes are data (routes table); route-check fails where one is still named, and the role hook warns at the start when a brief names one

Decision
: A routes table holds each retired route with what does its work now (lab-agent, oco-agent, oco-work, ocoeco, landit, OCOECO_BY), recorded with ikb route-retired. scripts/route-check flags a card, skill, brief, stored prompt, item text or memory line that still names one (a line saying it is retired or forbidding it does not count); a test runs it on ideal-agent's cards and skills. The role hook appends 'Retired routes your brief still names' with each replacement when it prints a brief. record-the-work: an item or decision names what to achieve, not the route. The patrol card runs route-check over the domain's chain each round. It is the text side of lab-agent-route-free (#69), which checks the host. Fixed now: record-the-work, practices 17 and 22.

Why
: The author, 2026-11-18: new agents should get an up-to-date chain from ideal-agent to the domain, without hardcoded instructions like walleye keepers running commands through lab-agent when Claude Code does it. Measured: retired names at every layer; walleye lost two tries. Others: deprecation lists as data with a failing check (pluto, conftest, semgrep), intent-level runbooks, checks at read time.

Rejected
: A list of allowed tools (it ages faster and blocks the domain's own); deleting every mention (a line that forbids a route is useful); checking only at write time (stored prompts and items go stale after they are written - the hook checks at read); a new role for it (the patrol measures the start; the test guards ideal-agent itself).

About
: organising-agents

Research
: instructions-drift


<a id="2026-11-18-a-run-signs-as-role-and-run"></a>
### 2026-11-18-a-run-signs-as-role-and-run

Date
: 2026-11-18

Brief
: A run signs as its role name and run id (surya-keeper.3f9a2c) with the owner's plus-tagged mailbox; AGENTS.md names the owner by role; who-lands counts by role

Decision
: agent-env: AGENT_NAME is the role name - the brief's Name: line, <place>-<role>, else the role - and six hex characters of the session's id; the author email is the owner's (git's user.email) plus-tagged with that name, so mail reaches the owner and a squash merge keeps the name as Co-authored-by; no Signed-off-by from an agent; OCOECO_BY no longer set. An AGENTS.md names its owner by role name (ideal-agent: ideal-agent-builder). scripts/who-lands REPO counts landings by role from those trailers against that owner; the patrol card runs it. land needs no Landed-by trailer: GitHub's squash already keeps the run's name.

Why
: The author, 2026-11-18: a precise naming convention for roles, propagated, with a short unique id per run so names never collide, signing git work with that name and the owner's email - and the owner in AGENTS.md as a role that survives its session. Measured: the name already survives squash in a trailer; names lacked a run id; the owner was a session.

Rejected
: A Landed-by trailer from land (the squash already keeps the run's name); a rotating counter (needs shared state); the owner's exact email (GitHub may fold it into the account and drop the name); a name[bot] email (links to no account); the run id in the owner line (it changes with every session); Signed-off-by from the agent (only a person certifies, per the kernel).

About
: organising-agents

Research
: run-names


<a id="2026-11-18-the-share-check-and-revoke-verb"></a>
### 2026-11-18-the-share-check-and-revoke-verb

Date
: 2026-11-18

Brief
: lpoco-host's share check is part of check and of prepare now's end; revoke now is its own verb that re-runs the check; the share unit starts on demand through polkit, not udev

Decision
: The lpoco-host share check runs in check and at the end of prepare now; revoke now is a verb of its own that removes the standing grant and re-runs the check. The share unit (lpoco-share@IFACE--UPLINK) is started on demand by the lab user through a polkit rule - not by udev as research 2026-11-18-lpoco-root-from-one-roof section 3.1 said - because the share is wanted only while a phone is provisioned.

Why
: From lab-agent-token-path, 2026-11-18, after the author's word 'no standing root' and his revoke at ~14:49. Look-around: kubeadm preflight, terraform plan/apply and nixos-rebuild test/switch - none has a retirement verb gated on a check, so the verb is ours, with the check run again after it.

Rejected
: A udev-started share (it would run whenever the device appears, not only while provisioning); revoking without re-checking (a revoke that leaves a grant behind is unseen).

About
: organising-agents

Amends
: 2026-11-18-job-route-retires-next

Scope
: lpoco-host, lab-machine, the lab's root


<a id="2026-11-18-a-tool-asks-only-on-a-change"></a>
### 2026-11-18-a-tool-asks-only-on-a-change

Date
: 2026-11-18

Brief
: Change something small: one line in write-code-by-the-canon - a tool converges, knows what it did and asks a person only on a change; a canon principle proposed to its owner; no check

Decision
: write-code-by-the-canon's core gains: a person's attention is spent only where it must be - a tool converges (run again with nothing changed, it changes nothing and asks nothing), knows what it did (a record or hash of what it installed), and asks for a password, hands or a decision only when something actually changed and only for what is the person's. The programmer and the builder load it; the programmer's review applies it. It belongs in software-engineering-canon as a principle with an id - proposed to the author, who keeps the canon; when it has one, the skill's line names the id instead of the words. No check: it is a judgment of design, not a pattern a script can find.

Why
: The author, 2026-11-18, only for consideration: the mindset would help in tools, but how to bring it so it stays, without cruft or drift. Looked around: it is in neither canon nor any skill, which is why lpoco-host's plan asked his password every prepare; others carry it as idempotency and convergence (Ansible, Nix, Puppet) and the rule of silence.

Rejected
: Nothing (the case shows the gap is real and costs the author's attention); a new practice for every agent (it is a rule for tools, read by those who write them); a check or guard (no pattern finds an unneeded question); a new role (the programmer already reviews by the canon).

About
: practices

Research
: attention-spent-only-where-it-must


<a id="2026-11-18-sessions-write-in-their-own-worktree"></a>
### 2026-11-18-sessions-write-in-their-own-worktree

Date
: 2026-11-18

Brief
: The guard refuses git that writes in a shared clone's main checkout; branch NAME makes a worktree of your own; clones-check lets the patrol count clones off main

Decision
: Three small parts: (1) refuse - the guard refuses commit, add, reset, checkout, switch, clean, rebase, stash, cherry-pick, revert, am, restore, and a merge or pull that is not --ff-only, in the main checkout of a clone under ~/Projects (a linked worktree passes); it follows cd and -C; SHARED_CLONE_OK=1 lets a deliberate one through. (2) make it easy - agent-env's branch NAME makes a worktree from origin/main under ~/.local/share/agent-worktrees/REPO/NAME and moves you there. (3) measure - scripts/clones-check lists each commons clone (one with an AGENTS.md) off main, holding uncommitted changes or behind; the patrol runs it and tells the owner. land-a-change says the same. The guard's push refusal no longer names oco-work.

Why
: The coordinator, 2026-11-18: seen four times today, the cause stays though land now refuses a revert. Measured: 9 of 13 commons clones off main. Others: a clean checkout per job (CI), a worktree per branch (git).

Rejected
: The patrol alone (it measures after the damage); branch alone (an agent that forgets it still writes in the clone); refusing every git command in a shared clone (status, fetch, log and a fast-forward pull keep it current); a separate clone per session (a worktree shares the objects and is git's own way); keeping shared clones at main by a timer (it fights a session that holds one).

About
: organising-agents

Research
: shared-clones


<a id="2026-11-18-fork-first-workarounds-named"></a>
### 2026-11-18-fork-first-workarounds-named

Date
: 2026-11-18

Brief
: An upstream fault is fixed in our fork and sent upstream; a workaround stands only until then, narrow, marked WORKAROUND(ITEM-ID), and goes when the item lands

Decision
: look-around-first's class question, at the root: where the root is an upstream's fault, the fix goes into our fork of that upstream and is sent as an upstream item - not a workaround in our tools; a workaround only until the fork's fix can be had, narrow, naming its item in place as WORKAROUND(ITEM-ID): what it stands in for. scripts/workarounds lists every marker with its item's state from a base's upstream_items and fails where the item has landed, been applied upstream, or is not known; the patrol runs it. Proposed to ideal-knowledge-base (the ikb session, which owns upstreaming): a field on upstream_items naming where an item is worked around, and the fork's commit-subject tags (UPSTREAM, FROMLIST, ours) in its patch life.

Why
: The author, 2026-11-18, for consideration: tools should not make workarounds and hacks but fork upstream where it hinders us, devise proper solutions and ship them upstream, hand in hand with ikb's upstreaming. Measured: three workarounds today with no tie to an item. Others: upstream first; each carried patch tied to its item (DEP-3); a TODO that fails when its issue closes (todocheck).

Rejected
: No workarounds at all (a phone must keep working while the upstream fix is weeks away); a workaround table of our own (upstream_items already holds the item; one field links it); a new role (the class question already asks for the root; the patrol measures).

About
: practices

Research
: fork-or-workaround


<a id="2026-11-18-our-fork-ships-the-fix"></a>
### 2026-11-18-our-fork-ships-the-fix

Date
: 2026-11-18

Brief
: We build and ship our fork while upstream decides: a workaround stands only until our fork carries the fix and the device runs it; scripts/workarounds is due once carried

Decision
: As 2026-11-18-fork-first-workarounds-named, with this change: a workaround stands only for the hours until our fork carries the fix (upstream_items.carried_in set; tad q carried tags it OURS, FROMLIST, FROMGIT or UPSTREAM) - not until upstream accepts it - and goes once the device runs that build. Where we already run a fork of the upstream (sxmo-utils, the kernel) carrying is cheaper than a workaround: the lab branch is never rebased, a daily fetch-and-test-merge job keeps it current (docs #509), and git-rhizoid's fork step makes a new one. A workaround is cheaper only where we run no fork and starting one costs more than it (a vendor blob, closed firmware). scripts/workarounds is due once the item is carried, landed, accepted or applied upstream, or is not known. The marker in place is the one record of a workaround (ikb: no worked-around field). lpoco-health awake's wake lock is not a workaround: a wake lock is the kernel's designed way to hold off suspend, so there is no upstream fault to name.

Why
: The author, 2026-11-18: what about building and shipping our fork and using it while we wait for upstream instead of workarounds - too much hassle keeping up with upstream? Looked: the keep-up is already a job (daily test-merge, an unrebased lab branch), and sxmo's lab apk is built from our fork's lab branch; four items are carried in our forks now (sxmo-autosuspend-backoff and two more on sxmo-utils, pmic-wdt-wake-in-suspend on the kernel).

Rejected
: Waiting for upstream before a workaround goes (weeks with a hack in our tools while our own fork could ship the fix); a fork of every upstream (a vendor blob or firmware costs more to fork than a narrow workaround); a worked-around field on upstream_items (the marker in place is the one record - ikb, idealkb 0.20.0).

About
: practices

Research
: fork-or-workaround

Supersedes
: 2026-11-18-fork-first-workarounds-named


<a id="2026-11-18-instructions-say-where-not-what"></a>
### 2026-11-18-instructions-say-where-not-what

Date
: 2026-11-18

Brief
: Instructions say where a thing is known and what to do if it cannot be reached; ask-a-knowledge-base points to the base's own table; overlay-check --against measures restating

Decision
: Small: ask-a-knowledge-base no longer copies idealkb's lookup table - it names the base's own AGENTS.md section, laid there by idealkb and current; lab-session-start says the cards, skills and briefs give where a thing is known (a query, a canon id, a record), and where a pointer cannot be followed the thing is not known yet: say so, keep to the card's rules, tell the place's owner, never fill it in from memory. overlay-check gains --against FILE to measure a text against the bases it points to; the patrol runs it over ideal-agent's skills and cards and the domain's briefs. What stays inline: the bootstrap, the safety rules (the guard enforces them even when a lookup fails) and start weight.

Why
: The author, 2026-11-18, for consideration: tell agents where to get knowledge and what to do if they cannot, rather than hardcoding it, so instructions do not drift from the bases. Measured: the verbatim copies are few and known (one table); write-code-by-the-canon already names ids. Others: one source referenced, never copied (DITA conref), reference apart from how-to (Diátaxis), just-in-time context (Anthropic).

Rejected
: Rewriting every skill as pointers (most already name skills, queries and ids; the copies are few); transclusion at start (the hook would print the bases' text and the start grows - pointers keep it light); removing safety lines in favour of a lookup (a rule must hold when the lookup fails); a check in CI (the bases are other repositories; the patrol has them).

About
: practices

Research
: where-not-what


<a id="2026-11-18-a-witnessed-go-on-the-item"></a>
### 2026-11-18-a-witnessed-go-on-the-item

Date
: 2026-11-18

Brief
: A witnessed step reaches a launched keeper as a "Witnessed go:" line on its item - the person's words, the time, what he was told, a window

Decision
: When the person says go for a step he must witness, the lane coordinator writes one line into the item's note before running the launcher: Witnessed go: "<words>" at HH:MM, until HH:MM; told: <what to expect and check>. The keeper takes only that step, only while the window is open, and reports what was seen at once. No line or a past window: it does the rest of the item and leaves the step. A go never carries to another item, and only the coordinator that heard it writes it.

Why
: On surya (2026-11-18) a launched keeper declined a bite the author had said Go to: a launched run hears no message, so practice 11 (say what to expect, wait for go) could not be met. The item is what a launched keeper reads; a go recorded there with words, time and expiry keeps both halves of practice 11 - he was told, he said go - and keeps the launchers.

Rejected
: Witnessed steps only for a directly briefed keeper: brings back the manual start the launchers retired, and a second way to start a keeper. A schema field on the item: a note line suffices and is read the same way; a field adds a record change for one line. A go that lasts until revoked or carries across items: the person witnesses one step at one moment; an open-ended go is no longer witnessed.

About
: keeper

Scope
: keeper, lane-coordinator


<a id="2026-11-18-workarounds-reads-sites-items-and-way-out"></a>
### 2026-11-18-workarounds-reads-sites-items-and-way-out

Date
: 2026-11-18

Brief
: scripts/workarounds reads sites only, knows backlog items as well as upstream items, and gives each workaround its way out

Decision
: scripts/workarounds skips lines under data/, docs/ and research/ of each path and the placeholder item-id; looks an item up in upstream_items, then in backlog; prints per site "ITEM - state; way out: patch upstream | patch carried in FORK | our work (backlog ITEM)" or "due: retire" (upstream has it, the backlog item is done, or the item is in neither table - then also "file its item"). Ends 1 when one is due.

Why
: linux-phone-oco decision 2026-11-18-workarounds-read-as-one (docs #542): a rule and a script read the same way. Its failing test research/workarounds/2026-11-18/workarounds-read.sh failed 7 checks on origin/main: records and the AGENTS.md example listed as sites, a backlog item read as not known, no way out named. Checks B-D now pass; A waits on the lanes marking their rules.

Rejected
: A separate reader for lane rules: one marker, one reader. Excluding data/ and docs/ by grep --exclude-dir: it also skips a PATH named docs (the docs clone itself). Treating an unknown item as merely not known: a marker with no item has no way out, so it is due.

About
: hooks

Amends
: 2026-11-18-fork-first-workarounds-named

Scope
: patrol, keepers, lane-coordinators


<a id="2026-11-18-a-witnessed-go-is-data"></a>
### 2026-11-18-a-witnessed-go-is-data

Date
: 2026-11-18

Brief
: A witnessed go is idealkb data: an item --witness person, opened by ikb backlog-go with a window; tad q ready offers it only while open

Decision
: keep-a-shared-resource ("A witnessed step") and the keeper and lane-coordinator cards point at idealkb 0.21.0: the item is marked --witness person; the lane coordinator that heard the go opens it with ikb backlog-go --until, and writes what the person was told in the note; tad q ready offers the item only while the go is open. The how stays in the base's AGENTS.md; ideal-agent says where, not what.

Why
: idealkb v0.21.0 (#93) made the go data, asked through the Top Coordinator: the window is read by the one picking query instead of a keeper parsing a note line, so the keeper needs no rule of its own to refuse an expired go.

Rejected
: Keeping the "Witnessed go:" note line beside the field: two ways to say one go. Restating backlog-go's options in the skill: they would go stale when idealkb changes them; the base's AGENTS.md row is the pointer.

About
: keeper

Supersedes
: 2026-11-18-a-witnessed-go-on-the-item

Scope
: keeper, lane-coordinator


<a id="2026-11-19-a-held-no-is-a-gate"></a>
### 2026-11-19-a-held-no-is-a-gate

Date
: 2026-11-19

Brief
: An author's held no on a risky device action becomes a check the artefact must pass, in build, CI and the keeper's recipe - not only a record

Decision
: change-a-device gains "A held no is a gate": a hold from the author on a risky action is turned into a check on the artefact (its device tree, config, command line) run in its build and CI and by the keeper before it boots or flashes; the check is removed when the hold is lifted. The class question gains a trigger: an action the author held back happened anyway.

Why
: walleye, lab PR 330: the author said wait on probing the Pixel 2 storage; it was recorded as a decision in prose, an enable for one parked image landed in the shared dts, and four or more unattended boots probed the card. No check tested the artefact against the hold, and keepers boot by try items, not by what the image enables. Walleye's words: "a decision held in prose, not in a check".

Rejected
: A new skill or practice: one bullet in the skill the keeper already loads suffices. Putting it in keep-a-shared-resource: it is about changing a device, which change-a-device carries for every keeper. A generic guard in ideal-agent's program: what to check is device-specific (a dts node, a cmdline); the lane writes the check, the skill says that it must exist.

About
: keeper

Scope
: keeper, builder, lane-coordinator


<a id="2026-11-19-python-tools-run-not-written"></a>
### 2026-11-19-python-tools-run-not-written

Date
: 2026-11-19

Brief
: Our own Python stays refused; a required third-party Python tool (dtschema) is installed in its own ~/.local environment and run by name

Decision
: Practice 21 and the guard: writing Python, or making our tools depend on it, stays refused. Installing a third-party tool a step requires is let through when it is by name and isolated: pipx install|upgrade|uninstall|reinstall|inject|list|ensurepath with package names; python -m venv into ~/.local; such a venv's bin/pip install|uninstall|list|show with package names. Refused still: python and pip otherwise, pipx run, paths, -r, -e. The tool then runs by its own name (make dt_binding_check, dt-doc-validate), which the guard never saw as Python.

Why
: The author, 2026-11-19, relayed by the Top Coordinator: "its ok to run python if its required, i just dont want our work to depend on it". The kernel's dt_binding_check and dtbs_check need dtschema, a Python tool, before any device-tree patch is mailed.

Rejected
: Lifting the guard on python and pip: lets our own scripts back in. A one-off override variable (PYTHON_OK=1): any script could carry it, so the rule would hold only by memory. pip install --user into the system Python: not isolated, and Arch refuses it (PEP 668). A system package via pacman: needs root, and dtschema must follow the kernel's version.

About
: hooks

Amends
: 2026-11-17-hooks-in-the-plugin

Scope
: all roles; the guard


<a id="2026-11-19-rust-for-scripts-shell-only-glue"></a>
### 2026-11-19-rust-for-scripts-shell-only-glue

Date
: 2026-11-19

Brief
: Rust stays the language for our logic and scripts; shell is only one-off glue; Mojo not now (re-check 2027); no second scripting language

Decision
: Practice 21 is tightened: shell only for one-off glue (a few commands in order, no parsing, no loops over data, no functions); anything with logic is Rust - rust-script for one file, a Rust tool for what repeats. No second language is adopted. Existing shell past glue moves to Rust as each owner touches it (backlog shell-past-glue-into-rust here; each lane its own), not in one rewrite. The canon does not change: it holds principles, and a language choice is our practice.

Why
: The author's remark (2026-11-19) and research languages-for-scripts: Rust scores highest on reliability and on static aarch64-musl phone binaries, warm script start 4 ms; its IDE is one step below Roslyn, closing as cargo scripts stabilise.

Rejected
: Mojo: 1.1 and 1.2 broke code, no static binaries, cross-compile stops at objects, part of it non-OSI - against "never depends on what is not open and stable". C#/F# beside Rust: the best IDE (Visual Studio is the benchmark), but a second toolchain, a 7 s cold start, and a musl-arm64 cross that needs a sysroot; worth it only if IDE outweighs one toolchain, and with Rust at IDE 4 it does not. Go: easiest cross, but errors are easy to drop and no inline deps; a second language for little gain. Deno, Kotlin: no musl phone target. Rewriting all shell now: ~10,500 lines; moving it as touched follows practice 20.

About
: practices

Research
: languages-for-scripts

Scope
: all roles; every repository


<a id="2026-11-19-existing-shell-stays"></a>
### 2026-11-19-existing-shell-stays

Date
: 2026-11-19

Brief
: Existing shell is left as it is unless a real need comes; practice 21 binds new work - a new script with logic starts in Rust

Decision
: The move of existing shell into Rust is dropped: backlog shell-past-glue-into-rust closes, and no lane is asked to open one. Practice 21 binds new work: a new script with logic starts in Rust. Existing shell is changed in shell, and rewritten only when a real need comes (it breaks, or grows past glue in the change at hand).

Why
: The author, 2026-11-19, relayed by the Top Coordinator: "i dont think its necessary, too much work.. if we dont rely on it much i say we leave them as is for now".

Rejected
: Moving shell as each owner touches it: still work he judged not needed for scripts we do not rely on much. Leaving practice 21 unworded on existing shell: a session reading "anything with logic is Rust" could rewrite a working script.

About
: practices

Amends
: 2026-11-19-rust-for-scripts-shell-only-glue

Scope
: all roles; every repository


<a id="2026-11-19-attended-one-command-away"></a>
### 2026-11-19-attended-one-command-away

Date
: 2026-11-19

Brief
: A person is asked to attend only when the step is one prepared, tested command away; the go is for that run; a failure holds the run, never a live fix

Decision
: Practice 11 is tightened. Each role carries its own part: the coordinator calls the author only on a lane's "ready, one command away"; the lane coordinator has the program built and tested without him, opens the go on the item naming the program, and launches the keeper before he is called; the builder writes a program whose entry reads like the procedure; the keeper runs only the prepared command and holds on failure. keep-a-shared-resource "An attended step" holds the whole; change-a-device, bring-up-a-part and write-code-by-the-canon point to it. ideal-agent's own main.rs now reads as its procedure (plumbing moved to cli.rs; every output byte-identical).

Why
: The author's two rules of 2026-11-19 (practice 11 quotes them) and research attended-steps: rehearse before asking, one action to start, an approval bound to one run, holds instead of improvising.

Rejected
: A run id in every go, as GitHub and Jenkins bind theirs: the go on an item that names its program already binds it to that program; whether a per-run id is needed is for the shared runner (docs lpoco-attended) to show. Keeping practice 11 as a heads-up only: it let a person wait while a procedure was written. Writing the attended runner here: it is device work, the lanes' and lpoco's (surya-lab #388/#390, google-walleye-lab #411, docs #634); ideal-agent holds the general rule.

About
: keeper

Research
: attended-steps

Amends
: 2026-11-18-a-witnessed-go-is-data

Scope
: coordinator, lane-coordinator, keeper, builder


<a id="2026-11-19-small-steps-compose"></a>
### 2026-11-19-small-steps-compose

Date
: 2026-11-19

Brief
: Test and bring-up procedures are chains of small steps with device values as data; a step proven on one device is lifted into the shared tool when a second needs it

Decision
: bring-up-a-part gains "Small steps that compose": one job per step, a chain not a script, device values in the device data over family defaults, the board's own path one marked unit, a step lifted into the shared tool on the second device that needs it as is (third copy if the copies differ), a shared step growing a device's flags copied back out. keep-a-shared-resource "An attended step", write-code-by-the-canon and the builder card point to it. Where the shared steps live is the project's: linux-phone-oco names lpoco's step library (docs lpoco-attended, bringup-step-runner).

Why
: The author, 2026-11-19, relayed by the Top Coordinator: "is test procedures are small so that they can be later on chained together and extracted into general tools that will work for any device ? do we have that reflected somewhere in our structures ?" - it was only in pieces (practice 20, bring-up-a-part, 2026-11-19-attended-one-command-away). Research steps-that-compose.

Rejected
: A new practice: practice 20 already counts hand-work into tools; the how belongs in the bring-up method that every builder and keeper of a device loads. Sharing every step from the start: Metz - the wrong abstraction costs more than a copy, and one device does not show which values vary. Writing the step library here: device work, lpoco's (orchestration's lpoco-attended).

About
: keeper

Research
: steps-that-compose

Scope
: builder, keeper, lane-coordinator


<a id="2026-11-19-large-outputs-on-disk"></a>
### 2026-11-19-large-outputs-on-disk

Date
: 2026-11-19

Brief
: Large outputs go on disk under AGENT_BUILD (~/.cache/agent-build/RUN), with TMPDIR there; /tmp is a RAM tmpfs for small scratch files only

Decision
: agent-env exports AGENT_BUILD=~/.cache/agent-build/RUN and TMPDIR=AGENT_BUILD/tmp, so kernel builds, images, package trees, cargo install builds and mktemp land on disk. A cargo target stays in its worktree (on disk, made by branch); CARGO_TARGET_DIR is left alone.

Why
: The lab machine's /tmp is a 16 GB RAM tmpfs that session scratchpads share; it reached 98% on 2026-11-19 from old builders' cargo targets and kernel and image copies. The author freed disk (500+ GB). The Top Coordinator asked that it hold without anyone remembering it.

Rejected
: A global CARGO_TARGET_DIR: packaging scripts in tad-engine, lab-agent, snapall and lab-tools read ./target/release and would break. A line in briefs only: it holds only while remembered.

Scope
: every agent shell (agent-env)


<a id="2026-11-19-roles-act-on-origin-main"></a>
### 2026-11-19-roles-act-on-origin-main

Date
: 2026-11-19

Brief
: A role acts on origin/main: the start writes its brief from main to a session file and prints a pointer; the guard refuses reads in a shared clone behind origin/main

Decision
: 1. The role start writes the brief, read from its repository's origin/main, whole to the session's file under ~/.local/state/ideal-agent/sessions, headed by its path and main's commit, and prints a pointer and its first paragraph, so the start stays under the app's 10,000-character hook-output cap. 2. The guard refuses, in a shared clone's main checkout whose HEAD is behind its local origin/main (no fetch), any command but git, branch and those that only look, a path there named in a command, and Read, Grep and Glob of its paths - naming a worktree of one's own, git show origin/main:PATH and git pull --ff-only; SHARED_CLONE_OK=1 lets a deliberate one through.

Why
: linux-phone-oco measured it (linux-phone-oco/docs research stale-clones-where-roles-read): the start's output, 10.6 KB for a builder, was over the cap in 203 of 333 starts, so only a 2 KB preview arrived and 200 of 333 read the brief from the stale disk copy; reads in shared clones 41 and 64 behind led to a missed row and a redone item. Others keep workers off a stale view by reading the source (CI checkouts, GitOps) and refusing when it does not match (If-Match): its decision 2026-11-19-roles-read-origin-main-not-shared-clones.

Rejected
: Shortening card and practices to fit the brief inline: briefs reach 10 KB on their own. Printing the brief whole and hoping: the cap is the app's. Fetching in the guard: a network call on every read; the clone's origin/main is as new as the last worktree add. A timer keeping clones on main (lab-tools host-clones-fresh): misses clones on a branch or detached, lands as a convenience only. Refusing only tad: the brief read is a Read, not tad.

About
: hooks

Scope
: every role session; ideal-agent guard and start; linux-phone-oco's briefs

Tracked by
: guard-refuses-stale-clone-reads


<a id="2026-11-23-structure-homes-held-by-ideal-agent"></a>
### 2026-11-23-structure-homes-held-by-ideal-agent

Date
: 2026-11-23

Brief
: ideal-agent holds the structure decisions at tool time and in CI: worktrees in one home, no loose files under ~/Projects, the README Map read by layout-check

Decision
: Built from linux-phone-oco/docs' structure decisions of 2026-11-23: the guard refuses git worktree add outside the worktree home and a file written under ~/Projects outside a clone or a place whose README says what it is; branch ROLE/WHAT and branch --read make worktrees there; ideal-agent layout-check reads the README's ## Map as the layout and refuses a tracked top-level folder with no README or no Map line; the steward role card. Two refinements of ours: a place outside git explains itself by a README.md at its top (the build areas the decision keeps under ~/Projects), and a folder whose every file is read as something else (a plugin's agents/) carries its meaning in its Map line, (no README: WHY).

Why
: The Steward's review (reflections of every role, a look-around) found worktrees in three homes, 138 left behind, loose logs beside the clones and no map; the decisions name ideal-agent's guard and a CI check as their holders. A README in agents/ would load as a stray agent (Claude Code docs: each .md under agents/ defines one). Refusing every write outside git under ~/Projects would have stopped the keepers' builds in walleye-build and surya-audio, which the decision keeps.

Rejected
: A list of allowed build areas in the guard: a second copy of what the places can say themselves. Exempting the build areas by name: the next one needs a release. A README in agents/: loads as an agent. Moving agents/ elsewhere via plugin.json's agents list: a list to keep in step with the cards. Reading HEAD in layout-check: a new folder counts only after its commit; the index serves both.

About
: hooks

Scope
: every agent session (guard, branch); every repository that runs layout-check in CI; the steward role

Tracked by
: layout-check


<a id="2026-11-23-rhizoid-named-where-a-project-adopts-it"></a>
### 2026-11-23-rhizoid-named-where-a-project-adopts-it

Date
: 2026-11-23

Brief
: ideal-agent's skills name git-rhizoid where a git flow it covers occurs, used where a project's README or brief names its graph or lists; nothing of it in the start

Decision
: git-rhizoid is a general git tool (status, assemble, bump, follow, cuttings, send-back), so the points where its flows occur in any project are named in ideal-agent's general skills: land-a-change says a flow a project gave to rhizoid runs through it and never by hand beside it (a test tree from topic branches by assemble, ended with --done; a pin bump by bump, its rhizoid/bump branch landed with land; a dependency to patch as a cutting; status for where each edge stands), and that elsewhere branch and land are the whole flow; bring-up-a-part says a fix is a topic branch and the tested tree is assembled from a list where the device's kernel is assembled from topics, and an upstream series is drafted by send-back, which never signs or sends. Each line is conditional on the project having adopted it. What stays in project briefs and READMEs: which graph file, list files and tag shapes, which repositories, the wrapper that adds record checks (linux-phone-oco's lpoco-bringup kernel assemble), whether int tags are pushed, the image build. Nothing in the start (scripts/agent-env), the guard or the plugin's install: rhizoid's worktrees already live in the worktree home (REPO/rhizoid/), assemble locks the ones it keeps and prune skips locked worktrees, so the two fit without code. Revisit when the author has judged rhizoid on walleye: a flow that proves itself in two projects may become the default named without the condition.

Why
: Practice 38: what every session does is ideal-agent's start and skills, and rhizoid is now generic git, not kernel-bound (Top Coordinator, 2026-11-23). Practice 13: build on the tool that exists rather than hand flows beside it; docs decision 2026-11-23-structure-git-flows-run-on-rhizoid already moved linux-phone-oco's git flows onto it and keeps worktree home, branch names, land and prune with ideal-agent. Practice 45: two skill lines, read only when the flow is in hand. The author has not judged rhizoid's quality for walleye ('we will see how it naturally develops'), so the skills name it where a project chose it rather than make it every project's default.

Rejected
: A rhizoid section in the start or a wrapper in agent-env (every session would carry a tool most do not use; practice 45). Making rhizoid every repository's default flow now (the author has not judged it; a project that never chose it would get a second flow beside branch/land). Leaving it to project briefs only (each brief would retell the same generic flow, and the generic skills would keep describing hand merges and hand-cut series; practice 38). Having rhizoid make its worktrees through branch (it already uses the same home, and prune reads locks; a coupling with no gain).

About
: skills

Scope
: skills: land-a-change, bring-up-a-part; roles: builder, keeper; projects that adopt git-rhizoid

Tracked by
: rhizoid-named-in-skills


<a id="2026-11-23-rhizoid-plan-then-now-pins-only-by-bump"></a>
### 2026-11-23-rhizoid-plan-then-now-pins-only-by-bump

Date
: 2026-11-23

Brief
: land-a-change adds rhizoid's plan-then-now for outward verbs, the author's go on a module's first outward step, and that a graph-named pin moves only by bump

Decision
: Where a project has adopted git-rhizoid, land-a-change also says: a verb that changes anything outside the machine prints its plan (outward=yes|no per step) and acts only with now, so read the plan, then run it with now; the first outward step for a module (a fork, a push, a merge from upstream, a cut tag) waits on the author's go; a pin the graph names moves only by rhizoid bump, never by hand; a cutting is followed with update. It points to linux-phone-oco's page of each lane's git jobs (ideal-agent-linux-phone-oco/rhizoid.md) as that project's specifics, as bring-up-a-part names lpoco's step library.

Why
: The rhizoid coordinator's handover page (docs #776, rhizoid v0.3.2): every outward verb plans and acts only with now (practice 8); docs decision 2026-11-23-pins-stay-with-their-readers, accepted by the author on 2026-11-23 on condition it brings no drift or busy work, makes bump the only mover of a pin; the author's go is needed for each module's first outward step. These hold for any project using rhizoid, so they belong with the general line (practice 38).

Rejected
: Copying the page's lane-by-lane command table into the skill (it is linux-phone-oco's and would go stale in two places; practice 45). Leaving the skill as 0.3.66 had it (a session would run bump or add without now and read the plan as done, or edit a pin by hand).

About
: skills

Amends
: 2026-11-23-rhizoid-named-where-a-project-adopts-it

Tracked by
: rhizoid-named-in-skills


<a id="2026-11-23-messages-between-sessions-carry-work"></a>
### 2026-11-23-messages-between-sessions-carry-work

Date
: 2026-11-23

Brief
: Between sessions a message carries work - a result, question, refusal or blocker, one per finished piece; no ack-only replies; delivery and main are the receipt; the author always answered

Decision
: Practice 4 is refined: read what was said at every pause; between sessions write only when there is a result, a question, a refusal or a blocker, one message per finished piece rather than per step, and never a reply that only acknowledges. The receipt is the send's own delivery (delivered, or queued while the reader is busy) and the record on main; a request is answered by its result, and a proposal no one objects to stands (lazy consensus). A sender that must know whether it was read checks the delivery, list_events or main, and never asks for an ack. The author's words are always answered. When the app pauses a session's sends, the message goes as a file into the shared notes folder the session's start names (the group's side-session-notes folder), named for its reader, who reads it at its next pause; a note is a pointer, the record still goes on main. lab-session-start says the same in one line. orchestrate-agents tells whoever writes briefs: a brief asks for one report at the end, never acks or step reports. The cards change only where they said otherwise: the steward card now carries practice 04; builder and research-lead already report once, as their last act; coordinator, keeper, lane-coordinator, orchestrator and patrol carry practice 04 and get the change through it, with no card text. Nothing in the start beyond the practice it already prints, and nothing in the guard.

Why
: The author's go, 2026-11-23 ('yes, with a bit of reflection of what would be the best'). The app's brake is deliberate and has no setting, so the budget is ours to spend well: acks bought nothing the transport's delivery result and the record on main did not already give (research messages-between-sessions-carry-work). Apache's lazy consensus, TCP's piggybacked ACK and 'no hello' all put the acknowledgement in the next piece of substance. Practice 27: answered by refining the whole (what a message is), not a counter or a guard.

Rejected
: A guard that refuses ack-only sends (a countermeasure, practice 27; and SendMessage is not a tool the hook sees). A budget counter in the start that warns near 20 (a state to keep true, practice 28; the brake's number is the app's, not ours). Keeping 'got it' for messages from coordinators only (the brake counts every send, and a coordinator reads delivery like anyone). Moving all traffic to the notes folder (messages wake a session, notes do not; notes are the fallback only). Asking the author to type in each paused session (that is the stall itself).

About
: practices

Research
: messages-between-sessions-carry-work

Scope
: all roles; practice 04; skills lab-session-start, orchestrate-agents; card steward; projects' briefs (linux-phone-oco: the steward)


<a id="2026-11-23-a-stop-is-read-before-the-fix"></a>
### 2026-11-23-a-stop-is-read-before-the-fix

Date
: 2026-11-23

Brief
: A stop is read before its fix (should it exist, how the working system does it, what let it through); expectations sourced; runs discriminate; instruments proven first

Decision
: No new practice: the look moves to the moment it was missing. Practice 32 names a stopped run or failed check as a halt read before it is fixed, with three questions: should this hindrance exist at all; how does the working system do it, its source read (Android's kernel and documentation, upstream, others' ports) and the device's captured text, never memory; what in our flow let it through; the fix comes after and cites what was read. Practice 25 adds that what a check expects names its source and a measure counts only once proven on a known case. look-around-first gains 'At a stop - read before the fix', ahead of the class question, which is now asked at the stop rather than after. change-a-device: expectations name their source and fixtures are captured text, refused otherwise by the project's procedure tests; the instrument first; a run's go names its outcomes and what each proves, none for a run that cannot tell the causes apart; findings marked measured, sourced or inferred, an inferred one opening no go. keep-a-shared-resource and bring-up-a-part point to it. Cards: the lane coordinator gives a go only on those terms; the keeper never narrows a check after a stop before it is read; the builder writes checks from sources and tests a measuring path on a known case; the top coordinator asks for a stop's three answers and reasons about no cause the lane has not read. Enforcement where it can be mechanical is the project's: its procedure tests refuse a check with no named source, and a go without outcomes (linux-phone-oco: the steward, with walleye and lab-tools).

Why
: The author, 2026-11-23 (turn-2026-11-23-hindrance-is-a-sign-not-a-hurdle), and his go via the Top Coordinator. Practices 22, 26, 27 and 32 already said it, yet did not bite: they are read at a start, the stop meets a session mid-run with a fix in reach, and the one structured moment at a failure, the class question, came after the fix (research a-stop-read-before-the-fix: walleye stage 2 runs 1, 2, 3 and 5; stage 1 runs 3 and 4; run 7; the busybox reboot argument; the 2,138 branches). Preregistration, strong inference, calibrating on a known case, reading the source and blameless postmortems all put the look before the act; phone bring-up reads the vendor kernel and Android's documentation as the reference.

Rejected
: A new practice restating 22, 27 and 32 (they existed and did not bite; another sentence read at a start would not either; practice 45). A hook on failed commands (it cannot tell what a device run's failure means, and it is a countermeasure, practice 27). A full postmortem document for every stop (too heavy for a run that stops several times a day; the three answers in the stop's record carry its point). Marking measured, sourced or inferred as a new field in ideal-agent's schema (the records of runs are each project's; the project's tests can require it). Asking the author to review each fix (his hands for what the records can carry).

About
: practices

Research
: a-stop-read-before-the-fix

Scope
: practices 25 and 32; skills look-around-first, change-a-device, keep-a-shared-resource, bring-up-a-part; cards coordinator, lane-coordinator, keeper, builder; projects' procedure tests (linux-phone-oco: the steward, walleye, lab-tools)

Tracked by
: a-stop-read-before-the-fix


<a id="2026-11-30-b4-patatt-for-agents-never-send"></a>
### 2026-11-30-b4-patatt-for-agents-never-send

Date
: 2026-11-29

Brief
: Agents may run the distro-packaged b4 and patatt; the guard refuses every b4 that sends mail - b4 send, b4 ty -S, b4 pr -s - since sending is the author's

Decision
: b4 and patatt, as installed from the distribution's packages, are the first named exception to practice 21 for agents: b4 prep (and --check), trailers, am, shazam, diff, mbox, ty without sending, pr without sending, and patatt run. The guard refuses any b4 command that sends mail: the send subcommand whatever its options (--dry-run and -o included, as the author said never), ty with -S/--send-email, and pr with -s/--send-as-identity. Global options before the subcommand are read past (-c takes a value). python, pip and any other Python stay refused as before; git send-email stays the author's fallback, used by him.

Why
: The author in this session, 2026-11-30: 'yes, allow b4 and patatt for agents, never b4 send' (turn-2026-11-30-b4-patatt-for-agents-never-send), his own go on loosening the safety hook, as backlog guard-allows-b4-for-agents asked. Conditions met per linux-phone-oco/docs decision 2026-11-29-established-python-tools-b4-patatt: proven, a failure cannot stop our flows, not ours to develop. b4 ty -S and b4 pr -s send mail in his name just as b4 send does, and bring-up-a-part already says never send mail yourself.

Rejected
: Refusing only the literal 'b4 send' (ty -S and pr -s would send the same mail by another route). Letting b4 send --dry-run or -o through (the author said never b4 send; a dry run is one flag from a real one, and b4 prep --check covers checking). Allowing b4 by path pattern in the python rule (b4 was never refused by name; adding a rule there would be code for nothing).

About
: guard-allows-b4-for-agents

Scope
: the guard; agents that prepare series (upstreams, builders); the author sends

Tracked by
: guard-allows-b4-for-agents


<a id="2026-11-30-python-tools-by-the-authors-option"></a>
### 2026-11-30-python-tools-by-the-authors-option

Date
: 2026-11-30

Brief
: An established Python tool is neither installed nor rewritten on an agent's own: another stack first, else an option to the author; the guard installs only what he approved

Decision
: Practice 21 carries the author's refined rule: when a job is already done well by an established tool written in Python, an agent neither installs it nor writes a replacement on its own; it looks first for an equally proven tool in another stack (C, Rust, Go, Perl, shell, git's own) and uses it; if the Python tool is the only established one, it brings it to the author as an option - what it does, why nothing else fits, and the three conditions (proven; its failure cannot stop our flows, the fallback named; not ours to develop). He decides; an approved tool gets a narrow, named guard exception and is installed from the distribution or user-level in its own environment; our own code stays free of Python. The guard now matches the rule: pipx install/upgrade/reinstall/inject and a ~/.local venv's pip install let through only the approved names (APPROVED_PYTHON_TOOLS: dtschema, yamllint), version pins kept; uninstall and list stay free; b4 and patatt run from the distribution, b4 never sends. The refusal message says the rule. write-code-by-the-canon and the builder card say it in a line; README's hook row lists the exceptions. Approval-needed choices are never made silently: when an agent proposes or lands one (a Python tool, a guard exception), the author is told what and why through the Top Coordinator, before or as it lands; practice 21 says so.

Why
: The author, 2026-11-29, relayed by the Top Coordinator and recorded in backlog practice-21-bounded-for-established-tools; his own go on the guard, 2026-11-30 (turn-2026-11-30-b4-patatt-for-agents-never-send). Since 2026-11-19 the guard let pipx install any package by name, which the refined rule takes back to the author's choice; no tool environment exists on the lab machine yet (~/.local/share/venvs and pipx's venvs absent, 2026-11-30), so narrowing it breaks nothing in use. The author approved the list on 2026-11-30 (turn-2026-11-30-dtschema-yamllint-approved-tell-me-why): "i do. yes, its reasonable call, especially that its basically a gate keeper for upstreaming, so again good call, i just want to be informed of such choices with reasoning, so i could be informed too" - dtschema and yamllint were named from his 2026-11-19 words without telling him, which his turn asks never to repeat.

Rejected
: Keeping the guard's install-any-package-by-name (an agent would 'jump straight to a new python tool', what the author asked to stop). Refusing every install, dtschema included (the kernel's dt_binding_check needs it; the author approved running required tools on 2026-11-19). An approval list in a config file read at run time (one more place to keep true; the list is short and each entry is a recorded decision, so it lives beside the rule in the guard's code and changes by a landed change).

About
: practice-21-bounded-for-established-tools

Amends
: 2026-11-19-python-tools-run-not-written

Scope
: all roles; practice 21; the guard; write-code-by-the-canon; builder card

Tracked by
: practice-21-bounded-for-established-tools


<a id="2026-12-02-ask-the-model-raise-the-gap"></a>
### 2026-12-02-ask-the-model-raise-the-gap

Date
: 2026-12-02

Brief
: A kept test with logic is Rust and asks the model a tool has; a need awkward to meet with what we have is stopped and raised through the coordinator, never bent around; shell-logic measures it

Decision
: 1. Practice 21: a kept test or check is not a one-off - with logic it is Rust, whatever the folder's other files are; a relation a tool of ours models (osfact's parts, distribution, init adapter) is asked of that tool, its library or a command, never re-guessed from its files' text. 2. Practice 26: a need awkward to meet with what we have is a gap: the piece stops, the gap goes to the coordinator (to the tool's owner, across lanes to the Top Coordinator), the next piece is taken; the bent-around version is not landed. 3. 26 joins the builder, keeper, research-lead, programmer and lane-coordinator cards (27 the lane coordinator's too); builder, keeper, research-lead and programmer each say the route in a line; the lane coordinator files a raised gap the same turn as the owner's item and blocks the held piece on it. 4. look-around-first gains 'Ask the model' (where to look: lib.rs, the tool's commands, its README; for osfact the modules by name) and 'When what we have does not fit' (stop, send, take the next). research-a-feature's failing test is the project's code, and a missing query is its first backlog row. 5. ideal-agent shell-logic [--since REF]: the share of .sh files with logic, and a failing run on new ones, phone-side scripts counted apart by their line; the patrol runs it per lane each round.

Why
: The author, 2026-12-02: agents should not warp into solving the task anyway possible; they communicate it up to the coordinator. Research agents-route-around-the-model: practice 21 was read and lost to the folder's habit, a carve-out read into the decisions, a library nobody pointed to, and a missing route; walleye added 109 logic scripts in two weeks.

Rejected
: A guard refusing shell edits with logic: practice 27 answers a sign by refining the whole, and phone-side BusyBox readings are legitimate; the measure shows it instead. A new practice for raising gaps: 26 already says it; it was missing from the cards, not from the list (practice 45, a light start). Editing walleye's and docs' briefs and decisions here: lanes own them; rows go to linux-phone-oco/docs. Converting the scripts now: lane work, recorded as rows, Rust first where osfact's model applies.

About
: practices

Research
: agents-route-around-the-model

Scope
: every role's start (practices 21, 26); builder, keeper, research-lead, programmer, lane-coordinator, patrol cards; look-around-first, research-a-feature

Tracked by
: ask-the-model-raise-the-gap


<a id="2026-12-02-drift-round-is-a-patrol-round"></a>
### 2026-12-02-drift-round-is-a-patrol-round

Date
: 2026-12-02

Brief
: The daily drift round is a round of the patrol, not a new role: the day's landings counted per place against the ways, each drift read with its lines and sent to the Top and ideal-agent

Decision
: The patrol card gains 'The daily drift round': once a day, per place, counts of landings, new .sh with logic (shell-logic --since REF), new .py, landings by another role (who-lands), and changed instructions that copy a base or name a retired route (overlay-check, route-check); a count not zero is read by a read-only researcher against the tools' models and the decisions, naming the line and the practice or decision. Each drift goes to the top coordinator and ideal-agent's builder and on its owner's backlog; none sends nothing. Its stored task is proposed to the author, who approves schedules.

Why
: The author, 2026-12-02: a role 'for regular occurrence, like a scheduled check' that looks at the current instructions and checks the past 24 hours have not drifted from the ways, notifying the Top and ideal-agent roles. The patrol is already a scheduled read-only round that reports signs and changes nothing, and already carries the measures this needs (shell-logic since 0.3.75, who-lands, overlay-check, route-check); finding agents-route-around-the-model: nothing measured the drift, and ~200 shell tests and a re-derivation of osfact's model went unseen.

Rejected
: A new role: a second card for a scheduled read-only round would overlap the patrol's (practice 32: one nature, two names). Adding drift to the six-hourly health round: that round is heavy and stood disabled since 2026-11-19; a day is the author's period. A Rust 'drift' command now: the counts are existing tools plus two git commands, glue; one is built when the round shows the glue grows (practice 21). Judgement alone: the round reads only what a count flagged (practice 25). A guard refusing shell: rejected in 2026-12-02-ask-the-model-raise-the-gap.

About
: practices

Research
: agents-route-around-the-model

Scope
: patrol card; the Top Coordinator; ideal-agent's builder; linux-phone-oco lanes

Tracked by
: daily-drift-round


<a id="2026-12-02-ways-in-instructions-specifics-by-asking"></a>
### 2026-12-02-ways-in-instructions-specifics-by-asking

Date
: 2026-12-02

Brief
: Instructions hold the ways; a specific is asked - the tool's record, then the live agent that owns it, for a pointer - and only what they point to is read

Decision
: Practice 46. The start (lab-session-start, 'Ask for the specifics') gives the order: (1) the record - the base's queries and, for a tool, its record of what it models (things and relations) and how to ask it (library, command with structured output, query); (2) the live agent that owns the thing - its place's AGENTS.md Owner, its lane coordinator or keeper, found by name in the session list - one short, specific question between its steps, answered in a few lines or a pointer, which the asker reads on main; (3) only then reading, only what those point to; neither knowing is a gap raised (practice 26). look-around-first's 'Ask the model' starts from the record and the owner; the lane coordinator answers a specific; every card carries 46. A tool's record is a row of the project's base: for linux-phone-oco a docs table 'tools' (id, project, models, ask, owner, about) with its ikb record and a 'tools' query - docs' schema is orchestration's, so it is filed there (docs-tools-record), osfact's record first (after docs decision 2026-12-02-system-relations-are-osfact-s-typed-model), then each lane's tools. Measured by the patrol: each place's cargo packages against tad q tools, the share recorded by lane; whether starts ask before reading is not measured yet (read-weight shows what they read before acting).

Why
: The author, 2026-12-02, agreeing to the Top Coordinator's wording ('instructions hold our ways; the specifics are found by asking') and adding that an agent 'can ask current agents that may already read relevant state and can inform new agent with ease, or point to the specific current structures, so that a new agent doesnt have to read the whole thing and speculate'. The start already says the cards name where a thing is known, not the thing (lab-session-start), keep-the-start-light keeps the start small, ask-a-knowledge-base asks queries, 0.3.75 asks the tool - but no record says what a tool models and no step asks a live agent, so walleye's tests grepped osfact's TOML (finding agents-route-around-the-model).

Rejected
: A tools table laid by ideal-knowledge-base in every base now: one base needs it; lifted to idealkb when a second does. Writing the tools' specifics into the cards or briefs: the opposite of the way - specifics go stale where they are copied (practice 45). Adding the docs table here: docs' schema is orchestration's (its AGENTS.md). Asking a live agent first: it costs that agent tokens, the app holds sends back, and an answer is not a proof - the record comes first. A registry or broker session answering for all: one more thing to keep alive; the owner already holds the state. Reading everything to be safe: what the start's measure (start-weight, read-weight) shows as given and not used.

About
: practices

Research
: agents-route-around-the-model

Scope
: every role card; lab-session-start; look-around-first; the patrol; linux-phone-oco docs (tools table, orchestration) and its lanes' tools

Tracked by
: ask-for-specifics


<a id="2026-12-02-a-run-leaves-nothing-of-its-own"></a>
### 2026-12-02-a-run-leaves-nothing-of-its-own

Date
: 2026-12-02

Brief
: A run leaves nothing of its own: builds go to disk (worktree target, AGENT_BUILD), never the RAM scratchpad; its build dir is emptied at its end; the patrol reads what ended runs left

Decision
: Every session's start (lab-session-start) says the harness's scratchpad is in /tmp, a RAM tmpfs all sessions share, for notes and small files only; a build, an image, a cargo target (never CARGO_TARGET_DIR there) go on disk - the worktree's target or $AGENT_BUILD. A builder or keeper ends with nothing of its own left: no process (as 2026-11-23-a-try-ends-by-itself says for processes), its landed worktrees removed, its $AGENT_BUILD emptied but for what a record names, nothing large in its scratchpad. The patrol reads df /tmp, each session folder under /tmp/claude-*, and each run's dir under ~/.cache/agent-build: an ended session's folder over 100 MB, /tmp over half, or an ended run's build dir is a sign for its role; it deletes nothing.

Why
: The Top Coordinator, 2026-12-02: /tmp (16 GB tmpfs) was 100% full, 117 MB left - five ended builder sessions' scratchpads, 0.8-4.9 GB each, 13.3 GB; deleted with the author's yes. Read today: a session's transcript sets CARGO_TARGET_DIR=/tmp/claude-1000/.../scratchpad/target (391 MB still there) - the harness's own prompt says to put temporary outputs in the scratchpad, which outweighed agent-env's comment (decision 2026-11-19-large-outputs-on-disk, after /tmp reached 98% on 2026-11-19). ~/.cache/agent-build holds 91 GB over 282 runs and nothing empties it (disk 56% used).

Rejected
: Moving the scratchpad or setting CARGO_TARGET_DIR in agent-env: the scratchpad's place is the harness's, and a shared target dir would mix branches (2026-11-19 kept target in the worktree). A SessionEnd hook deleting a session's files: a session may be resumed, and deleting is the owner's or the author's call. A guard refusing CARGO_TARGET_DIR under /tmp (practice 27: answer by the whole - the start now says it where the harness's word is read). A cleaner timer sweeping old build dirs: deletes without the owner's word; the patrol's sign comes first, and a sweep can follow when the signs show who never cleans.

About
: practices

Amends
: 2026-11-19-large-outputs-on-disk

Scope
: every session's start; builder and keeper cards; the patrol

Tracked by
: a-run-leaves-nothing-of-its-own


<a id="2026-12-02-ide-records-move-to-rust-ide-one"></a>
### 2026-12-02-ide-records-move-to-rust-ide-one

Date
: 2026-12-02

Brief
: The composed IDE's records move to grenudi/rust-ide-one's own base, ids kept; ideal-agent keeps what it changes in how agents work and a pointer

Decision
: Moved whole (rust-ide-one decision 2026-12-02-ide-records-moved-here, grenudi/rust-ide-one#2): decisions 2026-12-02-one-rust-ide-zed-base-agents-through-its-language-server, -zed-through-our-rhizcut, -composition-is-rust-ide-one; research rust-ide-landscape, rust-ide-rename-measured; backlog rust-ide-repository, -agent-bridge, -on-the-lab, -bridge-gaps, -acp-lsp-upstream, -presence-later, -zed-rhizcut; session log 2026-12-02-rust-ide-research. Removed here; the subject rust-ide and its summary point there. Stay: how-agents-write-rust-now, rust-ide-cards-and-skills (now waits on rust-ide-one's rust-ide-agent-bridge), tests/ide_rename.rs, and the sources (also cited by rows that stay).

Why
: The author, 2026-12-02: rust-ide-one records now have a place of their own, set up the right way with the steward. The steward's review: a project's domain stays in its own data (2026-11-17-one-home-for-agent-know-how), and named what moves and what stays.

Rejected
: Keeping a copy here: two homes drift. Removing the sources here: rows that stay cite some of them.

About
: rust-ide


<a id="2026-12-02-the-authors-words-live-with-the-work"></a>
### 2026-12-02-the-authors-words-live-with-the-work

Date
: 2026-12-02

Brief
: The author's words live with the work they shaped: each project's tad base records his turns; marshall-oco/conversation is frozen as history; practices 34 and 42 lose their ocoeco words

Decision
: Practice 34 reworded as he approved: his turn is recorded as said, with the moment, in the tad base of the project whose question it answers, tied --about to what it led to; a turn spanning projects goes where its question is owned, the others point to it. Practice 42 drops 'nothing of ocoeco by hand'. 40 and 41 stay retired (since 2026-11-17); 29 keeps its id. marshall-oco/conversation: route retired, frozen read-only with a README pointer, archived on GitHub by the Top (reversible). record-the-work says where a turn goes; a project without a base gets one, set up the current right way (rust-ide-one first). Whether idealkb lays a generic turns record is asked of its owner (authors-turns-record); until then a turn is a session-log entry with his words verbatim.

Why
: The author, 2026-12-02 (relayed by the Top Coordinator), verbatim: 'the original point was so that agents or people could have a context of what why and how was done, and i though we mostly implemented that with ikb and tad where each descission, research, data, has a place to live, an endpoints to add it, and to retreive it. so i suppose the second option is more appropriate, and where currently we dont have a place where to place rust-ide-one records, well, now we do, since we made that repo and it can get proper ikb system of its own (the right way, with latest improvements, organizings and so on, with consultation from our steward or something).' Then, on the proposed rewordings: 'Approve all'. conversation was still an ocoeco place (oco.toml, oco/turns.json, glimpses), surviving 2026-11-17-nothing-of-ocoeco because practice 34's text was his and not rewritten.

Rejected
: Keeping conversation as the one home of his words (the first option): a turn read apart from the decision it led to loses its why, and it kept an ocoeco place alive. Deleting it: frozen is his chosen form, reversible. Rewording the practices on our own reading: they are his text; he approved each.

About
: practices

Amends
: 2026-11-17-practices-without-oco-tools

Scope
: practices 34, 42; record-the-work; every base's turns; marshall-oco/conversation

Tracked by
: authors-turns-record


<a id="2026-12-02-agent-env-through-a-stable-link"></a>
### 2026-12-02-agent-env-through-a-stable-link

Date
: 2026-12-02

Brief
: The start names agent-env through ~/.local/state/ideal-agent/agent-env, a link to the newest installed version's script, and leaves one such line in the env file

Decision
: At each start (startup, resume, compaction), ideal-agent start (src/start_env.rs) links ~/.local/state/ideal-agent/agent-env to its own version's scripts/agent-env when that version is installed (under a plugins/cache folder) and no older than the one the link names, or when the link's target is gone - replaced by a rename; and rewrites the session's env file so that exactly one of our lines sources agent-env - the link - where the first of ours stood, every '. .../ideal-agent/.../agent-env' line earlier starts wrote taken away and others' lines kept in their order. A root outside the cache (a --plugin-dir worktree) or a link that cannot be made: the line names that version's script, as before.

Why
: Each start appended a line naming its versioned cache path; the 'once' check matched only the same version, so a long-lived session gathered one line per update (this builder's: 0.3.23 to 0.3.82, 8 lines; the Top's: 0.3.7, 0.3.23, 0.3.30 among them), and when an update removed a version every Bash command printed 'no such file or directory'. The link is shared by every session, so only an installed version moves it, never to an older one (the programmer's review: a worktree root would dangle once pruned, an old session's compaction would downgrade everyone).

Rejected
: CLAUDE_PLUGIN_ROOT in the line: Bash commands are not given it. CLAUDE_PLUGIN_DATA for the link: also version-independent, but a new input for what ~/.local/state/ideal-agent (the start's state home, already read by agent-env) holds. Guarding the line with [ -r ] && .: a missing start would pass silently, the token and name gone unseen. A clone path (~/Projects/grenudi/ideal-agent): a clone may be behind, off main or absent; the installed version is what the session runs. The last start's version, whatever it is: an older session's compaction or a --plugin-dir worktree would move the link for all.

About
: hooks

Amends
: 2026-11-17-a-neutral-start

Scope
: ideal-agent's start; every session's env file

Tracked by
: agent-env-through-a-stable-link


<a id="2026-12-03-a-named-stop-ends-the-run"></a>
### 2026-12-03-a-named-stop-ends-the-run

Date
: 2026-12-03

Brief
: A stop for review named in a brief or a later message ends the run there; the latest word outweighs the brief's list; a stop is put in the brief before the start

Decision
: The builder card says: a stop the brief or a later message names ends the run there, before any further row; the task list is redone to end at it; what was built past it stays unpushed, named in the report, never landed. lab-session-start says the same of any message that names a stop or a change of course. orchestrate-agents says a stop for review goes in the brief's first paragraph before the session starts, since a later message reaches a run only at its next pause.

Why
: The rust-ide-one builder (2026-12-03) built a row before a design-first stop reached it by message; it honoured the stop on arrival, but nothing in the ways said the latest word outweighs the brief's list, or that a stop belongs in the brief (research 2026-12-03-a-stop-for-review-met-late).

Rejected
: A head line (Stop at:) parsed by the start: a new key for what the brief's first paragraph already carries, read at every start. A guard refusing land after a stop: the stop lives in words, not in a state the guard can read, and practice 27 answers by refining the whole, not a guard. Dropping the built code at the stop: the author may keep it after his review.

About
: organising-agents

Research
: 2026-12-03-a-stop-for-review-met-late

Scope
: builders and every launched role; coordinators writing briefs

Tracked by
: a-named-stop-ends-the-run


<a id="2026-12-03-the-first-drift-rounds-signs"></a>
### 2026-12-03-the-first-drift-rounds-signs

Date
: 2026-12-03

Brief
: The first drift round's signs for ideal-agent: a renewed role keeps its Name; AGENTS.md:14 rejoined; a mid-run way is a backlog item

Decision
: From the patrol's first drift round (2026-12-03): (1) a way landed mid-run reaching a running session is item a-new-way-reaches-a-running-session (the guard notes a newer installed version once), not a card line; (2) route-check's AGENTS.md:14 reading: the line rejoined so 'Nothing of ocoeco' stands on one line; (3) who-lands reading orchestration-renewed as another role: keep-the-start-light's renewal says the renewed session keeps the role's Name - the run id tells runs apart; who-lands is not taught a suffix. (4) device-template and the labs' AGENTS.md naming landit: docs filed it (agents-md-names-retired-landit), not ideal-agent's.

Why
: The patrol's report to ideal-agent's builder, 2026-12-03 (docs#1228, session-log 2026-12-03-drift-round): counts per place, the walleye drift timed against 0.3.75, three readings that were the tools', not drifts.

Rejected
: A builder-card line to re-read the practices at each piece: costs every piece and relies on memory (practice 45). shell-logic leaving followed files to their source: needs idealkb's generic list in each follower; the logic still runs here, and moving it out of shell answers the count. who-lands stripping '-renewed': a guard for one name; the name is the thing to keep right (practice 27). route-check reading sentences: a larger change for one wrapped line.

About
: organising-agents

Scope
: ideal-agent's cards and skills, its AGENTS.md; idealkb's generic scripts


<a id="2026-12-03-ide-rename-stays-ignored-here"></a>
### 2026-12-03-ide-rename-stays-ignored-here

Date
: 2026-12-03

Brief
: ide_rename passes against rust-ide-one (5.65 s) but stays #[ignore] in ideal-agent, whose CI has no install; the canon skill names asking the language server for renames

Decision
: tests/ide_rename.rs keeps #[ignore], its reason now 'needs the composed IDE installed', and its header says it passes against grenudi/rust-ide-one 7bd9df7 (run here 2026-12-03, 5.65 s, RUST_IDE at a read worktree of its main). Its natural home is rust-ide-one, whose proof it is: offered to that repository's builder. write-code-by-the-canon's 'One fact, one owner' adds: a symbol's references and renames are asked of the language server where the workspace has one (rust-ide-one's plugin and its rust-ide skill), never sed or grep. The builder card is left as it is: it already says a relation a tool models is asked of the tool.

Why
: The rust-ide-one builder's request, 2026-12-03 (on the Top's order). ideal-agent's CI runs cargo test --locked on GitHub's runners without nix or the composition, so an un-ignored test would fail every land. The specifics - tool names, the indexing retry, the fallback - are the plugin's rust-ide skill's (practice 46).

Rejected
: Taking #[ignore] off: CI has no install and would refuse every land. A test that passes when RUST_IDE is unset: a check that passes without checking (practice 24). The proposed line whole in the canon skill and the builder card: it restates the plugin's skill (tool names, retry, fallback), read at every start (practices 45, 46).

About
: rust-ide

Scope
: ideal-agent's tests/ide_rename.rs and write-code-by-the-canon


<a id="2026-12-03-rust-ide-one-enabled-here"></a>
### 2026-12-03-rust-ide-one-enabled-here

Date
: 2026-12-03

Brief
: ideal-agent's .claude/settings.json enables the rust-ide-one plugin for sessions working here, as in each Rust repository; bridge memory watched in practice

Decision
: .claude/settings.json, copied byte for byte from grenudi/rust-ide-one main's, names the rust-ide-one marketplace (github grenudi/rust-ide-one) and enables rust-ide-one@rust-ide-one. Needs the composition installed (nix run github:grenudi/rust-ide-one#install), as it is on the lab.

Why
: The author, 2026-12-03, asked per Rust repository or for every session: 'do what best fits our ways' - the Top chose Rust repositories only, each in its own project settings; on memory (about 1.6 GB per bridge, no cap): 'about bridges we'll see on practise'; asked here directly: 'Yes, enable it' (turns 2026-12-03-rust-ide-one-what-fits-our-ways, -bridges-on-practise, -yes-enable-rust-ide-one).

Rejected
: Enabling it in user settings for every session: most sessions are not in Rust repositories and would start a bridge for nothing. A memory cap now: the author's word is to see in practice first.

About
: rust-ide

Scope
: sessions working in grenudi/ideal-agent


<a id="2026-12-03-text-through-a-file-or-quoted-heredoc"></a>
### 2026-12-03-text-through-a-file-or-quoted-heredoc

Date
: 2026-12-03

Brief
: Record text and commit messages go in from a file or a quoted heredoc (<<'EOF': ikb --opt @-, git commit -F -), never in double quotes on the command line

Decision
: record-the-work: text goes to ikb from a file or stdin (--found @- with a quoted heredoc <<'EOF', or @FILE), never inside double quotes, where the shell runs backticks and $(...); its turn example takes --text @-. land-a-change: a commit message from git commit -F - with a quoted heredoc, never -m holding a backtick or $(...). A plain word or id may stay inline.

Why
: The Top's sign, 2026-12-03: the rust-ide-one builder recorded a text holding a backtick command inline in double quotes; the shell ran it while the record was written and changed the author's live Zed interface font (the builder reset it). record-the-work's own example put the author's words inline in double quotes (`--text "HIS WORDS"`), and land-a-change said nothing about commit messages. ikb already reads every text option from @FILE or @- (ideal-knowledge-base ikb/src/text.rs), so nothing is missing in the tool.

Rejected
: A guard refusing double-quoted text with backticks on ikb and git commit lines: a countermeasure, where the way is to pass text as data (practice 27), and it would miss the next command. A new ikb input: ikb has @FILE and @- already. Single quotes inline: safe from the shell, but the author's words often hold an apostrophe, and the quoting rules are a trap of their own.

About
: skills

Scope
: every session recording or committing


<a id="2026-12-03-cleanup-is-the-runs"></a>
### 2026-12-03-cleanup-is-the-runs

Date
: 2026-12-03

Brief
: A run closes what it opened - processes, windows, units, mounts, worktrees, builds - or hands each on by name; the patrol shows what ended runs left running

Decision
: A run ends what it started: record-the-work's hand-over gains a step - close what you opened, as its owner: a process or background shell, a window (an editor such as rust-ide-zed, opened for a step, closed when the step ends), a timer or unit you installed, a loop device or mount, a tool version installed beside the pinned one, a worktree, $AGENT_BUILD but for what a record names; what must outlive the run is handed on by name in the how-it-stands row (what it is, who owns it now, when it ends). It holds for every role that starts something, not only builder and keeper, whose cards already list theirs. The patrol's 'Reads what ended runs left' also reads what they left running: processes naming a run's build dir or worktree (pgrep -af agent-build, agent-worktrees), user timers and services of ended runs, loop devices and mounts no session holds. Practice 48's words widened to things that keep running is proposed to the author, not changed here.

Why
: The author, 2026-12-03 (turn 2026-12-03-is-cleaning-up-baked-in): is cleaning up after themselves baked into agents, or will they keep spawning IDEs and leaving them; one-research found change is owned but cleaning up after a change isn't. one-research's answer (its session, 2026-12-03): the finding is notion limits-nobody-owns, ranked 'every limit and lifetime has an owner' (practice 48); its pains name stale loop devices, an old watcher unit, a stray installed lpoco version, unowned processes, 13.3 GB of ended scratchpads and 91 GB of build output; it asks for a place that shows leftovers, not only a promise on a card. Seen on the lab the same day: five zed-editor processes on a run's temporary folders (run 10ae7d), one an instant later. GUI windows are in no pain yet; they are named because rust-ide-zed now opens them.

Rejected
: A line on every role card: the hand-over step is read by every role when it ends, one place instead of eight (practice 45). A patrol that closes what it finds: it changes nothing (its card); removing another run's things waits on its owner or the author (decision 2026-12-02-a-run-leaves-nothing-of-its-own). Changing practice 48 here: its words are the author's.

About
: organising-agents

Amends
: 2026-12-02-a-run-leaves-nothing-of-its-own

Scope
: every role that starts something; the patrol


<a id="2026-12-03-know-the-thing"></a>
### 2026-12-03-know-the-thing

Date
: 2026-12-03

Brief
: Skill know-the-thing: before a design or a new part, name the thing's kind and level and answer the eleven questions in order, pointing at one-research's lists

Decision
: A new skill, know-the-thing: before designing, building or changing a thing, name its kind (one of one-research's seven natures) and its level (the kind, a variant, this one), then answer the eleven questions in an order - q-which, q-what; q-whose before q-ask; in the change that makes it q-until, q-whence (read or typed?) and q-why; q-where, q-touch, q-may, q-proof when others use it. The skill names where the lists live (one-research's tad q notions --kind nature|question, its decision 2026-12-02-every-thing-answers-the-same-questions), never copies them, and records the answers through idealkb's coming ikb thing / ikb answer / tad q unanswered (idealkb item things-and-answers), until then in the design's decision. The research-lead loads it before the design it hands over, the builder before a new part, and the patrol's drift round reads the day's new things against it.

Why
: The author, 2026-12-03 (turn 2026-12-03-consult-rto-on-its-system): ideal-agent should consult research toward one on what of its findings is most relevant for roles, practices and instructions - its system of questions and how they interrelate. Read in one-research's OVERVIEW parts 2 and 4 and its notions; its session answered (2026-12-03): whose before ask, since 26 of 47 pains were those two left open; until, whence and why at creation; the rest when others use it; ask the level now; point at tad q notions and the decision rather than copying. idealkb's owner proposed generic records for a thing's kind and answers (kinds, things, thing_questions, thing_answers; shaped with this builder).

Rejected
: Copying the seven kinds and eleven questions into the skill: two lists that would drift (practice 47). All eleven before any design: four of them can wait until others use the thing, and asking everything first stalls small changes. A practice instead of a skill: the method is long and wanted only before a design; a practice line is proposed to the author to name it.

About
: skills

Scope
: research-leads, builders, the patrol's drift round


<a id="2026-12-07-one-name-per-purpose"></a>
### 2026-12-07-one-name-per-purpose

Date
: 2026-12-07

Brief
: A purpose has one name - its record's id, two to four words in dashes, at most 24 characters - made once by ikb and carried whole by the session, Name, branch and brief

Decision
: A purpose - a piece of work, a research, a topic - has one name: the id of the record that holds it in the owning base (a backlog item, a research, a subject), lowercase words in dashes that read as one word, two to four words, at most 24 characters, no date (a-programs-surface). It is made once - by ikb from the title, or given with --id where the made one does not read well - and taken from the record ever after, never typed again (practices 31, 47). Its carriers take it whole: the app's session handle is NAME; the brief's Name: line is ROLE-NAME (a standing role keeps <place>-<role>); the branch is ROLE/NAME; the brief file is ROLE-NAME.md. A session's title stays prose, for people. A decision's id keeps its date and a practice its number: they name a moment and a way, not a purpose. The rule is ideal-agent's (this decision, practice 31, orchestrate-agents and land-a-change); the maker is ikb, whose made id for a purpose's record and whose records' wording of --id are ideal-knowledge-base's, sent there as an upstream item. The word is 'name' (practice 23): plain, already the Name: line's word.

Why
: The author, 2026-12-07 (turns 2026-12-07-140506, 2026-12-07-140924): composed names with dashes for agents spawned for one purpose, researches and topics, reading like one detailed word, easy to mention and reference; ikb aware of it, agents referring to it there; choose where it fits by looking at how things are organised. Measured (research where-names-are-made): ikb already makes record ids as composed words, but each carrier names the purpose again by hand, and the app cuts titles to 24 (builder-rust-ide-one-as).

Rejected
: An ikb rule alone (ikb makes ids but knows no sessions, branches or briefs: carrying a name is agent know-how, so the rule lives here and ikb makes the name); a tad check of id shape (tad stores and makes no names; a check guards what the maker can make right - practice 27); a new practice 50 (31 already says take the id; another practice weighs every start - 45); a purpose-name field or registry beside the id (a second name for one thing - 47); ikb's 48-character cut (the app cuts at 24, so the name would be carried in two forms); the role inside the name (the role is the carrier's prefix, so one name serves every role on the purpose); 'slug' (jargon), 'handle' (the app's word for one carrier), 'id' (dated or numbered ids name no purpose).

About
: organising-agents

Research
: where-names-are-made

Scope
: every role that starts a session, opens a branch or records a purpose; ikb (ideal-knowledge-base) as the maker; the app's session handle

Tracked by
: one-name-per-purpose


<a id="2026-12-07-abbr-role-purpose"></a>
### 2026-12-07-abbr-role-purpose

Date
: 2026-12-07

Brief
: An agent's name is ABBR--ROLE--PURPOSE: parts split by two dashes, words by one, the abbreviation their initials with abbreviations in use kept (sonpp--steward--one-name-per-purpose)

Decision
: Amends 2026-12-07-one-name-per-purpose. An agent's full name has three parts split by two dashes, each part's words joined by one: ABBR--ROLE--PURPOSE (sonpp--steward--one-name-per-purpose, lcw--lane-coordinator--walleye, rlaps--research-lead--a-programs-surface). ROLE is the card's name, which may itself be composed (lane-coordinator); PURPOSE is the purpose's name, its record's id, at most 24 characters as decided; a standing role's PURPOSE is its place (walleye, top). ABBR is made, never chosen: the initial of each word of ROLE then of PURPOSE, where a run of words that names a thing with an abbreviation in use is replaced by that abbreviation (ikb for ideal-knowledge-base, lpoco for linux-phone-oco, rio for rust-ide-one, iar for ideal-agent's roles) - briopp--builder--rust-ide-one-pacman-packages. Said alone, an abbreviation must name one live session; where two would clash, the full name is said. Carriers: the session title is the full name; the brief's Name: line is ROLE--PURPOSE (the signing name, the abbreviation left out: it is derived); the brief file is ROLE--PURPOSE.md; the branch is ROLE/PURPOSE; the app's handle (at most 24) is PURPOSE. A standing name an AGENTS.md gives as owner (ideal-agent-builder) changes only when its owner renews it, by its own change.

Why
: The author, 2026-12-07 (turns 2026-12-07-141102 and 2026-12-07-141435): an abbreviation of the composed word at the start, as in ikb--ideal-knowledge-base; the role also set off by two dashes, with room for a role of several words. The Top proposed initials with abbreviations in use kept and retitled the sessions that way; weighed here and kept, as it is mechanical (made, never typed) and reads at a glance.

Rejected
: One dash everywhere (a composed role cannot be told from the purpose); the abbreviation stored with each session or in the base (a second fact derived from the name - practice 47); the abbreviation in the Name: line or the handle (the signing name stays readable, and the handle's 24 characters hold the purpose whole only); free-chosen abbreviations (they drift and clash); initials of the purpose alone (two roles on one purpose would share one); the abbreviation as a key (it may clash; the full name is the key).

About
: organising-agents

Research
: where-names-are-made

Amends
: 2026-12-07-one-name-per-purpose

Scope
: every role that starts or titles a session or writes a brief; the Top's session titles; ikb (ideal-knowledge-base) as the maker

Tracked by
: names-in-two-dashes


<a id="2026-12-07-abbr-role-domain-purpose"></a>
### 2026-12-07-abbr-role-domain-purpose

Date
: 2026-12-07

Brief
: An agent's name is ABBR--ROLE--DOMAIN--PURPOSE; ABBR dashed per part (b-rio-pp); DOMAIN the repository or lane it answers in; a domain's standing owner has purpose owner

Decision
: Supersedes 2026-12-07-abbr-role-purpose; 2026-12-07-one-name-per-purpose stands for the purpose's name. An agent's full name has four parts split by two dashes, each part's words joined by one: ABBR--ROLE--DOMAIN--PURPOSE (b-rio-pp--builder--rust-ide-one--pacman-packages). ROLE is the card's name, one or more words (lane-coordinator). DOMAIN is the place the agent answers in: the repository whose base holds the purpose's record (rust-ide-one, one-research, ideal-agent), or a lane of one that has its own owner (walleye, upstreams); the top coordinator's is top. PURPOSE is the purpose's record id in that base, at most 24 characters, so DOMAIN--PURPOSE names one record everywhere. The standing owner of a domain - a lane-coordinator, a repository's builder (ikb's), the top coordinator - has the purpose owner: lc-w-o--lane-coordinator--walleye--owner, b-ikb-o--builder--ideal-knowledge-base--owner, c-t-o--coordinator--top--owner. ABBR is made, never chosen: one part per name part, joined by one dash - the initials of ROLE's words, DOMAIN's abbreviation in use or else its initials, the initials of PURPOSE's words; a run of words naming a thing with an abbreviation in use takes that abbreviation (ikb ideal-knowledge-base, lpoco linux-phone-oco, rio rust-ide-one); owner is o. iar is retired as an abbreviation: ideal-agent is ia by its initials, and its roles are ROLE. Said alone, ABBR must name one live session; on a clash the full name is said. Carriers: the session title is the full name; the app's handle (at most 24) is ABBR; the brief's Name: line, the signing name, is ROLE--DOMAIN--PURPOSE; the brief file ROLE--DOMAIN--PURPOSE.md; the branch ROLE/PURPOSE (the repository already says the domain). A standing name an AGENTS.md gives as owner (ideal-agent-builder) becomes ROLE--DOMAIN--owner when its owner renews it, by its own change.

Why
: The author, 2026-12-07T14:20:45Z (turn 2026-12-07-142045, after 141102 and 141435): the abbreviation dashed per part (b-ikb, rl-ikb), and the domain of the agent's responsibility added (b-rio-xxx--builder--rust-ide-one--the-purpose), domain owners taking an owner purpose. The Top relayed it and asked what DOMAIN is, the owner's purpose, and the 24-character handle.

Rejected
: DOMAIN as a subject of a base (a subject is a topic within a base; the agent answers to a repository's or lane's owner, and the base is found from the repository); DOMAIN as an organisation or the commons (one value for nearly all: says nothing); the owner's purpose being the domain repeated (walleye--walleye says it twice) or domain-owner (owner already follows the domain); PURPOSE still the handle (every owner would share the handle owner); ABBR undashed (bikb cannot be read back into its parts); DOMAIN in the branch (the repository is the domain already); keeping iar (it named the role cards, which ROLE now is; ideal-agent takes ia by the same initials rule as the rest).

About
: organising-agents

Research
: where-names-are-made

Supersedes
: 2026-12-07-abbr-role-purpose

Scope
: every role that starts or titles a session or writes a brief; the Top's session titles; ikb (ideal-knowledge-base) as the maker of ikb name

Tracked by
: names-with-a-domain


<a id="2026-12-08-rust-through-the-ide"></a>
### 2026-12-08-rust-through-the-ide

Date
: 2026-12-08

Brief
: Rust is read and changed through the IDE by a role's way of working: definition and references, diagnostics, rename_symbol, .rs only by the file tools; ide-use counts it

Decision
: The roles that write or read code - builder, programmer, research-lead - carry one line on their card, read at the session's first prompt: load rust-ide-one's rust-ide skill before the first Rust step; find a name by the bridge's definition and references (or the LSP tool) before grep; read errors by diagnostics before a cargo run; rename by rename_symbol; change a .rs file only with Edit or Write, never sed -i, perl -i or a heredoc over it. write-code-by-the-canon says the same in its one-fact-one-owner line. It is measured, not assumed: ideal-agent ide-use counts per session, from the transcripts and their subagents', the bridge and LSP calls against the .rs changes by shell and the text searches on Rust; the patrol runs it each round (a session that changed Rust by shell is a sign for its role's card), and --check exits 1 while any does.

Why
: The research ide-use-measured: of 134 sessions on Rust in a week, 3 used the IDE and 86 changed .rs by shell, though the plugin was offered to every one. The tools were there; nothing a role reads at its start said to use them, and the rust-ide skill loads only when a session matches its description. The author asked on 2026-12-08 whether agents work through the IDE "and not sed/grep edits to sources" (turn 2026-12-08-130420) and approved this work (turns 2026-12-08-130705, 2026-12-08-131004).

Rejected
: A guard refusing sed -i, perl -i or a redirect onto a .rs file: practice 27 answers a sign by refining the whole, not by a countermeasure, and a guard reads command text that the measure already shows has many shapes (sed, perl -0pi, cat > X.rs <<EOF, tee). A practice of its own for every role: every start would carry it, coordinators and keepers included, who rarely write Rust (practice 45). Preloading the rust-ide skill in every start: the same weight; the cards name it for the roles that write code. The canon skill's line alone: that is how it stood since 0.3.88, and the count shows it was not enough - the canon is loaded for code, after the habit has already picked sed and grep.

About
: rust-ide

Research
: ide-use-measured

Scope
: the builder, programmer, research-lead and patrol cards; write-code-by-the-canon; ideal-agent ide-use; every session that works on Rust

Tracked by
: agents-use-the-ide


<a id="2026-12-08-the-ide-at-the-moment"></a>
### 2026-12-08-the-ide-at-the-moment

Date
: 2026-12-08

Brief
: The IDE is named at the moment a session searches Rust past it - a PostToolUse note with the call and how to load the deferred tools - and the cards map each question to its IDE call

Decision
: A PostToolUse hook, ideal-agent ide-hint, reads each Bash, Grep, LSP and bridge call as ide-use counts it. A text search on Rust, in a session that has called no IDE tool yet, gets added context - whole the first time, one line after: the ToolSearch line that loads the deferred tools, and which call answers which question - a file's outline by LSP documentSymbol, a workspace name by workspaceSymbol or references, a dependency's API by goToDefinition or hover at a use site, callers by incomingCalls, errors by diagnostics. Once the session has called the IDE (marks per session and subagent under XDG_RUNTIME_DIR) searches go without it; a .rs file changed by shell gets its note every time. It never refuses, and the plugin wrapper never builds for it. The builder, programmer and research-lead cards say the first Rust step, a read included, loads the tools by that ToolSearch line, and map the same questions; the researcher subagent gets LSP and the bridge's read tools, and the same line.

Why
: Research ide-skipped-why: of five sessions started after 0.3.98, every one that called the IDE had fetched the deferred tools first, none of the four that did not ever did, and none of them mentioned the IDE when it reached for grep - the rule read at the first prompt was not there at the search. Their searches were mostly a dependency's API and a file's outline, which the cards did not map to an IDE call. The author asked on 2026-12-08 whether agents at least use the IDE's engines (turn 2026-12-08-174952) and said to start it (turn 2026-12-08-175147).

Rejected
: A guard refusing grep on .rs: a text search is right for strings, comments and non-Rust text, and decision 2026-12-08-rust-through-the-ide already rejected a countermeasure on command text. Repeating the rule at every prompt or in the start: weight on every session, and the transcripts show the start's words are gone by the search. Making the IDE tools not deferred: Claude Code decides what is deferred, not a plugin (not known yet whether it can be asked). The bridge's readiness: no session made a call for it to fail, so it was not the cause here; it stays rust-ide-one's item rust-ide-bridge-gaps. Loading the rust-ide skill as the first step: the argenv builder did, and still fetched no tool - the skill names no load step.

About
: rust-ide

Research
: ide-skipped-why

Amends
: 2026-12-08-rust-through-the-ide

Scope
: the builder, programmer, research-lead and researcher cards; ideal-agent's hooks (PostToolUse ide-hint); every session that works on Rust

Tracked by
: ide-at-the-moment


<a id="2026-12-08-ways-bound-to-moments"></a>
### 2026-12-08-ways-bound-to-moments

Date
: 2026-12-08

Brief
: A way that must be present when an act happens is bound to that act's moment - said or held by its event; the start only orients. ideal-agent names the moments, Claude Code's hooks adapt them

Decision
: ideal-agent's ways are its ports, said for any agent; each binds to a moment - the start, the first prompt, before a tool, after a tool, before a summary, after a rebuild, the turn's end. Claude Code's adapter is the event of each: SessionStart and UserPromptSubmit orient (as now); PreToolUse holds (the guard, as now) and may add context; PostToolUse names the way at the act (ide-hint, as now, then other ways declared as data - item ways-at-their-moment); PreCompact tells the summary to keep the task and SessionStart compact gives the role again (item precompact-keeps-task); Stop keeps a turn from ending unlanded or unreported (item guard-stop-unlanded). What a hook says fits under the harness's cut, larger parts by pointer (item hook-output-under-cut). A tool a way names is loaded where the harness allows it (alwaysLoad: item ide-tools-always-loaded). Facts stay the base's, asked by query: Claude's auto memory and an agent's memory field hold at most the user's preferences and pointers, never a fact the base owns. Another agent gets its own adapter for the same ports.

Why
: Research use-claude-fully: Claude Code summarises the context hooks added at the start and re-injects only what it loads from disk and what a SessionStart compact hook says; in 75 compactions here the role card came back only through ideal-agent start; nothing asked the summary to keep the task. Research ide-skipped-why: the IDE rule read at the first prompt was gone at the search, and the PostToolUse note at the search worked the first day (this session among them). Anthropic's own docs: CLAUDE.md and memory are context, not enforced configuration - use hooks for what must hold. The author asked on 2026-12-08 to rely on more than text briefs, renew memory when needed, with ideal-agent agent-agnostic and Claude's specifics composed from it as ports and adapters (turn 2026-12-08-181814).

Rejected
: More words at the start (CLAUDE.md, the role card, an output style, --append-system-prompt): they fade by the moment and are summarised away, and the start is already 77-84k tokens with hook output cut at ~10 KB. Our own harness on the Agent SDK: TypeScript or Python (practice 21), and it leaves the desktop app's sessions, whose hooks give the same events. The API's memory tool, context editing or Managed Agents memory stores: they need our own tool loop or Anthropic's hosting, and the base is already the notes outside the window Anthropic advises. Claude's auto memory as the store of what agents know: written by the model unreviewed, shared by every worktree, checked only by a timestamp - a second owner of the base's facts (practice 47). Prompt or agent hooks judging every act: a model call per event; kept in mind for the turn's end. Compacting earlier to renew more often: the author's setting and the cache's cost; not known yet whether it helps (item compact-window-effect). Hooks in role cards: a plugin's agents may not carry them.

About
: claude-code

Research
: use-claude-fully

Scope
: ideal-agent's practices, role cards and hooks (the port, any agent); its Claude Code adapter: hooks.json and the ideal-agent program; rust-ide-one's MCP server

Tracked by
: ways-at-their-moment


<a id="2026-12-08-the-idea-pinned-in-the-code"></a>
### 2026-12-08-the-idea-pinned-in-the-code

Date
: 2026-12-08

Brief
: An idea is pinned where its code is: realises!(IDEA, stamp) beside the item, the stamps generated into src/ideas.rs and checked fresh; Claude's adapter is rendered from the program and committed

Decision
: 1. A pin is the idea row's id and its stamp: the first 16 hex of SHA-256 over the id and the fields that carry the idea (a decision's brief, decision, why, rejected, scope; a practice's text and why; a moment's event, condition and saying), never bookkeeping fields, so recording progress moves no pin. 2. src/ideas.rs is generated from data/ by ideal-agent ideas --write, one const per row with its brief as doc and #[deprecated] when superseded, a retired row's const removed; a test regenerates and diffs it, so a changed idea lands only with the moved stamp in the same diff. 3. Code cites an idea by realises!(ideas::X, stamp) beside the item: a moved stamp fails to compile, an unknown id does not resolve, a superseded one is deprecated - seen in the IDE and refused by the build and CI; ideal-agent ideas --check names old and new stamp and ideal-agent ideas --diff ID, and a person re-stamps after reading. 4. Citations in Markdown (cards, skills, practice numbers) are checked, not pinned. 5. The link is written once, in the code; the idea-to-code view is computed from realises! lines (rust-analyzer references). 6. Claude's hooks.json, plugin.json and marketplace.json are rendered by ideal-agent adapter claude --write from a typed hook list and Cargo's version, committed, checked fresh by a test. Skills and card bodies stay prose files.

Why
: The author's turn of 2026-12-08. Measured: 28 adapter files all hand-written; 48 decision ids and 46 practice numbers cited, unchecked, one already pointing at a superseded decision in the code. Doorstop's stamped links and rust-analyzer's checked-in codegen are the two proven halves; Claude installs from git without building, so generated files are committed.

Rejected
: A pin on the base's release or a git commit: moves on every landing, names no idea. A whole-file hash: as coarse. A hand-raised revision (OpenFastTrack): relies on memory. build.rs into OUT_DIR: nothing in git, so the moved idea does not show in the pull request that moved it. A proc-macro attribute reading data/: a second crate, and file reads in proc macros are untracked on stable, so stale expansions hide a move. A test grepping ids only: notices in cargo test, never while coding. The idea row naming its items (one-research's point 3): with the stamp in the code, it would be the link written twice. Generating at install or a command marketplace source: no build step at install, and the installed adapter would not be the reviewed one. Generating skills and card bodies: they are the idea's prose, not its implementation.

About
: idea-to-code

Research
: adapter-from-the-idea

Scope
: ideal-agent's program and its adapters (Claude's first); a proposal to one-research, whose decision 2026-12-07-an-idea-is-held-as-typed-rows-realised-by-code-checked holds the link on the idea's side

Tracked by
: idea-pins


<a id="2026-12-08-software-practices-stated-in-the-canon"></a>
### 2026-12-08-software-practices-stated-in-the-canon

Date
: 2026-12-08

Brief
: A software practice is stated once in the software-engineering canon; ideal-agent applies it at the act (a moment, a check at land, the skill); ikb and Claude's memory hold none of it

Decision
: Taken by the author, 2026-12-08 (turn 2026-12-08-214820, "Yes, go", answering the Top: build the check and send each owner its part). A specific software practice (how code and its data are made) is a row of the software-engineering canon's practices table, with its why and sources - the one statement. ideal-agent applies it for sure, in this order of strength: a check that refuses (a guard before the tool, or land on the changed files), a moment said after the act (data/moments.json), and the skill write-code-by-the-canon naming it by id with what to copy. ideal-agent's own practices table stays how agents work. ikb holds none of it and is a user of each practice in its own formats. A project keeps at most a pointer.

Why
: The canon already holds such practices (enforce-boundaries, adr, test-at-the-seams) and is reached by write-code-by-the-canon; ideal-agent's practices are read whole at every start, so a software practice there costs every role (starts measured at 77-84k tokens); ikb's owner (2026-12-08, through the Top) keeps ikb out, as a record there would copy a fact the canon owns; decision 2026-12-08-ways-bound-to-moments binds a way to its act and keeps facts out of Claude's memory; the author asked for practices 'applied for sure' with no reinvention per project (turn 2026-12-08-213154).

Rejected
: ideal-agent's practices table as the home (start weight for every role, and it is how agents work, not how software is made); ikb records or a compose page (its owner declined; a copy of the canon's fact); Claude's auto memory (per machine, unreviewed, facts kept out by decision); each project's CLAUDE.md/AGENTS.md (a copy per project drifts - the reinvention asked to end); a skill alone with no check (said is not applied for sure).

About
: data-schemas

Research
: practices-home

Scope
: every project's software practices; the canon's owner, ideal-agent, ideal-knowledge-base; all roles that write code

Tracked by
: canon-schema-practice


<a id="2026-12-08-a-data-file-names-its-generated-schema"></a>
### 2026-12-08-a-data-file-names-its-generated-schema

Date
: 2026-12-08

Brief
: A data file our program writes names, in its first line, the schema generated from its types (draft-07), committed in the producer and held equal by a test, at raw GitHub at the producer's tag

Decision
: Taken by the author, 2026-12-08 (turn 2026-12-08-214820, "Yes, go", answering the Top: build the check and send each owner its part). (1) The type that writes or reads the file derives schemars::JsonSchema; the schema is generated as draft-07, with serde deny_unknown_fields on what is read. (2) It is committed in the producing project at schema/NAME.schema.json, printed by its tool's schema command, and a test regenerates it and fails when it differs (Cargo's and osfact's test); never a separate schema repository. (3) The file names it in its first line: TOML #:schema URL, JSON a first key $schema, YAML # yaml-language-server: $schema=URL, EDN ;; #:schema URL. (4) The URL is https://raw.githubusercontent.com/OWNER/REPO/TAG/schema/NAME.schema.json at the release tag of the producer the reader is pinned to; not main, not GitHub Pages. (5) The local backup is the committed file: the check reads a URL into its own repository from the working tree and one into another from its lab-machine checkout at that tag before the network; editors keep their cache. (6) Tool-owned files (SchemaStore) and a tad base's data/*.json rows (tables.toml) are not asked. (7) ideal-agent's check at land asks only the files a change touches; each producer's owner gets an item to publish its schema.

Why
: Research data-schemas: Cargo, rust-analyzer, osfact and argenv keep generated schemas fresh by a test and osfact's 35 pinned files are checked in Zed today, while the failure the world shows is the hand-kept schema that drifts (SchemaStore's cargo.json). Draft-07 is read fully by Taplo, VS Code, Tombi and the YAML server; 2020-12 is not by Taplo and only in part by VS Code. A tag URL checks a file against the tool that reads it; main changes under it in five minutes. Raw GitHub needs no site or build and is how 600 of SchemaStore's schemas are served. 35 of 772 own data files name a schema today, so only changed files are asked. The author asked for zero friction, no separate schema repository, a local backup and raw GitHub over Pages (turn 2026-12-08-213154).

Rejected
: GitHub Pages (a site and a build per repository, one per branch, a domain to keep); a URL at main (drift under existing files); a copy in each consuming repository (drifts, the reinvention); a separate schema repository (nothing holds it to the types); 2020-12 by default (Taplo, VS Code partial; argenv may keep it as its variant); validation only in the producer's CI (proves the schema, not that files name it); a mapping file per repository or editor - tombi.toml, json.schemas (one more place that drifts); SchemaStore as our catalogue (outside review, fileMatch does not suit our names; open once a format is used outside the commons); malli or spec for EDN (no Rust writer; one schema language); asking every file at once (737 unpinned files would stop every land).

About
: data-schemas

Research
: data-schemas

Scope
: every project of ours that writes or reads a data file (TOML, JSON, YAML, EDN); their owners; ideal-agent's check, moment and land

Tracked by
: data-schema-check


<a id="2026-12-08-a-refused-schema-escalates-to-its-producer"></a>
### 2026-12-08-a-refused-schema-escalates-to-its-producer

Date
: 2026-12-08

Brief
: The land schema check stays strict: a refused file names its producer and item, and the agent escalates to that producer's owner

Decision
: ideal-agent's land guard keeps refusing a data file its branch adds naming no schema, and one off its schema, whether or not its producer publishes one yet. The refusal names, for each file, its producer (the project whose types write it), the item that carries its schema there and who answers for it - read from this base's producers rows, never a list typed in the guard; a file whose producer is not recorded says so and how to record it. The refused agent escalates to that owner (a message, or an upstream item naming the producer), so the work goes where it belongs; LAND_SCHEMA_OK=1 stays for a deliberate landing. A small crate makes the producer's part two lines: derive JsonSchema, one test that holds the committed draft-07 schema to the types and writes the first line at the producer's tag.

Why
: The author, 2026-12-08 (turn 2026-12-08-213705): we don't need to soften it; as our practice says, agents escalate such cases so the work is directed where needed - to ikb, tad and so on - instead of postponing it. The Top measured that day no producer publishing a schema (tad-engine 16/16, ideal-knowledge-base 3/3 files naming none), so every refusal would otherwise leave the agent not knowing whom to ask.

Rejected
: Refusing only once the producer publishes its schema, warning before: rejected by the author - it postpones the producer's work instead of directing it there. A producer list typed in the guard: rejected - who produces a file is knowledge, kept as rows and read.

About
: data-schemas

Amends
: 2026-12-08-a-data-file-names-its-generated-schema

Scope
: every agent landing with ideal-agent's guard; producers' owners

Tracked by
: schema-refusal-names-producer


<a id="2026-12-08-schema-from-types-its-own-crate"></a>
### 2026-12-08-schema-from-types-its-own-crate

Date
: 2026-12-08

Brief
: The producer's part is the crate grenudi/schema-from-types, in a repository of its own, released by git tag; EDN names its schema ;; #:schema URL

Decision
: A producer keeps the practice schema-from-the-types with grenudi/schema-from-types: schemars = "1", the crate by git tag, derive JsonSchema, one test schema_from_types::hold::<T>("schema/NAME.schema.json"); a writer puts the line with named() and raw_url() at its own tag. The crate lives in its own small repository, released by a GitHub release tag (v0.1.1 now), not on crates.io. EDN's line is ;; #:schema URL - TOML's convention behind EDN's comment, as ideal-agent schemas already reads it.

Why
: The brief (Top, 2026-12-08, the author's yes 2026-12-08-213807): make the practice two lines in a producer; research schema-crate found only the glue missing. A git tag needs no registry account (none is set up here) and can be moved past; producers already pin git tags.

Rejected
: A crate in ideal-agent's workspace: a producer would depend on the plugin's repository and its version cadence. crates.io: no account here, and a publish cannot be taken back. expect-test or insta underneath: see research schema-crate. EDN #_ discard form (#_{:schema URL}): readers keep it as data in some tools; a comment is read by none.

About
: data-schemas

Research
: schema-crate

Scope
: producers of data files; ideal-agent's skill write-code-by-the-canon

Tracked by
: data-schemas-owners


<a id="2026-12-09-land-is-ideal-agents-verb"></a>
### 2026-12-09-land-is-ideal-agents-verb

Date
: 2026-12-08

Brief
: land is ideal-agent's verb: two routes, github until local is proven per repository (--route, git config land.route), the shell land kept installed until the switch

Decision
: land moves into ideal-agent's program as the command land (src/land.rs), carrying every step of lab-machine's shell land and its tests (tests/land/*.sh, run by tests/land.rs against the built program). Two routes: github - the shell land's, GitHub's checks and squash merge; local - under the repository's lock, the squash on origin/main checked in a fresh worktree by its make land-check, trailers Checked-tree and Checked-with, the commit pushed to the PR branch, status land/check posted, GitHub's main moved to it. The route is --route, else the clone's git config land.route, else github: a repository switches once its land-check is declared and a landing by it is read back. The lab machine installs it as it installs land: scripts/land, a shim rendered with the version by ideal-agent adapter, copied at a rev by lab.toml; it runs this version's program, built once with cargo from the tag vVERSION that land --tag puts on the release. Until lab-machine's pin moves to it, the shell land stays ~/.local/bin/land and the new one is run as scripts/land or ideal-agent land.

Why
: The author's go (turn 2026-12-08-233952) on one-research's decisions 2026-12-09-land-merges-locally-github-a-mirror and 2026-12-09-land-and-its-check-are-one-rust-program. Research land-protected-main-status: a protected main takes the local route's commit and refuses one without the status. The brief: keep the old route working until the new one is proven, the old shell land kept installed beside it until the switch.

Rejected
: A route chosen by a tracked file in each repository: a change to every repository before the route is proven; checks-declared-once will declare the checks, and the switch can move there. Parsing a repeated --manual by hand: practice 43; argenv 0.4 declares a repeatable flag only as a list of allowed tokens, so --manual takes one action (a gap sent to argenv's owner). A separate binary beside ideal-agent: a second program to build and pin for one verb. Porting the shell tests to Rust now: running the very same scripts against the new program proves it does what the shell land did; they move to Rust once the shell land is retired.

About
: land

Research
: land-protected-main-status

Scope
: land and the repositories it lands in; lab-machine's [tools.land] pin; every session that lands

Tracked by
: land-merges-locally


<a id="2026-12-09-land-fetches-the-pinned-toolchain"></a>
### 2026-12-09-land-fetches-the-pinned-toolchain

Date
: 2026-12-09

Brief
: land's local route checks with the Rust toolchain rust-toolchain.toml pins, fetching it from Rust's dist server into land's cache when the installed rustc is another

Decision
: When the merged tree pins a channel (rust-toolchain.toml or rust-toolchain) and the installed rustc is not that exact version, land reads the channel's manifest from static.rust-lang.org, fetches rustc, cargo, the host's rust-std, the pin's components (rustfmt and clippy too under rustup's default profile, none more under minimal) and targets, checks each against the manifest's sha256, installs them by their own manifest.in into ~/.cache/land/toolchains/CHANNEL-HOST-HASH (the hash of the components and targets, so a pin asking more never gets less), under a lock per pin, once; then make land-check runs with that bin first on PATH and RUSTC set, cargo's target kept per pin. A moving channel (stable, 1.88) is no pin and refuses; so does a pin that cannot be met. Checked-with says which rustc ran and whether it was the installed one or fetched. LAND_RUST_DIST names a mirror, for the manifest and its packages (file:// in the tests).

Why
: The author's go 2026-12-09 (turn 2026-12-09-001930, 'Yes, start it') for checks-declared-once with the toolchain pin; the brief asks for the way that needs no new system tool first. #203 was checked with rustc 1.100.1 against a pin of 1.88.0. Measured 2026-12-09: 1.88.0 with rustfmt and clippy fetched and installed in 21-23 s, and ideal-agent's fmt and clippy -D warnings pass with it. The programmer review of the first cut found the cache keyed without components, two installers racing, moving channels cached forever and the mirror covering only the manifest; each is met here.

Rejected
: rustup on the lab machine: a new system tool and a host change through lab-machine, earlier left as the author's call - not needed, land does the one part of rustup it uses. Refusing on a mismatch: honest, but every landing of a pinned repository would stop on this host (Arch's rustc is newer than every pin). Saying it plainly and going on with the installed rustc: what #203 did; the pin then means nothing here. Running the toolchain's install.sh: a foreign script, where the manifest.in lists are plain data. Following a moving channel by its manifest's date: a pin that moves is not what a check should rest on.

About
: land

Scope
: ideal-agent land (local route); every repository with a rust-toolchain file landed by it

Tracked by
: land-honours-the-pin


<a id="2026-12-09-land-is-the-rust-one-and-owns-its-cache"></a>
### 2026-12-09-land-is-the-rust-one-and-owns-its-cache

Date
: 2026-12-09

Brief
: land on PATH is ideal-agent land; the shell land and its tests retire; land owns ~/.cache/land and prunes it by age and size after each local landing

Decision
: Every session's land is ideal-agent land: lab-machine's [tools.land] installs ideal-agent's scripts/land (the shim that builds ideal-agent of its version once and runs its land); the default route stays github, a clone opts into the local route with git config land.route local. The shell bin/land, its tests/land-*.sh and the separate land-local name retire; the tests live on as Rust in ideal-agent's tests/land/ (one harness-less program that is also its fakes). land owns its cache: each entry (a clone's folder, a fetched toolchain) is stamped when used; at the end of each local-route landing what was unused for LAND_CACHE_DAYS (14) goes, then while the cache is over LAND_CACHE_LIMIT (8G) what was used least lately - never what the landing used, never what another landing holds by its lock; each removal and the total are said, and land --cache shows the cache.

Why
: The author's word, 2026-12-09T00:47Z ("Yes, switch"), answering the Top's question after 0.3.110 whether the Rust land-local becomes land. ~/.cache/land held 4.1 GB that day (ideal-agent 2.3 GB, tad-engine 742 MB, ideal-knowledge-base 565 MB, toolchains 574 MB) and nothing ever removed any of it: a limit with no owner (practice 48).

Rejected
: Keeping the shell land beside the Rust one: two programs to keep in step, its tests in shell (practice 21). A separate cleanup timer or a host job for the cache: a second owner of what land alone writes, and one that cannot know which entry a landing holds. Pruning at every landing of either route: the github route never writes the cache, and walking 4 GB on each landing costs time for nothing. Size alone, or age alone: age keeps a cache that grows within two weeks, size alone keeps a pin no repository asks any more until the limit bites.

About
: land

Tracked by
: land-replaces-the-shell


<a id="2026-12-09-names-said-at-the-act"></a>
### 2026-12-09-names-said-at-the-act

Date
: 2026-12-09

Brief
: The agreed session name and its link are said at the act - after start_session and a session's first message - and the lane-coordinator loads the title rule

Decision
: The agreed name and the link are said at the act, not only at the first prompt: a moment after start_session and hand_off_to_session (session-titled-at-start, every time) says the title ABBR--ROLE--DOMAIN--PURPOSE from ikb name, the handle ABBR, and set_session_title to fix a title that is not it; a moment after the first message, or start, of a session (peers-named-by-link) says a peer is named by its title linked [title](#local_ID), never in plain words or an old handle. The lane-coordinator, which starts builders and keepers, loads orchestrate-agents before it starts or briefs a session. Both moments are rows of data/moments.json: Claude's PostToolUse hook already meets every tool, so the adapter needs no change. Waiting on the author (backlog item names-held-before-start): practice 31 gaining the link; a guard refusing a start_session title not of four double-dash parts.

Why
: The author, 2026-12-09 (turn 2026-12-09-105216): use the names agreed and link agents when referring to them, and review how that reaches Claude's adapter. Research names-reach-the-adapter: practice 31 said once at the first prompt was gone by the start; the lane-coordinator never loaded the title rule; the link rule was in no way of ours.

Rejected
: A change to the adapter generator (src/adapter.rs) for this: the PostToolUse hook already meets every tool and moments are data, so nothing there is needed until a refusal is chosen; a refusing guard on start_session landed now (a new refusal on every role that starts sessions - the author's choice, offered); a check of outgoing prose for a peer named without its link (names in plain words cannot be told reliably, and a message has gone by the time PostToolUse sees it); a rule in each role card's text (the card carries practice 31 already - what lacked was its moment, as research ide-skipped-why found for the IDE rule).

About
: names-held-before-start

Research
: names-reach-the-adapter


<a id="2026-12-09-names-held-before-start"></a>
### 2026-12-09-names-held-before-start

Date
: 2026-12-09

Brief
: The guard refuses a start_session or hand_off_to_session title not of four double-dash parts, pointing to ikb name; practice 31 gains the linked name

Decision
: The guard refuses start_session and hand_off_to_session when the title given is not four parts split by two dashes, each part lowercase words joined by one dash (ABBR--ROLE--DOMAIN--PURPOSE); its refusal gives the form, an example and `ikb name --role R --purpose ID [--domain D]` to print it. A start with no title (a proposal started by its id) is let through. The adapter's PreToolUse matcher gains those two tools. Practice 31 gains the sentence: a session is named so wherever it is mentioned - by its title, linked where the place links sessions ([title](#local_ID)) - never in plain words or by an older handle. The moments of 2026-12-09-names-said-at-the-act stay: the title one now speaks only where a session started untitled by the guard's reach (another harness), the link one at the first message.

Why
: The author, 2026-12-09 (turn after 2026-12-09-105216): "Yes, both" to the two choices of backlog item names-held-before-start, relayed by the Top coordinator.

Rejected
: Checking ABBR against the other parts' initials (abbreviations in use, ikb, lpoco, rio, are not initials - the guard would refuse right names); checking PURPOSE against a record of the base (the start names no base, and a lane's purpose lives in its own); a refusal on outgoing prose naming a peer without its link (names in words cannot be told reliably).

About
: names-held-before-start

Research
: names-reach-the-adapter

Amends
: 2026-12-09-names-said-at-the-act


<a id="2026-12-09-one-lasting-owner-per-project"></a>
### 2026-12-09-one-lasting-owner-per-project

Date
: 2026-12-09

Brief
: One lasting owner per active project, titled ABBR--ROLE--DOMAIN--owner: it takes follow-ups by message, stays lean through subagents, renews by size, is archived when the project goes quiet.

Decision
: Amends 2026-11-17-experts-written-not-standing in one part: when a session ends. The expertise still lives in the rows; what changes is that each active project now has one lasting owner instead of a session per piece. (1) One owner per active project, its title fixed as ABBR--ROLE--DOMAIN--owner (ROLE the one the project needs - orchestrator for a project with several sessions, builder for one tool). It stays while the project has ranked work or follow-ups are likely, takes follow-ups and questions by message (practice 46's "the live agent that owns it"), and is archived only when the project goes quiet - not after each piece lands. A session started for one piece under another title still ends when its piece lands. (2) It stays lean: small things itself, heavy work - a build, a research, a review - through subagents, fresh contexts thrown away when they report, so that only their results enter its own. (3) It is renewed by size, not by task: it measures its own context (scripts/read-weight on its transcript, keep-the-start-light) and past 150 thousand tokens - its normal wake is after an idle hour, which is when keep-the-start-light already renews over 150k - it writes its hand-over into the project's PROJECT-how-it-stands row, and a fresh session takes the same title. That is practice 44's "a lasting role, not an immortal session". (4) Practice 47: the owner is named once, where every session entering the repository already reads it - its AGENTS.md **Owner** line (the role that keeps it, whichever session holds it), which now also gives the session title; others find the live session by that title in the session list and reach it by its id. The title, not the session id, is the record: ids change at each renewal, the title does not. Archived when the project goes quiet, the line says so ("no live session since DATE"); a repository without the line has no owner yet. The rest of the decision stands: rows over sessions, one writer per domain, questions by the record first, then the owner, then a short consult from the rows.

Why
: The author, 2026-12-09: "projects we are working on have standing agents that we need and we archive them only when we are sure we will not need them any time soon", then "Yes, write it". Ending sessions per piece made follow-ups churn, and the app refuses start_session in a turn woken by a peer or a timer, so each follow-up became a card waiting on the author (measured 2026-12-09: lab-machine and tad-engine follow-ups, with no owner to message). An idle session costs nothing. Waking one after more than an hour re-reads its context uncached, which is why it must stay lean - the 1000-1800-message sessions the amended decision measured are what a lean owner renewed at 150k never becomes.

Rejected
: Sessions kept forever (the costs the amended decision measured: thousand-message contexts re-read at full price after each idle hour, expertise lost at compaction, recall worse with length). A builder per piece (today's churn: each follow-up a new start, refused in a peer- or timer-woken turn, so a card waiting on the author). A launcher task that starts sessions from automated turns (it would dodge the app's safety check on starts nobody asked for). A new practice (practices 44, 46 and 47 already say it; only the decision's ending changes). A new file kind listing owners, or an Owner line in the how-it-stands row (AGENTS.md **Owner** already names each repository.s keeping role, and the session start shows it; a second place would be a second owner of the fact).

About
: organising-agents

Research
: expert-agents-written-not-standing

Amends
: 2026-11-17-experts-written-not-standing

Scope
: ideal-agent roles orchestrator and builder; skills orchestrate-agents, record-the-work, keep-the-start-light, lab-session-start; every repository's AGENTS.md Owner line


<a id="2026-12-09-releases-made-locally"></a>
### 2026-12-09-releases-made-locally

Date
: 2026-12-09

Brief
: A release-plz repository with no release workflow is released by land here: release-pr with land's token, the PR landed by its route, then release-plz release; crates.io token via cargo login

Decision
: A repository that keeps a release-plz config and no release-plz workflow is released by land on the lab machine (src/land/release.rs). After a landing (unless LAND_RELEASE says no), or on land --release: release-plz release-pr in a clone of origin's main kept in land's cache, on the branch main, with land's GitHub token as its git token; the release PR it opens is landed by the repository's own route like any change (the local route checks it and posts land/check); then release-plz release on the main it landed makes the tags, the GitHub release and cargo publish. The crates.io token is the author's: he places it once with cargo login (cargo's credentials.toml, mode 600); land asks only whether it is there (or CARGO_REGISTRY_TOKEN is set), never reads it, and without it leaves the release PR open and names the command, so main never holds a version that cannot be published. release-plz's copies and cargo's target stay under land's cache on disk, never in /tmp. A repository whose workflow releases it keeps the old way: the bot's release PR landed by GitHub's route, its held runs approved.

Why
: grenudi/one-research research github-as-a-mirror decided that GitHub is a mirror and releases are made on the lab machine; its backlog releases-made-locally (rank 3) was handed to argenv's lane, and the author said "Yes, start it" (turn 2026-12-09-132047), knowing one step needs a crates.io token he places himself. Measured 2026-12-08 (argenv research release-pr-ci-fails): the bot's release PRs had their CI held for approval (approval_policy first_time_contributors counts github-actions[bot] as a first-time contributor) and failing when the approval expired. A release PR opened with the token land holds is the token owner's, so its checks run with nothing held. release-plz's own behaviour read from its source (release_plz_core 0.43.0): release-pr refuses a detached HEAD and opens its PR against the branch it is on; it copies the project into TMPDIR; --output json prints {"prs": [...]} and {"releases": [...]}.

Rejected
: Keeping release-plz's GitHub workflow and approving its held runs from land (the author's fourth way of 2026-12-08): it works, but leaves the release on GitHub's runners with a repository secret, against github-as-a-mirror. A GitHub App or PAT secret for the workflow: a new secret on GitHub; the author chose no new secret on 2026-12-08 (argenv session log 2026-12-08-release-pr-runs-approved). Running release-plz release after every landing: it would ask crates.io each time for nothing; it runs only after a release PR landed, or on land --release (which also finishes a release whose publish failed). Running release-pr in a detached worktree: release-plz refuses it. A clone in the temporary folder: /tmp is a shared RAM tmpfs that filled on 2026-12-09. A timer that releases (as lpoco-host-releases lands bot release PRs every five minutes): a release follows the landing that causes it, in the landing's own run, signed by its lander; the timer is left to repositories whose workflow still releases them.

About
: land

Scope
: land; repositories released with release-plz (argenv first)

Tracked by
: releases-made-locally


<a id="2026-12-09-every-project-0bsd-said-once"></a>
### 2026-12-09-every-project-0bsd-said-once

Date
: 2026-12-09

Brief
: Every project of the author's is 0BSD, said once in its root; land refuses a change that adds a licence mark or a licence-annotation file

Decision
: (1) Each repository of the author's carries the 0BSD text in a root LICENSE and nothing else that speaks of a licence: the manifest's licence field says 0BSD where a registry needs one (Cargo.toml, package.json, our own PKGBUILD); no per-file licence or copyright line, no licence header, no licence-annotation file, no licence-checking script or CI step; a README says it in one line. (2) The canon states it as practice licence-said-once; ideal-agent applies it: land refuses a change whose own diff adds REUSE.toml or a file under .reuse/ or LICENSES/, or a line that begins, after a comment leader, with an SPDX licence or copyright mark (patch files excepted) - LAND_LICENCE_MARK_OK=1 lands others' code keeping its terms. (3) Others' code - forks, copies of others' projects, files headed to an upstream under its terms, vendored files, packaging of others' software - keeps the terms it came with.

Why
: The author: 0BSD, one short notice in a project's root, and enough. 0BSD asks nothing of whoever takes the work - no notice to keep - so a per-file mark carries nothing and a tool that checks marks checks nothing.

Rejected
: A check in each repository: a licence tool in every repository; the refusal lives once, in land.

About
: land

Scope
: every repository land lands (the refusal), the author's repositories on GitHub (the licence), ideal-agent's land and plugin, the software-engineering canon


<a id="2026-12-09-land-reads-the-default-branch"></a>
### 2026-12-09-land-reads-the-default-branch

Date
: 2026-12-09

Brief
: land and branch work on the repository's default branch, read from git's origin/HEAD - main, master or dev - never a typed main

Decision
: Wherever land (src/land) and branch (scripts/agent-env) said main, they say the repository's default branch: what refs/remotes/origin/HEAD points to (git symbolic-ref --short), git's own record of the remote's default, set at clone. When a clone lacks it, `git remote set-head origin --auto` asks the remote over git's protocol once and keeps the answer; when neither answers, main. One function in land's proc.rs (default_branch) gives it; every fetch, rev-list range, merge-base, pull request base, push to the default's ref, back-at-default checkout, refusal text and release step takes it from there. Proven on a master repository before the held 0BSD batch lands.

Why
: b-ia-zbe--builder--ideal-agent--zero-bsd-everywhere, 2026-12-09: on grenudi/all-tasks (default master) land pushed the branch and stopped at gh pr create (ambiguous argument origin/main...BRANCH); 61 of the author's repositories default to master and 2 to dev, 50 in the 0BSD batch, held until land handles them. git sets origin/HEAD at clone; git remote set-head --auto and ls-remote --symref read it over git, without GitHub's REST budget (practice 36).

Rejected
: gh repo view --json defaultBranchRef per landing (a GitHub API request each time where git already holds the answer; practice 36). Renaming the 61 master repositories to main (outward, changes others' clones and links; the author's call, not a fix for land). A --base flag (every caller would type what the repository already says). Treating master like main by name only (dev and any other default still fail).

About
: land

Scope
: land in every repository it lands; branch in scripts/agent-env


<a id="2026-12-10-a-coordinator-watches-by-a-sleep"></a>
### 2026-12-10-a-coordinator-watches-by-a-sleep

Date
: 2026-12-10

Brief
: A session watches the work it started by keeping one background sleep while that work is in progress; a Stop hook names a missing sleep, never what a wake means

Decision
: A session that started work - side sessions, background jobs - watches it itself: while any of it is in progress it keeps ONE background `sleep 900` (Bash run_in_background, so messages from the author and agents still arrive); when the sleep ends it looks around - its linked sessions' state and last activity, background jobs hanging after a session's turn ended (a docker or shell job idle at 0% CPU) - nudges what stalled, and starts the next sleep; with nothing in progress it starts none. What a wake means stays its judgment. Reliability: the Stop hook (src/watch.rs) blocks a turn's end once per state, with one line, when the app's last "Linked sessions now" note in the transcript shows a session it started working or starting and no `sleep` process runs under the session's own claude process (read from /proc, offline). It is read off the act of starting work, not a Role line: the Top runs with none, and no kept session is a coordinator (practice 28). The coordinator card and orchestrate-agents say the way in a few lines.

Why
: The author, 2026-12-10: "remake cto nudger, but more genereal ... its only purpose is to nodge you every 15 minutes"; "would it be cheaper on tokens ? for you just to run interruptable ... sleep command"; "Yes, switch"; "maybe it would be even easier to make it into a plugin so it works reliably ?"; "Yes, build it". The app already wakes a session when a side session it started ends a turn; the watch only catches hangs and sessions stuck mid-turn (the Lem proof hang of 2026-12-10: a docker job idle at 0% CPU after its session's turn ended), and costs only the watcher's own wake. Measured 2026-12-10: a background sleep is a process under its own session's claude process (one per session), so a hook can see it; the Top's note lists each linked session as idle, working, starting or done.

Rejected
: A scheduled nudger (the top-waker: a scheduled task starting a session every 15 minutes to nudge the Top): it knew the specifics of each lane, ran whether or not work was in progress, had to be switched off and on by hand, and each run was a whole session start - more tokens than a sleep in a session already holding its context. A memory note alone (the Top's top-waker-on-while-work-runs): it holds only while the Top remembers to read it; the author asked for it to work reliably. A marker file the loop writes (one more thing to keep true; the process itself is the fact). Gating the hook on Role: coordinator (no running coordinator has that line kept; the role is read off the work). The hook deciding what a wake should do (that is the coordinator's judgment; the hook only checks the sleep exists).

About
: coordinator-watch

Scope
: every session that starts work (the Top, lane coordinators, orchestrators); ideal-agent's Stop hook, the coordinator card, orchestrate-agents

Tracked by
: coordinator-watch


<a id="2026-12-10-no-background-job-without-an-end"></a>
### 2026-12-10-no-background-job-without-an-end

Date
: 2026-12-10

Brief
: No background job without an end: the guard refuses a run_in_background Bash command unless each of its simple commands ends by itself - under timeout DURATION, a sleep, or a quick builtin

Decision
: A Bash call with run_in_background: true passes the guard only when every simple command in it is bounded: `timeout [-k GRACE] DURATION ...` (after any variable assignments), a `sleep`, or a quick command that ends at once (cd, export, echo, printf, true, test, mkdir, date, pwd, source of agent-env and the like; `docker stop|kill|rm` to end a container). Anything else is refused with one line naming the unbounded command and how to bound it. A container: `timeout` ends only the docker client, so a background `docker run` is named and cleaned up in the same command - `timeout -k 30s 30m docker run --rm --init --name N ...; docker rm -f N` - the client's end then ends the container. Foreground commands are untouched (the harness bounds them, 10 minutes at most). Sibling of 2026-12-10-a-coordinator-watches-by-a-sleep: that one watches sessions a session started; this one gives every job an end, for agents that only run jobs (practice 48: whatever runs has an end; practice 24).

Why
: The author, 2026-12-10: "what if we suggest to ideal-agent for all agents to have nudge wait the same way ?", then on the Top's answer (bound every background job instead), "Yes, build it". The case: 2026-12-10 the Lem builder's proof (docker run ... prove.sh, run_in_background) hung after its SDL2 step at 0% CPU; the builder's turn had ended and nothing would wake it; the Top found it by hand. A bounded job ends, and its end wakes the session that started it (the harness notifies on exit).

Rejected
: A watch sleep in every agent (the coordinator watch for all): an agent that only runs jobs would pay a wake every 15 minutes to look at one job whose end can be built in. A default timeout wrapped around every background command by the hook (a hook cannot rewrite the command; and the right bound is the job's own). Refusing only docker or only long programs by name (a list of what hangs is never whole; a list of what ends at once is short and safe). Exempting land (its waits are bounded, but its local make land-check is not; it runs in the foreground anyway).

About
: bounded-background-jobs

Scope
: every session's Bash calls with run_in_background; ideal-agent's guard

Tracked by
: bounded-background-jobs


<a id="2026-12-23-land-is-a-tool-alone"></a>
### 2026-12-23-land-is-a-tool-alone

Date
: 2026-12-23

Brief
: land becomes a crate of its own in ideal-agent's repository (library and the binary land), had without the rest of ideal-agent; ideal-agent depends on it

Decision
: Amends 2026-12-09-land-is-ideal-agents-verb in one part, a separate binary: land (src/land.rs and src/land/) moves into a crate of its own in ideal-agent's repository, a workspace member beside the shell reader's crate (item shell-reader-own-crate), with a binary land and its tests (tests/land). It takes from ideal-agent only what it uses: the idea marks (realises!) move to a crate both use, or land keeps its own; default_branch and default_branch_here live in land's crate, and ideal-agent's guard and session_work depend on land's crate for them. One repository, one tag, one release: the versions move together, so there is still one thing to pin. scripts/land installs the land binary alone (cargo install --bin land at the tag), and lpoco-host, lpoco-lab and lab.toml's [tools.land] take land without the rest. The rest of the decision stands: land is the verb every session uses, its two routes, its shim.

Why
: The canon's principle a-tool-needs-no-bundle (source martin-design-principles-and-patterns), newer than the 2026-12-09 decision; the steward s-d-tabp--steward--docs--tools-and-bundles-picture (linux-phone-oco/docs upstream item land-is-a-tool-alone; research all-tools-as-they-are), 2026-12-23: lpoco-host, lpoco-lab and every session run land, but it comes only by building all of ideal-agent. Measured that day: land's files take only the idea marks from the crate, and guard.rs and session_work.rs use its default_branch_here - so the cut is clean in one direction. The 2026-12-09 reason against a second binary was a second program to build and pin; a workspace keeps one repository, one tag and one pin, so that cost is gone.

Rejected
: Keeping land inside ideal-agent's one binary (every land user builds and pins the guard, the hooks and the adapter it never runs; the principle a-tool-needs-no-bundle). A repository of its own for land (two releases and two pins where one workspace gives one; land and the guard share default_branch and move together). A second binary in the same crate (it would still build the whole crate and its dependencies).

About
: land

Amends
: 2026-12-09-land-is-ideal-agents-verb

Scope
: ideal-agent's repository (a workspace); land's users: lpoco-host, lpoco-lab, lab.toml [tools.land], every session's scripts/land

Tracked by
: land-is-a-tool-alone


<a id="2026-12-23-four-things-wait-on-the-author"></a>
### 2026-12-23-four-things-wait-on-the-author

Date
: 2026-12-23

Brief
: What waits on the author is one of four: hands nothing else replaces, money, a post in his name, a word on direction; the coordinator reads the work, not only the report

Decision
: Every role: a wait on the author is one of four things - his hands where nothing else replaces them (witness included), money, a post or send in his name, a word on direction. Anything else is looked into, designed by our ways, done, and told after. The standing bounds stay: a write that cannot be undone or risks a resource's recovery, and his settings, permissions and keys, are not ours to take. The coordinator: reads the work itself - the diff, main, the run's files - before passing a result on, never only the report; sweeps the queues for waits on the author and dissolves those that are not his; when a premise falls (a visit, a pause, a decision), goes after everything that rested on it.

Why
: The author's turn of 2026-12-23 (relayed by the Top): the coordinator's most important role is to coordinate, to look at what agents worked on and how rather than take their word, and agents should not stall awaiting him for what they can research, look around and design. The case: 40 open items of the phone lanes marked as waiting on him, most from before the tools that made him unnecessary; and the Top passed on 'you run this command' from an old plan without asking why.

Rejected
: A rule per wait (each item asked of him one by one): the cause is the reading, not the items. A list in each card of what is his beside the coordinator's longer one: one short line, the same four, so no card drifts. Dropping the standing bounds (irreversible writes, his settings and keys): those are safety bounds, not waits to dissolve.

About
: organising-agents

Amends
: 2026-11-19-attended-one-command-away

Scope
: every role card; the coordinator's most of all


<a id="2026-12-23-a-subagent-keeps-no-role-of-its-parents"></a>
### 2026-12-23-a-subagent-keeps-no-role-of-its-parents

Date
: 2026-12-23

Brief
: A subagent's hook events change nothing of its parent's kept role: it reads its own card, and a role once kept is changed only by the session itself

Decision
: A hook event with an agent_id is a subagent's: it carries its parent's session_id, so start, role and precompact write none of the parent's state or whole-text files - the subagent reads its own card (its agent_type), its whole-text files named SESSION-AGENT_ID. And after a session's startup, an agent_type never replaces a role already kept, so even an event without agent_id cannot re-role the parent. claude --agent ideal-agent:ROLE at startup still keeps its role.

Why
: Seen 2026-12-23 by the Top Coordinator: its state read 'role builder' after its compaction. Cause, to the second: its builder subagent ac2dfa55e9511f81f compacted (compact_boundary 11:08:50Z), its SessionStart carried the parent's session_id and agent_type ideal-agent:builder, and start()'s 'started as a role' branch kept it. Surya's coordinator e549e367 the same at 12:57:22Z. Real events show agent_id: ide-hint's marks are named SESSION--AGENT_ID from live subagent events.

Rejected
: Keying the state by transcript_path: one more field to trust, and agent_id already names the subagent. Refusing every agent_type after startup: a subagent without a card still needs no state, and a role subagent still needs its own card rendered.

About
: hooks

Amends
: 2026-11-17-roles-as-agent-cards

Scope
: ideal-agent's start, role and precompact hooks; every session that runs role subagents

Tracked by
: subagent-keeps-parent-role


<a id="2026-12-23-a-usage-limit-is-no-stop"></a>
### 2026-12-23-a-usage-limit-is-no-stop

Date
: 2026-12-23

Brief
: A usage limit is no instruction to stop: write where it stands, sleep in the background to the reset, go on by itself; never wait for his continue

Decision
: A session hit by a usage limit commits and writes where it stands with what is left, starts one background sleep until the reset the warning names, and when it wakes (or a message comes after the reset) goes on as if nothing was said to stop. It never waits for the author's 'continue'. Carried by lab-session-start, which every session reads at its start and after each compaction.

Why
: The author, 2026-12-23 (relayed by the Top): holding agents by his continue is unnecessary; a limit stop is not his intent. The Top does the same from now on.

Rejected
: A scheduled task per session to wake it: one more thing with no owner and no end; the sleep ends by itself. The line in each card: one place every session reads keeps it from drifting.

About
: organising-agents

Scope
: every long-lived role; lab-session-start

Tracked by
: limit-is-no-stop


<a id="2026-12-23-generated-files-are-never-merged-by-hand"></a>
### 2026-12-23-generated-files-are-never-merged-by-hand

Date
: 2026-12-23

Brief
: Rows merge by union and generated pages by regeneration, in git as in land: ikb lays .gitattributes, land settles every file marked generated and rebases itself

Decision
: ikb lays, in every base that declares make land-regen, a marked part of .gitattributes: data/*.json merge=union and its generated pages merge=binary. land keeps settling a rebase as it does (rows kept, pages taken from main and regenerated) and reads the attributes too, so a file marked merge=binary or linguist-generated is settled like a page; a conflict in any other file stops land as today. On a merge-tree conflict land rebases once itself before refusing. A row changed on both sides survives twice under union, and tad check fails on the duplicate key - loudly, never as markers in JSON.

Why
: ikb's owner, 2026-12-23 (the Top asked): walleye's triage replayed five conflicts in docs/backlog.md by hand. land already settles these in its own rebase (since lab-machine PR 79), so the gap is the rebase done by hand and the merge-tree refusal that sends a session to one; union settles rows there too, and binary keeps anyone from hand-merging a page.

Rejected
: Only land's step: hand rebases still meet markers in rows and pages. Only .gitattributes: a base without land's regeneration would be left with marker-less page conflicts. merge=binary on all of docs/**: a hand-written page under docs/ would then never merge; the marked part names the generated pages only.

About
: land

Scope
: every tad base (ikb lays .gitattributes); land

Tracked by
: land-settles-marked-files


<a id="2026-12-23-rows-are-never-merged-by-union"></a>
### 2026-12-23-rows-are-never-merged-by-union

Date
: 2026-12-23

Brief
: No merge=union on data/*.json: only generated pages are marked merge=binary; a row conflict stays visible, and land settles only rows both sides added

Decision
: ikb lays only the generated pages' merge=binary mark, not data/*.json merge=union. land settles a row conflict only where both sides added rows; a row removed on one side and changed on the other stops it as a real conflict.

Why
: ikb's owner tested union, 2026-12-23: a row removed on one side and changed on the other comes back without a conflict. land's own settling of rows has the same flaw.

Rejected
: union with tad check catching duplicate keys: a returned row has one key, so nothing catches it.

About
: land

Amends
: 2026-12-23-generated-files-are-never-merged-by-hand

Scope
: every tad base (ikb lays .gitattributes); land

Tracked by
: land-rows-stay-removed


<a id="2026-12-23-rows-settle-three-way-by-line"></a>
### 2026-12-23-rows-settle-three-way-by-line

Date
: 2026-12-23

Brief
: land settles a rows conflict line by line against its base: only a row neither side kept is a real conflict

Decision
: In land's rebase, a data/*.json conflict is re-marked with its base and settled per line: a base row on both sides stays, a base row gone from one side goes (that side removed or changed it), each side's new rows come in once; a base row gone from both sides stops land as a real conflict. Never union.

Why
: The review of the first cut (2026-12-23): settling only where both sides added refused ordinary neighbouring changes - main edits r2 while the branch adds r3 beside it - since git's diff3 puts them in one hunk. The three-way rule settles those and still refuses a row removed on one side and changed on the other, and a row changed on both.

Rejected
: Only pure additions: refuses ordinary work. A merge by key: tad's to give, raised with its owner.

About
: land

Amends
: 2026-12-23-rows-are-never-merged-by-union

Scope
: land

Tracked by
: land-rows-stay-removed


<a id="2026-12-23-a-check-passes-only-by-its-conclusion"></a>
### 2026-12-23-a-check-passes-only-by-its-conclusion

Date
: 2026-12-23

Brief
: land merges only on checks whose newest conclusion is success, skipped or neutral on the head it checked, judged after the wait and again before each merge try

Decision
: The end of gh pr checks --watch is not land's verdict. After it, land reads the PR's statusCheckRollup and judges the newest entry of each check (by kind, name and workflow, by startedAt): it passes only by a conclusion of success, skipped or neutral (a status: success); queued, in progress, cancelled (a re-run may follow), unknown, or a check seen at an earlier read and gone now is a wait (bounded: 30 looks of 10 s, then a refusal); failure, timed out, startup failure, action required or stale is a refusal. What it judged - the head and every check seen - is handed to the merge: before the plain try and again before the --admin try, the rollup is read and judged on that same head, and the merge carries --match-head-commit. The PR's head must be the commit land checked here (git rev-parse HEAD), so a push by another during the wait is never landed.

Why
: lab-tools #890, 2026-12-23 (land 0.3.124): its check 'build, test, lint' stalled, its run was cancelled and its job re-run, and land said 'checks passed' and merged at 15:32:11Z while the check was IN_PROGRESS again: gh's watch counts a cancelled check as neither failed nor pending. The Top: 'every check passed' is the one promise land makes. The programmer's review reproduced three more ways past a first cut - a moved head with no checks yet, the --admin retry unread, one check missing - and a superseded failed run refusing a PR whose newest checks passed.

Rejected
: Treating cancelled as failed: a person's cancel-and-re-run (as in #890) would refuse a landing that then passes; a bounded wait is enough. Reading only at the end of the wait: a re-run can start before the merge. Judging every entry of the rollup: an old failed run of an edited title would refuse for ever.

About
: land

Scope
: land's GitHub route: every repository landing through it

Tracked by
: land-merges-on-a-rerun


<a id="2026-12-24-purpose-before-rules"></a>
### 2026-12-24-purpose-before-rules

Date
: 2026-12-24

Brief
: Every role holds a purpose before rules: one short core above every card, a purpose each session writes in its own words and gets back first, questions to agents first

Decision
: One core (src/core.md), rendered at the top of every card and said first by the start hook for every session: ask what it is for, for whom, how it really is and why it got so; the best way by our ways, checked against the purpose, said; ways give way to purpose, bounds never do - a bound is crossed only on the author's own words for that step, quoted as said, one that seems wrong is raised; a question is found out first, then asked of the agent who knows (owner, lane coordinator, the Top); only his hands, money, a post in his name, a word on direction or his word on a bound reach him, through the Top, as a finished matter; in a talk he leads, talk with him; what can be undone, nobody needs held and breaks nothing others stand on is done and told after. Bounds listed once beside it. Card lines the core says are taken out. Each session keeps a purpose file in its own words (what it is for, for whom, what best looks like, what it understood, what it no longer believes - a help, not a form), renewed at natural pauses, given back first after a compaction and at a hand-over by name. A note, never a refusal, when a session with a role other than a coordinator's asks the author a question. The drift round reads a sample of turns for it and reports examples.

Why
: The author, 2026-12-23 and 24 (four turns): agents hold understanding of purpose, not instructions; the gate is quality, not his word; agents talk to each other first; purpose hygiene that survives compaction. The Top's design review (2026-12-24): bounds need their edge (surya's coordinator was right to refuse an erase on a relayed word), 'breaks nothing others stand on', 'why did it get so', talks he leads, shorter. Two blind readers given only the core handled the router-address leak (fix the cause, no question), the archiving (do it, tell after) and the relayed erase (refuse, ask for his own words) as meant; both asked whether his word lifts a bound, so the core says so. Outside: OpenAI's ExecPlan keeps a self-written purpose renewed at stops; only a SessionStart compact hook's output returns by mechanism after a Claude Code compaction; goal-drift research suggests renewing at pauses, not at compaction.

Rejected
: The core as one more practice or a skill: read only when loaded, and subagents would miss it. A refusal at a question to the author: another gate; the drift round measures instead. A Stop hook reading a final '?': misfires on questions to peers. A fixed purpose form: a session that says it better in five sentences should.

About
: organising-agents

Amends
: 2026-12-23-four-things-wait-on-the-author

Scope
: every role: cards, subagents, scheduled runs; ideal-agent's start, precompact and guard hooks; the patrol's drift round

Tracked by
: purpose-first


<a id="2026-12-24-scripts-land-installs-the-land-package-by-name"></a>
### 2026-12-24-scripts-land-installs-the-land-package-by-name

Date
: 2026-12-24

Brief
: scripts/land installs the land package by name from the tag: cargo install --git URL --tag vX land

Decision
: Amends 2026-12-23-land-is-a-tool-alone in one part, the install wording: scripts/land installs land by naming its package - cargo install --git https://github.com/grenudi/ideal-agent --tag vX land - into ~/.local/share/land/X, not cargo install --bin land. The package, because --bin alone is refused while the workspace has several packages with binaries. LAND_BIN, which names the program the shim runs instead, replaces IDEAL_AGENT_BIN. The rest of the decision stands.

Why
: Measured 2026-12-24 on the commit that added the land binary (v0.3.146's content): cargo install --git with --bin land and no package stopped with 'multiple packages with binaries found: ideal-agent, land'; naming the package land installed land 0.3.146 and nothing else.

Rejected
: --bin land alone (cargo refuses it in a git source with two packages that have binaries). --bin land beside the package name (the package has one binary: the flag adds nothing).

About
: land

Amends
: 2026-12-23-land-is-a-tool-alone

Scope
: scripts/land and whoever installs land from ideal-agent's repository: lab.toml [tools.land], lpoco-host, lpoco-lab, every session

Tracked by
: land-is-a-tool-alone
