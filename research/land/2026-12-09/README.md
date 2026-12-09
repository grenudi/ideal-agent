# A protected main takes a commit that carries our status - probed 2026-12-09

The open unknown of research github-as-a-mirror (grenudi/one-research#61): whether GitHub's rulesets and branch
protection accept a push of a commit that already carries the status land posts. Settled on a throwaway repository
made and removed for it (grenudi/land-status-probe-1796773332, 2026-12-08T23:5x UTC), with the author's token (scopes
repo, delete_repo) and ideal-agent's land at branch builder/land-merges-locally.

## What was done, and what GitHub answered
1. Made private, with a README: a ruleset and branch protection were both refused - HTTP 403 "Upgrade to GitHub Pro
   or make this repository public to enable this feature." (grenudi is on the free plan; so lab-machine's 403.)
   Made public (it held only a README) for the probe.
2. Ruleset `probe` on the default branch: required_status_checks [land/check] (no integration_id - any source),
   strict policy, non_fast_forward, deletion.
3. `land --route local` of a branch adding a Makefile with `land-check: test -f README.md`: the PR opened (#1), the
   squash checked in a fresh worktree, the commit pushed to the PR branch, status land/check posted on it, then
   `git push origin SHA:refs/heads/main` - **accepted**. GitHub showed PR #1 MERGED, its mergeCommit our commit
   c7a6d9a, the branch deleted after. origin/main's trailers: Landed-by, Checked-tree (= its tree), Checked-with.
4. A commit made by the API on main, no status, and `PATCH git/refs/heads/main` to it: **refused** - HTTP 422
   "Repository rule violations found. Required status check "land/check" is expected." After posting land/check
   success on that commit, the same PATCH was accepted.
5. Ruleset removed; classic branch protection instead: required_status_checks strict, contexts [land/check],
   enforce_admins true. A second `land --route local` (PR #2): **accepted**, PR #2 MERGED.
6. The repository was deleted (`gh repo delete`); `gh repo view` then answers "Could not resolve".

## What it means
- A main protected by a ruleset or by branch protection requiring the context land/check, from any source, takes
  land's local route as it is, and refuses a commit nobody checked - pushed or by the API.
- A required check pinned to an app (argenv's four checks, app 15368 GitHub Actions) is not met by our status: such
  a repository changes its requirement to land/check before it moves to the local route.
- Private repositories on the free plan can be protected by neither; there the lock and the trailers are the guard.
