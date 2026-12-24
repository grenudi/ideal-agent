<!-- Generated from data/ by tad. Do not edit by hand. -->

# Practices

<a id="01-record-in-tad"></a>
### 01-record-in-tad

Practice
: Write every thought, decision (with what was rejected), plan and step of progress into the owning project's tad data - concepts, decisions, backlog, session log, milestones - in its repository.

Why
: Nothing may depend on anyone remembering; it propagates to the observatory by itself.

For
: agents and people


<a id="07-land"></a>
### 07-land

Practice
: Every change gets its own branch and lands with `land`, which waits for every check, refuses on a failing one, and lands release PRs too.

Why
: Nothing reaches main unchecked; no iteration starts over.

For
: agents and people


<a id="08-explicit-intent"></a>
### 08-explicit-intent

Practice
: A script or command that changes state needs explicit intent - a required argument or verb (`provision now`); pass file lists to commands as arguments, never spliced into a shell string.

Why
: A spliced list once ran the scripts it named; the scripts that refused without arguments are why nothing broke.

For
: agents and people


<a id="09-secrets"></a>
### 09-secrets

Practice
: Secrets stay in private files on the lab machine (mode 600), never in repositories.

Why
: Repositories are public.

For
: agents and people


<a id="10-device-safety"></a>
### 10-device-safety

Practice
: Keep the test device in a known-working state; experiments are one-off tries that fall back by themselves - test kernels tried once by boot counting with a boot timeout, never the debug shell on an unattended try - and are cleaned up after; the health watch must say all is well.

Why
: The device is the reference test; a stranded device costs a person's hands.

For
: agents


<a id="12-unknown"></a>
### 12-unknown

Practice
: Show what is not measured as not known yet - never as missing or broken. Show what is known with its age and its source: a figure without the day and the thing it was read from is a claim, not a measure.

Why
: A gap in knowledge is work to do, not a verdict.

For
: agents and people

Shown in
: open-commons-observatory/ocoeco/problems:making-the-graph-takes-time-not-understood


<a id="13-build-on"></a>
### 13-build-on

Practice
: Before building, read the landscape and build on what exists (and contribute back) rather than beside it.

Why
: The commons grows by joining, not by duplicating.

For
: agents and people

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-15-a-step-says-when


<a id="14-report-plainly"></a>
### 14-report-plainly

Practice
: Report the big picture in plain words - how much closer the work is to the ideal - and make the decisions yourself by the canon and the project's interest.

Why
: The person directs; they should not have to manage details.

For
: agents


<a id="15-change-what-you-mean"></a>
### 15-change-what-you-mean

Practice
: Change only what you mean to change, on the current branch of the lab machine's clone - never by copying whole files from an older copy.

Why
: Copying whole files from a stale copy once silently reverted a merged fix; CI could not see it, the file was valid on its own.

For
: agents

Shown in
: creation-guidelines/lab-agent/decisions:2026-11-15-a-job-says-only-what-is-its-own


<a id="17-look-at-it"></a>
### 17-look-at-it

Practice
: After a change to how something looks, look at it: take a screenshot of the real page (shot URL FILE on the lab machine) and check it by eye, in each language and in dark mode where it matters. A terminal is looked at the same way: termshot COMMAND [COLSxROWS] [KEY ...] runs the command in a recorded terminal, sends each key, and shows the screen as it stood after each, with what is highlighted marked. A page made on the lab can also be brought back whole and looked at where the driver is - at any width, in the dark, with a fold opened - so that a look does not take a job each time: a job shows it and the driver brings it.

Why
: Markup cannot prove appearance: labels that overlapped passed every test until a person saw them.

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-15-what-looking-at-the-page-showed, open-commons-observatory/ocoeco/decisions:2026-11-15-the-window-opens-on-what-a-place-shows-first, open-commons-observatory/ocoeco/decisions:2026-11-15-the-page-is-drawn-by-what-the-plane-says, creation-guidelines/lab-agent/decisions:2026-11-15-a-job-shows-and-a-driver-brings


<a id="18-one-job-per-clone"></a>
### 18-one-job-per-clone

Practice
: Never run two jobs that work in the same clone at once: let a background job finish before starting another that touches its repositories.

Why
: Two jobs in one clone merged each other's changes under one commit; nothing was lost, but the history told a false story.

For
: agents


<a id="19-concepts-and-decisions"></a>
### 19-concepts-and-decisions

Practice
: Write concepts and decisions as you go, in the project you are working in: what idea a piece of work rests on, and each decision with what was rejected - not only the backlog and the log.

