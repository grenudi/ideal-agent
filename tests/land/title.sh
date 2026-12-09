#!/bin/sh
# land-title.sh - the squash commit's title is a conventional commit, never the branch name (docs item
# land-squash-title-is-conventional; seen 2026-12-08 on grenudi/rust-lowering-chains-lensed #6 and rust-ide-one #58:
# `gh pr create --fill` titles a PR of several commits with the branch name, and GitHub's squash takes the PR title).
# A local bare repo is origin, a fake `gh` (it records the merge's arguments) and a fake `sleep` are on PATH:
#   1. a branch of two commits whose PR is titled with the branch name squashes as its first commit's title, "(#1)" after it;
#   2. a PR whose title is conventional squashes with that title;
#   3. the subject is given to the merge both times (plain merge, and the --admin retry); 4. no second "(#1)".
# Every miss exits non-zero. Run: sh tests/land/title.sh
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/bin"
printf '%s\n' ghp_FAKE_land_title_0123456789 >"$tmp/home/.config/ideal-agent/token"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/sleep"
cat >"$tmp/bin/gh" <<'GH'
#!/bin/sh
# fake gh: a PR is open once created; its title is $FAKE_TITLE; each merge's arguments go to $FAKE_DIR/merge, one per line
case "$1 $2" in
	"pr view") case "$*" in
			*url*) echo https://example.test/pr/1 ;;
			*state*) [ -e "$FAKE_DIR/merged" ] && echo MERGED || echo OPEN ;;
			*title*) echo "$FAKE_TITLE" ;;
			*body*) echo "a body" ;;
			*) echo "$FAKE_BRANCH" ;;
		esac ;;
	"pr create") : >"$FAKE_DIR/pr"; echo https://example.test/pr/1 ;;
	"pr list") [ -e "$FAKE_DIR/pr" ] && echo 1 ;;
	"pr checks") echo "no checks reported on the branch" >&2; exit 1 ;;
	"pr merge") shift 2; for a in "$@"; do printf '%s\n' "$a"; done >>"$FAKE_DIR/merge"
		[ -z "${FAKE_MERGE_PLAIN_FAIL:-}" ] || case "$*" in *--admin*) ;; *) exit 1 ;; esac
		: >"$FAKE_DIR/merged" ;;
	"repo view") echo owner/repo ;;
esac
exit 0
GH
chmod +x "$tmp/bin/sleep" "$tmp/bin/gh"
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
n=0
# scenario BRANCH - a fresh bare origin and a clone w on BRANCH holding two commits: feat(x): y, then fix: z
scenario() {
	n=$((n + 1)); s=$tmp/s$n; bare=$s/origin.git; w=$s/w
	mkdir -p "$s/fake"
	git init -q --bare -b main "$bare"
	git clone -q "$bare" "$w" 2>/dev/null
	git -C "$w" checkout -q -b main 2>/dev/null || true
	git -C "$w" commit -q --allow-empty -m "chore: init"
	git -C "$w" push -q origin main
	git -C "$w" checkout -q -b "$1"
	echo a >"$w/a"; git -C "$w" add a; git -C "$w" commit -q -m "feat(x): y"
	echo b >"$w/b"; git -C "$w" add b; git -C "$w" commit -q -m "fix: z"
}
# run_land BRANCH TITLE [VAR=VAL...] - land in w, the PR titled TITLE; output in $s/out, status in $rc
run_land() {
	b=$1; title=$2; shift 2
	( cd "$w" && env HOME="$tmp/home" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_BRANCH="$b" FAKE_TITLE="$title" LAND_RELEASE=0 "$@" sh "$land" --no-manual . >"$s/out" 2>&1 )
	rc=$?
}
# subjects - each --subject the merges were given, one per line
subjects() { sed -n '/^--subject$/{n;p;}' "$s/fake/merge" 2>/dev/null; }

# 1. the PR is titled with the branch name: the squash is titled with the first conventional commit
scenario "builder/x-y"
run_land "builder/x-y" "builder/x-y"
[ "$rc" = 0 ] || bad "1: land exited $rc: $(cat "$s/out")"
[ "$(subjects)" = "feat(x): y (#1)" ] || bad "1: squash subject is '$(subjects)', not 'feat(x): y (#1)'"

# 2. a conventional PR title is kept
scenario two
run_land two "fix(a): b"
[ "$rc" = 0 ] || bad "2: land exited $rc: $(cat "$s/out")"
[ "$(subjects)" = "fix(a): b (#1)" ] || bad "2: squash subject is '$(subjects)', not 'fix(a): b (#1)'"

# 3. the --admin retry carries the same subject
scenario three
run_land three "three" FAKE_MERGE_PLAIN_FAIL=1
[ "$rc" = 0 ] || bad "3: land exited $rc: $(cat "$s/out")"
[ "$(subjects | sort -u)" = "feat(x): y (#1)" ] || bad "3: subjects: $(subjects | tr '\n' '|')"
[ "$(subjects | wc -l | tr -d ' ')" = 2 ] || bad "3: not both merges were given the subject: $(subjects | tr '\n' '|')"

# 4. a title that already ends in its number gets no second one
scenario four
run_land four "fix(a): b (#1)"
[ "$(subjects)" = "fix(a): b (#1)" ] || bad "4: squash subject is '$(subjects)', not 'fix(a): b (#1)'"

[ "$fail" = 0 ] && echo "land title: all cases hold"
exit "$fail"
