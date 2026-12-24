<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="release-binaries"></a>
### Prebuilt ideal-agent binaries, so the hooks hold on a machine without cargo

Status
: open

Note
: The plugin builds ideal-agent from its source with cargo at the first session start (scripts/ideal-agent); a machine or cloud session without Rust gets no guard and is told so. Next: a release workflow (release-plz and musl builds, as tad-engine has) and scripts/ideal-agent fetching the pinned release with its checksum before falling back to cargo.

About
: hooks

Opened
: 2026-11-17


<a id="guard-stop-unlanded"></a>
### A Stop hook: a turn does not end with unlanded changes in a place the session worked in

Status
: done

Note
: ideal-agent stop (src/stop.rs, places from src/session_work.rs) and hooks.json Stop: a place the session wrote in with changes not committed or commits not on origin/main keeps the turn going once ({"decision":"block"}) naming them - land, or say why they stay; the same state once, never while stop_hook_active. Test a_turn_ending_with_unlanded_work_is_kept_going_once (a real repo). Live: proven on the session that built it once 0.3.102 is installed.

About
: hooks

Opened
: 2026-11-17


<a id="session-start-size"></a>
### The session start says less: its output is about 20 KB

Status
: done

Note
: Done 2026-11-17: the session start prints each practice's words without its reason (22.5 KB to 13.9 KB, measured on main with scripts/start-weight); the reasons are one command away (lab-agent guide, scripts/ideal-agent practices). Kept by practice 45-keep-the-start-light.

About
: housekeeping

Opened
: 2026-11-17


<a id="devlab-reads-commands-here"></a>
### devlab's guard reads shell commands with ideal-agent's reader instead of its own copy

Status
: done

Note
: Done 2026-11-17 by orchestration: devlab's guard uses ideal_agent::shell::{simple_commands, unwrapped}, pinned in devlab/Cargo.toml at rev 5967ea8 (read back from lab-tools' main); its own copy is gone. A quoted here-document naming the phone's address passes, a real ssh there is refused. When the reader changes here, devlab takes it by bumping the rev.

About
: hooks

Opened
: 2026-11-17


<a id="move-in"></a>
### Move the general agent know-how here and retire the old places with a pointer

Status
: done

Note
: Done 2026-11-17, each read back from main: ideal-agent #1 and #2; lab-tools #65 (devlab guard keeps only the phone's rule; installed; the lab's settings keep only its PreToolUse hook); lab-agent #218 (guide reads the practices here, built-in copy refreshed, oco-agent/skills retired with a pointer; installed); docs #159 (briefs keep their domain and name the skills; decisions for lab-tools and docs); marshall-oco #32 and ecosystem #159 gather ideal-agent; ocoeco #456 and ecosystem #160 repoint the links to the practices; the observatory's design/data/practices.json retired with a pointer. The plugin is installed on the lab (user scope) and proven live in a fresh session: practices and inbox at start, push to main and pip refused by ideal-agent guard, a branch push and grep python allowed, ssh to the phone refused by devlab guard, a quoted here-document allowed, all eight skills and the researcher listed. The old ~/.claude/skills links are in ~/.claude/backups/skills-links-before-ideal-agent.

About
: ideal-agent

Opened
: 2026-11-17


<a id="follow-ideal-knowledge-base"></a>
### ideal-agent follows grenudi/ideal-knowledge-base, as its second follower

Status
: done

Note
: Done 2026-11-17: follows idealkb 0.1.0 (idealkb.toml), about on every record, subjects table with references rules (decision 2026-11-17-follows-ideal-knowledge-base).

About
: knowledge-base

Opened
: 2026-11-17


<a id="sources-by-back"></a>
### Move the sources' 'Made by ...' back into by, once idealkb v0.3.0 is pinned

Status
: done

Note
: Done 2026-11-17: idealkb 0.3.0 is pinned and declares by; the three 'Made by ...' prefixes are back in by (lava-scheduler, ci-tron-introduction, pmos-hw-ci-status).

Waits
: the idealkb pin moving to 0.3.0

About
: knowledge-base

Opened
: 2026-11-17


<a id="practices-short-at-the-start"></a>
### Proposed to the author: the session start shows each practice's first sentence only

Status
: done

Note
: Done 2026-11-17 at the author's word: the session start prints first sentences (decision 2026-11-17-the-start-reads-first-sentences).

Waits
: the author

About
: housekeeping

Opened
: 2026-11-17


<a id="measure-start-without-connectors"></a>
### Measure the next keeper's first turn without Gmail and Claude Docs

Status
: open

Note
: Before: surya-keeper-2 (started by hand) first turn 81,280 tokens, 33.5 KB read before acting. A first 'after' (waker run 45833ff5, 12:33 UTC): first turn 75,649, 39.1 KB read before acting (devlab start 10.8 KB, the phone queue asked 5 times ~13 KB, a tad sql 5.1 KB), first act 26 min in (a permission prompt). Not yet comparable: that run began before Gmail and Claude Docs were turned off, and the scheduled runs measured earlier started at 73.5-75.6k too - a scheduled run's system part is smaller than a hand-started session's. Next: a keeper started after the connector change, by the same route as its before, measured with read-weight.

About
: housekeeping

Opened
: 2026-11-17


<a id="measure-a-role-start"></a>
### Measure a role-named session's first turn with read-weight on plugin 0.3.0

Status
: in-progress

Note
: keeper-6 had no Role line (every practice at the first prompt): 80,864 tokens, as before. The clean after is surya-keeper-7, started with Role: keeper; orchestration measures it.

Waits
: plugin 0.3.0 installed on the lab and a session started with a Role line

About
: housekeeping

Opened
: 2026-11-17


<a id="briefs-name-their-role"></a>
### linux-phone's briefs name their role and drop what the card says

Status
: done

Note
: docs #230: every brief names its role, Name and Also practices; trimming is orchestration's.

Waits
: orchestration's word

About
: organising-agents

Opened
: 2026-11-17


<a id="briefs-drop-oco-work"></a>
### linux-phone's briefs drop . oco-work and OCOECO_BY for Role and Name lines

Status
: done

Note
: docs #230: no brief says . oco-work, OCOECO_BY or landit.

Waits
: orchestration's word

About
: organising-agents

Opened
: 2026-11-17


<a id="skills-listed-per-role"></a>
### Which skills and plugins a role's session lists at its start

Status
: done

Note
: The author chose skillOverrides name-only for the 33 unused skills (research claude-code-skill-overrides); the after is backlog measure-skill-overrides.

Waits
: the author's word on his settings

About
: housekeeping

Opened
: 2026-11-17


<a id="lab-agent-1-token-neutral-path"></a>
### lab-agent retires 1: the token to a neutral path

Status
: done

Note
: Done 2026-11-17: token at ~/.config/ideal-agent/token (600), old path a symlink to it; land, agent-env and the 2 pins units read the new path (lab-machine PR 29, this change). oco-agent and oco-* tools stay on the symlink until step 2. lab-agent-free count 34 -> 28 (the rest are other steps: src, skills, units, setup, devlab).

About
: organising-agents

Opened
: 2026-11-17


<a id="lab-agent-2-ocoeco-timers-stop"></a>
### lab-agent retires 2: stop the oco timers

Status
: done

Note
: Done 2026-11-18 by the author's word (turn-2026-11-18-lab-agent-timers-and-keep-awake): oco-agent-shadow, oco-say-what-is-new and oco-ask-to-observe timers disabled and stopped (systemctl --user disable --now; the unit files stay). list-timers shows no oco-* timer. lab-agent-update.timer goes with the daemon (step 7).

About
: organising-agents

Opened
: 2026-11-17


<a id="lab-agent-5-inbox-guide-out-of-the-start"></a>
### lab-agent retires 5: the session start without lab-agent inbox

Status
: done

Note
: Done 2026-11-18 (author: the ntfy inbox is not carried anymore): the plugin's session start no longer runs lab-agent inbox, its practices line and the skill name scripts/ideal-agent practices, practice 04 says messages arrive in the conversation. The linux-phone-oco briefs' 'lab-agent guide' words are lab-agent-7. lab-agent-free 28 -> 22.

About
: organising-agents

Opened
: 2026-11-17


<a id="lab-agent-6-root-exec-grant"></a>
### lab-agent retires 6: root for devlab and setup without lab-agent

Status
: in-progress

Note
: Grant revoked 2026-11-18 ~14:49 by the author (lpoco-host revoke now): /etc/sudoers.d/lab-agent is gone and sudo -n lab-agent root-exec asks for a password (checked). No standing root: lpoco-host prepare now runs each root command behind sudo with his password. The guard no longer unwraps lab-agent root-exec (ideal-agent 0.3.43). Waits only on the author's rerun of lpoco-host prepare now for the per-device helper (lpoco 0.14.2).

About
: organising-agents

Opened
: 2026-11-17


<a id="lab-agent-4-board-notify-to-curl-and-backlog"></a>
### lab-agent retires 4: devlab watch to curl and a backlog row

Status
: done

Note
: Done 2026-11-18, by the author's word (turn-2026-11-18-lab-agent-board-alerts-not-needed: not needed, nothing replaces it, the concept is not carried): devlab watch files no board task and sends no alert, its verdict is a journal line (lab-tools PR 152, merged; in use after the next lpoco release and prepare). The board's 40 stale items are left to die with the daemon. Replaces the curl-and-backlog-row plan.

About
: organising-agents

Opened
: 2026-11-17


<a id="measure-skill-overrides"></a>
### Measure a fresh session's skill listing after the name-only overrides

Status
: open

Note
: read-weight on the first session started after 2026-11-17 17:00 UTC: skills listed, bytes, first-turn tokens; compare with 44 skills, 22,455 B, ~80k tokens. Then supersede claude-code-skill-overrides with the number.

About
: claude-code

Opened
: 2026-11-17


<a id="canon-one-source"></a>
### The author's canons as one source: software-engineering-canon, the playbook, design-canon

Status
: open

Note
: About ten rules repeat across software-engineering-canon, ideal-project-playbook and design-canon (likely an earlier version); ideal-agent practices 22, 23, 43 repeat canon ids too. Next: the author's word on retiring design-canon; link overlaps by id rather than restate (upstream items to the canon's owner).

Waits
: the author's word on design-canon

About
: practices

Opened
: 2026-11-17


<a id="ideal-agent-follows-idealkb"></a>
### ideal-agent's base follows idealkb past 0.5.0

Status
: done

Note
: Followed 0.5.0 -> 0.14.0 (2026-11-18); the class lines are in session log 2026-11-18-ideal-agent-follows-idealkb-0-14.

About
: knowledge-base

Opened
: 2026-11-18


<a id="lab-agent-0-five-words-from-the-author"></a>
### lab-agent retires 0: the five words only the author can give, asked once

Status
: done

Note
: Closed 2026-11-18: all five answered. 2 (oco timers): unwanted, stopped. 3 (keep-awake): only the build's own unit holds the lab awake, designed from lpoco's one roof. 4: board and phone alerts not carried. 5: the ntfy inbox not carried. 6: the root grant viewed from lpoco's one roof (research 2026-11-18-lpoco-root-from-one-roof), direction waits on his word. His words: marshall-oco/conversation turns turn-2026-11-18-lab-agent-*.

Waits
: the author

About
: organising-agents

Opened
: 2026-11-18


<a id="lab-agent-7-briefs-name-no-lab-agent"></a>
### lab-agent retires 7: linux-phone-oco briefs and docs stop naming lab-agent guide and runs

Status
: open

Note
: Proof: in linux-phone-oco main checkouts 'lab-agent guide' and 'lab-agent runs' find nothing outside dated records; the root prefix constant is the only live string left until lab-agent-6.

Blocked by
: lab-agent-5-inbox-guide-out-of-the-start

About
: organising-agents

Opened
: 2026-11-18


<a id="landed-by-trailer"></a>
### land keeps who landed: a Landed-by: trailer

Status
: done

Note
: Not needed: GitHub's squash keeps the run's name as Co-authored-by; who-lands reads it (decision 2026-11-18-a-run-signs-as-role-and-run).

Waits
: land's owner

About
: organising-agents

Opened
: 2026-11-18


<a id="land-refuses-a-dirty-rebase"></a>
### land's rebase refuses while the clone holds uncommitted work

Status
: open

Note
: From the class question 2026-11-18-uncommitted-work-reset-away: as agent-env's branch does. land is lab-machine's (lab-agent-token-path keeps it).

Waits
: land's owner

About
: organising-agents

Opened
: 2026-11-18


<a id="canon-attention-principle"></a>
### software-engineering-canon: a principle for converging tools that ask only on a change

Status
: done

Note
: Landed 2026-11-18 in software-engineering-canon #36: principle converge-and-ask-only-on-change, three sources opened; the canon no longer exports ocoeco glimpses (which made land ask a retired route). write-code-by-the-canon names the id.

Waits
: the author, who keeps the canon

About
: practices

Opened
: 2026-11-18


<a id="shell-past-glue-into-rust"></a>
### Move ideal-agent's scripts that are past glue into the Rust program

