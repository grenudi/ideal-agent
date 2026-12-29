//! land's tests (decision 2026-12-09-land-and-its-check-are-one-rust-program; item land-replaces-the-shell): what the
//! shell land of grenudi/lab-machine guaranteed - its tests/land-*.sh, each case and expectation carried over - and
//! the local route's. Each case lands in scratch repositories through scripts/land, the shim the lab machine installs
//! as `land`, on the `land` binary cargo built.
//!
//! The fakes land meets on PATH (gh, sleep, rustc, a git that moves the remote, a host tool) are this same program:
//! `harness = false`, so `main` first asks the name it was called by, and a link named `gh` answers as GitHub would
//! for the case (fakes.rs). Run: `cargo test --test land [NAME...]`; KEEP=1 keeps the scratch folders.
mod approve;
mod builds;
mod cache;
mod check;
mod fakes;
mod guard;
mod local;
mod push;
mod regen;
mod release;
mod rerun;
mod running;
mod shim;
mod stuck;
mod title;
mod trace;
mod workflows;
mod world;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

type Case = (&'static str, fn());

/// Every case, by the name `cargo test --test land NAME` picks it with.
const CASES: &[Case] = &[
    (
        "shim::the_shim_installs_the_land_package_alone",
        shim::the_shim_installs_the_land_package_alone,
    ),
    (
        "release::the_release_is_made_here_by_githubs_route",
        release::the_release_is_made_here_by_githubs_route,
    ),
    (
        "release::the_release_pr_lands_by_the_local_route",
        release::the_release_pr_lands_by_the_local_route,
    ),
    (
        "release::no_token_leaves_the_release_pr",
        release::no_token_leaves_the_release_pr,
    ),
    (
        "release::nothing_to_release_is_said",
        release::nothing_to_release_is_said,
    ),
    (
        "release::land_release_0_makes_none",
        release::land_release_0_makes_none,
    ),
    (
        "release::a_release_prs_ci_is_waited_for",
        release::a_release_prs_ci_is_waited_for,
    ),
    (
        "release::land_release_with_no_pr_releases_main",
        release::land_release_with_no_pr_releases_main,
    ),
    (
        "release::a_failed_publish_names_land_release",
        release::a_failed_publish_names_land_release,
    ),
    (
        "release::a_release_waits_for_the_landing_lock",
        release::a_release_waits_for_the_landing_lock,
    ),
    (
        "release::a_bots_release_pr_waits_for_the_landing_lock",
        release::a_bots_release_pr_waits_for_the_landing_lock,
    ),
    (
        "release::a_release_pr_merged_meanwhile_is_left",
        release::a_release_pr_merged_meanwhile_is_left,
    ),
    (
        "trace::never_prints_the_token",
        trace::never_prints_the_token,
    ),
    ("guard::a_stale_tree_refused", guard::a_stale_tree_refused),
    (
        "guard::a_lock_follows_its_manifest",
        guard::a_lock_follows_its_manifest,
    ),
    (
        "guard::a_renewed_row_in_a_generated_page_lands",
        guard::a_renewed_row_in_a_generated_page_lands,
    ),
    (
        "guard::a_licence_mark_refused",
        guard::a_licence_mark_refused,
    ),
    (
        "running::an_unnamed_landing_says_so",
        running::an_unnamed_landing_says_so,
    ),
    (
        "running::land_says_its_version",
        running::land_says_its_version,
    ),
    (
        "running::a_second_land_on_a_branch_is_refused_while_one_runs",
        running::a_second_land_on_a_branch_is_refused_while_one_runs,
    ),
    (
        "check::a_failing_check_stops_before_the_push",
        check::a_failing_check_stops_before_the_push,
    ),
    (
        "regen::records_settle_on_a_rebase",
        regen::records_settle_on_a_rebase,
    ),
    (
        "regen::files_marked_generated_settle_on_a_rebase",
        regen::files_marked_generated_settle_on_a_rebase,
    ),
    (
        "title::a_branch_named_pr_squashes_as_its_first_commit",
        title::a_branch_named_pr_squashes_as_its_first_commit,
    ),
    (
        "title::a_conventional_title_is_kept",
        title::a_conventional_title_is_kept,
    ),
    (
        "title::the_admin_retry_carries_the_subject",
        title::the_admin_retry_carries_the_subject,
    ),
    ("title::no_second_number", title::no_second_number),
    (
        "push::a_rebased_branch_is_pushed_with_a_lease",
        push::a_rebased_branch_is_pushed_with_a_lease,
    ),
    ("push::a_refused_push_is_said", push::a_refused_push_is_said),
    (
        "push::a_stale_lease_is_a_refusal",
        push::a_stale_lease_is_a_refusal,
    ),
    (
        "push::a_failed_pr_create_is_said",
        push::a_failed_pr_create_is_said,
    ),
    ("push::a_failed_merge_is_said", push::a_failed_merge_is_said),
    (
        "push::an_admin_retry_that_works_goes_on",
        push::an_admin_retry_that_works_goes_on,
    ),
    (
        "push::a_merge_that_stands_goes_on",
        push::a_merge_that_stands_goes_on,
    ),
    (
        "push::a_failed_pull_of_main_is_said",
        push::a_failed_pull_of_main_is_said,
    ),
    (
        "push::a_foreign_commit_is_never_overwritten",
        push::a_foreign_commit_is_never_overwritten,
    ),
    (
        "push::a_failed_release_lookup_is_said",
        push::a_failed_release_lookup_is_said,
    ),
    (
        "approve::a_bots_held_runs_are_approved",
        approve::a_bots_held_runs_are_approved,
    ),
    (
        "approve::a_persons_release_pr_is_not",
        approve::a_persons_release_pr_is_not,
    ),
    (
        "approve::a_refused_approval_stops",
        approve::a_refused_approval_stops,
    ),
    (
        "approve::runs_registered_late_are_approved",
        approve::runs_registered_late_are_approved,
    ),
    (
        "approve::the_older_bot_name_is_a_bot",
        approve::the_older_bot_name_is_a_bot,
    ),
    (
        "approve::one_failed_run_list_is_asked_again",
        approve::one_failed_run_list_is_asked_again,
    ),
    (
        "approve::a_persons_pr_is_said_once",
        approve::a_persons_pr_is_said_once,
    ),
    (
        "rerun::a_cancelled_then_re_run_check_is_waited_on",
        rerun::a_cancelled_then_re_run_check_is_waited_on,
    ),
    (
        "rerun::a_check_running_again_at_the_merge_stops_it",
        rerun::a_check_running_again_at_the_merge_stops_it,
    ),
    (
        "rerun::a_failed_check_in_the_rollup_refuses",
        rerun::a_failed_check_in_the_rollup_refuses,
    ),
    (
        "rerun::a_re_run_before_the_admin_retry_stops_it",
        rerun::a_re_run_before_the_admin_retry_stops_it,
    ),
    (
        "rerun::a_moved_head_is_never_merged",
        rerun::a_moved_head_is_never_merged,
    ),
    (
        "rerun::a_check_gone_missing_stops_the_merge",
        rerun::a_check_gone_missing_stops_the_merge,
    ),
    (
        "rerun::the_newest_run_of_a_check_says",
        rerun::the_newest_run_of_a_check_says,
    ),
    (
        "rerun::a_watch_that_broke_is_no_failed_check",
        rerun::a_watch_that_broke_is_no_failed_check,
    ),
    (
        "rerun::a_watch_that_stays_broken_refuses",
        rerun::a_watch_that_stays_broken_refuses,
    ),
    (
        "rerun::a_watch_over_a_failed_check_names_it",
        rerun::a_watch_over_a_failed_check_names_it,
    ),
    (
        "rerun::checks_unread_once_are_read_again",
        rerun::checks_unread_once_are_read_again,
    ),
    (
        "rerun::a_check_gh_calls_failed_is_named",
        rerun::a_check_gh_calls_failed_is_named,
    ),
    (
        "rerun::a_broken_watch_is_said_while_a_check_runs",
        rerun::a_broken_watch_is_said_while_a_check_runs,
    ),
    (
        "workflows::a_workflow_not_reported_yet_is_waited_for",
        workflows::a_workflow_not_reported_yet_is_waited_for,
    ),
    (
        "workflows::a_workflow_that_never_reports_refuses",
        workflows::a_workflow_that_never_reports_refuses,
    ),
    (
        "workflows::a_filtered_workflow_is_not_waited_for",
        workflows::a_filtered_workflow_is_not_waited_for,
    ),
    (
        "workflows::the_workflows_are_those_github_runs",
        workflows::the_workflows_are_those_github_runs,
    ),
    (
        "workflows::a_bots_release_waits_for_every_workflow_too",
        workflows::a_bots_release_waits_for_every_workflow_too,
    ),
    (
        "workflows::a_check_the_last_landing_had_is_named",
        workflows::a_check_the_last_landing_had_is_named,
    ),
    (
        "workflows::nothing_missing_says_nothing_and_unread_is_said",
        workflows::nothing_missing_says_nothing_and_unread_is_said,
    ),
    (
        "stuck::a_stall_with_its_log_ended_is_re_run",
        stuck::a_stall_with_its_log_ended_is_re_run,
    ),
    (
        "stuck::a_running_job_is_waited_on",
        stuck::a_running_job_is_waited_on,
    ),
    (
        "stuck::a_second_stall_refuses",
        stuck::a_second_stall_refuses,
    ),
    (
        "stuck::the_usual_time_is_read_once",
        stuck::the_usual_time_is_read_once,
    ),
    (
        "stuck::cancelled_before_re_run",
        stuck::cancelled_before_re_run,
    ),
    (
        "stuck::a_refused_cancel_stops",
        stuck::a_refused_cancel_stops,
    ),
    (
        "stuck::a_run_that_never_completes_stops",
        stuck::a_run_that_never_completes_stops,
    ),
    (
        "stuck::a_completed_run_is_re_run_directly",
        stuck::a_completed_run_is_re_run_directly,
    ),
    (
        "stuck::a_completed_run_stalling_again_refuses",
        stuck::a_completed_run_stalling_again_refuses,
    ),
    (
        "stuck::a_check_stuck_with_nothing_to_re_run_refuses_in_time",
        stuck::a_check_stuck_with_nothing_to_re_run_refuses_in_time,
    ),
    (
        "stuck::a_broken_watch_does_not_start_the_looks_again",
        stuck::a_broken_watch_does_not_start_the_looks_again,
    ),
    (
        "local::main_moves_to_the_checked_squash",
        local::main_moves_to_the_checked_squash,
    ),
    (
        "local::github_checks_run_beside_the_local_check",
        local::github_checks_run_beside_the_local_check,
    ),
    (
        "local::a_late_workflow_holds_main_here_too",
        local::a_late_workflow_holds_main_here_too,
    ),
    (
        "local::kept_commits_land_as_they_are",
        local::kept_commits_land_as_they_are,
    ),
    (
        "local::main_moving_under_the_merge_is_rebased_on_once",
        local::main_moving_under_the_merge_is_rebased_on_once,
    ),
    (
        "local::a_master_repository_lands_on_master",
        local::a_master_repository_lands_on_master,
    ),
    (
        "local::the_merged_tree_is_checked",
        local::the_merged_tree_is_checked,
    ),
    (
        "local::a_fresh_worktree_is_checked",
        local::a_fresh_worktree_is_checked,
    ),
    (
        "local::a_failing_check_moves_nothing",
        local::a_failing_check_moves_nothing,
    ),
    (
        "local::a_conflict_moves_nothing",
        local::a_conflict_moves_nothing,
    ),
    (
        "local::no_land_check_is_refused",
        local::no_land_check_is_refused,
    ),
    (
        "local::a_check_that_rewrites_the_tree_is_refused",
        local::a_check_that_rewrites_the_tree_is_refused,
    ),
    (
        "local::the_lock_is_waited_for",
        local::the_lock_is_waited_for,
    ),
    (
        "local::the_route_comes_from_git_config",
        local::the_route_comes_from_git_config,
    ),
    (
        "local::the_pinned_toolchain_is_named",
        local::the_pinned_toolchain_is_named,
    ),
    (
        "local::an_empty_change_is_refused",
        local::an_empty_change_is_refused,
    ),
    (
        "local::the_tag_goes_on_mains_commit",
        local::the_tag_goes_on_mains_commit,
    ),
    (
        "local::a_pin_is_fetched_checked_and_installed",
        local::a_pin_is_fetched_checked_and_installed,
    ),
    (
        "local::an_installed_pin_is_used_again",
        local::an_installed_pin_is_used_again,
    ),
    (
        "local::a_wrong_sha256_refuses",
        local::a_wrong_sha256_refuses,
    ),
    (
        "local::an_unreachable_pin_refuses",
        local::an_unreachable_pin_refuses,
    ),
    (
        "local::a_moving_channel_refuses",
        local::a_moving_channel_refuses,
    ),
    (
        "cache::what_is_unused_past_its_age_goes",
        cache::what_is_unused_past_its_age_goes,
    ),
    (
        "cache::over_the_limit_the_least_used_goes",
        cache::over_the_limit_the_least_used_goes,
    ),
    (
        "cache::short_of_room_the_cache_gives",
        cache::short_of_room_the_cache_gives,
    ),
    ("cache::an_entry_in_use_stays", cache::an_entry_in_use_stays),
    ("cache::the_cache_is_shown", cache::the_cache_is_shown),
    (
        "cache::the_landings_own_entry_is_held_to_the_limit",
        cache::the_landings_own_entry_is_held_to_the_limit,
    ),
    (
        "builds::a_large_target_keeps_only_the_dependencies_builds",
        builds::a_large_target_keeps_only_the_dependencies_builds,
    ),
    (
        "builds::a_check_builds_again_only_what_changed",
        builds::a_check_builds_again_only_what_changed,
    ),
    (
        "builds::a_landed_worktree_keeps_no_build_output",
        builds::a_landed_worktree_keeps_no_build_output,
    ),
    ("builds::a_build_in_use_stays", builds::a_build_in_use_stays),
    (
        "builds::work_not_committed_keeps_its_builds",
        builds::work_not_committed_keeps_its_builds,
    ),
];

fn main() {
    if let Some(code) = fakes::called_as_a_fake() {
        std::process::exit(code);
    }
    world::once();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--list") {
        for (name, _) in CASES {
            println!("{name}: test");
        }
        return;
    }
    // libtest's flags that take a value: their value is no filter
    let valued = [
        "--test-threads",
        "--skip",
        "--format",
        "--color",
        "--logfile",
        "-Z",
    ];
    let mut filters: Vec<&String> = Vec::new();
    let mut skips: Vec<&String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--skip" {
            skips.extend(it.next());
        } else if valued.contains(&a.as_str()) {
            it.next();
        } else if !a.starts_with('-') {
            filters.push(a);
        }
    }
    let exact = args.iter().any(|a| a == "--exact");
    let picked: Vec<&Case> = CASES
        .iter()
        .filter(|(n, _)| {
            filters.is_empty()
                || filters.iter().any(|f| {
                    if exact {
                        n == f
                    } else {
                        n.contains(f.as_str())
                    }
                })
        })
        .filter(|(n, _)| !skips.iter().any(|s| n.contains(s.as_str())))
        .collect();
    if picked.is_empty() {
        eprintln!("no case of land's tests matches {filters:?}");
        std::process::exit(101);
    }
    println!("\nrunning {} tests", picked.len());
    let next = AtomicUsize::new(0);
    let failed = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(8);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some((name, case)) = picked.get(i) else {
                    break;
                };
                let ok = std::thread::Builder::new()
                    .name(name.to_string())
                    .spawn(*case)
                    .expect("a thread starts")
                    .join()
                    .is_ok();
                println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
                if !ok {
                    failed.lock().expect("the list of failures").push(*name);
                }
            });
        }
    });
    let failed = failed.into_inner().expect("the list of failures");
    println!(
        "\ntest result: {}. {} passed; {} failed",
        if failed.is_empty() { "ok" } else { "FAILED" },
        picked.len() - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        println!("failures:\n    {}", failed.join("\n    "));
        std::process::exit(101);
    }
}