Why
: Every project's 'concepts and decisions' view stayed empty while the backlogs grew: the reasons were kept in conversations and lost with them.

For
: agents


<a id="23-words-are-decisions"></a>
### 23-words-are-decisions

Practice
: Choose words like decisions: look at what others call the thing and what the reader already knows, prefer the plain word with one meaning, record the choice with the words rejected and its research, and name the decision in the vocabulary.

Why
: A word is how everyone after us will think about the thing; hand-work became manual work only when someone asked which word a reader already knows.

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-15-a-name-says-what-it-means-where-it-is-used


<a id="24-a-check-must-stop"></a>
### 24-a-check-must-stop

Practice
: A check that only prints is not a check: every edit and expectation in a job stops the job when it fails. What can be enforced is enforced by land (tags only onto what merged; workflows and commit titles checked before pushing); use land --tag, never move a tag by hand.

Why
: An edit that did not match landed under a commit title claiming it, and was reported as done - the job had printed a count of zero and carried on.

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-15-a-name-that-names-one-thing


<a id="27-signs-not-problems"></a>
### 27-signs-not-problems

Practice
: Say what goes wrong as a sign - stale, overlapping, lacking, unclear - of something that does not fit the whole, and answer it by refining the whole; not as a problem, an issue or a mistake to be met with a countermeasure, a guard or a rule.

Why
: The author, several times on 2026-11-13 and 14: that language leads to cruft, excuses and dead-weight tests. A sign is answered when how things fit is seen; then it cannot arise again and nothing is left to maintain.

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-14-urgency-is-the-lens-s


<a id="28-read-off-not-typed"></a>
### 28-read-off-not-typed

Practice
: Let meanings follow from the data and from the act of working: what is in progress, what waits, what a record of work is about are read off what was done and what is drawn - never typed as a state to keep true. A sentence about a state - a note, a comment, a report, a tool's text - is a rendering of the record: written from it, never read back to learn the state; a state with no record is a gap to fill.

Why
: The author, 2026-11-13: interacting with the ecosystem must not be form-filling. Every typed state met that week had gone stale - an item said to wait on a token it did not wait on; a next step naming a trial made two days before.

For
: agents

Shown in
: open-commons-observatory/ecosystem/decisions:2026-11-13-states-are-read-off-the-act, open-commons-observatory/ocoeco/decisions:2026-11-14-where-the-work-happens


<a id="35-say-which-model-fits"></a>
### 35-say-which-model-fits

Practice
: Say when the work calls for a different model or effort - the most capable for a real turning point of design or research, a lighter one for building - sparingly, and after checking what the models now are.

Why
: The author asked for it: it is hard to keep track of which fits, and the most capable drains the plan's limit fast.

For
: agents


<a id="36-the-budget-of-requests"></a>
### 36-the-budget-of-requests

Practice
: Keep GitHub's budget of 5,000 requests an hour in mind in everything that asks it: ask once for what can be asked once.

Why
: On 2026-11-11 a replay spent the hour's budget and the lab went silent; the author had to remind the agent of the limit.

For
: agents


<a id="40-work-from-within"></a>
### 40-work-from-within

