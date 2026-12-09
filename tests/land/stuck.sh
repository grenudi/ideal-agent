#!/bin/sh
# land-stuck.sh - land re-runs, once, a check stuck in_progress past its usual time whose job log has ended
# (2026-11-24: walleye's land waited 72 minutes on a job that had passed and still showed in_progress).
# A local bare repo is origin, a fake `gh` (state in $FAKE_DIR) and a fake `sleep` are on PATH:
#   1. stuck, job log ended: one `gh run rerun`, a line says so, the second watch passes, land merges;
#   2. stuck, job log not ended (still running): no re-run, land goes on waiting (and merges once it passes);
#   3. stuck again after the one re-run: refused, "not merged", still one re-run;
#   5. the run is cancelled and seen completed BEFORE it is re-run (events: cancel, rerun); a refused cancel, or a run
#      that never completes (waits at most LAND_CANCEL_WAIT s), stops land: "not merged", no re-run.
#      Source: docs.github.com/en/rest/actions/workflow-runs ("Cancel a workflow run", "Re-run a workflow") and the
#      orchestration session's word, 2026-11-24, that GitHub refuses a re-run while the run is in_progress - the docs'
#      pages name no refusal text; the fake gh refuses a re-run before a cancel to hold that reading.
#   8, 9. a run already completed (GitHub left one job in_progress) is re-run directly, never cancelled; a second stall refuses.
#   4. the usual time is read once from the recent runs (`gh run list`), and a limit from it is said.
# Every miss exits non-zero. Run: sh tests/land/stuck.sh
set -u
here=$(cd "$(dirname "$0")/../.." && pwd)
land=${LAND:-$here/scripts/land}
tmp=$(mktemp -d)
trap '[ -n "${KEEP:-}" ] || rm -rf "$tmp"' EXIT
mkdir -p "$tmp/home/.config/ideal-agent" "$tmp/bin"
printf '%s\n' ghp_FAKE_land_stuck_0123456789 >"$tmp/home/.config/ideal-agent/token"
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/sleep"
real_sleep=$(command -v sleep)
cat >"$tmp/bin/gh" <<GH
#!/bin/sh
# fake gh. The check "build" is in_progress at https://example.test/o/r/actions/runs/77/job/88. Its watch blocks
# (a real sleep, longer than the limit land sets) until a re-run happened, then passes - except under
# FAKE_STUCK_FOR_EVER, where it blocks always. FAKE_LOG_ENDED=1: the job's log is complete.
case "\$1 \$2" in
	"pr view") case "\$*" in
			*url*) echo https://example.test/pr/1 ;;
			*state*) [ -e "\$FAKE_DIR/merged" ] && echo MERGED || echo OPEN ;;
			*) echo "\$FAKE_BRANCH" ;;
		esac ;;
	"pr create") : >"\$FAKE_DIR/pr"; echo https://example.test/pr/1 ;;
	"pr list") if [ -e "\$FAKE_DIR/pr" ]; then echo 1; fi ;;
	"pr checks") case "\$*" in
			*--watch*) if [ -e "\$FAKE_DIR/rerun" ] && [ -z "\${FAKE_STUCK_FOR_EVER:-}" ]; then exit 0; fi
				$real_sleep 6; exit 1 ;;
			*--json*) echo https://example.test/o/r/actions/runs/77/job/88 ;;
			*) printf 'build\tpending\t0\thttps://example.test/o/r/actions/runs/77/job/88\n' ;;
		esac ;;
	"run list") echo "\$*" >>"\$FAKE_DIR/run-list"; echo 60 ;;
	"run view") case "\$*" in *--json*) if [ -n "\${FAKE_RUN_COMPLETED:-}" ] || { [ -e "\$FAKE_DIR/cancelled" ] && [ -z "\${FAKE_NEVER_COMPLETES:-}" ]; }; then echo completed; else echo in_progress; fi; exit 0 ;; esac
		[ -n "\${FAKE_LOG_ENDED:-}" ] && { echo "build  step  done"; exit 0; }
		echo "run is still in progress; logs will be available when it is complete" >&2; exit 1 ;;
	"run cancel") [ -z "\${FAKE_RUN_COMPLETED:-}" ] && [ -z "\${FAKE_CANCEL_REFUSED:-}" ] || { echo "HTTP 409: cannot cancel" >&2; exit 1; }
		echo cancel >>"\$FAKE_DIR/events"; : >"\$FAKE_DIR/cancelled" ;;
	"run rerun") [ -e "\$FAKE_DIR/cancelled" ] || [ -n "\${FAKE_RUN_COMPLETED:-}" ] || { echo "HTTP 403: cannot rerun a run that has not completed" >&2; exit 1; }
		echo "\$3" >>"\$FAKE_DIR/reruns"; echo rerun >>"\$FAKE_DIR/events"; : >"\$FAKE_DIR/rerun" ;;
	"pr merge") : >"\$FAKE_DIR/merged" ;;
	"repo view") echo owner/repo ;;
esac
GH
chmod +x "$tmp/bin/sleep" "$tmp/bin/gh"
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
n=0
# scenario BRANCH - a fresh bare origin and a clone w on BRANCH with one commit pushed; sets $s and $w
scenario() {
	n=$((n + 1)); s=$tmp/s$n; bare=$s/origin.git; w=$s/w
	mkdir -p "$s/fake"
	git init -q --bare -b main "$bare"
	git clone -q "$bare" "$w" 2>/dev/null
	git -C "$w" checkout -q -b main 2>/dev/null || true
	git -C "$w" commit -q --allow-empty -m "chore: init"
	git -C "$w" push -q origin main
	git -C "$w" checkout -q -b "$1"
	echo a >"$w/a"; git -C "$w" add a; git -C "$w" commit -q -m "feat: a"
	git -C "$w" push -q -u origin "$1"
}
# run_land BRANCH [VAR=VAL...] - land in w with a one-second limit; output in $s/out, status in $rc
run_land() {
	b=$1; shift
	( cd "$w" && env HOME="$tmp/home" PATH="$tmp/bin:$PATH" FAKE_DIR="$s/fake" FAKE_BRANCH="$b" LAND_RELEASE=0 LAND_STUCK_AFTER=1 "$@" sh "$land" --no-manual . >"$s/out" 2>&1 )
	rc=$?
}
said() { grep -q "$1" "$s/out"; }
reruns() { [ -e "$s/fake/reruns" ] && wc -l <"$s/fake/reruns" | tr -d ' ' || echo 0; }

