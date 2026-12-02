# Agents route around the model - the trail, the measure, the causes (2026-12-02)

Material of research agents-route-around-the-model: why linux-phone-oco's agents wrote logic in shell that
re-derives from text what osfact models in Rust, and why none raised the gap. Read from each repository's
origin/main on 2026-12-02 (walleye f502a04f; ideal-agent 43f8146).

## The author's question (2026-12-02)

"can we first start investigation for our agents how did that happen, for ideal-agent to adjust instructions,
knowledge bases where agents look, by the end of the investigation so that this doesnt happen, and if agents
see a need that is awkward or uncomfortable to meet with what we have they dont warp into solving the task
anyway possible they communicate it up to coordinator"

## The trail of the case

- `google-walleye-lab tests/host/osfact-alpine-profile.sh`: born #1518 (2026-11-30, landed by
  walleye-builder), grown #1627, #1637, #1646 (osfact pins 0.16-0.18), #1707.
- `tests/host/osfact-debian-profile.sh`: #1774 (2026-12-02), landed by the research-debian-base session (a
  research lead), "the Debian twin of osfact-alpine-profile.sh". Its brief asked for "a failing test", nothing
  of its form. It reads the parts' TOML with `grep -HE '^path *= *"etc/(conf\.d|init\.d|runlevels)/'` (the
  relation "files only OpenRC reads" held as a regex), `grep -h '^path' | sed` for the files a part writes,
  guesses unit paths (`usr/lib/systemd/system`, `lib/systemd/system`) and the preset's line shape.
- What osfact offered then: a public Rust library (`osfact/src/lib.rs`: `part`, `tree`, `compose`,
  `initsys` - the init adapter with `PRESET_FILE` and the wiring of a neutral service), `osfact check`
  (refuses what pack refuses, changes nothing) and `osfact schema`. No command lists a composed image's files
  or services, and the init adapter does not say which files an init reads. No walleye crate depends on osfact
  (tools/*/Cargo.toml, procedures/steps). Nothing in docs' backlog asked osfact to be queried: the gap was never
  raised.

## The measure (ideal-agent shell-logic, this change)

| lane (main) | .sh with logic, all | added since 2026-11-19 | added since 2026-11-26 |
|---|---|---|---|
| google-walleye-lab | 199 of 222 | 109 of 125 | 61 of 67 |
| lab-tools | 24 of 30 | 1 of 2 | 1 of 2 |
| docs | 34 of 36 | 2 of 2 | 0 of 0 |
| surya-lab | 27 of 32 | 3 of 3 | 0 of 0 |

Walleye's new ones: 95 in tests/host, 7 tests/health, 2 tests/ci, the rest build/ and bin/. Landed by
walleye-builder in 108 of the 120 commits since 2026-11-19 that touched tests/host/*.sh. The 2026-12-02
brief's rougher count (198, 23, 34) agrees.

## What each start carried

- Practice 21 reached every role: the builder, keeper, research-lead and programmer cards all list it, and its
  first sentence is clear ("shell only for one-off glue ... no parsing, no loops over data, no functions").
- Practices 26 (refining first), 27 (signs) and 32 (the whole) - the ones that say "raise the gap" - were on
  none of builder, keeper, research-lead, programmer and lane-coordinator; only on the coordinator,
  orchestrator, patrol and steward cards. No card named a route for "what we have does not fit": the keeper's
  route was for "a question it cannot decide", and a builder or keeper who can work around a gap has no
  question it cannot decide.
- linux-phone-oco's builder brief (docs ideal-agent-linux-phone-oco/builder.md): walleye-builder "any program
  in Rust with argenv, no new Python"; surya-builder "a program in Rust with argenv ..., no new Python or shell
  logic". Surya's lane added 3 logic scripts since 2026-11-19, walleye's 109: a test was not read as a
  "program", and walleye's line does not name shell.

## What steered it

1. **Imitation of the folder.** walleye tests/host holds 177 files, nearly all shell; its AGENTS.md teaches
   `sh tests/host/phone-state.sh`, `battery-ok.sh`; the twin was there to copy. device-template's tests/
   seeds `tests/ci/check-device-toml.sh`.
2. **Decisions read as a carve-out.** docs 2026-11-17-health-checks-shell-and-rust: "shell for readings
   (sysfs, a command's output, a few readable lines on BusyBox)" - written for the phone, read as any
   "reading"; 2026-11-18-workarounds-read-as-one point 4 names "walleye's tests/host (its images' checks)" as
   the home of device-specific scripts, point 5 "shell for one-offs that run commands and read their lines".
   Practice 21's own "existing shell stays as it is" let a twin pass as continuation.
3. **No way to ask the model that was easy to see.** osfact's library was public but nothing said a test may
   depend on it; no command answers "which files does this composition write, which init reads them".
4. **The research method's failing test had no form.** research-a-feature step 5 asked for "the failing
   test the feature needs"; written fast, it was a copy of the nearest test.
5. **No gap route on the doing roles' cards** (above), and the lane coordinator, which would receive it,
   did not carry practice 26 either.
6. **Nothing measured it.** The guard refuses Python; nothing counted shell logic, in land checks or the
   patrol's round. A rule with no measure drifted the way the folder went.

## How others keep contributors on the model and surface friction

- Toyota's jidoka and andon cord: a worker who meets an abnormality stops the line and calls, rather than
  working around it - the stop is the signal that improves the process.
- Spotify's golden paths and the "paved road": make the supported way the easiest to find and copy;
  fragmentation came from each team copying what was nearest.
- ArchUnit: architecture rules written as tests in the project's own test suite, so the rule is measured on
  every change instead of remembered.
- Kent Beck: "make the change easy (warning: this may be hard), then make the easy change" - the missing query
  first, then the test that uses it.

Taken: stop-and-raise as the doing roles' rule with a named route (jidoka); the way to ask osfact written where
agents look first (paved road); a measure the patrol runs and lanes can put in CI (ArchUnit); the query is the
first backlog row (Beck). Set aside: a guard refusing shell edits (practice 27: a sign is answered by refining
the whole, not a guard; and phone-side BusyBox readings are legitimate).