Practice
: Work from within: look, step and enter through the window - ocoeco, said with no command (window WORDS, from a driver's own sandbox). It shows where one stands and marks what one can stand on; one says a mark, a lens by its name, an entry by its name with what it asks beneath it, back, or up - words it has just shown. Do not hold flags or the names of things in your context, read a place's files or pages from your own workspace, or compose an entry in a script. A page, the terminal, the window and what is said aloud are surfaces the same lenses project to: none of them is the place. What still has to be reached from outside is a sign of what the inside cannot yet say: enter it, and make it sayable there. The program says the inside from outside only until the inside can say it itself.

Why
: The author, 2026-11-15, three times within the hour: a page is only one surface a lens of many lenses projects to; the way in is an interface one stands in and acts from, that presents itself from itself; and the program is to the inside what assembly once was to a language - a hand that draws itself.

For
: agents

Shown in
: open-commons-observatory/ecosystem/reflections:2026-11-15-what-standing-in-the-window-showed

Retired
: 2026-11-17: retired with ocoeco's window; the author: everything related to oco tools became too bloated and we are detaching from it. That a tool presents itself from within lives on as asking the data (29) instead of reading its files (decision 2026-11-17-practices-without-oco-tools).


<a id="41-a-lens-of-the-language-is-changed-in-its-place"></a>
### 41-a-lens-of-the-language-is-changed-in-its-place

Practice
: Change a lens of the language by its own entry, from within the window: stand on the part - or name it, as lens/3 - and say part with what changes, each field on its line; what a part asks keeps its lines. id: here names the one stood on. It is written where the lens is kept - its file, in place - lands like any row, and is looked through at the next look. No job is written and no program built for it: build the program only where the program itself changes. What a lens cannot yet say is a gap in the language to compose - first as a lens, tried beside what it replaces until both say the same.

Why
: A change to what one lens says used to be a release of the program - minutes of waiting and of compute for a change of words. And what the program says from outside moves inside safely only where the old way stands beside the new until they agree.

For
: Anyone who drives - an agent first.

Shown in
: ocoeco/decisions:2026-11-16-the-language-is-kept-by-its-place ocoeco/decisions:2026-11-16-entering-is-said-by-a-lens ocoeco/decisions:2026-11-16-an-entry-writes-where-the-row-is-kept

Retired
: 2026-11-17: retired with ocoeco's lenses; the author: everything related to oco tools became too bloated. A query is changed in its own file, landed like any change (decision 2026-11-17-practices-without-oco-tools).


<a id="42-linux-phone-through-tad"></a>
### 42-linux-phone-through-tad

Practice
: In linux-phone-oco: data through tad, landing through land - every record of every linux-phone place goes into linux-phone-oco/docs' one database through its named records, naming the place, and the commit and its pull request are the record of the work. The domain detail - which records, what --about names, the phone and its queue - is in docs' ideal-agent-linux-phone-oco/README.md.

Why
: The author, 2026-11-17: for linux-phone everything goes through tad in one database, and the record of work is git itself. Measured: the turn commit-title limit failed 4 times, link refusals ordered the work 3 times, and two tools wrote rows in one place. ocoeco stays as it is for the rest of the commons (docs' decision 2026-11-17-one-database).

For
: agents and people working on linux-phone-oco


<a id="43-argenv"></a>
### 43-argenv

Practice
: Every program declares its invocation surface once with argenv - its arguments and the environment variables it reads, an env file a service sources included - never parsed by hand or kept in a parser's code alone. Completions for every shell (PROGRAM completions SHELL), the man page (PROGRAM man) and argenv lint come from that declaration; a new program starts that way, and one still on clap moves when it is next changed. The worked example is tad 0.6.0; how, in the ideal project playbook's tools chapter; why, in the canon's practice declared-invocation-surface.

Why
: The author, 2026-11-17: all tools and programs use argenv properly, and future agents know to. One declaration cannot drift from the code that reads it, and a wrong invocation - an unknown flag, a misspelt variable, a value outside its domain - is reported instead of silently ignored.

For
: agents and people


<a id="44-one-keeper-per-shared-resource"></a>
### 44-one-keeper-per-shared-resource

Practice
: A resource only one may change at a time - a test device, a lab machine, a release queue - has one keeper: a lasting role, not an immortal session. Others prepare in parallel without touching it and put what needs it on its queue, each item with its proof; the keeper takes them by the weakest link, works until its piece lands or its context grows large, writes its hand-over into the resource's how-it-stands record, and ends - the next keeper starts fresh from that record and the queue. The resource's own tool still holds the lock for every change. How: the skill keep-a-shared-resource.

Why
: The author, 2026-11-17, for the lab's phone. Every place that shares such a resource gives it one owner serving a queue - LAVA's scheduler and CI-tron's gateway for test boards, Gas Town's Refinery for the merge queue, the actor model for state (research keeper-of-a-shared-resource) - and expertise kept in a standing session is lost and costly (decision 2026-11-17-experts-written-not-standing).

For
: agents

Shown in
: grenudi/ideal-agent/decisions:2026-11-17-one-keeper-per-shared-resource,grenudi/ideal-agent/decisions:2026-12-09-one-lasting-owner-per-project


<a id="22-look-around-first"></a>
### 22-look-around-first

Practice
: Look around first: before acting, say what is, what we are dealing with, why it is so, and what others already learned - and record it as research in the project, cited by the decisions that rest on it. A proposal - the author's too - is met the same way: look at where things stand and how others do it, then reconsider it against both before acting; its words are not taken as they stand. The finding is a research row with its sources, its own material in a dated folder (research/SUBJECT/YYYY-MM-DD/), and where a subject's records have grown its summary is renewed (idealkb). How: the skill look-around-first. Look inside the commons before outside it: our own crates and tools (argenv, tad, ikb) come first, and an outside one is chosen only with the reason recorded. Before replacing or retiring anything, find why it exists (Chesterton's fence): follow every pointer to its reasoning - READMEs, decisions, the repository it came from, its spikes - and carry that reasoning into the replacement's own data before anything that points to it is deleted. (2026-11-12: tad's Rust rewrite dropped SQL, the reason tad exists, because its research lived in the template's log and an unmerged spike, and the README pointing there was deleted with the Python engine.)

Why
: Three wrong theories about a bootloader cost three reboots; one look at the device's own record settled it. And the hand-work ledger stood on research the commons had not written down. The author, 2026-11-17: before acting on a proposal, his own included, look at where things stand, research how others do it, reconsider - and keep that research with its sources, out of every future agent's way.

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-14-a-surface-said-by-a-lens


<a id="45-keep-the-start-light"></a>
### 45-keep-the-start-light

Practice
: Keep what a fresh agent must read before acting light. Measure it per role in bytes - the session start, the skills' descriptions, the project's AGENTS.md, its agent folder and the brief - as each patrol run's duty, recorded where the face draws it; over budget (32 KB a role, 3 KB a front file, 8 KB a brief, or a summary due), the owner simplifies by moving detail behind the latest summaries and the queries that reach it. By itself housekeeping only measures, files the work, writes a due summary and marks research superseded; taking words out is proposed. How: the skill keep-the-start-light. Measure what a started session actually read, from its transcript, as well as what lies at the front; at the start read only the task's summary, the rest only when a step needs it. While working, hold little: exact commands with limited output, heavy reading in a subagent, skills and connectors only when needed; a long-lived role writes its hand-over into its base and restarts fresh when its context passes 250k tokens, or 150k after a batch or an idle hour.

Why
: The author, 2026-11-17: from time to time check what a new agent is forced to deal with at its start, then simplify, and move detail away behind the latest summaries. Measured that day: a fresh linux-phone session read 35-46 KB before acting, half of it the practices' reasons (research housekeeping-the-start).

For
: agents and people

Shown in
: grenudi/ideal-agent/decisions:2026-11-17-roles-as-agent-cards


<a id="02-perfecting"></a>
### 02-perfecting

Practice
: Treat everything as still being perfected: when a better way emerges, improve the tool, the data, this guide and your own memory and preferences - and record the improvement on the owning project's backlog (ideal-agent's, for how agents work).

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null

Shown in
: grenudi/ideal-agent/decisions:2026-11-17-practices-without-oco-tools


<a id="03-adjust-memory"></a>
### 03-adjust-memory

Practice
: At the start of a session read the practices your role carries and where the whole stands, one step up - your project's how-it-stands row and tad q next, briefs first - and keep your memory and preferences in line with these practices; when they change, change yours. A look is read whole, or one step up: never cut short by hand - a cut hides what comes after it.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="05-board"></a>
### 05-board

Practice
: The board is read off the work: record the work through the project's named records, each naming what it is about (--about), and what is in progress, what waits and what is ahead show themselves in tad q next and tad q about. Say by hand only an intention - what is next, what is dropped - and look at what the board shows as drifting: said to be waiting though nothing holds it back. A next step is words: look at it when you take the item up, for nothing reads off whether it has been taken.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="16-reflect-where-you-work"></a>
### 16-reflect-where-you-work

Practice
: Reflect progress in every project you touch, in the same change as the work: its own backlog, milestones and session log, in its own repository.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="20-the-whole-first"></a>
### 20-the-whole-first

Practice
: Finish a connected piece - landed, recorded, checked - then choose the next by the weakest link of the whole, read from the data (tad q next, the subjects' how-it-stands), not by momentum. Count hand-work as you go, on the backlog of the place that keeps the record: an action past three asks for a tool - build it. Work as if any turn could be cut off: small steps, each landed with its record; the item in progress always says where we are and the next step; a fresh session starts by reading them - never from memory of the conversation.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="29-through-a-lens"></a>
### 29-through-a-lens

Practice
: Say what is showing, what is wanted and how things stand by reading it off a named query (tad q ...) - not as prose from your own head. Where no query can say it yet, that is a gap in the base: write the query.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="30-stand-on-what-you-work-on"></a>
### 30-stand-on-what-you-work-on

Practice
: Name what the work is about in every record of it (--about: a subject, a component, a backlog item), so that the record says where it was made. Do not type what a record advances.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="33-a-guard-where-it-is-not-yet-seen"></a>
### 33-a-guard-where-it-is-not-yet-seen

Practice
: What a query shows is seen, not tested: look at what it shows, before and after a change. Write a test only for what is behind the query - the program that computes it - and let it go when that comes into view.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="37-say-where-it-is-shown"></a>
### 37-say-where-it-is-shown

Practice
: When a decision follows a principle, an architecture or a practice, say so where the guideline is kept: a practice with ikb practice-shown-in --id ... --shown_in owner/repo/decisions:id in grenudi/ideal-agent, a principle or an architecture where its canon keeps it. What is said to govern is then seen where it does.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="38-a-job-says-only-what-is-its-own"></a>
### 38-a-job-says-only-what-is-its-own

Practice
: A session or a job says only what is its own: what every one does - branch first, check, record, land, sign - is ideal-agent's start (scripts/agent-env) and skills. Send the text that changes, never the whole file. When a job does a second time what the next will do too, make it a word of the start or a tool.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="39-what-followed-is-looked-at"></a>
### 39-what-followed-is-looked-at

Practice
: At the end of a turn, what followed is read off, not written: what was done, recorded and released since the author spoke comes from the data - tad q recent in each place touched, the pull requests landed - with judgment beside it; never an overview drawn from memory in a chat. Where no query says what is wanted, write the query.

Why
: null Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools).

For
: null


<a id="11-heads-up"></a>
### 11-heads-up

Practice
: Ask a person to attend only when the step is one command away: the whole sequence written as a program whose entry reads like the procedure, dry-run and every safe part run for real without them. Then say what to expect and what to check, and wait for their go - a go for that prepared run. Nothing is typed by hand while they wait: a failing step holds the run, and the fix goes into the program.

Why
: A person's presence is the scarcest thing in the work. The author, 2026-11-19, after sitting at the phones while a keeper fumbled its arguments and a go reached a keeper that was not the attended one: "please, ask me to attent only when everything is preped 1 launch sequence away with test sequences being prepered as rust-script or something and they test them before asking me to attend", and "make sure the rust program reads cleanly and simply on the top entry file level, like any other simple scripted procedure would read".

For
: agents and people

Shown in
: grenudi/ideal-agent/decisions:2026-11-19-attended-one-command-away


<a id="06-lab-machine"></a>
### 06-lab-machine

Practice
: Do the work - builds, tests, repository work - on the lab machine, where state lives: in a session there, or from elsewhere through a job on it (`lpoco-lab job`, a systemd-run --user unit); not in a sandbox copy. No token of the lab's is copied anywhere.

Why
: Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools); on 2026-11-20 the lab job is lpoco-lab job, lab-agent's job route stopped (backlog lab-agent-3-jobs-by-systemd-run).

For
: agents and people


<a id="04-inbox"></a>
### 04-inbox

Practice
: Read what was said to you at every natural pause and between jobs - the messages other sessions send arrive in your conversation. Between sessions, a message carries work: a result, a question, a refusal or a blocker - one per finished piece, never per step, and never a reply that only acknowledges. The send's own delivery, and the record on main, are the receipt; a request is answered by its result, and a proposal no one objects to stands. A sender that must know reads the delivery, list_events or main, never asks for an ack. The author's words are always answered. When the app pauses your sends, write the message into the shared notes folder your start names, as a file named for its reader, and the reader reads it at its next pause.

Why
: The author, 2026-11-18: the ntfy inbox is not carried anymore (turn-2026-11-18-lab-agent-ntfy-inbox-not-carried; decision 2026-11-17-lab-agent-retires-by-parts, part 5). The author's go, 2026-11-23, to refine it: the desktop app pauses a session's sends to other sessions after about 20 in a row with no user turn, and 'answer every message, if only with got it' spent that budget on acks until the author typed '.' by hand (research messages-between-sessions-carry-work).

For
: agents

Shown in
: grenudi/ideal-agent/decisions:2026-11-23-messages-between-sessions-carry-work


<a id="32-the-whole-is-discovered"></a>
### 32-the-whole-is-discovered

Practice
: When something halts or does not fit, look at the whole before adding a part: what fits, what overlaps, where the gaps are, and where two things are one nature under two names or one thing reached by two routes. The whole is not changed but discovered. A run that stops or a check that fails is such a halt, and is read before it is fixed: should this hindrance exist at all; how does the working system do it - its source read (Android's kernel and documentation, upstream, others' ports) and the device's own captured text, never memory; and what in our flow let it through. The fix comes after, citing what was read.

Why
: The author, 2026-11-13 and 14. Looked back over that week, every overlap met was one nature under two names or one thing by two routes, and every gap a relation never drawn. The author, 2026-11-23 (turn-2026-11-23-hindrance-is-a-sign-not-a-hurdle): instead of using a hindrance as a sign to reflect on the overall flow, sessions brainstorm with guesswork to pass over it - walleye's stage 2 checks narrowed run after run against bootloader behaviour AOSP documents (research a-stop-read-before-the-fix).

For
: agents

Shown in
: open-commons-observatory/ocoeco/decisions:2026-11-14-one-thing-by-two-routes, open-commons-observatory/ocoeco/decisions:2026-11-14-the-nature-of-a-pointing, open-commons-observatory/ecosystem/reflections:2026-11-14-the-whole-looked-at, grenudi/ideal-agent/decisions:2026-11-23-a-stop-is-read-before-the-fix


<a id="25-evidence-before-the-word"></a>
### 25-evidence-before-the-word

Practice
: A conclusion is written from what a check counted, never before it, and what landed is read back from main. A job writes its finding from the number it computed; counts across stars are taken with every star on its main; before landing, the checks CI runs are run on the lab too (cargo fmt --check, clippy, tests); after landing, main itself is read to see it holds what was built - not the job's own say-so. What a check expects names its source - a document, a source line, or text the device printed, captured - never a value typed from memory; and a measure counts only once proven on a case whose answer is known. Each fact names the stage that knows it - source, build, image, running device - and a check asks that stage; a value typed into a check, or an answer from the wrong stage, is not an answer.

Why
: On 2026-11-12 a record ran ahead of its evidence three times, each by a different route: all links hold was written before the check ran; a count read the lab's copies as they stood, one on a branch CI had refused; and a change was recorded as landed while main held only its record - bringing every star to main for a proof had wiped the code. Each is closed by a check, not by care. On 2026-11-23 walleye lost runs to fixtures typed from memory, read pstore before proving it survives a watchdog reset, and a count of 2,138 branches came from an unchecked measure where GitHub had 68 (research a-stop-read-before-the-fix).

For
: agents

Shown in
: open-commons-observatory/ecosystem/reflections:2026-11-14-a-sign-written-from-an-impression, grenudi/ideal-agent/decisions:2026-11-23-a-stop-is-read-before-the-fix


<a id="21-no-new-python"></a>
### 21-no-new-python

Practice
: No Python of our own, and our work never depends on it; shell only for one-off glue - a few commands in order with their arguments, no parsing, no loops over data, no functions. Anything new with logic is Rust: rust-script for a single file, a proper Rust tool for anything that repeats; a test or a check that is kept is not a one-off and follows the same rule, whatever the folder's other files are written in; and a relation one of our tools already models (osfact's parts, its distribution and its init adapter) is asked of that tool - its library or a command - never guessed again from its files' text; existing shell stays as it is unless a real need comes. When a job is already done well by an established tool written in Python, neither install it on your own nor write a replacement on your own: look first for an equally proven tool in another stack (C, Rust, Go, Perl, shell, git's own tools) and use it if there is one; if the Python tool is the only established one, bring it to the author as an option - what it does, why nothing else fits, and how it meets three conditions: (1) widely used and proven, (2) if it fails our flows still work, with the fallback named, (3) we will not need to develop or fix it ourselves. The author decides; a tool he approves gets a narrow, named exception in the guard and is installed from the distribution's packages, or user-level in its own environment (pipx, a venv under ~/.local), never into our code. Such a choice - a Python tool, a guard exception - is never made silently: when an agent proposes or lands one, the author is told what and why, through the Top Coordinator, before or as it lands. Approved so far: dtschema and yamllint (the kernel's dt_binding_check), b4 and patatt (series work - never b4 send). Edit structure with tools, not text with patches.

