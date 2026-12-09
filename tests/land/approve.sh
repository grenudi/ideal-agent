#!/bin/sh
# land-approve.sh - land approves a release PR's runs held for approval before it waits on them (docs item
# land-approves-release-pr-runs). Measured on argenv-opencommons/argenv, 2026-12-08: with approval_policy
# first_time_contributors, GitHub holds every run on a release-plz PR (author app/github-actions) as action_required;
# the PR then shows "no checks reported" (argenv #62), its runs' head is the PR's head commit while their headBranch may
# name an older release-plz branch (run 43900966701), and a held run fails when the approval expires. POST
# .../actions/runs/ID/approve with the author's gh login was accepted (run 43900966278, then passed).
# A local bare repo is origin, a fake `gh` (state in $FAKE_DIR) and a fake `sleep` are on PATH; `land --release` lands PR 7:
#   1. a bot's release PR with two runs held on its head commit: both approved by the API (runs 901, 902), each said,
#      then its checks are waited on and it merges;
#   2. a release PR by a person: nothing is approved (what land then does with no checks is as before);
#   3. an approval GitHub refuses stops land: "not merged";
#   4. the approval setting is never touched: no call but runs/ID/approve reaches the API;
#   5. runs GitHub registers late (third look) are still approved: a bot's release PR is looked at a minute before "no checks";
#   6. a PR by "github-actions" (an older gh's name for the bot) is approved; 7. one failed gh run list is asked again.
# Every miss exits non-zero. Run: sh tests/land/approve.sh
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/bin"
printf '%s\n' ghp_FAKE_land_approve_0123456789 >"$tmp/home/.config/ideal-agent/token"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/sleep"
cat >"$tmp/bin/gh" <<'GH'
#!/bin/sh
# fake gh: PR 7, branch release-plz-2026-12-08T18-12-24Z, head commit abc123, author $FAKE_AUTHOR. Runs 901 and 902 on
# abc123 are held (action_required) until approved; once both are, the PR's checks register and pass. Every gh api
# call goes to $FAKE_DIR/api.
case "$1 $2" in
	"pr list") echo 7 ;;
	"pr view") case "$*" in
			*author*) echo "$FAKE_AUTHOR" ;;
			*headRefOid*) echo abc123 ;;
			*headRefName*) echo release-plz-2026-12-08T18-12-24Z ;;
			*state*) [ -e "$FAKE_DIR/merged" ] && echo MERGED || echo OPEN ;;
			*title*) echo "chore: release v0.2.0" ;;
		esac ;;
	"run list") case "$*" in *"--commit abc123"*"--status action_required"*) ;; *) exit 0 ;; esac
		echo x >>"$FAKE_DIR/looks"; looks=$(wc -l <"$FAKE_DIR/looks")
		[ -z "${FAKE_LIST_FAILS_ONCE:-}" ] || [ "$looks" -gt 1 ] || { echo "HTTP 502" >&2; exit 1; }
		[ "$looks" -ge "${FAKE_HELD_FROM:-1}" ] || exit 0
		for id in 901 902; do [ -e "$FAKE_DIR/approved-$id" ] || echo "$id"; done ;;
	"api "*) echo "$*" >>"$FAKE_DIR/api"
		[ -z "${FAKE_APPROVE_REFUSED:-}" ] || { echo "HTTP 403: Must have admin rights" >&2; exit 1; }
		case "$*" in *"-X POST repos/{owner}/{repo}/actions/runs/"*/approve*) a=$*; id=${a##*/runs/}; id=${id%%/*}; : >"$FAKE_DIR/approved-$id" ;; *) exit 1 ;; esac ;;
	"pr checks") if [ -e "$FAKE_DIR/approved-901" ] && [ -e "$FAKE_DIR/approved-902" ]; then
			case "$*" in *--watch*) exit 0 ;; *) printf 'CI\tpass\t1m\thttps://example.test/r/1\n' ;; esac
		else echo "no checks reported on the 'release-plz-2026-12-08T18-12-24Z' branch" >&2; exit 1; fi ;;
	"pr merge") : >"$FAKE_DIR/merged" ;;
	"repo view") echo owner/repo ;;