Status
: done

Note
: Closed without doing: dropped on the author's word (decision 2026-11-19-existing-shell-stays) - existing shell stays as it is unless a real need comes.

About
: practices

Opened
: 2026-11-19

Rank
: 20


<a id="role-start-brief-whole"></a>
### The role start hands the brief over whole from origin/main: a per-session file with its commit, the start's output under the app's cap

Status
: done

Note
: Done in 0.3.63: the brief is written to ~/.local/state/ideal-agent/sessions/SESSION.brief.md, headed by its path and main's commit; the start prints a pointer and the first paragraph past the title and head. Measured with linux-phone-oco's briefs: builder 5.7 KB, keeper 6.7, coordinator 8.3, patrol 7.4, orchestrator 7.5 (cap 10,000); each file equals origin/main's. From linux-phone-oco/docs upstream item role-start-brief-whole.

About
: hooks

Opened
: 2026-11-19

Proof
: brief test: a 20 KB brief prints under 2 KB and the file holds it whole; live: five roles' starts under the cap, the file equal to origin/main


<a id="guard-refuses-stale-clone-reads"></a>
### The guard refuses a command in, or a read from, a shared clone's main checkout behind its local origin/main

Status
: done

Note
: Done in 0.3.63: PreToolUse matches Bash|Read|Grep|Glob; in a shared clone (shared_main) whose HEAD..origin/main counts more than 0, a command other than git, branch and a few that only look is refused, and so is a path there named in a command or read by Read/Grep/Glob; the refusal names the worktree line, git show and git pull --ff-only; SHARED_CLONE_OK=1, in the command or the environment, lets a deliberate one through. 17 clones under ~/Projects were behind at landing (lab-agent 213, linux-phone-oco/docs 25, surya-lab 23). From linux-phone-oco/docs upstream item guard-refuses-stale-clone-reads.

About
: hooks

Opened
: 2026-11-19

Proof
: guard test reading_in_a_stale_shared_clone_is_refused_and_main_is_not; live against a real clone one behind: cat, Read, Grep and tad -C refused (rc 2), git pull, a worktree Read, SHARED_CLONE_OK=1 and the current clone allowed


<a id="stale-worktrees-pruned"></a>
### Agent worktrees left behind are pruned: a clean one nothing wrote to for 3 days is removed, a dirty one named

Status
: done

Note
: Done in 0.3.64: ideal-agent prune now|show (src/prune.rs), started once a day by the session start in its own process group, its report in ~/.local/state/ideal-agent/pruned.log. Worktrees: every linked worktree of the clones under ~/Projects, locked ones never; git worktree remove keeps the branch. Build runs moved here from agent-env, whose loop used find -newermt '-3 days': in a Claude Bash shell find is the app's bfs wrapper, which rejects that date, so every other run folder was removed whatever its age (one left on 2026-11-19); now find -mtime -3, from Rust. At landing: 138 worktrees, 70 untouched for a day, 16 for two, none for three. From linux-phone-oco/docs upstream item stale-worktrees-pruned.

About
: housekeeping

Opened
: 2026-11-19

Proof
: prune test an_old_clean_worktree_is_removed_and_a_dirty_one_kept (live git: show removes nothing, now removes the clean old one, keeps the dirty and the fresh, the branch stays); prune show on the lab machine: nothing 3 days old yet


<a id="lab-agent-3-jobs-by-systemd-run"></a>
### lab-agent retires 3: long jobs by systemd-run --user

Status
: done

