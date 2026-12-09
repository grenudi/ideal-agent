# scripts/ - the executables

`ideal-agent` builds and runs the program; `land` runs this version's `ideal-agent land`, built once from its tag
(rendered by `ideal-agent adapter claude --write`; the lab machine installs it as it installs the shell land, by
lab.toml's pin); `agent-env` is the shell every session and job starts from
(`branch`, `land`, AGENT_NAME, AGENT_BUILD). The rest are checks run by hand or by patrol, each saying its use
in its first lines: clones-check, route-check, start-weight, read-weight, who-lands, workarounds,
overlay-check, lab-agent-free; `install-tad.sh` installs tad.
