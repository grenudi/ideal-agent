#!/bin/sh
# The guard of scripts/land that refuses a change built on a stale tree, checked on scratch repositories with a stub
# gh: each case is a branch whose own diff takes out what main landed lately, or one that does not.
# Usage: sh tests/land/guard.sh   (exit 1 on the first case that goes wrong)
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
mkdir "$t/bin"; printf '#!/bin/sh\nexit 1\n' > "$t/bin/gh"; chmod +x "$t/bin/gh"
fail() { echo "FAIL: $1" >&2; exit 1; }
git init -q -b main "$t/o"; cd "$t/o"; git config user.email a@b; git config user.name t
i=0; while [ $i -lt 25 ]; do echo "line $i of the history" > "h$i.txt"; git add .; git commit -qm "chore: h$i"; i=$((i + 1)); done
git clone -q "$t/o" "$t/w"; cd "$t/w"; git config user.email a@b; git config user.name t
# main then lands: a new file with ten lines, and the deletion of another file
cd "$t/o"
i=0; while [ $i -lt 10 ]; do echo "a line main added lately $i"; i=$((i + 1)); done > y.txt
git add .; git commit -qm "feat: y"
git rm -q h3.txt; git commit -qm "fix: drop h3"
cd "$t/w"; git fetch -q origin
runland() { LAND_REVERT_OK="${1:-0}" PATH="$t/bin:$PATH" sh "$land" 2>&1 || true; }
# 1. a stale tree: parent is main's tip, but y.txt lost five of its lines
git checkout -q -b stale origin/main
head -5 y.txt > y.new; mv y.new y.txt; git commit -qam "fix: something unrelated"
runland | grep -q 'takes out what main landed' || fail "a stale tree dropping new lines was not refused"
runland 1 | grep -q 'takes out what main landed' && fail "LAND_REVERT_OK=1 did not override"
# 2. a file main deleted lately comes back
git checkout -q -b readds origin/main; echo "line 3 of the history" > h3.txt; git add .; git commit -qm "fix: unrelated"
runland | grep -q 'added back; main deleted it recently' || fail "a re-added file was not refused"
# 3. a file main added lately is deleted
git checkout -q -b deletes origin/main; git rm -q y.txt; git commit -qm "fix: unrelated"
runland | grep -q 'deleted; main added it recently' || fail "a deleted new file was not refused"
# 4. an ordinary change, and a small fix of lately added lines, pass the guard
git checkout -q -b fine origin/main; echo "one more line" >> y.txt; git commit -qam "fix: add a line"
runland | grep -q 'takes out what main landed' && fail "an ordinary change was refused"
git checkout -q -b small origin/main; sed -i '1s/.*/a line main added lately, reworded/' y.txt; git commit -qam "fix: reword"
runland | grep -q 'takes out what main landed' && fail "a one-line fix of a new line was refused"
# 5. lines that only change - a record count, a version - are no revert, even when main added them lately
git checkout -q -b counts origin/main; i=0; while [ $i -lt 10 ]; do sed -i "$((i + 1))s/.*/a line main added lately $i, counted again/" y.txt; i=$((i + 1)); done; git commit -qam "fix: recount"
runland | grep -q 'takes out what main landed' && fail "changed lines were taken for a revert"
# 6. the same ten lines taken out with nothing in their place are refused
git checkout -q -b gone origin/main; sed -i 1,10d y.txt; echo x > other.txt; git add -A; git commit -qm "fix: unrelated"
runland | grep -q 'takes out what main landed' || fail "ten lines taken out were not refused"
# 7. a file taken out on purpose is named in the commit message: that file passes, another does not
git checkout -q -b named origin/main; sed -i 1,10d y.txt; git commit -qam "fix: slim y

Takes-out: y.txt"
runland | grep -q 'takes out what main landed' && fail "a named file was refused"
git checkout -q -b named-other origin/main; sed -i 1,10d y.txt; git commit -qam "fix: slim y

