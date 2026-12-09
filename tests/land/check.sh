#!/bin/sh
# land runs a repository's `make land-check` on the branch it is about to merge: a failing check - a tool missing on
# this host included - stops the landing before anything is pushed and names why; a passing one lets it go on; no
# switch skips it. Scratch repositories, a stub gh that refuses everything (nothing can reach GitHub).
# Usage: sh tests/land/check.sh   (exit 1 on the first case that goes wrong)
set -eu
land=${LAND:-$(cd "$(dirname "$0")/../.." && pwd)/scripts/land}
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
mkdir "$t/bin"; printf '#!/bin/sh\nexit 1\n' > "$t/bin/gh"; chmod +x "$t/bin/gh"
fail() { echo "FAIL: $1" >&2; exit 1; }
git init -q --bare "$t/o.git"
git clone -q "$t/o.git" "$t/w" 2>/dev/null; cd "$t/w"; git config user.email a@b; git config user.name t
# the check needs a tool only some hosts have (docs' needs rhizoid >= 0.3.9); here: labtool
printf 'land-check:\n\t@command -v labtool >/dev/null 2>&1 || { echo "land-check: no labtool on this host" >&2; exit 1; }\n\t@labtool\n' > Makefile
git add .; git commit -qm "feat: base"; git push -q origin HEAD:main; git fetch -q origin
git checkout -q -b mine; echo x > x; git add x; git commit -qm "feat: a change"
# 1. the tool is missing: refused, named, nothing pushed
out=$(PATH="$t/bin:/usr/bin:/bin" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'make land-check failed - nothing pushed' || fail "a missing tool did not stop the landing: $out"
echo "$out" | grep -q 'no labtool on this host' || fail "the check's reason was not passed on: $out"
git ls-remote --heads "$t/o.git" mine | grep -q . && fail "the branch was pushed though land-check failed"
# 2. the tool is there but says no: refused the same way
printf '#!/bin/sh\necho "graph unreadable: unknown field pins" >&2\nexit 2\n' > "$t/bin/labtool"; chmod +x "$t/bin/labtool"
out=$(PATH="$t/bin:/usr/bin:/bin" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'unknown field pins' || fail "a failing tool did not stop the landing: $out"
git ls-remote --heads "$t/o.git" mine | grep -q . && fail "the branch was pushed though the tool failed"
# 3. the tool passes: land goes on past the check (and stops later at the stub gh)
printf '#!/bin/sh\nexit 0\n' > "$t/bin/labtool"
out=$(PATH="$t/bin:/usr/bin:/bin" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'make land-check passed' || fail "a passing check was not reported: $out"
# 4. no switch skips it: LAND_CHECK=0, the old switch, still runs the check and refuses
rm "$t/bin/labtool"
out=$(LAND_CHECK=0 PATH="$t/bin:/usr/bin:/bin" sh "$land" 2>&1 || true)
echo "$out" | grep -q "make land-check failed - nothing pushed" || fail "LAND_CHECK=0 skipped the check: $out"
echo "land check: all cases hold"
