# Where names are made - the look-around behind one-name-per-purpose

Read 2026-12-07 off ideal-agent and ideal-knowledge-base at origin/main (e988c28, 88d6c3e) and the desktop app's
start_session contract, for the author's two turns of that day (tad q about organising-agents). One piece of work
carried three or four names; this says who makes each.

| Name | Made by | Shape | Example |
|---|---|---|---|
| a record's id (backlog, research, subject, upstream, source) | ikb, `text::slug` from the brief or title when `--id` is not given (ideal-knowledge-base `ikb/src/text.rs`) | lowercase words in dashes, cut between words at 48 characters; a decision's and a practice's carry a date or number in front | `branch-names-role-what`, `agents-route-around-the-model` |
| the records' wording of `--id` | idealkb's generic `records/*.sql`, laid into every base | "a-short-name" - says nothing of length or of what the name is for | |
| the signing name | the brief's `Name:` line, by whoever writes the brief; ideal-agent `roles::name_in` accepts `[a-z0-9-]`; scripts/agent-env adds six hex of the run | standing role `<place>-<role>` (orchestrate-agents); a one-purpose run so far `ROLE-what`, typed by hand | `linux-phone-patrol`, `steward-one-name-per-purpose` |
| the branch | the session, `branch ROLE/WHAT` (land-a-change) | WHAT typed by hand, again | `builder/structure-homes` |
| the brief file | the starting session, by hand | `ROLE-brief-WHAT.md` in the notes folder | `research-brief-programs-surface.md` |
| the session's handle | the app: `start_session` `name`, `[a-z0-9-]`, at most 24 characters, derived from the title when omitted | cut at 24 mid-word | `builder-rust-ide-one-as`, `upstreams-coordinator-th` |
| the session's title | the starting session, prose, under 60 characters | prose | "Builder: conveyor's Arch release gaps" |

What is: names are already composed words where a tool makes them (ikb ids, the Name line's charset). The
same purpose is named again by hand at each carrier (Name, branch, brief file), and the app makes a fourth by
cutting the title, so they drift (practice 31, 47: a fact typed again). Nothing ties them to one record.

How others do it (from what the reader knows): a ticket key carried into the branch and the commit
(`PROJ-123-short-what` in Jira/GitHub flows), the kernel's topic branches named once and used in the
cover letter and the merge, Kubernetes' object names (DNS-label, lowercase and dashes, at most 63, carried by
every object that belongs to it). Common: one key, made where the work is recorded, carried verbatim.

The tightest carrier is the app's handle, 24 characters; a name that fits it is carried whole everywhere.
Two to four words fit 24 (`a-programs-surface` 18, `one-name-per-purpose` 20).
