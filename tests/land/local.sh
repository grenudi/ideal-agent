#!/bin/sh
# land-local.sh - the local route (decision 2026-12-09-land-merges-locally-github-a-mirror): main moves only to a
# tree checked here, and the commit says so. A local bare repo is origin, a fake `gh` (it records each api call and
# merge; a PR shows MERGED once origin's main holds its branch) and a fake `sleep` are on PATH:
#   1. the squash on origin/main is checked and lands: origin's main is that commit, its Checked-tree names the very
#      tree it holds, Checked-with the check, Landed-by the session; status land/check posted on it; no GitHub merge;
#      the branch deleted; the fresh worktree removed;
#   2. the check runs on the merged tree, not the branch: a file main gained after the cut is there;
#   3. the check runs in a fresh worktree: an untracked file of the session's worktree is not;
#   4. a failing check moves nothing: main as it was, no status, its reason passed on;
#   5. a branch that conflicts with main moves nothing;
#   6. a repository that declares no land-check is refused on the local route;
#   7. a check that rewrites a tracked file (cargo without --locked) is refused;
#   8. a landing waits for the repository's lock another lander holds, says so, then lands;
#   9. `git config land.route local` chooses the route; with none, GitHub's route (gh pr merge) as before;
#  10. with a rust-toolchain.toml, Checked-with names the toolchain the check ran with (rustc --version there).
#  11. a branch that changes nothing on main is refused; 12. --tag goes on the commit main was moved to.
#  13-16. a pin the installed rustc is not (backlog item land-honours-the-pin): fetched from the dist server,
#      sha256-checked, installed into land's cache and checked with; used again without fetching; a wrong sha256
#      or an unreachable dist refuses, main unmoved.
# Every miss exits non-zero. Run: sh tests/land/local.sh (IDEAL_AGENT_BIN names the program; cargo test runs it)
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
tmp=$(mktemp -d)
trap '[ -n "${KEEP:-}" ] || rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/bin"
printf '%s\n' ghp_FAKE_land_local_0123456789 >"$tmp/home/.config/ideal-agent/token"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/sleep"
printf '#!/bin/sh\necho "rustc 9.9.9 (land-local test)"\n[ "${1:-}" = -vV ] && echo "host: x86_64-test-linux"\nexit 0\n' >"$tmp/bin/rustc"
cat >"$tmp/bin/gh" <<'GH'
#!/bin/sh
# fake gh: PR 1 is open once created; MERGED once origin's main holds the PR branch's head; api calls and merges recorded
case "$1 $2" in
	"pr view") case "$*" in
			*url*) echo https://example.test/pr/1 ;;
			*state*) if git -C "$FAKE_BARE" merge-base --is-ancestor "refs/heads/$FAKE_BRANCH" refs/heads/main 2>/dev/null; then echo MERGED; else echo OPEN; fi ;;
			*title*) echo "$FAKE_BRANCH" ;;
			*body*) echo "a body" ;;
			*) echo "$FAKE_BRANCH" ;;
		esac ;;
	"pr create") : >"$FAKE_DIR/pr"; echo https://example.test/pr/1 ;;
	"pr list") [ -e "$FAKE_DIR/pr" ] && echo 1 ;;
	"pr checks") echo "no checks reported on the branch" >&2; exit 1 ;;
	"pr merge") echo "$*" >>"$FAKE_DIR/merge"; git -C "$FAKE_BARE" update-ref refs/heads/main "refs/heads/$FAKE_BRANCH" ;;
	"api "*) echo "$*" >>"$FAKE_DIR/api" ;;
	"repo view") echo owner/repo ;;
