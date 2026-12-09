#!/bin/sh
# land-push.sh - land never stops without saying why (the 2026-11-18 sign: `land --no-manual` on a branch
# rebased onto a newer origin/main, its PR open on the old head, exited with no output and pushed nothing).
# A local bare repo is origin, a fake `gh` and a fake `sleep` are on PATH, HOME is a temporary one.
#   1. a rebased change's own branch is pushed with a lease and land goes on to merge;
#   2. a push the remote refuses makes land say `push of BRANCH refused` and exit 1;
#   3. a stale lease (the remote moved after land looked) is a refusal, not an overwrite; land on main stops;
#   4. `gh pr create` failing says so; 5. `gh pr merge` failing says so (but a retry that works, or a merge that stands, goes on);
#      6. the pull of main after the merge failing says so; 7. a remote branch someone else pushed to is never overwritten;
#   8. `gh pr list` (the release-PR lookup) failing says so.
# Every miss exits non-zero. Run: sh tests/land/push.sh   (no repository CI here: run it before landing a change to scripts/land)
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/bin"
printf '%s\n' ghp_FAKE_land_push_0123456789 >"$tmp/home/.config/ideal-agent/token"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/sleep"
cat >"$tmp/bin/gh" <<'GH'
#!/bin/sh
# fake gh: state in $FAKE_DIR (a file "pr" = a PR is open); behaviour switched by FAKE_* variables
case "$1 $2" in
	"pr view") case "$*" in
			*url*) [ -e "$FAKE_DIR/pr" ] && { echo https://example.test/pr/1; exit 0; }; exit 1 ;;
			*state*) [ -e "$FAKE_DIR/merged" ] && echo MERGED || echo OPEN ;;
			*) echo "$FAKE_BRANCH" ;;
		esac ;;
	"pr create") [ -z "${FAKE_CREATE_FAIL:-}" ] || { echo "boom: pr create refused" >&2; exit 1; }
		: >"$FAKE_DIR/pr"; echo https://example.test/pr/1 ;;
	"pr checks") echo "no checks reported on the branch" >&2; exit 1 ;;
	"pr merge") [ -z "${FAKE_MERGE_PLAIN_FAIL:-}" ] || case "$*" in *--admin*) ;; *) exit 1 ;; esac
		[ -z "${FAKE_MERGE_FAIL_BUT_MERGED:-}" ] || { : >"$FAKE_DIR/merged"; exit 1; }
		[ -z "${FAKE_MERGE_FAIL:-}" ] || exit 1
		: >"$FAKE_DIR/merged"
		[ -z "${FAKE_MERGE_BREAKS_ORIGIN:-}" ] || git remote set-url origin "$FAKE_DIR/gone" ;;
	"pr list") case "$*" in *--head*) [ ! -e "$FAKE_DIR/pr" ] || echo 1 ;; *) exit 1 ;; esac ;;
	"repo view") echo owner/repo ;;
esac
GH
chmod +x "$tmp/bin/sleep" "$tmp/bin/gh"
real_git=$(command -v git)
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
n=0

# scenario BRANCH - a fresh bare origin, a clone w on BRANCH (pushed, one commit), and a second clone o;
# sets $s (the scenario dir), $w, $o, $bare
scenario() {
	n=$((n + 1)); s=$tmp/s$n; bare=$s/origin.git; w=$s/w; o=$s/o
	mkdir -p "$s/fake"
	git init -q --bare -b main "$bare"
	git clone -q "$bare" "$w" 2>/dev/null
	git -C "$w" checkout -q -b main 2>/dev/null || true
	git -C "$w" commit -q --allow-empty -m "chore: init"
	git -C "$w" push -q origin main
	git clone -q "$bare" "$o"
	git -C "$w" checkout -q -b "$1"
	echo a >"$w/a"; git -C "$w" add a; git -C "$w" commit -q -m "feat: a"
	git -C "$w" push -q -u origin "$1"
}
# newer_main - another hand lands a commit on origin's main, then w's branch is rebased onto it
newer_main() {
	echo n >"$o/n"; git -C "$o" add n; git -C "$o" commit -q -m "chore: newer"; git -C "$o" push -q origin HEAD:main
	git -C "$w" fetch -q origin; git -C "$w" rebase -q origin/main
}
# run_land BRANCH [VAR=VAL...] - land in w; stdout in $s/out, stderr in $s/err, exit status in $rc
run_land() {
	b=$1; shift
	( cd "$w" && env HOME="$tmp/home" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_BRANCH="$b" LAND_RELEASE=1 "$@" sh "$land" --no-manual . >"$s/out" 2>"$s/err" )
	rc=$?
}
# said WHAT - land printed a line of the pattern on stdout or stderr
said() { cat "$s/out" "$s/err" | grep -q "$1"; }

# 1. rebased own branch, PR already open on the old head: pushed with a lease, land goes on
scenario feat; : >"$s/fake/pr"; newer_main
old=$(git -C "$bare" rev-parse refs/heads/feat)
run_land feat
[ "$rc" = 0 ] || bad "1: rebased branch: land exited $rc, not 0 ($(cat "$s/err"))"
[ "$(git -C "$bare" rev-parse refs/heads/feat)" != "$old" ] || bad "1: rebased branch was not pushed (remote still at the old head)"
[ "$(git -C "$bare" rev-parse refs/heads/feat)" = "$(git -C "$w" rev-parse feat)" ] || bad "1: remote feat is not the rebased head"
said 'land: merged into' || bad "1: land did not go on to the merge: $(cat "$s/out" "$s/err")"
[ "$(git -C "$bare" rev-parse refs/heads/main)" = "$(git -C "$o" rev-parse HEAD)" ] || bad "1: origin main was touched"

