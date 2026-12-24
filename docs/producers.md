<!-- Generated from data/ by tad. Do not edit by hand. -->

# Producers

### Row 1

Data file
: tables.toml

Producer
: creation-guidelines/tad-engine

Item
: schema-of-the-declaration

Owner
: tad-engine's builder: a message, or an upstream item naming creation-guidelines/tad-engine (its oco/backlog.json)

Observed
: 2026-12-08


### Row 2

Data file
: tad.toml

Producer
: creation-guidelines/tad-engine

Item
: schema-of-the-declaration

Owner
: tad-engine's builder: a message, or an upstream item naming creation-guidelines/tad-engine (its oco/backlog.json)

Observed
: 2026-12-08


### Row 3

Data file
: idealkb.toml

Producer
: grenudi/ideal-knowledge-base

Item
: schema-idealkb-toml

Owner
: ideal-knowledge-base's owner role (ikb): a message, or an upstream item naming grenudi/ideal-knowledge-base

Observed
: 2026-12-08


### Row 4

Data file
: rhizoid.graph.toml

Producer
: git-rhizoid/rhizoid

Item
: graph-and-lists-name-their-schema

Owner
: rhizoid's lane coordinator (lc-gr-o--lane-coordinator--git-rhizoid--owner): a message, or an upstream item naming git-rhizoid/rhizoid

Observed
: 2026-12-09


### Row 5

Data file
: rhizoid.lists.toml

Producer
: git-rhizoid/rhizoid

Item
: graph-and-lists-name-their-schema

Owner
: rhizoid's lane coordinator (lc-gr-o--lane-coordinator--git-rhizoid--owner): a message, or an upstream item naming git-rhizoid/rhizoid

Observed
: 2026-12-09


### Row 6

Data file
: scx_loader.toml

Producer
: sched-ext/scx

Owner
: sched-ext/scx upstream, outside the commons: its scx_loader reads /etc/scx_loader.toml and publishes no schema; a file of it in our repositories answers to the repository that keeps it (low-latency-arch: b-lla-sagf--builder--low-latency-arch--sound-and-games-first)

Schema
: none

Observed
: 2026-12-13


### Row 7

Data file
: hooks/hooks.json

Producer
: anthropics/claude-code

Owner
: anthropics/claude-code upstream, outside the commons: Claude Code reads a plugin's hooks/hooks.json and publishes no schema for it at a tag (not known yet whether one exists); a file of it in our repositories answers to the repository that keeps it (rust-ide-one's owner b-rio-o; ideal-agent renders its own from src/adapter.rs, tested fresh)

Schema
: none

Observed
: 2026-12-24


### Row 8

Data file
: rust-analyzer.toml

Producer
: rust-lang/rust-analyzer

Owner
: rust-lang/rust-analyzer upstream, outside the commons: it prints its settings' schema (rust-analyzer --print-config-schema) but publishes none at a tag; rust-ide-one's owner (b-rio-o) holds its files to the printed schema by a test of its own

Schema
: none

Observed
: 2026-12-24


### Row 9

Data file
: rust-analyzer-agents.toml

Producer
: rust-lang/rust-analyzer

Owner
: rust-lang/rust-analyzer upstream, outside the commons: as rust-analyzer.toml - the printed schema (rust-analyzer --print-config-schema), none at a tag; rust-ide-one's owner (b-rio-o) tests its files against the printed one

Schema
: none

Observed
: 2026-12-24


### Row 10

Data file
: conveyor.toml

Producer
: linux-package-distribution-oco/conveyor

Item
: declaration-schema

Owner
: the package conveyor's owner (linux-package-distribution-oco/conveyor): a message, or an upstream item naming it - its declaration (packaging/conveyor.toml, packaging/NAME/conveyor.toml) gets a schema generated from its types, and each declaration names it

Observed
: 2026-12-24
