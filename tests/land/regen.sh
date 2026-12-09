#!/bin/sh
# land's rebase for repositories that declare `make land-regen`: records appended on two branches and the pages
# generated from them settle by themselves; a real conflict is undone. Scratch repositories, a stub gh.
# Usage: sh tests/land/regen.sh   (exit 1 on the first case that goes wrong)
set -eu
land=${LAND:-$(cd "$(dirname "$0")/../.." && pwd)/scripts/land}
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
mkdir "$t/bin"; printf '#!/bin/sh\nexit 1\n' > "$t/bin/gh"; chmod +x "$t/bin/gh"
fail() { echo "FAIL: $1" >&2; exit 1; }
git init -q -b main "$t/o"; cd "$t/o"; git config user.email a@b; git config user.name t
mkdir data docs
printf '{"id":"r1"}\n{"id":"r2"}\n' > data/rows.json
printf 'land-regen:\n\tsed "s/^/- /" data/rows.json > docs/rows.md\n' > Makefile
printf 'one\ntwo\n' > notes.txt
make -s land-regen; git add .; git commit -qm "feat: base"
git clone -q "$t/o" "$t/w"; cd "$t/w"; git config user.email a@b; git config user.name t
# a branch records a row; meanwhile main records another
git checkout -q -b mine; echo '{"id":"mine"}' >> data/rows.json; make -s land-regen; git add .; git commit -qm "docs: record mine"
cd "$t/o"; echo '{"id":"theirs"}' >> data/rows.json; make -s land-regen; git commit -qam "docs: record theirs"
cd "$t/w"; git fetch -q origin
out=$(PATH="$t/bin:$PATH" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'rebased on origin/main' || fail "the branch was not rebased: $out"
[ "$(git rev-parse HEAD~1 2>/dev/null)" = "$(git rev-parse origin/main)" ] || [ "$(git merge-base origin/main HEAD)" = "$(git rev-parse origin/main)" ] || fail "not on main's tip"
grep -q '"mine"' data/rows.json && grep -q '"theirs"' data/rows.json || fail "a record was lost: $(cat data/rows.json)"
grep -q -- '- {"id":"mine"}' docs/rows.md && grep -q -- '- {"id":"theirs"}' docs/rows.md || fail "the page was not regenerated"
! grep -q '^<<<<<<<\|^>>>>>>>' data/rows.json docs/rows.md || fail "conflict markers are left"
[ -z "$(git status --porcelain)" ] || fail "the tree is dirty"
# a real conflict (the same line of a plain file changed on both sides) is undone, the branch left as it was
git checkout -q -b clash origin/main; sed -i 's/^one$/one, mine/' notes.txt; git commit -qam "fix: mine"; before=$(git rev-parse HEAD)
cd "$t/o"; sed -i 's/^one$/one, theirs/' notes.txt; git commit -qam "fix: theirs"; cd "$t/w"; git fetch -q origin
out=$(PATH="$t/bin:$PATH" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'conflicts with main for real' || fail "a real conflict was not named: $out"
[ "$(git rev-parse HEAD)" = "$before" ] || fail "the branch moved after a real conflict"
[ -z "$(git status --porcelain)" ] || fail "the tree is dirty after a real conflict"
# LAND_REGEN=0 leaves the branch alone
out=$(LAND_REGEN=0 PATH="$t/bin:$PATH" sh "$land" 2>&1 || true)
echo "$out" | grep -q 'rebased on origin/main' && fail "LAND_REGEN=0 still rebased"
echo "land regen: all cases hold"