# 2. the remote refuses the push: a line, exit 1
scenario nope
printf '#!/bin/sh\necho "remote: hook says no" >&2\nexit 1\n' >"$bare/hooks/pre-receive"; chmod +x "$bare/hooks/pre-receive"
echo b >"$w/b"; git -C "$w" add b; git -C "$w" commit -q -m "feat: b"
run_land nope
[ "$rc" = 1 ] || bad "2: refused push: land exited $rc, not 1"
grep -q 'land: push of nope refused' "$s/err" || bad "2: no refusal line: $(cat "$s/err")"
grep -q 'nothing landed' "$s/err" || bad "2: refusal does not say nothing landed"
grep -q 'hook says no' "$s/err" || bad "2: git's own reason was hidden"

# 3. a stale lease: another hand pushes to the branch after land looked at the remote (a git wrapper does it just
# before the leased push) - land refuses, the other hand's commit stays; and land on main stops before any push
scenario lease; newer_main
cat >"$tmp/bin/git" <<WRAP
#!/bin/sh
case " \$* " in *" --force-with-lease"*) if [ -n "\${FAKE_MOVE_REMOTE:-}" ]; then
	$real_git -C "\$FAKE_O" fetch -q origin && $real_git -C "\$FAKE_O" checkout -q -B lease origin/lease && echo x >"\$FAKE_O/x" \\
		&& $real_git -C "\$FAKE_O" add x && $real_git -C "\$FAKE_O" commit -q -m "feat: x" && $real_git -C "\$FAKE_O" push -q origin lease
fi ;; esac
exec $real_git "\$@"
WRAP
chmod +x "$tmp/bin/git"
run_land lease FAKE_MOVE_REMOTE=1 FAKE_O="$o"
[ "$rc" = 1 ] || bad "3: stale lease: land exited $rc, not 1"
grep -q 'land: push of lease refused' "$s/err" || bad "3: no refusal line for the stale lease: $(cat "$s/err")"
[ "$(git -C "$bare" log -1 --format=%s refs/heads/lease)" = "feat: x" ] || bad "3: the other hand's commit on the remote branch was overwritten"
rm "$tmp/bin/git"
( cd "$w" && git checkout -q main && env HOME="$tmp/home" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_BRANCH=main sh "$land" --no-manual . >"$s/out" 2>"$s/err" ); rc=$?
if [ "$rc" != 2 ] || ! said 'on main - nothing to land'; then bad "3: land on main did not stop with its refusal (rc=$rc)"; fi

# 4. gh pr create fails: a line, exit 1
scenario mk
run_land mk FAKE_CREATE_FAIL=1
[ "$rc" = 1 ] || bad "4: pr create failing: land exited $rc, not 1"
grep -q 'land: .*pull request' "$s/err" || bad "4: no line about the failed pull request: $(cat "$s/err")"

# 5. gh pr merge fails (plain and admin): a line, exit 1
scenario mg
run_land mg FAKE_MERGE_FAIL=1
[ "$rc" = 1 ] || bad "5: pr merge failing: land exited $rc, not 1"
grep -q 'land: merge of 1 refused' "$s/err" || bad "5: no line about the failed merge: $(cat "$s/err")"
# 5b. the plain merge fails, the admin retry works: land goes on; 5c. both fail but the PR shows merged: land goes on
scenario mg2
run_land mg2 FAKE_MERGE_PLAIN_FAIL=1
{ [ "$rc" = 0 ] && said 'land: merged into'; } || bad "5b: plain merge failing, admin working: rc=$rc $(cat "$s/err")"
scenario mg3
run_land mg3 FAKE_MERGE_FAIL_BUT_MERGED=1
{ [ "$rc" = 0 ] && said 'land: merged into'; } || bad "5c: merge failing locally but merged remotely: rc=$rc $(cat "$s/err")"

# 6. main cannot be pulled after the merge: a line, exit 1
scenario pl
run_land pl FAKE_MERGE_BREAKS_ORIGIN=1
[ "$rc" = 1 ] || bad "6: failing pull of main: land exited $rc, not 1"
grep -q 'land: the merge went through, but updating main here failed' "$s/err" || bad "6: no line about the failed pull of main: $(cat "$s/err")"

# 7. someone else pushed to the branch since this clone last looked: their commit is never overwritten
scenario fo
git -C "$o" fetch -q origin; git -C "$o" checkout -q -B fo origin/fo
echo f >"$o/f"; git -C "$o" add f; git -C "$o" commit -q -m "feat: foreign"; git -C "$o" push -q origin fo
echo m >"$w/m"; git -C "$w" add m; git -C "$w" commit -q -m "feat: mine"
run_land fo
[ "$rc" = 1 ] || bad "7: foreign commit: land exited $rc, not 1"
grep -q 'land: push of fo refused' "$s/err" || bad "7: no refusal line: $(cat "$s/err")"
[ "$(git -C "$bare" log -1 --format=%s refs/heads/fo)" = "feat: foreign" ] || bad "7: the foreign commit on the remote branch was overwritten"

# 8. the release-PR lookup fails (a repository that releases with release-plz): a line, exit 1
scenario rl
mkdir -p "$o/.github/workflows"
printf 'name: r\non: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo release-plz\n' >"$o/.github/workflows/r.yml"
git -C "$o" add .github; git -C "$o" commit -q -m "ci: release"; git -C "$o" push -q origin HEAD:main
git -C "$w" fetch -q origin; git -C "$w" rebase -q origin/main
run_land rl
[ "$rc" = 1 ] || bad "8: gh pr list failing: land exited $rc, not 1"
grep -q 'land: could not list the pull requests' "$s/err" || bad "8: no line about the failed pr list: $(cat "$s/err")"

[ "$fail" = 0 ] && echo "land-push: ok"
exit "$fail"