esac
exit 0
GH
chmod +x "$tmp/bin/sleep" "$tmp/bin/gh"
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
n=0
# scenario - a fresh bare origin and a clone w on main, released by release-plz, with a pull_request workflow
scenario() {
	n=$((n + 1)); s=$tmp/s$n; bare=$s/origin.git; w=$s/w
	mkdir -p "$s/fake"
	git init -q --bare -b main "$bare"
	git clone -q "$bare" "$w" 2>/dev/null
	git -C "$w" checkout -q -b main 2>/dev/null || true
	mkdir -p "$w/.github/workflows"
	printf 'name: CI\non: pull_request\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo release-plz\n' >"$w/.github/workflows/ci.yml"
	git -C "$w" add .github; git -C "$w" commit -q -m "ci: release"; git -C "$w" push -q origin main
}
# run_land [VAR=VAL...] - land --release in w; output in $s/out, status in $rc
run_land() {
	( cd "$w" && env HOME="$tmp/home" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_AUTHOR=app/github-actions "$@" sh "$land" --release . >"$s/out" 2>&1 )
	rc=$?
}
said() { grep -q "$1" "$s/out"; }

# 1. a bot's release PR: both held runs approved, said, waited on, merged
scenario
run_land
[ "$rc" = 0 ] || bad "1: land exited $rc: $(cat "$s/out")"
[ -e "$s/fake/approved-901" ] && [ -e "$s/fake/approved-902" ] || bad "1: not both held runs approved: $(cat "$s/fake/api" 2>/dev/null)"
said "approved run 901 of 7" || bad "1: the approval of 901 is not said: $(cat "$s/out")"
said "approved run 902 of 7" || bad "1: the approval of 902 is not said"
said "checks passed on 7" || bad "1: the checks were not waited on: $(cat "$s/out")"
said "land: released" || bad "1: not merged: $(cat "$s/out")"
# 4. only approvals reach the API, never the repository's approval setting
grep -v '^api -X POST repos/{owner}/{repo}/actions/runs/90[12]/approve$' "$s/fake/api" && bad "4: another API call was made"

# 2. a release PR by a person: nothing approved
scenario
run_land FAKE_AUTHOR=grenudi
[ ! -e "$s/fake/api" ] || bad "2: a person's release PR had runs approved: $(cat "$s/fake/api")"

# 3. GitHub refuses the approval: land stops, not merged
scenario
run_land FAKE_APPROVE_REFUSED=1
[ "$rc" != 0 ] || bad "3: land exited 0"
said "approval of run 901.*refused.*not merged" || bad "3: no refusal line: $(cat "$s/out")"
[ ! -e "$s/fake/merged" ] || bad "3: merged"


# 5. GitHub registers the held runs only at the third look: land looks again before believing "no checks", approves, merges
scenario
run_land FAKE_HELD_FROM=3
[ -e "$s/fake/approved-901" ] && [ -e "$s/fake/approved-902" ] || bad "5: runs held late were not approved: $(cat "$s/out")"
said "checks passed on 7" || bad "5: the checks were not waited on: $(cat "$s/out")"

# 6. the author as an older gh names it (github-actions, no app/): its runs are approved
scenario
run_land FAKE_AUTHOR=github-actions
[ -e "$s/fake/approved-901" ] || bad "6: a PR by github-actions had no run approved: $(cat "$s/out")"

# 7. gh run list fails once: asked again, approved, merged
scenario
run_land FAKE_LIST_FAILS_ONCE=1
[ "$rc" = 0 ] && said "land: released" || bad "7: one failed gh run list stopped land: $(cat "$s/out")"

# 2b. a person's release PR is said once, not at each look
scenario
run_land FAKE_AUTHOR=grenudi
[ "$(grep -c 'is by grenudi, not a release bot' "$s/out")" = 1 ] || bad "2b: the person's PR is not said once: $(cat "$s/out")"
[ "$fail" = 0 ] && echo "land approve: all cases hold"
exit "$fail"