Note
: Done 2026-11-20 (lab-agent-token-path's session): lab-agent.service, oco-agent.service, lab-agent-update.timer and the four oco timers are off and their unit files removed (lab-machine PR 83); long jobs run as lpoco-lab job. Read on the lab machine: no lab-agent or oco unit in systemctl --user, no lab-agent or oco-agent process; scripts/lab-agent-free: the job route has 0 parts up. Left of the plan: step 7, the daemon and package (the author removes /usr/bin/lab-agent as root; then ~/.local/bin/lab-agent, ~/.config/lab-agent and the two GitHub repos). Still named by what the lab runs, read from origin/main: lab-machine bin/land (a fallback author name lab-agent-session) and setup/ (two comments), lpoco host's grant revoke (names it by purpose).

About
: organising-agents

Opened
: 2026-11-19

Proof
: walleye-c3 and walleye-c4 built through lpoco-lab job on 2026-11-18; systemctl --user list-units and pgrep find nothing of lab-agent or oco-agent on 2026-11-20


<a id="worktree-home-guarded"></a>
### One worktree home: the guard refuses git worktree add outside it; branch --read makes a detached worktree there

Status
: done

Note
: Done in 0.3.65: guard worktree_outside_home (a literal path, ~ and $HOME expanded, judged by what precedes any other variable); agent-env branch ROLE/WHAT and branch --read [CLONE], both in ${AGENT_WORKTREES:-~/.local/share/agent-worktrees}/REPO/NAME, fetching with --prune; the stale-clone refusal names branch --read. Also fixed: the guard read 'cd ~' as a folder named ~ under the current one. From linux-phone-oco/docs decisions 2026-11-23-structure-lab-machine-homes, -checks-refuse-wrong-homes, -branch-names.

About
: organising-agents

Opened
: 2026-11-23

Proof
: guard test a_worktree_lives_in_the_worktree_home and cd_home_goes_home; live: worktree beside the clones refused, in the home allowed; branch and branch --read run in zsh and sh


<a id="loose-files-under-projects-refused"></a>
### The guard refuses a file written under ~/Projects outside a clone or a place whose README says what it is

Status
: done

Note
: Done in 0.3.65: PreToolUse matches Write, Edit, MultiEdit and NotebookEdit too; shell redirects (> F, >> F, 2>F) where the parse sees them, best effort. A place outside git with a README.md at its top is a home of its own (the build areas walleye-build and surya-audio, whose READMEs were written 2026-11-23), and a README.md itself may always be written; git clone stays allowed. From linux-phone-oco/docs decisions 2026-11-23-structure-lab-machine-homes, -checks-refuse-wrong-homes, -branch-names.

About
: organising-agents

Opened
: 2026-11-23

Proof
: guard test a_loose_file_under_projects_is_refused_where_the_parse_sees_it; live: Write in ~/Projects/ORG and ~/Projects and a redirect refused; Edit and a new folder in a clone, git clone, the build area with its README allowed


<a id="layout-check"></a>
### ideal-agent layout-check: every tracked top-level folder has a README.md and a line in the README's ## Map

Status
: done

Note
: Done in 0.3.65: src/layout.rs, run from a CI step (ideal-agent's rust job: cargo run -- layout-check; another repository installs it with cargo install --git https://github.com/grenudi/ideal-agent). Reads the index (git ls-files), so it holds before a commit as in CI; dot-folders and LICENSES aside; a stale Map line is named too. A folder whose every file is read as something else says so in its Map line, (no README: WHY) - a plugin's agents/, where a README would load as an agent. ideal-agent itself passes: a header, a Map and a README in each folder (idealkb's data, docs, queries, records, research, bin written here until idealkb lays them). From linux-phone-oco/docs decisions 2026-11-23-structure-lab-machine-homes, -checks-refuse-wrong-homes, -branch-names.

About
: organising-agents

Opened
: 2026-11-23

Proof
: layout tests; ideal-agent layout-check rc 0, and 23 problems before the READMEs


<a id="steward-role-card"></a>
### The steward role card, agents/steward.md

Status
: done

Note
: Done in 0.3.65: the Steward's draft with its three additions, shaped as the other cards (opus, high; look-around-first, land-a-change); named in the role lists (start text, orchestrate-agents, README). From linux-phone-oco/docs decisions 2026-11-23-structure-lab-machine-homes, -checks-refuse-wrong-homes, -branch-names.

About
: organising-agents

Opened
: 2026-11-23

Proof
: agents/steward.md on main


<a id="branch-names-role-what"></a>
### Branch names ROLE/WHAT in land-a-change

Status
: done

Note
: Done in 0.3.65: land-a-change says branch ROLE/WHAT in the worktree home, one change, deleted when it lands; a repository with a scheme of its own (the kernel's topic/, wip/, int/) says so in its README; branch --read to read main. From linux-phone-oco/docs decisions 2026-11-23-structure-lab-machine-homes, -checks-refuse-wrong-homes, -branch-names.

About
: organising-agents

Opened
: 2026-11-23

Proof
: land-a-change on main


<a id="rhizoid-named-in-skills"></a>
### git-rhizoid's general flows named in land-a-change and bring-up-a-part, where a project adopts it

Status
: done

Note
: Done in plugin 0.3.66: land-a-change names assemble, bump, cuttings and status for a flow a project gave to rhizoid; bring-up-a-part names topic branches assembled from a list and send-back for a series. Project specifics (graph, lists, tags, wrapper, int-tag push) stay in briefs. Revisit when the author has judged rhizoid on walleye.

About
: skills

Opened
: 2026-11-23


<a id="guard-reads-dup-redirect"></a>
### The guard's parse reads 2>&1, <&N and &> as redirections, not & and a command named 1

Status
: done

Note
: Done in plugin 0.3.68: the steward saw '`1` there is refused' for 'cmd 2>&1 | tail -5' in a stale clone; the & of >& was taken as a separator. The refusal itself was right by the rule; only the name was wrong. Test a_duplicated_descriptor_is_a_redirection_not_a_command.

About
: hooks

Opened
: 2026-11-23


<a id="steward-reads-scheme-from-rhizoid-status"></a>
### The steward card reads a repository's branch and tag scheme from rhizoid status, where the project's graph names it

Status
: done

Note
: Done in plugin 0.3.69, the steward's ask: one line under 'Keeps the layout as data the checks read', conditional on the project adopting git-rhizoid (decision 2026-11-23-rhizoid-named-where-a-project-adopts-it).

About
: skills

Opened
: 2026-11-23


<a id="messages-between-sessions-carry-work"></a>
### Practice 4 refined: between sessions a message carries work, no ack-only replies, notes folder when paused

Status
: done

Note
: Done in plugin 0.3.70: practice 04, lab-session-start, orchestrate-agents, steward card carries 04. Next, outside this base: the steward brings linux-phone-oco's briefs into line.

About
: practices

Opened
: 2026-11-23


<a id="a-stop-read-before-the-fix"></a>
### A stop is read before its fix; checks expect sourced values; runs discriminate; instruments proven first

Status
: done

Note
: Done in plugin 0.3.71: practices 25 and 32, look-around-first 'At a stop', change-a-device, keep-a-shared-resource, bring-up-a-part, cards coordinator, lane-coordinator, keeper, builder. Next, outside this base: the steward brings linux-phone-oco's briefs and walleye's and lab-tools' procedure tests into line (a check with no source refused; a go with outcomes).

About
: practices

Opened
: 2026-11-23


<a id="hand-off-starts-on-the-report"></a>
### orchestrate-agents and keep-a-shared-resource: the next step starts in the turn a report is read back; archiving after; a turn's end waited on with notify_when_idle; the waker only a safety net

Status
: open

Note
: From linux-phone-oco/docs research flow-gaps-from-a-working-piece-to-the-phone and decision 2026-11-28-a-hand-off-starts-on-the-report (2026-11-28): in 24 h the lanes stood idle 35%, 55% of the long gaps ending only at the hourly waker, mostly where a coordinator waited for a reported launcher's turn to end before archiving it and starting the next. Today keep-a-shared-resource says the waker starts the next keeper - make the report the trigger and the waker the net. Also: the patrol's start-weight and hand-off-gap signs measure it.

About
: organising-agents

Opened
: 2026-11-28

Needs
: build

Proof
: The skills' text says it (orchestrate-agents' hand-off step, keep-a-shared-resource's waker paragraph, the launcher's end: report as the last act, then end the turn), and a linux-phone-oco day after it shows a median launcher-to-launcher gap under 5 min with no lane restarted by its waker


<a id="a-repeated-stop-gates-the-next-run"></a>
### A repeated stop gates the next run: an item whose last two runs stopped at the same step is not ready until a look-wider research row newer than the stop exists; the keeper and builder cards say so

Status
: open

Note
: The author's turn 2026-11-28 (linux-phone-oco/docs session log 2026-11-28-author-agents-look-around-unprompted): agents still dig into one problem until nudged (that day: iommu passthrough, stock Android's SMMU, a shell stall at check 13 three times), though coordinator.md and look-around-first 'At a stop' say to look wider. Read off the data, not memory: (1) the keeper and builder cards gain the line the coordinator card has - at a stop, before another try, look wider: should the hindrance exist, how the working system (stock, upstream, others) does it, read its source, what in the flow let it through; (2) a ready query rule any tad base can carry: an item with two runs stopped at the same step is not ready for a third until a research row about that stop is newer than the last stop, and tad q ready says why. linux-phone-oco/docs carries the first instance (its item ready-gates-a-repeated-stop). One agent at a time, after the current walleye cut.

Waits
: linux-phone-oco's current walleye cut (the osfact display run) ending - one agent at a time

About
: hand-off-starts-on-the-report

Opened
: 2026-11-28

Needs
: build

Proof
: a fixture base: an item with two same-step stops is listed not-ready with the reason, and becomes ready once a research row about that stop, newer than the stop, lands; keeper.md and builder.md carry the line


<a id="upstream-threads-are-the-first-read"></a>
### bring-up-a-part's 'others' work' step reads the upstream-thread records first, and the briefs carry the ready rule: an item waits while its subject has a lore thread newer than its last look

Status
: open

Note
: From linux-phone-oco/docs research lore-tracking-design-2026-11-29 (docs #1040; research/upstream-forks/2026-11-29/lore-tracking-design.md, 'Who owns what'): the ideal-agent piece of daily lore tracking. (1) bring-up-a-part's 'others' work' step names the project's upstream-thread records (tad q about SUBJECT) as its first read, before searching anew; (2) the role briefs' ready rule gains the clause: a kernel or bring-up item is not ready while its subject has an upstream thread newer than its last look - the same shape as a-repeated-stop-gates-the-next-run, so they go together. linux-phone-oco/docs carries the first instance (lore-upstream-thread-record).

Waits
: with a-repeated-stop-gates-the-next-run, in ideal-agent-roles' slot (the Top's order)

About
: a-repeated-stop-gates-the-next-run

Opened
: 2026-11-29

Needs
: build

Proof
: bring-up-a-part's 'others' work' step and the keeper and builder cards carry the lines; a fixture base: an item whose subject has a thread newer than its last look is listed not ready with the reason


<a id="guard-allows-b4-for-agents"></a>
### The guard's python/pip refusal gains one narrow exception: the executables b4 and patatt for b4 prep, trailers, shazam/am and prep --check; b4 send stays refused for agents

Status
: done

Note
: The author's approval as relayed by the Top Coordinator (2026-11-29): "yes, b4 for agents" - "yes as you reasoned before". Reasons and conditions: practice-21-bounded-for-established-tools and linux-phone-oco/docs decision 2026-11-29-established-python-tools-b4-patatt (proven; a failure cannot stop our flows, git send-email the fallback; not ours to develop). Scope: only the executables b4 and patatt as installed for the author (b4 0.15.2, distro packages), for b4 prep, b4 trailers, b4 shazam / b4 am and b4 prep --check; b4 send stays refused for agents (sending is the author's); any other python, pip or script stays refused. This loosens a safety hook: before the hook changes, the author confirms it in his own words in the session that makes the change (the relay is recorded here, not taken as the change's go). Done in plugin 0.3.72 on the author's own words in the builder session, 2026-11-30: "yes, allow b4 and patatt for agents, never b4 send" (marshall-oco/conversation turn-2026-11-30-b4-patatt-for-agents-never-send). The guard never refused b4 or patatt by name (it matches python and pip), so the allowing half needed no code; what changed is that b4 sending mail is refused: b4 send (any options), b4 ty -S/--send-email and b4 pr -s/--send-as-identity. Test b4_and_patatt_run_but_b4_never_sends.

Opened
: 2026-11-29


<a id="practice-21-bounded-for-established-tools"></a>
### Practice 21 says how an agent meets an established Python tool: look for an equally proven tool in another stack first; if the Python tool is the only one, bring it to the author as an option with the three conditions; he decides; an approved tool gets a narrow guard exception; our own code stays free of Python

Status
: done

Note
: The author's turn 2026-11-29, relayed by the Top Coordinator, verbatim: "its alright to use those tools in python if they are proven to work well, and if their failures will not hinder our flows, and if there is not much need to participate in their improvements upstreaming them own tools". First recorded as linux-phone-oco/docs decision 2026-11-29-established-python-tools-b4-patatt (docs #1042): (1) proven to work well; (2) its failure cannot stop our flows - for kernel sends git send-email (Perl) stays the fallback; (3) we need not develop it ourselves; installed from the distribution's packages, never pip. It bounds practice 21, it does not replace it. The guard part - ideal-agent's guard refuses python/pip, so a send session running a distro-packaged b4 would be refused - loosens a safety hook: the author approves that change himself; this item only records the practice note and names the guard question. Refined by the author 2026-11-29, relayed by the Top Coordinator, verbatim: "i want the earlier narrower explanation on when to use and not use python to be used by agents, so in future they dont jump straight to a new python tool but dont reinvent a wheel either right away, but present an option to consider if the python tool fits the narrow exception like b4 tool, and there is no other more reliable robust tools of stacks other than python". The rule the practice carries: When a job is already done well by an existing tool written in Python, an agent neither installs it on its own nor writes a replacement on its own. It looks around first: is there an equally proven tool in another stack (C, Rust, Go, shell, Perl - e.g. git's own tools)? If yes, use that. If the Python tool is the only established one, the agent brings it to the author as an option - what it does, why nothing else fits, and how it meets the three conditions: (1) widely used and proven, (2) if it fails, our flows still work (a named fallback), (3) we will not need to develop or fix it ourselves. The author decides; an approved tool gets a narrow, named exception in the guard (b4 and patatt are the first: guard-allows-b4-for-agents). Our own code stays free of Python. Done in plugin 0.3.73: practice 21's text, the guard's install list (dtschema, yamllint) and refusal message, write-code-by-the-canon, the builder card, README (decision 2026-11-30-python-tools-by-the-authors-option).

Opened
: 2026-11-30


<a id="ask-the-model-raise-the-gap"></a>
### Agents ask the model a tool has and raise a gap instead of bending around it: practices 21 and 26, the cards, look-around-first, research-a-feature, a shell-logic measure

Status
: done

Note
: Done 2026-12-02 (plugin 0.3.75): research agents-route-around-the-model; decision 2026-12-02-ask-the-model-raise-the-gap. The measure is the patrol's; lane rows (osfact queryable, conversion) recorded in linux-phone-oco/docs.

About
: practices

Opened
: 2026-12-02

Proof
: ideal-agent shell-logic --since REF in each lane: 0 new logic scripts not phone-side


<a id="daily-drift-round"></a>
### A daily drift round: the past 24 hours against the ways, read off counts, reported to the Top and ideal-agent

Status
: done

Note
: 0.3.76: patrol card 'The daily drift round'. The author approved its schedule ('yes', 2026-12-02, through the Top Coordinator); the Top created stored task drift-round, daily 05:30 (runs about 05:43), first run 2026-12-03, Role patrol with the linux-phone patrol brief for places and filing.

About
: practices

Opened
: 2026-12-02


<a id="ask-for-specifics"></a>
### Instructions hold the ways; the specifics are asked - the record, the live owner, then reading

Status
: done

Note
: 0.3.77: practice 46; lab-session-start 'Ask for the specifics'; look-around-first 'Ask the model' asks the record and the owner first; lane-coordinator answers a specific; patrol counts the tools' records. docs: the tools table goes to orchestration (docs-tools-record), osfact's record first.

About
: practices

Opened
: 2026-12-02


<a id="programmer-review-runs-shell-logic"></a>
### A programmer review runs ideal-agent shell-logic --since the branch's base and names a new logic script as a finding (practice 21)

Status
: done

Note
: 0.3.78: programmer card 'Review a branch' runs it first; write-code-by-the-canon's checks name it. A finding, never a refusal: its fix names where the logic belongs (a model to ask, a Rust home) and, where that home is missing, the gap the caller raises (practice 26). Evidence: docs #1204 (session-log 2026-12-02-first-case-after-practice-21-reworded). The Top Coordinator's go, 2026-12-02, for the author's 'so that this doesn't happen'.

About
: practices

Opened
: 2026-12-02


<a id="rust-ide-cards-and-skills"></a>
### The builder and programmer cards and write-code-by-the-canon tell agents to rename, find references and read diagnostics through the IDE, and to raise what it lacks as a composition or upstream item

Status
: done

Note
: Done 2026-12-08 by item agents-use-the-ide (decision 2026-12-08-rust-through-the-ide): the builder, programmer and research-lead cards and write-code-by-the-canon say to find, read errors, rename and edit Rust through the IDE; the bridge it waited on (rust-ide-one's rust-ide-agent-bridge) answers in sessions since the plugin is enabled user-wide.

Waits
: grenudi/rust-ide-one's item rust-ide-agent-bridge (the bridge agents rename through)

About
: rust-ide

Opened
: 2026-12-02

Needs
: build

Proof
: a builder transcript's rename made by the IDE's rename, counted (research how-agents-write-rust-now's count again)


<a id="intent-claims"></a>
### How any actor announces what it is trying to make and answers another's claim: a claim states intent - what, why, a few-step plan, the change it expects, what it needs - live to the actors at work, not the files it touches

Status
: open

Note
: The author, 2026-12-02 (marshall-oco turn-2026-12-02-claims-state-intent-not-files). Nearest now: a backlog item in progress with its --about records (practice 30, tad q about); missing: live to concurrent actors, and a way to answer (take a piece, point at an overlap, hand over what is known). Prior art: kernel RFCs before code, issue assignment and draft PRs, mcp_agent_mail's leases, Claude Code agent teams' task claims - territory or tasks, not intent.

About
: organising-agents

Opened
: 2026-12-02

Needs
: research


<a id="a-run-leaves-nothing-of-its-own"></a>
### A run leaves nothing of its own: large output on disk, never the RAM scratchpad; its build dir emptied at its end; the patrol reads what ended runs left

Status
: done

Note
: 0.3.79: lab-session-start (scratchpad is RAM; builds to the worktree's target or AGENT_BUILD), builder and keeper hand-overs, patrol 'Reads what ended runs left'. Sign: /tmp at 100% on 2026-12-02, five builder scratchpads 13.3 GB, deleted with the author's yes by the Top.

About
: practices

Opened
: 2026-12-02


<a id="authors-turns-record"></a>
### Each base has a record of the author's turns (moment, verbatim text, about, after) - asked of idealkb's owner

Status
: done

Note
: idealkb 0.28.0 lays turns and ikb turn in every base (the ikb-cli session's answer, 2026-12-02); ideal-agent and rust-ide-one name turns.about's targets; record-the-work says ikb turn.

About
: practices

Opened
: 2026-12-02


<a id="own-forge-github-as-mirror"></a>
### Research our own forge on the lab, GitHub as mirror and public outlet (the author's direction, low priority)

Status
: open

Note
: The author, 2026-12-02 (turn 2026-12-02-own-forge-with-github-as-mirror): a direction to keep on the radar, low priority, no work now - our own forge on the lab, with GitHub as a mirror and public outlet, because relying on a third party can grow costly. Seen the same day: GitHub's incident of 2026-12-02 (a cascading failure from 16:26 UTC in Actions, webhooks, notifications and pull requests) stalled every land across our repositories for hours.

The question, when taken up (needs research; a researcher reads, the finding goes in a dated research row): (1) self-hosted forges with Actions-compatible CI - Forgejo with forgejo-runner, Gitea with act_runner, GitLab CE - and running our existing workflows locally (act); (2) git's second remote and push-mirroring, both ways; (3) what in our tools assumes GitHub: land (pull requests, checks, merge), release-please, the pin jobs, gh in skills, GitHub Pages for package repositories, practice 36's budget of 5,000 requests an hour; (4) what failing over would take, and the cost to keep it (host, backups, upkeep, who keeps it). It touches owning our own facts: grenudi/one-research, subject one.

About
: own-forge-github-as-mirror

Opened
: 2026-12-02

Needs
: research

Rank
: 99


<a id="agent-env-through-a-stable-link"></a>
### The start names agent-env through a link that outlives plugin versions, one line in the env file

Status
: done

Note
: Seen by this builder and the Top, 2026-12-02: each start appended '. <cache>/VER/scripts/agent-env' to the session's env file, one line per version; once an update removed a version, every Bash command of a long-lived session printed 'no such file or directory' (later lines still ran). Fixed in plugin 0.3.83: the start keeps ~/.local/state/ideal-agent/agent-env linked to its version's script and leaves one line sourcing that link in place of earlier ones (decision 2026-12-02-agent-env-through-a-stable-link).

About
: hooks

Opened
: 2026-12-02


<a id="no-role-signs-as-agent"></a>
### A session without a role signs as agent.RUN, not -.RUN

Status
: done

Note
: Seen 2026-12-02: this builder, started with no role, signed as '-.d2219f': the start keeps 'role -' for no role (roles::remember) and agent-env took '-' as the name. Fixed in plugin 0.3.84: agent-env skips 'role -', so the name falls back to agent, as decision 2026-11-18-a-run-signs-as-role-and-run says; test a_run_without_a_role_signs_as_agent_and_run.

About
: hooks

Opened
: 2026-12-02


<a id="a-named-stop-ends-the-run"></a>
### A stop for review named in a brief or message ends a builder's run there

Status
: done

Note
: Sign from the Top, 2026-12-03 (rust-ide-one #9; research 2026-12-03-a-stop-for-review-met-late). Landed in plugin 0.3.85: the builder card's 'Stops where it is told to', lab-session-start's 'a message that names a stop outweighs your brief's list', orchestrate-agents' 'a stop for review goes in the brief's first paragraph'.

About
: organising-agents

Opened
: 2026-12-03


<a id="a-new-way-reaches-a-running-session"></a>
### A way landed mid-run reaches a running session, not only its next start

Status
: open

Note
: Sign from the first drift round (2026-12-03, docs session-log 2026-12-03-drift-round): walleye-builder.5ecfe5 added two host tests with logic (#1777, #1782) about 1.5 h after practice 21's sharper way (0.3.75) was on main - a way reaches a session at its next start. Rejected: a builder-card line to re-read the practices at each piece (it costs every piece, practice 45, and is a habit to remember, not a fact). The way to look at: the guard, run on every tool call, compares the version the session started under with the newest installed (the link ~/.local/state/ideal-agent/agent-env names, 0.3.83) and says once, in a line, that the ways changed since its start and where to read what changed (the plugin's changelog or ideal-agent practices). Next: look at what the hook may print without blocking (PreToolUse additionalContext), then build.

About
: organising-agents

Opened
: 2026-12-03

Rank
: 50


<a id="kernel-send-skill"></a>
### One short skill for sending a kernel patch, as pointers: the order (reproduce, fix, build, rust-ide-check gate, trailers from its run record, hand to the author, never send, dry-run read by him), no flag or version in it; bring-up-a-part's upstream step points to it

Status
: open

Note
: Origin: grenudi/rust-ide-one #38 and #39 (decisions 2026-12-03-kernel-is-a-pack-of-the-one-composition, 2026-12-03-kernel-trailers-assisted-by; the pack is called kernel). The kernel's own rule (Documentation/process/coding-assistants.rst at v7.3): no agent Signed-off-by, Assisted-by naming the tools run, never send; the author said yes. Filed only; nothing started.

Waits
: rust-ide-one item kernel-trailers-verb (rust-ide-check trailers and gate)

Opened
: 2026-12-03

Needs
: build

Proof
: a skill test that the skill names no tool flag or version (those are asked of rust-ide-check list), and that bring-up-a-part links it


<a id="one-name-per-purpose"></a>
### One name per purpose: the record's id, carried whole by Name, branch, brief and session handle

Status
: done

Note
: Landed in ideal-agent: practice 31, orchestrate-agents, land-a-change, four role cards; ikb's side is upstream item ikb-makes-purpose-names

About
: organising-agents

Opened
: 2026-12-07


<a id="names-in-two-dashes"></a>
### An agent's name is ABBR--ROLE--PURPOSE: practice 31, orchestrate-agents and the upstream item take it; standing owner names follow when their owners renew them

Status
: done

Note
: Landed in ideal-agent: practice 31, orchestrate-agents, land-a-change, a test of the Name line; ikb's side in upstream item ikb-makes-purpose-names; standing owner names change when their owners renew them

About
: organising-agents

Opened
: 2026-12-07


<a id="names-with-a-domain"></a>
### An agent's name is ABBR--ROLE--DOMAIN--PURPOSE, the abbreviation dashed per part; practice 31, orchestrate-agents and the ikb item take it

Status
: done

Note
: Landed in ideal-agent: practice 31, orchestrate-agents, land-a-change, the ikb finding; the Top renames the linked sessions; standing owner names change when their owners renew them

About
: organising-agents

Opened
: 2026-12-07


<a id="ikb-in-shared-clone"></a>
### The guard refuses a record written in a shared clone's main checkout, and branch X && ... in one command

Status
: open

Note
: Seen: session-log 2026-12-07-turn-stranded-in-clone. Refuse ikb and tad record commands (and any write by a tool) whose working folder is a shared clone's main checkout, naming the worktree to use; and make branch say, or refuse, when more follows it in the same command, since that rest stays in the clone.

About
: hooks

Opened
: 2026-12-07

Needs
: build

Proof
: a guard test: 'cd SHARED/knowledge-base && ikb turn ...' is refused; 'branch X && cd knowledge-base && ikb turn ...' is refused or runs in the worktree


<a id="agents-use-the-ide"></a>
### A session working on Rust uses the IDE by its way of working: role cards and the canon skill say how, and ideal-agent ide-use counts it per session from the transcripts

Status
: done

Note
: Done 2026-12-08 (decision 2026-12-08-rust-through-the-ide, research ide-use-measured): builder, programmer and research-lead cards and write-code-by-the-canon say Rust is read and changed through the IDE; the patrol counts it with ideal-agent ide-use. Next: the patrol's rounds read the trend; ide-use --check fails until sessions stop changing Rust by shell.

About
: rust-ide

Opened
: 2026-12-08

Needs
: build

Proof
: src/ide_use.rs tests on captured calls (tests/ide-use/captured.jsonl); ideal-agent ide-use --days 7 --check exits 1 today


<a id="rust-ide-use-trend"></a>
### Sessions on Rust use the IDE in practice: the patrol's rounds count it with ideal-agent ide-use until a week passes with none changing Rust by shell and renames go through rename_symbol

Status
: open

Note
: Opened 2026-12-08 after item agents-use-the-ide (decision 2026-12-08-rust-through-the-ide). Today: 3 of 134 sessions on Rust in the week used the IDE, 86 changed Rust by shell (research ide-use-measured); this builder's own session counts one sed -i on src/lib.rs. Next: the patrol's rounds read the trend; a role whose sessions keep sed, perl or heredocs on .rs is a sign for its card or for the rust-ide skill.

About
: rust-ide

Opened
: 2026-12-08

Needs
: build

Proof
: ideal-agent ide-use --days 7 --check exits 0, with sessions on Rust counted


<a id="ide-at-the-moment"></a>
### The IDE named at the moment a session searches Rust past it: the ide-hint hook, the load step and the questions' IDE calls on the cards, the IDE in the researcher's tools

Status
: done

Note
: Landed in 0.3.99 (builder--ideal-agent--why-agents-skip-the-ide). Its effect is measured by item rust-ide-use-trend.

About
: rust-ide

Opened
: 2026-12-08

Needs
: build

Proof
: src/ide_hint.rs tests; ide-use on sessions started after 0.3.99


<a id="hook-output-under-cut"></a>
### What a hook says fits under Claude Code's ~10 KB cut: every role's first prompt and every practice whole, larger parts named by pointer

Status
: done

Note
: Every hook's output fitted under 9,500 B in code (src/hook_output.rs): a role's practices shortened at a word to the room left by its card and brief, anything over written whole to the session's state and pointed at. tests/claude_adapter.rs every_roles_first_prompt_fits_under_the_cut un-ignored, with patrol and a 1,500 B brief. The author's go: turn 2026-12-08-183739.

About
: claude-code

Opened
: 2026-12-08

Needs
: build

Proof
: tests/claude_adapter.rs every_roles_first_prompt_fits_under_the_cut, un-ignored


<a id="precompact-keeps-task"></a>
### A PreCompact hook tells the summary to keep the task: the role, the brief's Name and Brief path, the branch and worktree, the open item and what is unlanded

Status
: in-progress

Note
: ideal-agent precompact (src/precompact.rs, src/session_work.rs) and hooks.json PreCompact: the summary told to keep Role, Name, Brief path, each place worked in with its branch and what is not landed, the step in hand and what is owed to whom. The test a_compaction_is_told_to_keep_the_role_and_the_task un-ignored and passing. Left: one real autocompaction whose summary holds the Name and Brief path.

About
: claude-code

Opened
: 2026-12-08

Needs
: build

Proof
: tests/claude_adapter.rs a_compaction_is_told_to_keep_the_role_and_the_task, un-ignored; then one real autocompaction whose summary holds the Name and Brief path


<a id="ways-at-their-moment"></a>
### The ways bound to moments as data: which practice or rule is said at which event and on which condition, read by one hook program; ide-hint its first row

Status
: done

Note
: The moments table (tables.toml, records/moment.sql, ikb moment) and one PostToolUse hook for every tool, ideal-agent moment (src/moments.rs): a row says its words and its practice when its tool, Bash command or path is the act, once per session or every time; ide-hint is its first row (built_in). Rows: ide-hint, committed-then-land, data-by-record. Proof: tests/claude_adapter.rs a_moment_row_added_to_the_data_reaches_its_event_without_a_code_change. Before a tool the guard holds the ways. Next rows come from the transcripts: where a session broke a practice, which tool call preceded it.

Blocked by
: precompact-keeps-task

About
: claude-code

Opened
: 2026-12-08

Needs
: build

Proof
: a test to write: a moment row added to the data reaches the PostToolUse output for its event without a code change


<a id="ide-tools-always-loaded"></a>
### rust-ide-one's MCP server sets alwaysLoad, so its bridge tools are at hand without a ToolSearch step

Status
: open

Note
: Decision 2026-12-08-the-ide-at-the-moment left it not known whether deferral could be asked: it can - alwaysLoad on the server in .mcp.json, or anthropic/alwaysLoad in a tool's _meta, honoured from a plugin (code.claude.com/docs/en/mcp). Raised to the Top for rust-ide-one; LSP is Claude's own tool and stays deferred.

Waits
: rust-ide-one's owner; the author's word: changing hooks or settings is a build talked through with him first

About
: rust-ide

Opened
: 2026-12-08

Needs
: build

Proof
: a fresh session's transcript: the bridge's tools in its tool list, not in deferred_tools_delta


<a id="docs-composed"></a>
### ideal-agent's docs organised as one-research's: docs/composed/ pages written from the rows (use-claude-fully first, a how-is page on how a Claude Code session loads and keeps what it knows), table pages on demand

Status
: open

Note
: Blocked: no composing in ikb or idealkb (ikb's owner via the Top, 2026-12-08). Until it moves there, the page is research/claude-code/2026-12-08/README.md.

Waits
: composing moving into ikb (ikb's owner's work, raised by the Top): ikb and idealkb have no composed-page command or compose script - one-research's is its own (ikb's owner, 2026-12-08); then a structure review (the steward's way)

About
: ideal-agent

Opened
: 2026-12-08

Needs
: build

Proof
: a CI step: every composed page is what its query writes


<a id="compact-window-effect"></a>
### Whether compacting earlier renews better: sessions here compact at a median 367k tokens (autoCompactWindow 1M) - measure a way's presence by distance from the start, and what an earlier window costs

Status
: open

Note
: Not known yet; the window is the author's setting.

About
: claude-code

Opened
: 2026-12-08

Needs
: research

Proof
: a measurement over transcripts: practice-breaking calls by tokens since the last start or compaction


<a id="idea-pins"></a>
### Ideas pinned in the code: src/ideas.rs generated from data/ (a stamp per row over its idea fields, brief as doc, deprecated when superseded), realises!(IDEA, stamp) failing to compile when it moved, ideal-agent ideas --write/--check/--diff/--stamp/--realised

Status
: done

Note
: Landed in 0.3.105: src/idea.rs stamps every decision, practice and moment (SHA-256 over the idea fields, 16 hex), src/ideas.rs generated by ideal-agent ideas --write (138 consts), realises!(ideas::X, STAMP) pins beside 15 items in 13 files fail the build when an idea moves (proved: a moved stamp fails cargo build with E0080 naming the idea); ideas --check also reads every decision id and practice number cited in src, agents, skills, hooks, scripts and refuses superseded, retired or unknown ones (7 of other bases named in idea::ELSEWHERE); --diff shows the idea as pinned (found in git by stamp) beside now. Fixed: roles.rs cited superseded 2026-12-07-abbr-role-purpose; scripts/workarounds cited superseded 2026-11-18-fork-first-workarounds-named. The author's go: turn 2026-12-08-190557, also for claude-adapter-generated. Not known yet: whether rust-ide-one shows the const-eval error on save

About
: idea-to-code

Opened
: 2026-12-08

Needs
: build

Proof
: tests/idea_pins.rs: this_repositorys_ideas_are_pinned_and_fresh, a_moved_pin_is_named_with_both_stamps_and_the_way_to_read_the_change, a_citation_of_a_superseded_idea_names_its_successor, a_recorded_progress_does_not_move_a_pin pass un-ignored


<a id="claude-adapter-generated"></a>
### Claude's adapter rendered by ideal-agent adapter claude --write from a typed hook list (event, matcher, timeout, subcommand, the idea it realises) and Cargo's version: hooks/hooks.json, .claude-plugin/plugin.json and marketplace.json, committed, checked fresh

Status
: done

Note
: Landed in 0.3.105: src/adapter.rs holds the typed hook list (event, matcher, subcommand, timeout, the idea it realises); ideal-agent adapter claude --write renders hooks/hooks.json, .claude-plugin/plugin.json (Cargo's version) and marketplace.json, committed; tests/idea_pins.rs claudes_adapter_is_generated_and_fresh checks them; CI's jq/sed version step removed. Rendered files equal the hand-written ones as JSON (jq -S). The author's go: turn 2026-12-08-190557

Blocked by
: idea-pins,ways-at-their-moment

About
: idea-to-code

Opened
: 2026-12-08

Needs
: build

Proof
: tests/idea_pins.rs claudes_adapter_is_generated_and_fresh passes un-ignored; CI's jq/sed version step removed


<a id="roles-as-rows"></a>
### Whether a role's card is held as a row (name, one line, owns, never, loads, skills, model, effort) so agents/*.md frontmatter is rendered for Claude and another adapter alike, the card's prose kept as a file

Status
: open

Note
: From research adapter-from-the-idea: card frontmatter is adapter, card prose is the idea; no measure yet shows the cards drift

Waits
: the author's word

About
: idea-to-code

Opened
: 2026-12-08

Needs
: research


<a id="data-schema-check"></a>
### ideal-agent schemas --check [--changed-from REF]: each data file of our own formats names a schema and keeps to it

Status
: done

Note
: Built 0.3.106: ideal-agent schemas [--check] [--changed-from REF] [--root DIR] (src/schemas.rs; jsonschema, toml, serde_norway, clojure-reader). A URL into this repository is read from the working tree, one into another from its clone under ~/Projects at that ref, then curl. With a ref, a file naming no schema is refused only when the change adds it (a changed old file is said, not refused): debts only shrink without stopping lands of bases whose producer has no schema yet. tests/data_schemas.rs, 6 tests.

Waits
: the author's go (a new command and a dependency, jsonschema)

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: tests/data_schemas.rs: a_data_file_without_its_schema_is_refused, a_data_file_naming_its_schema_and_keeping_to_it_is_allowed, a_data_file_off_its_schema_is_refused, a_url_into_this_repository_is_read_from_its_own_file (ignored today)


<a id="moment-path-alternatives"></a>
### A moment's path takes |-separated alternatives, as its tools do

Status
: done

Note
: Built 0.3.106: a moment's path takes |-separated alternatives (src/moments.rs is_for); tests/data_schemas.rs the_moment_reaches_every_data_file_extension holds it.

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: tests/data_schemas.rs the_moment_reaches_every_data_file_extension (ignored today)


<a id="data-schema-moment"></a>
### Moment data-file-names-its-schema: after Edit/Write of .toml|.json|.yaml|.yml|.edn, once per session, say the practice and where the schema comes from

Status
: done

Note
: Moment row data-file-names-its-schema in data/moments.json: after Edit|Write|MultiEdit of .toml|.json|.yaml|.yml|.edn, once per session (0.3.106).

Blocked by
: moment-path-alternatives

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: the moments test with the row: the_rows_in_the_base_parse_and_ide_hint_is_one, and a Write of a .toml is said


<a id="land-runs-schema-check"></a>
### land runs ideal-agent schemas --check --changed-from origin/main and refuses on a failure

Status
: done

Note
: Built 0.3.106 as the guard's: a Bash line running land (not --help or --release) runs the schemas check --changed-from origin/main where it lands, offline (the working tree and clones under ~/Projects; a schema only the network has is said not checked), and refuses on a refusal; LAND_SCHEMA_OK=1 assigned on the land or exported before it lets a deliberate one through; a check that cannot run (no origin/main) says so on stderr and lets the land go. land itself is unchanged. The guard asks every repository that lands; files a tool owns are a closed list in src/schemas.rs, grown as found. tests/data_schemas.rs the_guard_refuses_a_land_adding_a_file_that_names_no_schema.

Blocked by
: data-schema-check

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: a land refused on a branch adding a TOML with no schema line, and one allowed with it - live, as a guard is proven


<a id="canon-schema-practice"></a>
### The canon's practices table gets schema-from-the-types: a data file a program writes names the schema generated from its types, committed and held equal by a test

Status
: done

Note
: Landed in creation-guidelines/software-engineering-canon#56 (main d60a75d): practices row schema-from-the-types with three sources; read back from main.

Waits
: the canon's owner (creation-guidelines/software-engineering-canon), through the Top

About
: data-schemas

Opened
: 2026-12-08

Needs
: research

Proof
: the row on the canon's main


<a id="data-schemas-owners"></a>
### Each producer publishes the schema of its format and its files name it

Status
: in-progress

Note
: Filed 2026-12-08 with each producer. Landed: tad-engine schema-of-the-declaration in tad 0.10.0 (schema/tables.schema.json, tad.schema.json; tad init names it), and ideal-agent's tables.toml names it. The refusal names each file's producer (producers rows, ideal-agent 0.3.107). idealkb.toml: its owner (ikb) given grenudi/schema-from-types v0.1.1 for schema-idealkb-toml. lab-tools lab-tools-files-name-their-schema (linux-phone-oco/docs#1297, landed); snapall backlog G (grenudi/snapall#199, held by cargo-deny); rhizoid's is its owner's; rust-ide-one's rust-ide-schema-tad, -idealkb, -pins-missing. Every other base's tables.toml names tad's schema at its next change (the guard says so). Done when each producer's freshness test is on its main.

Waits
: each producer's owner, messages from the Top

About
: data-schemas

Opened
: 2026-12-08

Needs
: research

Proof
: per owner, its freshness test and its files' lines


<a id="data-schema-editor-probe"></a>
### Do Tombi and Zed's JSON server resolve ./ in a schema line, and fall back to a cached or local schema offline?

Status
: open

Note
: Not known yet from any source. Settles whether a producer's own files may name ./schema/... and what the local backup is to an editor.

Waits
: rust-ide-one's owner

About
: data-schemas

Opened
: 2026-12-08

Needs
: research

Proof
: a probe through rust-ide-one's lazy front: a misspelled key marked with ./ and offline


<a id="schema-in-canon-skill"></a>
### write-code-by-the-canon names the canon's schema-from-the-types and carries the producer's test to copy

Status
: done

Note
: write-code-by-the-canon names schema-from-the-types; skills/write-code-by-the-canon/schema.md carries the derive, the freshness test (compiled and run against schemars 1.2 on 2026-12-08) and each format's line.

Blocked by
: canon-schema-practice

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: the skill read back from main


<a id="card-builders-home"></a>
### A builder started from a card works in the worktree home: owners propose with use_worktree false, the builder makes its own worktree with branch ROLE/PURPOSE

Status
: open

Note
: Seen 2026-12-08: argenv's builders, started from lc-a-o's cards, got the app's own worktrees inside the repository (argenv/.claude/worktrees/eloquent-morse-79ec31, branch claude/loving-williams-55c123), outside ${AGENT_WORKTREES:-~/.local/share/agent-worktrees} and off the ROLE/PURPOSE branch rule. The Top removed the leftover. The lane-coordinator card and orchestrate-agents say: a proposed session for a builder passes use_worktree false (a session in the main clone), and the builder's first step is branch ROLE/PURPOSE.

About
: organising-agents

Opened
: 2026-12-08

Needs
: build


<a id="schema-refusal-names-producer"></a>
### A refused data file names its producer, the item there and who to ask

Status
: done

Note
: ideal-agent 0.3.107: ideal-agent schemas and the land guard name, for each refused file, its producer, item and owner from this base's producers rows (ikb producer); proven live on a scratch repository - land refused with tad-engine named, LAND_SCHEMA_OK=1 let through.

About
: data-schemas

Opened
: 2026-12-08

Needs
: build

Proof
: ideal-agent schemas on a refused tables.toml names tad-engine and schema-of-the-declaration; an unknown one says to record its producer


<a id="land-merges-locally"></a>
### land merges locally: land in Rust in ideal-agent, the squash on origin/main checked in a fresh worktree under a per-repository lock, trailers and status land/check, then GitHub's main moved to it

Status
: done

Note
: Done 2026-12-09. ideal-agent 0.3.109 (#203, tag v0.3.109): land in Rust, routes github and local; the shell land's eight tests carried over and passing against it, the local route's twelve cases. Landed by the local route for real: grenudi/one-research#65 (747247140b, its failing test main_moved_only_to_a_checked_tree passes) and this repository's #203 (6a34f2d), each read back - trailers Checked-tree = its tree, status land/check, the PR MERGED. Installed on the lab machine as land-local beside the shell land (lab-machine#251, lpoco host prepare); git config land.route local set in the clones of one-research and ideal-agent. Rulesets settled: research land-protected-main-status. Left: land-honours-the-pin, land-replaces-the-shell-land.

About
: land

Opened
: 2026-12-08

Needs
: build

Proof
: one-research's research/github-as-a-mirror/2026-12-08/landed-checked: main_moved_only_to_a_checked_tree; tests/land.rs


<a id="land-honours-the-pin"></a>
### land's local route checks with the toolchain the repository pins: this machine has no rustup, so rust-toolchain.toml is not honoured (ideal-agent #203 was checked with rustc 1.100.1, pin 1.88.0)

Status
: done

Note
: Done in 0.3.110 (decision 2026-12-09-land-fetches-the-pinned-toolchain): src/land/toolchain.rs fetches the pinned channel from static.rust-lang.org into ~/.cache/land/toolchains, sha256 from the manifest; tests/land/local.sh 13-16; live: cargo test --ignored a_real_pin (1.88.0 + rustfmt, clippy in 21 s). No rustup needed.

About
: land

Opened
: 2026-12-09

Needs
: build

Proof
: tests/land/local.sh: a check whose rustc differs from rust-toolchain.toml's channel is refused, or run through the pinned toolchain


<a id="land-replaces-the-shell"></a>
### land-local becomes land: lab-machine's [tools.land] takes ideal-agent's scripts/land, the shell land retired, its tests ported to Rust

Status
: done

Note
: Done 2026-12-09 and read back: ideal-agent 0.3.111 (#208, main 011c626, tag v0.3.111) holds the shell tests as Rust and the cache's end. lab-machine#252 installs its scripts/land as land; lpoco host prepare ran and `check` reads land ok at 011c626; bin/land, tests/land-*.sh and land-local are retired. Landed by it: #208 by the local route, lab-machine#252 by the github route, docs#1300 by the installed land. How it stands: research land-how-it-stands.

Blocked by
: land-honours-the-pin

About
: land

Opened
: 2026-12-09

Needs
: build

Proof
: lab.toml [tools.land] at ideal-agent's scripts/land; tests/land.rs without shell scripts


<a id="land-manual-repeats"></a>
### land --manual takes each action done by hand, repeated, as the shell land did: today argenv 0.4 declares no repeatable free-text flag, so a second --manual is refused

Status
: open

Note
: Seen 2026-12-09 in land 0.3.109. Sent to argenv's owner (lc-a-o) the same day; recorded on argenv-open-lists, not a new item. Once argenv declares a repeated free-text option, LAND_MANUAL in src/contract.rs takes it and Options.manual gets every value.

Waits
: argenv-opencommons/argenv backlog argenv-open-lists (status next; land --manual its fourth case, argenv#66)

About
: land

Opened
: 2026-12-09

Needs
: build

Proof
: ideal-agent land --manual a --manual 'b c' records both actions (tests/land, a case to write)


<a id="checks-declared-prereqs"></a>
### checks-declared accepts make T where T is a prerequisite of land-check, so a repository with required per-job contexts keeps its jobs without repeating the whole check

Status
: done

Note
: Done in 0.3.111 (#208, read back from main 011c626): checks-declared asks make for land-check's prerequisites (make -pnqr land-check) and lets a pull-request step `make T...` through when every T is among them and the step runs this Makefile: no working-directory, shell, or MAKEFLAGS/MFLAGS/MAKEFILES set by the step, its job or its workflow. argenv's builder (b-ae-cdo) can run make lint, make msrv... per job, each a prerequisite of land-check.

Opened
: 2026-12-09

Needs
: build

Proof
: a repository whose land-check: lint test msrv and whose jobs run make lint, make test, make msrv passes checks-declared --check; a job running make other (not a prerequisite) is flagged


<a id="toolchain-fetch-command"></a>
### a command that fetches a named Rust toolchain into land's cache and prints its bin dir, so a Makefile can check with a second toolchain (an MSRV) beside the tree's pin

Status
: open

Note
: Raised 2026-12-09 by argenv's builder (b-ae-cdo), filed by argenv's lane owner. src/land/toolchain.rs reaches its fetch only through for_tree(wt, cache, dist), from local.rs:197: it reads the tree's own rust-toolchain.toml and takes no channel. argenv checks on stable and also on 1.75 (its MSRV); pinning 1.75 would move every check off stable, and a Makefile's own fetcher would be a second one (rejected). Asked: e.g. ideal-agent toolchain fetch 1.75.0 - the same fetch, the same cache (~/.cache/land), printing the bin dir. Until then argenv keeps land-check-msrv out of land-check and runs it only in CI's msrv job (argenv backlog checks-declared-once).

Opened
: 2026-12-09

Needs
: build

Proof
: ideal-agent toolchain fetch 1.75.0 prints a dir whose rustc --version says 1.75.0, a second call fetches nothing, and argenv's land-check-msrv passes on the lab machine through it


<a id="names-held-before-start"></a>
### The agreed session name held before a start, and the link in practice 31 (the author's choices)

Status
: done

Note
: The author's 'Yes, both' (2026-12-09): practice 31 gained the linked-name sentence; the guard refuses start_session and hand_off_to_session under a title not of four double-dash parts, pointing to ikb name (decision 2026-12-09-names-held-before-start, 0.3.113).

Waits
: the author's choice on practice 31's text and on a refusing guard

About
: organising-agents

Opened
: 2026-12-09

Needs
: build

Proof
: the next drift round finds every session started since titled ABBR--ROLE--DOMAIN--PURPOSE and peers named by linked title in the Top's reports

Rank
: 25


<a id="releases-made-locally"></a>
### land releases a release-plz repository on the lab machine: release-plz release-pr, the release PR landed like any change, then release-plz release

Status
: in-progress

Note
: From grenudi/one-research backlog releases-made-locally (research github-as-a-mirror), carried by argenv's lane (argenv backlog releases-made-locally). Built and released 2026-12-09: #219, v0.3.116 (#220) - decision 2026-12-09-releases-made-locally, src/land/release.rs, tests/land/release.rs. A repository with a release-plz config and no release-plz workflow is released by land: release-plz release-pr with land's GitHub token in a clone of origin's main in land's cache, the PR landed by the repository's route, then release-plz release; without a crates.io token the PR is left open and `cargo login` named. Measured live on argenv after its #72: release-pr ran with the token (no PR, up to date) and land stopped at no crates.io token. Waits: the author's crates.io token; argenv's next crate change for the first release, read back by argenv's lane owner; and ~/.local/bin/land moved past 0.3.111 by lab-machine's owner (until then land --release from v0.3.116). Builder b-ae-rml--builder--argenv--releases-made-locally.

Waits
: author: crates.io token (cargo login && chmod 600 ~/.cargo/credentials.toml); argenv's next crate change; ~/.local/bin/land past 0.3.111 (lab-machine's owner)

About
: land

Opened
: 2026-12-09


<a id="land-says-its-version"></a>
### land answers --version, so a pin check can ask it what it runs

Status
: done

Note
: 0.3.134: land --version says 'land VERSION' and lands nothing, declared in the contract; test running::land_says_its_version.

About
: land

Opened
: 2026-12-09

Rank
: 40


<a id="guard-reads-the-default"></a>
### The guard and stop read the default branch, as land does

Status
: done

Note
: Landed 0.3.119: guard (push refusal adds the repository's own default, schema base, stale-read check) and session_work (stop hook, start) read origin/HEAD offline via land::proc::default_branch_here. Proven live: on a dev-default clone 'git push origin dev' exits 2, 'git push origin feat/x' exits 0.

About
: land

Opened
: 2026-12-09

Rank
: 25


<a id="coordinator-watch"></a>
### A coordinator watches the work it started by one background sleep, and a Stop hook names a missing one

Status
: done

Note
: Landed 0.3.121: src/watch.rs + the Stop hook. Started sessions read from the app's start_session results, states from its last note (only app entries opening a system reminder), a watch sleep (60 s or more) under the session's own claude process from /proc; named once until the next sleep. Proven live: blocked on a transcript with started sessions working and no sleep, allowed with sleep 900 running, silent on stop_hook_active; 1.5-2.9 s (debug build) on 63-91 MB transcripts.

About
: organising-agents

Opened
: 2026-12-10


<a id="bounded-background-jobs"></a>
### No background job without an end: the guard refuses an unbounded run_in_background command

Status
: done

Note
: Landed 0.3.122: src/bounded.rs, asked by the guard for a Bash call with run_in_background. Proven live: background 'docker run --rm lem ./prove.sh' exits 2 with the refusal; the bounded docker form, sleep 900 and a foreground command exit 0. Measured: timeout -k 3s 4s docker run --rm (no --init) left the container running (exit 137, 1 left) until docker rm -f; with --init it ended (exit 124, 0 left).

About
: organising-agents

Opened
: 2026-12-10


<a id="renewed-row-not-stale"></a>
### A renewed row in a generated page is not a stale tree

Status
: done

Note
: Sign from o-lpoco-o--orchestrator--linux-phone-oco--owner via the Top, 2026-12-13 (docs #1340): land refused an ordinary renewal of orchestration-how-it-stands - the rendered page moved the superseded row's block, a pure removal of lines main added lately - and demanded a Takes-out: docs/research.md line. Fixed: in a repository that renders its pages (declares make land-regen), a changed docs/**/*.md follows its records and is passed over by the stale-tree check; data/*.json is still judged (tests/land guard::a_renewed_row_in_a_generated_page_lands: the renewal lands, the same lines out of data/ are refused).

About
: land

Opened
: 2026-12-13


<a id="outside-reader-no-schema"></a>
### A file read by an outside tool that publishes no schema is named once, not bypassed at every landing

Status
: done

Note
: Sign from b-lla-sagf--builder--low-latency-arch--sound-and-games-first via the Top, 2026-12-13 (one-research item low-latency-arch-schema-gap): the schemas check refused packaging/arch/scx-lavd-gaming/scx_loader.toml in grenudi/low-latency-arch - read by sched-ext's scx_loader, which publishes no schema - so its landing needed LAND_SCHEMA_OK=1. Fixed: a producer row may say schema none (its reader, a tool outside the commons, publishes no schema); such a file is not asked, named once for every repository. Row recorded: scx_loader.toml, sched-ext/scx. Test first: tests/data_schemas a_file_read_by_an_outside_tool_without_a_schema_is_not_asked. Live: on low-latency-arch 0.3.123 refuses it (1 asked, 1 refused), the new build asks 0, refuses 0.

About
: land

Opened
: 2026-12-13


<a id="local-only-repo-landing"></a>
### Name how a change lands in a local-only repository (no remote)

Status
: open

Note
: Met building the MFBD crate for the video-text lane (~/Projects/grenudi/multi-frame-blind-deconvolution: local git, no remote, by the author's word). branch NAME fetches origin and fails with no remote; the guard refuses git add in a clone's main checkout and names only branch NAME (or SHARED_CLONE_OK=1); land needs a remote and PR checks. Done there instead: the creation commit and the fast-forward of main with SHARED_CLONE_OK=1, a worktree by git worktree add from main, cargo test and clippy run locally before the merge. Also: data-file-names-its-schema wants a raw-GitHub URL at a tag; with no remote the JSON names its schema by crate, version and path. Next: a local-only case for branch (worktree from local main), the guard, land (checks run locally, ff-merge), and the schema rule. First recorded in lab-machine (same id), moved here as this base's owner's.

About
: land

Opened
: 2026-12-19

Needs
: build


<a id="shell-reader-own-crate"></a>
### The shell reader (simple_commands, unwrapped) is a small crate of its own, used by ideal-agent and lpoco-lab

Status
: done

Note
: Asked 2026-12-23 by b-of-it (osfact; lpoco-lab depends on the whole of ideal-agent for simple_commands and unwrapped); the Top, 2026-12-24: brush-parser first - three faults came from the hand-made reader, and tee was a way of writing it did not see; then: the guard catches an honest slip, the measure is the real lines; a refusal of an unread line says what to do; a broken guard must not lock sessions out. 0.3.142: crates/shell-reader (a workspace member, 0BSD) reads a line through brush-parser 0.5.0's AST - words and redirections, inside substitutions, backticks and unquoted here-documents, subshells and pipeline members in their own scope for cd; fish -c read statement by statement. read() is Result<Line, Unread>; the guard refuses an unread line (does not parse, nests past 5000, past the one 8 s deadline of the call) and says to put the commands in a script file or split the line. tee's file arguments are writes. A panic in the guard hands the event to the newest other installed version (way_back.rs); with none, it refuses naming claude plugin update. Old vs new on 81,861 real agent commands: the sampled differences were old faults (backslashes in double quotes dropped, keywords taken as programs so 'then python3' passed, words split at $(...), escaped backticks run). Open: devlab taking the crate must call read and refuse on Unread; an abort (not a panic) is not caught by the way back - the nesting cap prevents the one known; rarer option forms: guard-fish-rare-forms; eval, $'\x70ython3' and A+=1 as before.

About
: hooks

Opened
: 2026-12-22

Proof
: crates/shell-reader tests; guard::tests (tee, unread lines, pipeline cd, one deadline); tests/guard_way_back.rs; old vs new guard over 81,861 real agent commands: 38 newly refused (22 unreadable, 12 writes incl. 9 tee, 4 git add/commit in a shared clone), 3 no longer (2 old misreadings); live: a forced panic in 0.3.142 judged by 0.3.141 (ls 0, python3 2), and with none beside it the refusal names claude plugin update


<a id="land-is-a-tool-alone"></a>
### land is a crate of its own in ideal-agent's workspace, its binary installable without the rest

Status
: done

Note
: Decision 2026-12-23-land-is-a-tool-alone. Plan (a programmer's, 2026-12-24, five steps each landed alone): 1 crates/idea-pins - Idea, same, realises! and the generated ideas.rs, which both crates cite (no cycle, no copy); 2 the land library - src/land*, schemas and producers move into crates/land, ideal-agent re-exports them, crates/land in default-members (or make land-check checks nothing of land); 3 the land binary - its own contract, ideal-agent land forwards its arguments; 4 the shim installs the land package from the tag, tests/land moves with it; 5 tag and prove (cargo install from the tag into a scratch root, land --version, the next landing by it). The lab's pin copies scripts/land at a tag, so it needs no change. 0.3.144: step 1 landed - ideas --check reads crates/*/src (not their tests' fixtures). 0.3.145: step 2 landed - crates/land holds land, schemas and producers; ideal-agent re-exports them; one [workspace.package] version; the 290 test names and 82 land cases the same before and after; make land-check runs land's own tests. 0.3.146: step 3 landed - the land binary (crates/land: contract, cli run(args), main); ideal-agent land forwards its arguments; land and ideal-agent land answer the same 18 calls alike; cargo install --git ... land (by package) installs it, --bin land does not (several packages with binaries). 0.3.147: step 4 landed - scripts/land installs only the land package from the tag (cargo install --git URL --tag vX land, decision 2026-12-24-scripts-land-installs-the-land-package-by-name) into ~/.local/share/land/VERSION and runs it; LAND_BIN for tests; tests/land moved into crates/land (83 cases). Shown: the shim rendered for v0.3.146 in a scratch HOME built land alone in 64 s and answered land 0.3.146. Step 5: from the tag v0.3.147, scripts/land in an empty environment with a scratch HOME built only the land binary into ~/.local/share/land/0.3.147 and answered land 0.3.147.

About
: land

Opened
: 2026-12-23

Proof
: crates/land tests (83 land cases); scripts/land from the tag v0.3.147 in a scratch HOME: land 0.3.147, the land binary alone


<a id="shell-logic-hidden-forms"></a>
### shell-logic counts practice 21's hidden forms: shell kept as Rust string consts passed to a shell, .awk files, scripts kept as .sh.txt

Status
: done

Note
: 0.3.136: shell-logic reads every file that can carry shell (shell_logic::PATHSPECS): .sh, .bash, a script kept as .sh.txt; an .awk program, logic by what it is; and Rust read by its own parser (syn), outside #[cfg(test)]/#[test] items and tests/ folders: a string literal holding a shell control structure (do/done, then/fi after ; or a newline), wherever it goes, or in a file naming a shell, one opening with sed, awk or jq and its arguments. '// shell-logic: phone-side' counts a Rust file apart. On google-walleye-lab main: log-timed.awk, both pack-charger*.sh.txt and modem_reads.rs (for, until, while) now counted; ideal-agent's own 0 of 2. Tests shell_logic::tests::the_hidden_forms_are_read (with the review's cases). Gap left: shell-logic-changed-files.

About
: practices

Opened
: 2026-12-23

Needs
: build


<a id="kept-script-not-one-off"></a>
### A script kept to repeat a build or run as a check is not one-off glue (practice 21)

Status
: open

Note
: Drift round 2026-12-23 (docs session-log 2026-12-23-drift-round): 'one-off' is read as 'anything under research/ or in a container check' - docs research/osfact/2026-12-23-debian-trial/fetch-list.sh:10-23 and tools.sh:3 ('so the build can be repeated'), surya-lab debian/in-the-root.sh:42-43,:68 (parses apt-cache and systemctl text), by builder--osfact and lane-coordinator--surya. docs' shell-logic check let two in: why not known yet. Next: the line in write-code-by-the-canon (a skill, ours); the practice text only with the author's word; read why docs' check passed them.

Waits
: the author's word for a practice text

About
: practices

Opened
: 2026-12-23

Needs
: build


<a id="pin-job-signs"></a>
### The idealkb pin job signs its landings with a name, and who-lands knows it and the lanes' launcher names

Status
: done

Note
: Drift round 2026-12-23: every idealkb pin-job landing read Landed-by: unknown. 0.3.135: land says when it lands unnamed. The jobs sign now: idealkb v0.46.3's update-pins.sh lands as ikb-pin-job.RUN (b-ikb-o), and lab-machine's timers rhizoid-bump, idealkb-update-pins, tad-update-pins, lpoco-host-follow and lpoco-host-releases as UNIT.RUN (b-lm-o's host drop-ins). who-lands strips any run after the last dot and counts those names as 'job', never as another role. Test roles::tests::who_lands_reads_landed_by_then_co_authors.

About
: organising-agents

Opened
: 2026-12-23

Needs
: build


<a id="steward-lands-elsewhere"></a>
### The steward card's never - lands in a repository another role owns - against surya-lab #499 and #501-#503

Status
: open

Note
: Drift round 2026-12-23 (docs session-log 2026-12-23-drift-round): steward--linux-phone-oco--surya-beside-walleye landed data/parts.json and steps.json (#499) and added and dropped backlog items (#501-#503) in surya-lab. Whether the author's turn asked for it: not known yet; the Top has it. If it did, the card's never names the case; if not, the brief that let it.

Waits
: the Top's read of the author's turn

About
: organising-agents

Opened
: 2026-12-23

Needs
: research


<a id="lanes-land-unrendered"></a>
### Lab data lands without its pages rendered: tad render on a fresh origin/main rewrites pages beyond the change

Status
: done

Note
: Read 2026-12-24 (a researcher, origin/main of google-walleye-lab 15492c2e and surya-lab f18d76b): nobody lands data wrongly - every landing went through land (Landed-by on all). No landing has made the pages since tad dropped render (tad-engine 2ca215a, #142, 2026-12-11, decision 2026-12-11-tad-drops-render): both labs pin tad 0.19.1 (bin/install-tad.sh:5, #1968), which has no render; their land-regen is only canon (walleye Makefile:21, surya Makefile:14); land runs land-regen only on a rebase (src/land/regen.rs:134-151) and the stale-tree check passes docs/*.md over in a land-regen base (guards.rs:231-234). The pages, still headed 'Generated from data/ by tad', move only when a session runs an old tad by hand (~/.local/bin/tad is 0.13.0 since 2026-12-23 16:11, by what not known yet) - then one diff carries everyone's backlog (walleye #2229: 92 lines of backlog.md and 145 of research.md for one row). Today walleye's render moves 7 pages (+274 -37); surya's none. Ways: retire the pages (tad q/view; Takes-out lines, READMEs fixed); write the ones people need as composed pages (land-regen runs ikb compose, compose --check in CI; ikb #230 may lean this way); land always running land-regen alone fixes nothing while it is canon; keeping tad 0.13 for render goes against the decision. ideal-agent's own pages: ideal-agent-drops-render.

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: handed: idealkb's owner makes it for every base (the Top, 2026-12-24)


<a id="runs-land-unnamed"></a>
### Runs land with no role name: the start or land names the gap before a merge signed agent.RUN

Status
: open

Note
: Drift round 2026-12-04 (docs #1279, session log 2026-12-04-drift-round): runs land unnamed. agent.d2219f (this builder's own run, started with no Role line) landed 10 of ideal-agent's 12 (#163-#172), 9 after #163 answered the first count; agent.2fe271 landed the four tables-for-things PRs (docs #1242, device-template #52, surya-lab #483, google-walleye-lab #1842). The rule is decision 2026-11-18-a-run-signs-as-role-and-run; agent-env signs a run with no role as agent.RUN (#157), so the gap is the brief, not the signing. Ways to weigh: the start says once, at a start with no Role line, that the run will sign as agent and asks the starter's brief for one; land names the signer and refuses (or asks) when it is agent.*; orchestrate-agents' brief header already requires Role/Name - who starts runs without it. Next: look around (who started each unnamed run, from what brief), then decide start or land. Drift round 2026-12-23: still so - docs 22 signed, none as the owner's title; surya's Owner line names surya-coordinator; ideal-agent #236 and #237 signed agent.d2219f (this owner session, started with no Role line) against Owner ideal-agent-builder. The pin job's unsigned landings are pin-job-signs. 0.3.135: land names the gap itself - an unnamed landing says so at its start (no AGENT_NAME, signed unknown).

About
: organising-agents

Opened
: 2026-12-04

Needs
: build

Rank
: 20


<a id="practice-49-reaches-the-lanes"></a>
### Practice 49 reaches the lanes: a change that makes a thing records it (ikb thing, ikb answer), prompted from land-a-change

Status
: open

Note
: Drift round 2026-12-04: tad q unanswered empty and things = 0 in docs, surya-lab, google-walleye-lab and device-template, while 2026-12-03 made new things (walleye's petter, the host lease, osfact's lease and pins). One day is short; the next round reads it again. Likely causes, to read before acting: know-the-thing landed 2026-12-03 (0.3.92-0.3.94) and the bases reached idealkb 0.33.0's tables the same day, so running sessions had not started on it (a-new-way-reaches-a-running-session). Builder's view on the prompt: land-a-change, not the start - practice 49 puts q-until, q-whence and q-why in the change that makes a thing, and land is where every change passes; one line there (a change that makes a new tool, file, service, record or run records it with ikb thing and ikb answer, know-the-thing) costs nothing at the start's weight. Proof: the next drift round finds things > 0 in the lanes that made new things. Drift round 2026-12-23: still not reaching - surya-lab's things.json empty after a day that made two packages, kernel/topics.toml and a procedure; walleye's new tool walleye-rmtfs-fsg-oem not checked against the eleven questions.

About
: organising-agents

Opened
: 2026-12-04

Needs
: research

Proof
: the next drift round counts things > 0 where new things were made

Rank
: 30


<a id="subagent-keeps-parent-role"></a>
### A subagent's compaction never changes its parent's kept role

Status
: done

Note
: Fixed in 0.3.126 (decision 2026-12-23-a-subagent-keeps-no-role-of-its-parents); the Top tests it with a helper of its own.

About
: hooks

Opened
: 2026-12-23

Needs
: build

Proof
: a_subagents_role_never_changes_its_parents


<a id="limit-is-no-stop"></a>
### A usage limit is no stop: a session writes where it stands, sleeps to the reset and goes on by itself

Status
: done

Note
: lab-session-start's section 'A usage limit is no stop' (0.3.127). Whether a background sleep's end re-invokes a session past its reset is the Top's practice from 2026-12-23; not measured here yet.

About
: organising-agents

Opened
: 2026-12-23

Needs
: build

Proof
: a session hit by a limit wakes by its own sleep after the reset and goes on, seen in its transcript (not measured yet)


<a id="role-without-a-card"></a>
### A first prompt naming a role with no card is kept as every practice, not as that word

Status
: done

Note
: 0.3.132: a first prompt whose Role line names no card (a Role line in prose, as the scheduled runs' 'Role: upstreams coordinator's daily lore watch ...', or a typo) is kept as role - with every practice, its Name and Brief kept (the work is still signed with its name), and the start says the Role line names no card. Test a_role_line_naming_no_card_is_every_practice. The scheduled tasks' prompts are their owners' to correct.

About
: hooks

Opened
: 2026-12-23

Needs
: build

Proof
: a first prompt 'Role: comment watch (ideal-agent)' keeps role - and every practice (test to write)


<a id="land-stuck-check-run"></a>
### land never waits forever on a check-run GitHub leaves in_progress after its job and run completed

Status
: done

Note
: 0.3.132: the wait for checks is never without end. With no usual time to read, the stuck limit is 1800 s (it was none, so a watch could block for ever); past the limit, 8 looks that find nothing re-runnable (as google-walleye-lab #2036 waited 12 hours) refuse, naming the unfinished checks - and when the limit was read from the median rather than set, only after an hour in all, so a healthy long check is not refused; a re-run starts the count again. The merge guard of 0.3.130 judges by the rollup after the wait. Test stuck::a_check_stuck_with_nothing_to_re_run_refuses_in_time.

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: a fake gh whose check-run stays in_progress while its job and run are completed: land ends (lands or refuses) within its bound (test to write)


<a id="verify-pinned-tad"></a>
### make verify uses the pinned tad and fails when render fails

Status
: done

Note
: Seen 2026-12-23: ~/.local/bin/tad became 0.19.1 (no render, tad-engine 2026-12-11-tad-drops-render) at 15:24; make verify with TAD=tad printed tad's help and still said 'docs fresh' (render's failure ignored), so #246 landed only on the second try (land-check uses the pinned 0.6.0). Now TAD defaults to the pin and a failing canon or render stops verify.

About
: ideal-agent

Opened
: 2026-12-23

Needs
: build


<a id="ideal-agent-drops-render"></a>
### ideal-agent stops rendering table pages with tad render, as ikb did (ikb-drops-render)

Status
: open

Note
: tad dropped render (tad-engine 2026-12-11-tad-drops-render); ikb's own table pages went (its #177). ideal-agent still renders docs/*.md with the pinned tad 0.6.0 and land settles them on a rebase (regen.rs). Next: weigh what reads docs/*.md here (people on GitHub; the generated-page rule in land and the stale-tree check), then drop or replace them (composed pages), and move the tad pin.

Waits
: idealkb's way for every base: pages nobody is led to go, the few people read composed in land-regen and checked in CI (the Top, 2026-12-24)

Waits kind
: none

About
: ideal-agent

Opened
: 2026-12-23

Needs
: build


<a id="land-settles-marked-files"></a>
### land settles every file marked generated, and tells a session to land again instead of rebasing by hand

Status
: done

Note
: 0.3.128: a file .gitattributes marks merge=binary or linguist-generated settles like docs/**/*.md (main's taken, regenerated) - only when both sides have it and the regeneration writes it, else a real conflict (the review's two silent losses, tested); the stale-tree check uses the same predicate; the merge-tree refusal in a land-regen base says land again (with a clean tree, LAND_REGEN unset), never a hand rebase. Left: land rebasing once itself when main moves under the merge - land-rebases-on-a-race.

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: regen::files_marked_generated_settle_on_a_rebase


<a id="land-rebases-on-a-race"></a>
### land rebases once itself when main moves between its rebase and its merge, before refusing

Status
: done

Note
: 0.3.134: on the local route, when main moved between land's rebase and its merge in a repository that declares make land-regen, land rebases once more itself (records and pages settled), pushes the branch with its lease and merges - never sends the session to rebase by hand. Test local::main_moving_under_the_merge_is_rebased_on_once (a fake git moves main at the second fetch).

About
: land

Opened
: 2026-12-23

Needs
: build


<a id="land-rows-stay-removed"></a>
### land's row settling never brings back a row one side removed

Status
: done

Note
: 0.3.129: a rows conflict is re-marked with its base (diff3) and settled per line as a three-way merge: a base row kept on both sides stays, one gone from one side goes, new rows come in once; a base row gone from both sides (removed vs changed, changed on both) is a real conflict. The review's finding: the first cut (settle only pure additions) refused neighbouring edits. A merge by key belongs in tad (its owner's gap).

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: regen::records_settle_on_a_rebase (a removed row changed on main stops land); settle_rows unit tests


<a id="land-says-it-runs"></a>
### land says it is running its land-check, and refuses a second land on the same branch while one runs

Status
: done

Note
: 0.3.132: land says its first line before anything slow (land: landing BRANCH (pid N) - each step is said as it goes), and holds an exclusive flock on its branch's file in the repository's common git folder (land-running/BRANCH.lock) for the whole landing, its release included; a second land on the branch is refused while the first runs, with the first's pid and time; the kernel lets the lock go when the run ends, however it ends. Test running::a_second_land_on_a_branch_is_refused_while_one_runs.

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: land prints a line before its local land-check, and a second land on a branch with one running is refused (tests to write)


<a id="land-merges-on-a-rerun"></a>
### land never merges while a check is cancelled or re-running

Status
: done

Note
: 0.3.130 (decision 2026-12-23-a-check-passes-only-by-its-conclusion): after the watch, land reads the rollup and passes only on success, skipped or neutral; pending (queued, in progress, cancelled, missing) waits up to 30 looks of 10 s, then refuses; a failed conclusion refuses. Right before the merge it reads again and merges with --match-head-commit. land-stuck-check-run shares the reader: a check left in_progress now waits bounded instead of being read as passed, but its re-run rule is still its own item.

About
: land

Opened
: 2026-12-23

Needs
: build

Proof
: tests/land/rerun.rs (#890's states: cancelled, in progress again, failed in the rollup; read again at the merge); github::tests

Rank
: 10


<a id="purpose-first"></a>
### Every role holds a purpose before rules: a short core above the cards, a purpose each session writes and gets back first after compaction, questions to agents first

Status
: done

Note
: The author's four turns of 2026-12-23 and 24, relayed by the Top on 2026-12-24: their own moments are not known, so each is kept at the moment the relay arrived, in the order he said them. Design sent to the Top first (one page in the shared notes folder, purpose-first-design.md); the cards change after his answer. Parts: the core carried by every role; a purpose file per session, given back first after compaction; the way of a question; the drift round reading a sample of turns for it.

About
: organising-agents

Opened
: 2026-12-24

Needs
: build

Proof
: tests/claude_adapter.rs a_purpose_comes_back_first_after_a_compaction_and_at_a_hand_over, a_question_to_the_author_gets_a_note_and_is_never_refused; purpose::tests; two blind readings of the core

Rank
: 1


<a id="guard-schema-redirect"></a>
### The schema check before a landing runs in land at the repository's top, and a check that cannot run stops it

Status
: done

Note
: The Top, 2026-12-24: the guard's schema check took the 2>&1 of 'land 2>&1' for a folder, could not run there, and let land go on unchecked. A first fix read redirections; the review showed the guard's guessing of land's folder from a shell line fails in many more ways (cd --, $PWD, subshells, land --cache) and that from a subfolder the check read no file and passed. 0.3.132: the check moved into land (land::guards::schemas, at git rev-parse --show-toplevel, LAND_SCHEMA_OK=1 declared in the contract); the guard no longer guesses; a check that cannot run stops land (practice 24).

About
: land

Opened
: 2026-12-24

Needs
: build

Proof
: data_schemas::land_refuses_a_branch_adding_a_file_that_names_no_schema (at the top, from a subfolder, LAND_SCHEMA_OK=1, no clone stops)


<a id="land-schema-untracked"></a>
### land's schema check reads only what the branch adds or changes, not untracked files in the tree

Status
: done

Note
: 0.3.133: land's check judges only what the branch commits (schemas::check_branch: git diff MERGE-BASE HEAD); a file only in the tree, as a report a check left, is never asked. The schemas command keeps the tree and untracked files for work in progress. Test data_schemas::land_refuses_a_branch_adding_a_file_that_names_no_schema.

About
: land

Opened
: 2026-12-24

Needs
: build


<a id="land-release-one-at-a-time"></a>
### A land's release is held like its landing: a second land --release is refused while one releases

Status
: done

Note
: 0.3.133: a land's release holds one lock per repository (land-running/.release.lock in the common git folder), whichever branch the landing came from; a second release - after a merge, or land --release - is refused while one releases. Test running::a_second_land_on_a_branch_is_refused_while_one_runs.

About
: land

Opened
: 2026-12-24

Needs
: build


<a id="shell-logic-changed-files"></a>
### shell-logic --since reads a script added to an existing file, not only files added

Status
: done

Note
: Review of 0.3.136 (2026-12-24): --since read only files added (diff-filter=A), so a script added to an existing .rs (walleye's modem_reads.rs case) or a loop added to an old .sh went unreported. 0.3.143: --since reads the files added or changed since where REF parted from HEAD; a changed file is judged by what the change adds - a marker (a loop, a function, sed, awk, jq) it now holds more times than before, in a script's text or in Rust's script literals - so a second loop like an old one is new and an old loop's own line edited is not; an awk program only changed adds none. Logic a changed file carried before is said ('old logic PATH'), never failed. The programmer and patrol cards and write-code-by-the-canon and drift-round say so. Live on a scratch repo: 0.3.142 saw 0 files; the new build named the loop added to a.sh (exit 1) and old.sh's loop as old.

About
: practices

Opened
: 2026-12-24

Needs
: build

Proof
: shell_logic::tests::a_changed_file_is_judged_by_what_it_adds, gits_list_is_read_whole, an_if_condition_is_a_command; live on a scratch repo: a pure rename and an if rewritten as && are old, a name with é and a tab is read, a symlink replaced by a loop fails


<a id="guard-quoted-redirect"></a>
### The guard reads a word with > inside it (a quoted filter) as an argument, never a redirection

Status
: done

Note
: The Top, 2026-12-24: with the shell in ~/Projects, the guard read the > of a quoted jq filter (select(.updatedAt > "...") | "x") as a redirection and refused the command as writing there. The parse takes quotes off, so a redirection is now only a word that opens with it (>F, >>F, 2>F, &>F). 0.3.138.

About
: hooks

Opened
: 2026-12-24

Needs
: build

Proof
: guard::tests::a_loose_file_under_projects_is_refused_where_the_parse_sees_it (a quoted jq and awk filter allowed); live: the Top's jq filter in ~/Projects exits 0, a loose write there is refused


<a id="redirections-by-the-parse"></a>
### Redirections are told from quoted words by the shell reader, where the quotes are known - the guard asks for them

Status
: done

Note
: The Top, 2026-12-24: 0.3.138 (#268) let 'echo hi>loose.txt', '>>' and '"a b">' through in ~/Projects while freeing a quoted jq filter: the reader took the quotes off and the guard guessed by a character. 0.3.139: shell::parse gives each simple command its words and its redirections (operator with its fd or &, and its target), an unquoted > or < being an operator wherever it stands; simple_commands is its words; guard and ide_use read the redirections. A maintained parser (brush-parser, MIT) is the lasting home - with shell-reader-own-crate. The rule for a loosened check (old and new on the same cases) is in write-code-by-the-canon.

About
: hooks

Opened
: 2026-12-24

Needs
: build

Proof
: shell::tests::redirections_are_told_from_quoted_words_by_the_parse; guard::tests::a_loose_file_under_projects_is_refused_where_the_parse_sees_it; old-and-new run: 0.3.137, 0.3.138 and 0.3.139 on 14 cases in ~/Projects - only the quoted jq, quoted awk and escaped > changed from 0.3.137


<a id="land-keeps-commits"></a>
### land --keep-commits lands a branch's commits as they are, the checks once on the final tree

Status
: done

Note
: lab-tools' owner, 2026-12-24 (the Top: lab-tools' landing is today's weakest link - 13 read commits waiting, ~30 min each). 0.3.140: land --keep-commits (local route) lands a branch's commits each as it is: a merge in the range refused; rebased on main once when behind (a conflict refuses, the rebase undone); the checks once on the checked head's tree; the last commit made again from that head by commit-tree - same tree, parent, author and date, never the index or a HEAD moved since - with Checked-tree, Checked-with and Landed-by by git interpret-trailers (--no-divider, replaced if there); main fast-forwarded; a release PR waited for. Every title held to the conventional rule and the range to the stale-tree and revert guards before the push. GitHub's route refuses the flag. Review findings (staged work landing, a commit made during the check, a merge dropped, trailers past ---) fixed and tested. Test local::kept_commits_land_as_they_are.

About
: land

Opened
: 2026-12-24

Needs
: build

Rank
: 5


<a id="land-checks-side-by-side"></a>
### land pushes the checked candidate first, so GitHub's checks run while the local land-check runs; main moves when both are green

Status
: done

Note
: lab-tools' owner and the Top, 2026-12-24: the local route checked (lab-tools 19 min) and only then pushed, GitHub's checks following (11 min). 0.3.141: the check is prepared first (its worktree and toolchain, so what it is checked with is known), the commit that lands - squash or kept commits - made with Checked-tree and Checked-with and pushed to the PR's branch first; GitHub's checks run on it while make land-check runs on the same tree, under the landing lock; a local failure posts land/check=failure on it and refuses; on a pass land/check=success, then GitHub's checks on that same commit judged as the GitHub route judges them (the merge guard), and main moves only when both passed. A landing costs the longer of the two, not the sum. Test local::github_checks_run_beside_the_local_check.

About
: land

Opened
: 2026-12-24

Needs
: build

Rank
: 6


<a id="guard-fish-rare-forms"></a>
### The guard reads fish's and the shells' rarer option forms: -c'..', --command=, -C/--init-command, -ic, -xc, -eo pipefail -c, --login -c

Status
: open

Note
: Second review of shell-reader (2026-12-24): fish --command='python3 x', fish -c'python3 x', -C and option clusters pass the guard, which reads only -c, -lc, -ec and --command followed by the next word (fish braces against a word, {python3 x}, were fixed in 0.3.142). The Top, 2026-12-24: the guard catches an agent's honest slip, not someone getting round it; the measure is the 81,861 real lines, where these forms do not appear - a row, not a fix now.

About
: hooks

Opened
: 2026-12-24

Needs
: build


<a id="red-runs-reach-owner"></a>
### At a session's start and a turn's end, the hook says in one line the red runs on main of the repositories this session owns, each once

Status
: open

Note
: Asked 2026-12-24 by o-lpoco-o (orchestration), on the Top's word (red-reaches-its-owner): a red run on any repository's main reaches its owner session without anyone remembering to look, and without a model woken to find nothing. The form, agreed by lab-machine's owner (lab-machine #394 records place and form) with lab-tools' (the writer, item host-queues-red-runs-for-their-owner): ~/.local/state/lpoco/red-runs.jsonl on the lab host, one JSON object per line - $schema first (lab-tools' host/schema/red-run.schema.json), then repository, branch, workflow, run, url, job, head, conclusion, owner (the session title from that repository's AGENTS.md Owner, or null), seen; an entry leaves when that workflow is green again. The hook (SessionStart and Stop) says the reds whose owner is this session's Name (the kept Name, roles::kept_name_and_brief), one line each, once per red - keyed by repository, workflow, run, remembered per session; nothing when there are none or the file is absent; a line that does not read against its schema is said as such, never skipped silently. 0.3.148: built - src/red_runs.rs; said at SessionStart and UserPromptSubmit (a Stop hook's context keeps the session going, so none there), after the practices in room kept for it; matched to the kept Name or the app title (an empty name matches nothing); at most 10 listed (fields cut at 200 chars) and only the listed marked told, the rest following ten at a time; unread lines in one line; a compaction or clear says them again; only a regular file, at most 1 MiB. Open until lab-tools' writer lands a real queue (its owner_of to take the title after 'session titled', asked 2026-12-24) and its schema, against which each line is then read.

About
: hooks

Opened
: 2026-12-24

Needs
: build

Proof
: tests/red_runs_cli.rs and red_runs unit tests; live with a fake queue: said once, again after a compaction, a 20 KB field leaves the card and practices whole, a FIFO answers in 45 ms

Rank
: 7


<a id="release-waits-for-landing"></a>
### A release's landing holds the repository's landing lock, so it never moves main under a landing's check

Status
: done

Note
: lab-tools' owner, 2026-12-24 (lab-tools PR #929, --keep-commits, local route): the local check and GitHub's passed, then main refused the checked commit as non-fast-forward - during the 25 minutes of checking, the host's timer landed the release PR of the previous landing (#930, v0.65.10). Nothing wrong landed; the next land rebased and checked again. Each landing's own release can so undo the next landing's check whenever two follow within one release interval. Ways: the release's landing takes the same landing lock (it waits while a land holds it, and land takes an open release in first at its start); or land, on a non-fast-forward whose only new commits are release commits (versions, lock, changelog), rebases and re-runs only what those can break. Next: read where the local route's lock is held (local.rs prepare) and where the timer's release lands (land --release, release.rs, the .release lock), and whether they are one lock. 0.3.149: they were two - the local route's landing held land.lock, GitHub's merge of a release PR (both release paths) held only .release. A release now holds land.lock from finding its PR to its merge (release here: before release-plz release-pr, so the PR is made from a main that holds what the waited-for land brought; a bot's PR: once found, its state read again and a merged one left). Order: .release then land.lock; a landing lets land.lock go before its own release. The lock is per clone: a release from another clone or GitHub's button still moves main. Tests release::a_release_waits_for_the_landing_lock, a_bots_release_pr_waits_for_the_landing_lock, a_release_pr_merged_meanwhile_is_left. 0.3.149: both release paths hold the landing lock (land.lock in the common git dir) from finding the release PR to its merge and back at main, and say so while they wait; a release made here takes it before release-plz release-pr; a bot's PR merged meanwhile is said and left. Lock order everywhere: .release, then land.lock; local::land takes the lock from its caller. The lock is per clone: a release from another clone or GitHub's merge button still moves main.

About
: land

Opened
: 2026-12-24

Needs
: build

Proof
: release::a_release_waits_for_the_landing_lock, a_bots_release_pr_waits_for_the_landing_lock, a_release_pr_merged_meanwhile_is_left

Rank
: 6


<a id="land-check-tail-shown"></a>
### land shows the last lines of a passing make land-check, so Checked-with can be read against what ran

Status
: done

Note
: lab-tools' landing-check builder, 2026-12-24: land printed nothing from a passing make land-check, so the check's last line (which crates ran and why) was lost from the landing's output. 0.3.150: on both routes a passing check's last three lines (each cut to 300 characters) follow 'make land-check passed' as 'land: land-check said: ...'; a failing one is shown whole, as before.

About
: land

Opened
: 2026-12-24

Needs
: build

Proof
: check::a_failing_check_stops_before_the_push (3: the passing check's last line is shown)


<a id="builds-never-on-tmpfs"></a>
### The guard refuses a cargo build whose target dir is on a tmpfs (/tmp), naming $AGENT_BUILD

Status
: open

Note
: The Top, 2026-12-24 (night): /tmp - memory - reached 90 %, swap nearly full, before the phone runs at 00:15; three sessions' builders did it independently, this builder's among them (3.9 GB of cargo targets in its scratchpad: an old-vs-new comparison, a review's guard builds, a 1.88 clippy target). A sentence in a brief will not hold; the guard knows places. Next: the guard refuses cargo (build, test, run, clippy, install, check) whose target dir is on a tmpfs - CARGO_TARGET_DIR or --target-dir under /tmp, or a cargo run in a worktree or copy below /tmp with no target dir set elsewhere - and names $AGENT_BUILD as the place. By the rule for a changed check: old and new guards on the same real lines first (the corpus of 81,861 agent commands).

About
: hooks

Opened
: 2026-12-24

Needs
: build

Rank
: 1