# 1. stuck and its log ended: re-run once (run 77), say so, merge
scenario one
run_land one FAKE_LOG_ENDED=1
[ "$rc" = 0 ] || bad "1: land exited $rc: $(cat "$s/out")"
[ "$(reruns)" = 1 ] || bad "1: re-runs: $(reruns), not 1"
[ "$(cat "$s/fake/reruns" 2>/dev/null)" = 77 ] || bad "1: the run re-run is not 77"
said "stuck in_progress.*log ended.*re-running run 77" || bad "1: the re-run is not said: $(cat "$s/out")"
said 'land: merged into' || bad "1: land did not merge after the re-run: $(cat "$s/out")"

# 2. stuck but its log goes on (the job runs): no re-run; it passes at last (the re-run file stands for a pass)
scenario two
( sleep 3; : >"$s/fake/rerun" ) &
run_land two
wait
[ "$(reruns)" = 0 ] || bad "2: a running job was re-run"
said 're-running' && bad "2: land says it re-ran"
said 'land: merged into' || bad "2: land did not merge once the check passed: $(cat "$s/out")"

# 3. stuck again after the re-run: refused, one re-run only
scenario three
run_land three FAKE_LOG_ENDED=1 FAKE_STUCK_FOR_EVER=1
[ "$rc" != 0 ] || bad "3: a second stall landed"
[ "$(reruns)" = 1 ] || bad "3: re-runs: $(reruns), not 1"
said 'stalled again after one re-run.*not merged' || bad "3: no refusal line: $(cat "$s/out")"
[ ! -e "$s/fake/merged" ] || bad "3: merged"

# 4. the usual time: one gh run list call, its median named in a line (no LAND_STUCK_AFTER override)
scenario four
run_land four FAKE_LOG_ENDED=1 LAND_STUCK_AFTER=
[ "$(wc -l <"$s/fake/run-list" | tr -d ' ')" = 1 ] || bad "4: gh run list calls: $(cat "$s/fake/run-list" 2>/dev/null)"
said 'checks usually take 60 s' || bad "4: the usual time is not said: $(cat "$s/out")"

# 5. cancel first, then re-run
scenario five
run_land five FAKE_LOG_ENDED=1
[ "$(cat "$s/fake/events" 2>/dev/null | tr "\n" " ")" = "cancel rerun " ] || bad "5: events: $(cat "$s/fake/events" 2>/dev/null | tr "\n" " ")"
said "run 77 cancelled; waiting" || bad "5: the cancel is not said: $(cat "$s/out")"
said "^land: re-running run 77$" || bad "5: the re-run is not said"
said "land: merged into" || bad "5: no merge: $(cat "$s/out")"
# 6. a refused cancel stops, with no re-run
scenario six
run_land six FAKE_LOG_ENDED=1 FAKE_CANCEL_REFUSED=1
[ "$rc" != 0 ] || bad "6: landed"
[ "$(reruns)" = 0 ] || bad "6: re-run after a refused cancel"
said "cancel of run 77 was refused.*not merged" || bad "6: no refusal line: $(cat "$s/out")"
# 7. a run that never completes after the cancel: bounded wait, then stops
scenario seven
run_land seven FAKE_LOG_ENDED=1 FAKE_NEVER_COMPLETES=1 LAND_CANCEL_WAIT=10
[ "$rc" != 0 ] || bad "7: landed"
[ "$(reruns)" = 0 ] || bad "7: re-run of a run that never completed"
said "did not complete within 10 s.*not merged" || bad "7: no bound line: $(cat "$s/out")"

# 8. a run already completed (success) with one job left in_progress (google-walleye-lab#1416, 2026-11-28; GitHub
#    refuses to cancel a completed run): re-run directly, no cancel (events: rerun only), each step said, land merges
scenario eight
run_land eight FAKE_LOG_ENDED=1 FAKE_RUN_COMPLETED=1
[ "$rc" = 0 ] || bad "8: land exited $rc: $(cat "$s/out")"
[ "$(cat "$s/fake/events" 2>/dev/null | tr "\n" " ")" = "rerun " ] || bad "8: events: $(cat "$s/fake/events" 2>/dev/null | tr "\n" " ")"
said "run 77 is already completed" || bad "8: the direct re-run is not said: $(cat "$s/out")"
said "^land: re-running run 77$" || bad "8: the re-run is not said"
said "land: merged into" || bad "8: no merge: $(cat "$s/out")"
# 9. the completed run stalls again after its one re-run: refused, one re-run only
scenario nine
run_land nine FAKE_LOG_ENDED=1 FAKE_RUN_COMPLETED=1 FAKE_STUCK_FOR_EVER=1
[ "$rc" != 0 ] || bad "9: a second stall landed"
[ "$(reruns)" = 1 ] || bad "9: re-runs: $(reruns), not 1"
said 'stalled again after one re-run.*not merged' || bad "9: no refusal line: $(cat "$s/out")"

[ "$fail" = 0 ] && echo "land stuck: all cases hold"
exit "$fail"