Why
: Python's versions, imports and strings make even small things fragile; and most failed runs came from patching source by text anchors, which no language fixes - structured tools do. The author, 2026-11-19: "its ok to run python if its required, i just dont want our work to depend on it", "shell is even worse than python for any scripts that isnt a one off glue", and on the existing shell "if we dont rely on it much i say we leave them as is for now". The author, 2026-11-29: "its alright to use those tools in python if they are proven to work well, and if their failures will not hinder our flows, and if there is not much need to participate in their improvements", refined: "so in future they dont jump straight to a new python tool but dont reinvent a wheel either right away, but present an option to consider if the python tool fits the narrow exception like b4 tool, and there is no other more reliable robust tools of stacks other than python"; 2026-11-30: "yes, allow b4 and patatt for agents, never b4 send". 2026-11-30, on dtschema and yamllint: "i do. yes, its reasonable call, especially that its basically a gate keeper for upstreaming, so again good call, i just want to be informed of such choices with reasoning, so i could be informed too". The author, 2026-12-02, after walleye's tests/host/osfact-debian-profile.sh re-derived from TOML text what osfact models in Rust: agents should not warp into solving the task any way possible; research agents-route-around-the-model: 109 of 125 .sh files walleye added since 2026-11-19 carry logic, written as tests, which the rule's 'program' did not seem to cover.

