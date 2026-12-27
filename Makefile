# Thin entry point. The data engine is tad (creation-guidelines/tad-engine), a released Rust tool;
# tables.toml declares the tables and the rules across them.
SHELL := /bin/bash
# tad is the pinned one (scripts/install-tad.sh, its checksum checked), kept under the cache, one folder per pin:
# the tad on PATH may be another release.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/ideal-agent/tools/$(shell sha256sum scripts/install-tad.sh | cut -c1-16)
TAD ?= $(TOOLS)/tad
# ikb writes the pages of docs/composed/ and asks the pinned tad; kept beside it, one folder per pin.
IKBS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/ideal-agent/tools/ikb-$(shell sha256sum bin/install-ikb.sh | cut -c1-16)
COMPOSE = XDG_DATA_HOME=$(TOOLS)/share PATH="$(TOOLS):$$PATH" $(IKBS)/ikb compose
.PHONY: setup check canon sql compose land-regen verify land-check
setup:            ## install tad from its pinned release (its checksum checked)
	./scripts/install-tad.sh
	$(TAD) engine
check: $(TOOLS)/tad            ## every row and every rule across tables (tables.toml)
	$(TAD) check
canon: $(TOOLS)/tad            ## rewrite data/ in canonical form (only when it checks out)
	$(TAD) canon
sql:              ## ask the data in SQL: make sql Q="SELECT ..." (a change is kept only if every rule holds)
	$(TAD) sql "$(Q)"
compose: $(TOOLS)/engine $(IKBS)/ikb ## the pages of docs/composed/, each from its query
	$(COMPOSE)
land-regen: $(TOOLS)/engine $(IKBS)/ikb ## what land runs after rebasing a branch onto a moved main: all that is written from data/
	$(TAD) canon
	$(COMPOSE)
	cargo run --locked --quiet -p ideal-agent -- ideas --write
verify: $(TOOLS)/engine $(IKBS)/ikb check ## what CI runs: data is valid and canonical, the pages are what their queries write
	$(COMPOSE) --check
	@before="$$(find data -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	$(TAD) canon || { echo "verify: $(TAD) canon failed"; exit 1; }; \
	after="$$(find data -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/ was not canonical and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical, pages as their queries write them"
# The checks, declared once (backlog item checks-declared-once): what land runs on the merged tree before main moves
# (land --route local, with the toolchain rust-toolchain.toml pins) and all the shallow ci.yml runs on GitHub, with
# the pinned tad.
$(TOOLS)/tad:
	TAD_DEST=$(TOOLS) sh scripts/install-tad.sh
# DuckDB, which tad asks for the queries: kept beside the pinned tad, so a machine that never had it can check
$(TOOLS)/engine: $(TOOLS)/tad
	XDG_DATA_HOME=$(TOOLS)/share $(TOOLS)/tad engine && touch $@
# its shell completions go to a folder of their own: a check changes nothing in the home it runs in
$(IKBS)/ikb:
	IKB_DEST=$(IKBS) XDG_DATA_HOME=$(IKBS)/share XDG_CONFIG_HOME=$(IKBS)/config sh bin/install-ikb.sh
land-check: $(TOOLS)/tad ## what land runs on the merged tree before main moves, and all CI runs
	$(MAKE) -s verify TAD=$(TOOLS)/tad
	cargo fmt --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo test --locked
	cargo run --locked --quiet -p ideal-agent -- layout-check
	for f in skills/*/SKILL.md agents/*.md; do head -n 5 "$$f" | grep -q '^name: ' && head -n 5 "$$f" | grep -q '^description: ' || { echo "$$f has no name or description"; exit 1; }; done
	sh -n scripts/ideal-agent && sh -n scripts/install-tad.sh && sh -n scripts/land && shellcheck scripts/ideal-agent scripts/install-tad.sh scripts/land
	cargo run --locked --quiet -p ideal-agent -- checks-declared --check