esac
exit 0
GH
chmod +x "$tmp/bin/sleep" "$tmp/bin/gh" "$tmp/bin/rustc"
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
n=0
# scenario BRANCH CHECK - a fresh bare origin whose main declares `land-check: CHECK`, a clone w on BRANCH with one
# commit (file a); sets $s, $w, $o (a second clone), $bare
scenario() {
	n=$((n + 1)); s=$tmp/s$n; bare=$s/origin.git; w=$s/w; o=$s/o
	mkdir -p "$s/fake"
	git init -q --bare -b main "$bare"
	git clone -q "$bare" "$w" 2>/dev/null
	git -C "$w" checkout -q -b main 2>/dev/null || true
	if [ -n "$2" ]; then printf 'land-check:\n\t%s\n' "$2" >"$w/Makefile"; else printf 'all:\n\ttrue\n' >"$w/Makefile"; fi
	git -C "$w" add Makefile; git -C "$w" commit -q -m "chore: init"
	git -C "$w" push -q origin main
	git clone -q "$bare" "$o"
	git -C "$w" checkout -q -b "$1"
	echo a >"$w/a"; git -C "$w" add a; git -C "$w" commit -q -m "feat: a"
}
# main_gains FILE - another hand lands FILE on origin's main
main_gains() { echo "$1" >"$o/$1"; git -C "$o" add "$1"; git -C "$o" commit -q -m "chore: $1"; git -C "$o" push -q origin HEAD:main; }
# run_land BRANCH [ARG...] - land in w (env VAR=VAL before through ENV); output in $s/out, status in $rc
run_land() {
	b=$1; shift
	( cd "$w" && env HOME="$tmp/home" XDG_CACHE_HOME="$tmp/cache" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_BARE="$bare" FAKE_BRANCH="$b" LAND_RELEASE=0 AGENT_NAME=tester.abc123 sh "$land" "$@" . >"$s/out" 2>&1 )
	rc=$?
}
said() { grep -q "$1" "$s/out"; }
main_at() { git -C "$bare" rev-parse refs/heads/main; }
trailer() { git -C "$bare" log -1 --format="%(trailers:key=$1,valueonly)" refs/heads/main | head -1; }

# 1. lands: main is the checked squash, and says so
scenario one 'test -f a'
before=$(main_at)
run_land one --route local
[ "$rc" = 0 ] || bad "1: land exited $rc: $(cat "$s/out")"
[ "$(main_at)" != "$before" ] || bad "1: main did not move"
[ "$(git -C "$bare" rev-parse refs/heads/main^)" = "$before" ] || bad "1: main's new commit is not on the old main"
[ "$(trailer Checked-tree)" = "$(git -C "$bare" rev-parse 'refs/heads/main^{tree}')" ] || bad "1: Checked-tree '$(trailer Checked-tree)' is not the commit's tree"
trailer Checked-with | grep -q 'make land-check' || bad "1: Checked-with: '$(trailer Checked-with)'"
[ "$(trailer Landed-by)" = tester.abc123 ] || bad "1: Landed-by: '$(trailer Landed-by)'"
[ "$(git -C "$bare" log -1 --format=%s refs/heads/main)" = "feat: a (#1)" ] || bad "1: title: $(git -C "$bare" log -1 --format=%s refs/heads/main)"
grep -q "statuses/$(main_at) .*state=success.*context=land/check" "$s/fake/api" 2>/dev/null || bad "1: no status land/check on the commit: $(cat "$s/fake/api" 2>/dev/null)"
[ ! -e "$s/fake/merge" ] || bad "1: GitHub was asked to merge"
git -C "$bare" rev-parse -q --verify refs/heads/one >/dev/null && bad "1: the branch was not deleted"
[ -z "$(ls "$tmp/cache/land/w" 2>/dev/null | grep -v '^target$')" ] || bad "1: the fresh worktree was left: $(ls "$tmp/cache/land/w")"
[ "$(git -C "$w" worktree list | wc -l | tr -d ' ')" = 1 ] || bad "1: a worktree is left registered: $(git -C "$w" worktree list)"
said 'land: merged into owner/repo' || bad "1: no merged line: $(cat "$s/out")"

# 2. the merged tree: main gained m after the cut
scenario two 'test -f a && test -f m'
main_gains m
run_land two --route local
[ "$rc" = 0 ] || bad "2: the merged tree was not what was checked: $(cat "$s/out")"
git -C "$bare" cat-file -e refs/heads/main:m 2>/dev/null && git -C "$bare" cat-file -e refs/heads/main:a 2>/dev/null || bad "2: main lacks a or m"

# 3. a fresh worktree: the session's untracked file is not there
scenario three 'test ! -e leak'
echo x >"$w/leak"
run_land three --route local
[ "$rc" = 0 ] || bad "3: the check saw the session's untracked file: $(cat "$s/out")"

# 4. a failing check moves nothing
scenario four 'echo "the graph does not hold" >&2; false'
before=$(main_at)
run_land four --route local
[ "$rc" = 1 ] || bad "4: land exited $rc"
[ "$(main_at)" = "$before" ] || bad "4: main moved"
[ ! -e "$s/fake/api" ] || bad "4: a status was posted"
said 'make land-check failed on the merged tree - nothing landed' || bad "4: no refusal line: $(cat "$s/out")"
said 'the graph does not hold' || bad "4: the check's reason was not passed on"

