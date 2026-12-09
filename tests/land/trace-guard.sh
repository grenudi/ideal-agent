#!/bin/sh
# land-trace-guard.sh - `sh -x scripts/land` must never print the GitHub token.
# A trace echoes every expanded command, and land reads the token with `cat` and exports it as
# GH_TOKEN; a session that ran `sh -x land` once put the token in its log. The test gives land a fake
# token (in the token file, and again in GH_TOKEN) and fails if the fake value reaches stderr or stdout
# of a traced run. It also checks that land stops the traced run with exit 2 and that an untraced run
# still gets as far as the token read (it reaches "on main - nothing to land").
# Run: sh tests/land/trace-guard.sh   (no repository CI here: run it before landing a change to scripts/land)
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
fake=ghp_FAKE_land_trace_guard_0123456789
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/repo"
printf '%s\n' "$fake" >"$tmp/home/.config/ideal-agent/token"
git -C "$tmp/repo" init -q -b main
git -C "$tmp/repo" -c user.email=t@t -c user.name=t commit -q --allow-empty -m init
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }

# shellcheck disable=SC2086 # $mode is one or two words for sh, on purpose
run() { # run MODE [ENVVAR=VAL] - traced or plain land in the empty repo on main, on a fake HOME
	mode=$1; shift
	( cd "$tmp/repo" && env -u GH_TOKEN HOME="$tmp/home" "$@" sh $mode "$land" . >"$tmp/out" 2>"$tmp/err" ) ; echo $? >"$tmp/rc"
}

# 1. traced, token read from the file
run -x
grep -qF "$fake" "$tmp/err" "$tmp/out" && bad "traced run printed the token read from the file"
[ "$(cat "$tmp/rc")" = 2 ] || bad "traced run exited $(cat "$tmp/rc"), not 2"
grep -q 'trac' "$tmp/err" || bad "traced run did not say why it stopped"

# 2. traced, token already in the environment
run -x GH_TOKEN="$fake"
grep -qF "$fake" "$tmp/err" "$tmp/out" && bad "traced run printed the token given in GH_TOKEN"

# 3. tracing switched on by an option of the shell, and --help traced
run "-o xtrace"
grep -qF "$fake" "$tmp/err" "$tmp/out" && bad "run with -o xtrace printed the token"
( cd "$tmp/repo" && env HOME="$tmp/home" GH_TOKEN="$fake" sh -x "$land" --help >"$tmp/out" 2>"$tmp/err" )
grep -qF "$fake" "$tmp/err" "$tmp/out" && bad "traced --help printed the token"

# 4. untraced run still works as far as the token read (main has nothing to land: exit 2, that message)
run +x
grep -q 'nothing to land' "$tmp/err" || bad "untraced run did not reach the token read and the main check: $(cat "$tmp/err")"

[ "$fail" = 0 ] && echo "land-trace-guard: ok"
exit "$fail"