Takes-out: z.txt"
runland | grep -q 'takes out what main landed' || fail "a file named wrongly was not refused"
# 8. a lock file follows its manifest (docs item land-reads-a-lock-change-as-a-change; grenudi/rust-lowering-chains-lensed
#    #6, 2026-12-08: moving a dependency onto a cut tag took its package's lines out of Cargo.lock). main lately landed
#    Cargo.toml and a Cargo.lock with a package; then it moved the "old" package to "new", so a branch cut before that
#    still carries lines main dropped.
cd "$t/o"
printf '[package]\nname = "a"\n\n[dependencies]\nold = "1"\ndep = { git = "https://example.test/dep" }\n' > Cargo.toml
printf '[[package]]\nname = "a"\nversion = "0.1.0"\n\n[[package]]\nname = "dep"\nversion = "0.1.0"\nsource = "git+https://example.test/dep#0123456789abcdef"\ndependencies = [\n "dep-inner",\n "shared-helper",\n]\n\n[[package]]\nname = "dep-inner"\nversion = "0.2.0"\nsource = "git+https://example.test/dep#0123456789abcdef"\n\n[[package]]\nname = "old"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"\n' > Cargo.lock
git add .; git commit -qm "feat: depend on dep"
cd "$t/w"; git fetch -q origin; git branch -q -f before-new origin/main
cd "$t/o"
sed -i 's/^old = "1"$/new = "1"/' Cargo.toml
sed -i 's/^name = "old"$/name = "new"/; s/^checksum = "a*"$/checksum = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"/' Cargo.lock
git commit -qam "fix: old -> new"
cd "$t/w"; git fetch -q origin
# 8a. dep moves to a tag that needs no dep-inner: Cargo.toml changes, and the lock loses dep-inner's lines: it lands
git checkout -q -b lock-step origin/main
sed -i 's|^dep = .*|dep = { git = "https://example.test/dep", tag = "v0.2.0" }|' Cargo.toml
sed -i '/^ "dep-inner",$/d' Cargo.lock
awk 'BEGIN{RS=""; ORS="\n\n"} !/name = "dep-inner"/' Cargo.lock > l.new; mv l.new Cargo.lock
sed -i 's|#0123456789abcdef"|?tag=v0.2.0#fedcba9876543210"|' Cargo.lock
git commit -qam "fix: dep at v0.2.0"
runland | grep -q 'takes out what main landed' && fail "a lock change in step with Cargo.toml was refused as a stale tree"
# 8b. the same lock lines taken out with no change to a manifest are still refused
git checkout -q -b lock-alone origin/main
awk 'BEGIN{RS=""; ORS="\n\n"} !/name = "dep-inner"/' Cargo.lock > l.new; mv l.new Cargo.lock
git commit -qam "fix: unrelated"
runland | grep -q 'takes out what main landed' || fail "lock lines taken out with no manifest change were not refused"
# 8c. a manifest change lets the lock through, never another file: y.txt's lines taken out are still refused
git checkout -q -b lock-and-y origin/main
sed -i 's/^new = "1"$/new = "1.1"/' Cargo.toml; sed -i 1,10d y.txt; git commit -qam "fix: unrelated"
runland | grep -q 'takes out what main landed' || fail "a manifest change let another file's taken-out lines through"
# 8d. a branch cut before main moved old -> new, changing Cargo.toml and its lock, still carries old's lines main
#     dropped: refused as putting back what main changed
git checkout -q -b lock-behind before-new
sed -i 's|^dep = .*|dep = { git = "https://example.test/dep", tag = "v0.2.0" }|' Cargo.toml
sed -i 's|#0123456789abcdef"|?tag=v0.2.0#fedcba9876543210"|' Cargo.lock
git commit -qam "fix: dep at v0.2.0"
runland | grep -q 'puts back lines that main changed' || fail "a lock from before main's change was not refused"
# 8e. a lock in a folder follows the manifests in that folder or under it, not one elsewhere
cd "$t/o"; mkdir -p ws/crate other; cp Cargo.lock ws/Cargo.lock; printf '[package]\nname = "c"\n' > ws/crate/Cargo.toml
printf '[package]\nname = "o"\n' > other/Cargo.toml; git add .; git commit -qm "feat: a workspace"
cd "$t/w"; git fetch -q origin
git checkout -q -b ws-other origin/main
awk 'BEGIN{RS=""; ORS="\n\n"} !/name = "dep-inner"/' ws/Cargo.lock > l.new; mv l.new ws/Cargo.lock; echo 'edition = "2021"' >> other/Cargo.toml
git commit -qam "fix: unrelated"
runland | grep -q 'takes out what main landed' || fail "a manifest outside the lock's folder let the lock through"
git checkout -q -b ws-own origin/main
awk 'BEGIN{RS=""; ORS="\n\n"} !/name = "dep-inner"/' ws/Cargo.lock > l.new; mv l.new ws/Cargo.lock; echo 'edition = "2021"' >> ws/crate/Cargo.toml
git commit -qam "fix: dep at v0.2.0"
runland | grep -q 'takes out what main landed' && fail "a lock in step with its workspace's manifest was refused"
echo "land guard: all cases hold"