# 5. a conflict with main moves nothing
scenario five 'true'
echo theirs >"$o/a"; git -C "$o" add a; git -C "$o" commit -q -m "chore: a"; git -C "$o" push -q origin HEAD:main
before=$(main_at)
run_land five --route local
[ "$rc" = 1 ] || bad "5: land exited $rc"
[ "$(main_at)" = "$before" ] || bad "5: main moved"
said 'conflicts with main' || bad "5: no conflict line: $(cat "$s/out")"

# 6. no land-check declared
scenario six ''
before=$(main_at)
run_land six --route local
[ "$rc" = 1 ] && said 'declares no land-check.*nothing pushed' || bad "6: rc=$rc $(cat "$s/out")"
[ "$(main_at)" = "$before" ] || bad "6: main moved"
git -C "$bare" rev-parse -q --verify refs/heads/six >/dev/null && bad "6: the branch was pushed though it cannot land"

# 7. a check that rewrites a tracked file
scenario seven 'echo changed >a'
before=$(main_at)
run_land seven --route local
[ "$rc" = 1 ] && said 'changed the tree it checked' || bad "7: rc=$rc $(cat "$s/out")"
[ "$(main_at)" = "$before" ] || bad "7: main moved"

# 8. the lock: another lander holds it for 3 s
scenario eight 'true'
( flock "$(git -C "$w" rev-parse --path-format=absolute --git-common-dir)/land.lock" sleep 3 ) &
real_sleep=$(command -v sleep); PATH="/usr/bin:/bin" "$real_sleep" 1
run_land eight --route local
wait
[ "$rc" = 0 ] || bad "8: land exited $rc: $(cat "$s/out")"
said "waiting for this repository's landing lock" || bad "8: the wait is not said: $(cat "$s/out")"

# 9. the route from git config; none is GitHub's route
scenario nine 'true'
git -C "$w" config land.route local
run_land nine
[ "$rc" = 0 ] && [ ! -e "$s/fake/merge" ] && [ -n "$(trailer Checked-tree)" ] || bad "9: land.route local was not followed: rc=$rc $(cat "$s/out")"
scenario nine-github 'true'
run_land nine-github
[ "$rc" = 0 ] && [ -e "$s/fake/merge" ] || bad "9: without a route, GitHub's merge was not used: rc=$rc $(cat "$s/out")"

# 10. the pinned toolchain is named
scenario ten 'true'
printf '[toolchain]\nchannel = "9.9.9"\n' >"$w/rust-toolchain.toml"; git -C "$w" add rust-toolchain.toml; git -C "$w" commit -q -m "build: pin"
run_land ten --route local
trailer Checked-with | grep -qF 'rustc 9.9.9 (land-local test), the pin' || bad "10: Checked-with does not name the toolchain: '$(trailer Checked-with)' $(cat "$s/out")"

# 11. a branch that changes nothing on main is refused, not landed as an empty commit
scenario eleven 'true'
git -C "$w" rm -q a; git -C "$w" commit -q -m "fix: take a back"
before=$(main_at)
run_land eleven --route local
[ "$rc" = 1 ] && said 'changes nothing on origin/main' || bad "11: rc=$rc $(cat "$s/out")"
[ "$(main_at)" = "$before" ] || bad "11: main moved"

# 12. --tag goes on the very commit main was moved to
scenario twelve 'true'
run_land twelve --route local --tag v9.9.9
[ "$rc" = 0 ] || bad "12: land exited $rc: $(cat "$s/out")"
[ "$(git -C "$bare" rev-parse -q --verify 'refs/tags/v9.9.9^{commit}')" = "$(main_at)" ] || bad "12: the tag is not on main's commit: $(cat "$s/out")"

