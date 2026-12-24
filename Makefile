# Thin entry point. The data engine is tad (creation-guidelines/tad-engine), a released Rust tool;
# tables.toml declares the tables and the rules across them.
SHELL := /bin/bash
# tad is the pinned one (scripts/install-tad.sh, its checksum checked), kept under the cache, one folder per pin:
# the tad on PATH may be a later release with no render (tad-engine 2026-12-11-tad-drops-render).
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/ideal-agent/tools/$(shell sha256sum scripts/install-tad.sh | cut -c1-16)
TAD ?= $(TOOLS)/tad
# The format of the rendered pages: md (the default), rst, or both as md,rst.
export DOCS_FORMAT ?= md

.PHONY: setup check canon render sql verify land-check
setup:            ## install tad from its pinned release (its checksum checked)
	./scripts/install-tad.sh
	$(TAD) engine
check:            ## every row and every rule across tables (tables.toml)
	$(TAD) check
canon:            ## rewrite data/ in canonical form (only when it checks out)
	$(TAD) canon
render:           ## data/ -> docs/
	$(TAD) render
sql:              ## ask the data in SQL: make sql Q="SELECT ..." (a change is kept only if every rule holds)
	$(TAD) sql "$(Q)"
verify: $(TOOLS)/tad check ## what CI runs: data is valid and canonical, docs are fresh
	@before="$$(find data docs -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	$(TAD) canon && $(TAD) render || { echo "verify: $(TAD) canon or render failed"; exit 1; }; \
	after="$$(find data docs -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ or docs/ was not canonical/fresh and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical, docs fresh"
# The checks, declared once (backlog item checks-declared-once): what land runs on the merged tree before main moves
# (land --route local, with the toolchain rust-toolchain.toml pins) and all the shallow ci.yml runs on GitHub, with
# the pinned tad.
$(TOOLS)/tad:
	TAD_DEST=$(TOOLS) sh scripts/install-tad.sh
land-check: $(TOOLS)/tad ## what land runs on the merged tree before main moves, and all CI runs
	$(MAKE) -s verify TAD=$(TOOLS)/tad
	cargo fmt --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo test --locked
	cargo run --locked --quiet -p ideal-agent -- layout-check
	for f in skills/*/SKILL.md agents/*.md; do head -n 5 "$$f" | grep -q '^name: ' && head -n 5 "$$f" | grep -q '^description: ' || { echo "$$f has no name or description"; exit 1; }; done
	sh -n scripts/ideal-agent && sh -n scripts/install-tad.sh && sh -n scripts/land && shellcheck scripts/ideal-agent scripts/install-tad.sh scripts/land
	cargo run --locked --quiet -p ideal-agent -- checks-declared --check