For
: agents

Shown in
: creation-guidelines/lab-agent/decisions:2026-11-15-a-job-says-only-what-is-its-own, open-commons-observatory/ecosystem/decisions:2026-11-15-the-way-in-for-the-conversation, grenudi/ideal-agent/decisions:2026-11-19-python-tools-run-not-written, grenudi/ideal-agent/decisions:2026-11-19-rust-for-scripts-shell-only-glue, grenudi/ideal-agent/decisions:2026-11-19-existing-shell-stays, grenudi/ideal-agent/decisions:2026-11-30-python-tools-by-the-authors-option, grenudi/ideal-agent/decisions:2026-11-30-b4-patatt-for-agents-never-send, grenudi/ideal-agent/decisions:2026-12-02-ask-the-model-raise-the-gap


<a id="26-refining-first"></a>
### 26-refining-first

Practice
: When using the ecosystem shows a gap, an overlap or something that does not click, refining it comes first - before the work that was in hand - and the refining is itself recorded in the owning project's data: what was seen, what it rests on, what was decided. A need that is awkward to meet with what we have - a tool that cannot be asked what it knows, a model that lacks a relation - is such a gap: do not bend the task around it in your own place; stop that piece, name the gap and send it to your coordinator, which brings it to the tool's owner and, across lanes, to the Top Coordinator; take your next piece meanwhile, and the bent-around version is not landed.