# 13. a pin the installed rustc is not is fetched from the dist server (LAND_RUST_DIST), checked against the
#     manifest's sha256, installed into land's cache, and the check runs with it; Checked-with says so
# dist_package DIST NAME VERSION - a package laid out as Rust's are (components, NAME/manifest.in, its file
#     bin/NAME printing "NAME VERSION (fetched)"), its tarball under DIST/dist/; prints its sha256
dist_package() {
	pk=$1/src/$2-$3-x86_64-test-linux; mkdir -p "$pk/$2/bin"
	echo "$2" >"$pk/components"; echo "file:bin/$2" >"$pk/$2/manifest.in"
	printf '#!/bin/sh\necho "%s %s (fetched)"\n' "$2" "$3" >"$pk/$2/bin/$2"; chmod +x "$pk/$2/bin/$2"
	mkdir -p "$1/dist"; tar -cJf "$1/dist/$2-$3-x86_64-test-linux.tar.xz" -C "$1/src" "$2-$3-x86_64-test-linux"
	sha256sum "$1/dist/$2-$3-x86_64-test-linux.tar.xz" | cut -d' ' -f1
}
# dist VERSION [bad] - a new dist server for Rust VERSION with rustc, cargo and rust-std, its manifest in the shape
#     of tests/land/channel-rust-1.88.0.cut.toml (captured); "bad" gives rustc a wrong sha256. Prints its URL
dist() {
	d=$tmp/dist-$1${2:+-$2}
	for p in rustc cargo rust-std; do
		h=$(dist_package "$d" "$p" "$1")
		[ "$p" = rustc ] && [ -n "${2:-}" ] && h=0000000000000000000000000000000000000000000000000000000000000000
		printf '[pkg.%s]\nversion = "%s (fetched)"\n\n[pkg.%s.target.x86_64-test-linux]\navailable = true\nxz_url = "file://%s/dist/%s-%s-x86_64-test-linux.tar.xz"\nxz_hash = "%s"\n\n' "$p" "$1" "$p" "$d" "$p" "$1" "$h" >>"$d/dist/channel-rust-$1.toml"
	done
	echo "file://$d"
}
pinned() { printf '[toolchain]\nchannel = "%s"\nprofile = "minimal"\n' "$1" >"$w/rust-toolchain.toml"; git -C "$w" add rust-toolchain.toml; git -C "$w" commit -q -m "build: pin $1"; }
scenario thirteen 'test "$$(rustc --version)" = "rustc 8.8.8 (fetched)" && test "$$(cargo)" = "cargo 8.8.8 (fetched)"'
pinned 8.8.8
LAND_RUST_DIST=$(dist 8.8.8); export LAND_RUST_DIST
run_land thirteen --route local
[ "$rc" = 0 ] || bad "13: land exited $rc: $(cat "$s/out")"
trailer Checked-with | grep -qF 'rustc 8.8.8 (fetched), the pin, fetched (installed: rustc 9.9.9 (land-local test))' || bad "13: Checked-with: '$(trailer Checked-with)'"
ls "$tmp"/cache/land/toolchains/8.8.8-x86_64-test-linux-*/bin/rustc >/dev/null 2>&1 || bad "13: the toolchain is not in land's cache"

# 14. once installed it is used again, the dist server not asked
scenario fourteen 'test "$$(rustc --version)" = "rustc 8.8.8 (fetched)"'
pinned 8.8.8
LAND_RUST_DIST=file://$tmp/nowhere
run_land fourteen --route local
[ "$rc" = 0 ] || bad "14: land exited $rc: $(cat "$s/out")"

# 15. a package whose sha256 is not the manifest's refuses, nothing is installed, and main does not move
scenario fifteen 'true'
pinned 7.7.7
before=$(main_at)
LAND_RUST_DIST=$(dist 7.7.7 bad)
run_land fifteen --route local
[ "$rc" = 1 ] && said 'the manifest says 0000' || bad "15: rc=$rc $(cat "$s/out")"
[ "$(main_at)" = "$before" ] || bad "15: main moved"
[ -z "$(ls -A "$tmp/cache/land/toolchains" | grep '^7\.7\.7\|^\.7\.7\.7.*part')" ] || bad "15: a toolchain that failed its hash was installed"

# 16. a pin that cannot be fetched refuses, saying where it looked
scenario sixteen 'true'
pinned 6.6.6
LAND_RUST_DIST=file://$tmp/nowhere
run_land sixteen --route local
[ "$rc" = 1 ] && said 'could not fetch file://.*channel-rust-6.6.6.toml' || bad "16: rc=$rc $(cat "$s/out")"

# 17. a moving channel is no pin: refused, nothing fetched
scenario seventeen 'true'
pinned stable
run_land seventeen --route local
[ "$rc" = 1 ] && said 'not one toolchain' || bad "17: rc=$rc $(cat "$s/out")"
unset LAND_RUST_DIST

[ "$fail" = 0 ] && echo "land local: all cases hold"
exit "$fail"
