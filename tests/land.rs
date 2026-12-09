//! land's tests, run against the program cargo built (decision 2026-12-09-land-and-its-check-are-one-rust-program):
//! the shell land's own tests, carried over from grenudi/lab-machine's tests/land-*.sh with their fakes and
//! expectations unchanged - so the Rust land is held to what the shell land was - and the local route's
//! (tests/land/local.sh). Each script runs scripts/land, the shim the lab machine installs, on IDEAL_AGENT_BIN.
use std::path::Path;
use std::process::Command;

fn script(name: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("sh")
        .arg(root.join("tests/land").join(format!("{name}.sh")))
        .env("IDEAL_AGENT_BIN", env!("CARGO_BIN_EXE_ideal-agent"))
        .env_remove("LAND")
        .env_remove("GH_TOKEN")
        .env_remove("LAND_RELEASE")
        .env_remove("LAND_STUCK_AFTER")
        .env_remove("LAND_REVERT_OK")
        .env_remove("LAND_REGEN")
        .output()
        .expect("sh starts");
    assert!(
        out.status.success(),
        "tests/land/{name}.sh failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn never_traced() {
    script("trace-guard");
}

#[test]
fn a_stale_tree_refused() {
    script("guard");
}

#[test]
fn land_check_in_place() {
    script("check");
}

#[test]
fn records_settle_on_a_rebase() {
    script("regen");
}

#[test]
fn the_squash_title_is_conventional() {
    script("title");
}

#[test]
fn never_stops_without_saying_why() {
    script("push");
}

#[test]
fn a_release_bots_held_runs_approved() {
    script("approve");
}

#[test]
fn a_stuck_check_re_run_once() {
    script("stuck");
}

#[test]
fn the_local_route_moves_main_to_a_checked_tree() {
    script("local");
}
