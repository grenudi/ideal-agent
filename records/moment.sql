-- A way bound to its moment: what is said at which event, for which act (a moment of that id is replaced);
-- `ideal-agent moment` reads it from the next tool call, no change to the program.
-- --id         string   a-short-name
-- --event      string   after-tool (before a tool, the guard holds the ways)
-- --tools      string   the tools whose call is the act, |-separated: Bash, Edit|Write
-- --command    string?  for Bash: the words a simple command begins with (git commit)
-- --path       string?  for a file tool: a part of the path it names (.rs, /data/), |-separated alternatives (.toml|.json)
-- --says       string?  what is said, in plain words
-- --practice   string?  the practice it says, by id (its first sentence is said)
-- --once       string   session (once per session and subagent) or every
-- --built_in   string?  a moment whose condition is in the program, by name (ide-hint)
-- --why        string   what happened when it was not said there
DELETE FROM moments WHERE id = $id;
INSERT INTO moments (id, event, tools, command, path, says, practice, once, built_in, why) VALUES ($id, $event, $tools, $command, $path, $says, $practice, $once, $built_in, $why);
