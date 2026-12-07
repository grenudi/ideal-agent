# ikb makes a purpose's name - a finding for ideal-knowledge-base's owner

From ideal-agent's decision 2026-12-07-one-name-per-purpose (the author's turns 2026-12-07-140506 and -140924):
a purpose - a piece of work, a research, a topic - has one name, its record's id, two to four words in dashes, at
most 24 characters, carried whole by the session handle, the Name: line (ROLE-NAME), the branch (ROLE/NAME) and the
brief (ROLE-NAME.md). The rule lives in ideal-agent (practice 31); the name is made where the record is: by ikb.

What would make ikb the maker of it, for the owner to decide:

1. `ikb/src/text.rs` `slug`: an id made without a date in front (backlog, research, subject, upstream, source,
   thing) is cut between words at 24 characters - the app's session handle is `[a-z0-9-]`, at most 24, so a
   longer name is carried in two forms (`builder-rust-ide-one-as`). Dated ids (decisions) keep 48.
2. The generic records' `--id` wording, now "a-short-name", says what the name is for: "the purpose's name: two to
   four words in dashes, at most 24 characters - the one name its session, branch and brief carry".
3. ikb says the made name on its own line (`name NAME`), so the session that records a purpose takes it from there.

Until then the rule stands without it: agents give `--id` when the made one is longer or does not read well.
Material: ideal-agent research where-names-are-made (research/organising-agents/2026-12-07/).

Amended the same day (decision 2026-12-07-abbr-role-domain-purpose, superseding 2026-12-07-abbr-role-purpose; turns
2026-12-07-141102, -141435, -142045): an agent's full name is ABBR--ROLE--DOMAIN--PURPOSE. Parts split by two
dashes, words by one; DOMAIN the repository (or lane) whose base holds the purpose's record; a domain's standing
owner has the purpose `owner`; ABBR one dashed part per name part - ROLE's initials, DOMAIN's abbreviation in use
(ikb, lpoco, rio) or initials, PURPOSE's initials (`owner` is o): b-rio-pp--builder--rust-ide-one--pacman-packages,
b-ikb-o--builder--ideal-knowledge-base--owner. For ikb, should its owner take it:

4. `ikb name --role R --purpose ID` printing `ABBR--R--DOMAIN--ID`, DOMAIN the base's own repository name, so no
   session forms the abbreviation by hand; `--purpose owner` for a standing owner.
5. A home for the abbreviations in use, as a field of the row that names the thing (a subject, an upstream, a
   thing), so (4) reads them rather than a list kept in a decision.