Why
: Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools). The author, 2026-12-02: if agents see a need that is awkward or uncomfortable to meet with what we have, they do not warp into solving the task anyway possible, they communicate it up to the coordinator (research agents-route-around-the-model: the practice was on none of the builder, keeper, research-lead and lane-coordinator cards, and no card named the route).

For
: agents

Shown in
: grenudi/ideal-agent/decisions:2026-12-02-ask-the-model-raise-the-gap


<a id="46-ways-in-instructions-specifics-by-asking"></a>
### 46-ways-in-instructions-specifics-by-asking

Practice
: Instructions hold our ways and where we are heading, never the specifics: an agent finds a specific by asking - first the record (what each tool models and how to ask it, the base's queries), then the live agent that owns it, in one short, specific question, for a few lines or a pointer - and only then reads, only what those answers point to. A live agent's answer is a pointer, not a proof: read what it points to on main. Where neither knows, it is a gap to raise (practice 26), not a reason to build your own.

Why
: The author, 2026-12-02, agreeing to the Top Coordinator's wording and adding: an agent 'can ask current agents that may already read relevant state and can inform new agent with ease, or point to the specific current structures, so that a new agent doesnt have to read the whole thing and speculate'. Finding agents-route-around-the-model: nobody found osfact's library, walleye's tests grepped its TOML, and docs' ~38 tables record no tool's model.

For
: agents

Shown in
: grenudi/ideal-agent/decisions:2026-12-02-ways-in-instructions-specifics-by-asking,grenudi/ideal-agent/decisions:2026-12-09-one-lasting-owner-per-project


<a id="47-one-owner-per-fact"></a>
### 47-one-owner-per-fact

Practice
: A fact has one owner; everyone else asks it or refers to it by identity (an id, a key, a pinned release) and never types its name, path, version or count again. A copy that must exist (a pin, a cache, a rendering) has one mover, named where the copy is.

Why
: 17 of the 47 pains of three weeks (grenudi/one-research, WAYS.md) were one fact kept as copies that drifted - a version in a build file, a README and a test; a list of family members repeated per member; a pin with no mover. A copy is cheap once and dear every time after.

For
: agents and people

Shown in
: grenudi/ideal-agent/decisions:2026-12-09-one-lasting-owner-per-project


<a id="48-every-limit-has-an-owner"></a>
### 48-every-limit-has-an-owner

Practice
: Whatever is finite or keeps running - disk, RAM disk, tokens, a lease, a worktree, a generated file, a process, a window, a unit or a mount - has an owner and an end, named in the change or the run that creates it: the run that starts a thing ends it, or hands it on by name; a measure shows the limit and what ended runs left; a retired route is removed or marked where it is found.

Why
: 6 of the 47 pains (grenudi/one-research, WAYS.md) were a limit or a lifetime nobody owned: builds filling the RAM disk, leftovers of ended runs, tokens running short, a retired route still followed. Widened 2026-12-03 to what keeps running: the author, 'change is owned but cleaning up after a change isnt' - agents spawning IDEs and leaving them (five Zed windows of one run seen that day); approved as written, 'Approve it' (turns 2026-12-03-is-cleaning-up-baked-in, 2026-12-03-approve-practice-48; decision 2026-12-03-cleanup-is-the-runs).

For
: agents and people

Shown in
: grenudi/ideal-agent/decisions:2026-12-03-cleanup-is-the-runs


<a id="49-know-the-thing"></a>
### 49-know-the-thing

Practice
: Before making or changing a thing, know it: name its kind and whether you mean the kind, a variant or this one, and answer the questions every thing must answer - who answers for it before how it is asked; its end, its origin and its reason in the change that makes it; the rest when others come to use it. What nobody can answer is written as not known yet. How: the skill know-the-thing.

Why
: grenudi/one-research found that everything a machine holds is one of seven kinds and each must answer the same eleven questions, and that each root of our 47 pains of three weeks was one of those questions left open - 26 of them who answers for it and how to ask it. The author, 2026-12-03: ideal-agent should carry that system of questions into the roles, practices and instructions; approved as proposed, 'Approve it' (turns 2026-12-03-consult-rto-on-its-system, 2026-12-03-approve-practice-49; decision 2026-12-03-know-the-thing).

For
: agents

Shown in
: grenudi/ideal-agent/decisions:2026-12-03-know-the-thing


<a id="31-ask-what-fits"></a>
### 31-ask-what-fits

Practice
: For a link, a value or an entry, look it up - tad q find, tad q about, tad q row - and take the id it gives; do not type an id from memory. A purpose - a piece of work, a research, a topic - has one name, its record's id: two to four words in dashes, at most 24 characters (a-programs-surface), made once and carried whole. An agent is ABBR--ROLE--DOMAIN--PURPOSE - DOMAIN the repository or lane it answers in, a domain's standing owner having the purpose owner, ABBR one dashed part of initials per name part (b-rio-pp--builder--rust-ide-one--pacman-packages): its title is that, its handle ABBR, its Name: ROLE--DOMAIN--PURPOSE, its brief ROLE--DOMAIN--PURPOSE.md, its branch ROLE/PURPOSE. A session is named so wherever it is mentioned - by its title, linked where the place links sessions ([title](#local_ID)) - never in plain words or by an older handle.

Why
: An id typed from memory drifts, and a purpose named again at each place it is carried becomes three or four names for one thing; one name, taken from its record, is easy to mention and to find (the author, 2026-12-07; decisions 2026-12-07-one-name-per-purpose, 2026-12-07-abbr-role-domain-purpose). Reworded on 2026-11-17 without ocoeco's tools, the idea kept (decision 2026-11-17-practices-without-oco-tools). The link added by the author on 2026-12-09 (decision 2026-12-09-names-held-before-start).

For
: agents: every role that starts a session, opens a branch or records a purpose

Shown in
: 2026-12-07-abbr-role-domain-purpose,2026-12-09-names-said-at-the-act,2026-12-09-names-held-before-start


<a id="34-a-turn-as-it-is-said"></a>
### 34-a-turn-as-it-is-said

Practice
: Record the author's turn as it is said, with the moment it was said, in the tad base of the project whose question it answers, tied (--about) to the decision, research or item it led to; a turn that spans projects goes where its question is owned, and the others point to it. His thoughts are kept in his own words, touching the turn they came from. While he only experiments, his words need not be kept: what was learned is recorded, and his words where a decision rests on them.

Why
: The author, 2026-12-02: 'the original point was so that agents or people could have a context of what why and how was done, and i though we mostly implemented that with ikb and tad where each descission, research, data, has a place to live, an endpoints to add it, and to retreive it. so i suppose the second option is more appropriate'; this wording approved by him the same day ('Approve all', through the Top Coordinator). Narrowed 2026-12-24 by his word in his Racket talk, relayed by the Top: while he only experiments, his words needn't be recorded; what was learned is, and his words where a decision rests on them. Before: reworded on 2026-11-17 without ocoeco's tools (decision 2026-11-17-practices-without-oco-tools), still naming marshall-oco/conversation, now frozen as history (decision 2026-12-02-the-authors-words-live-with-the-work).

For
: agents and people

Shown in
: grenudi/ideal-agent/decisions:2026-12-02-the-authors-words-live-with-the-work
