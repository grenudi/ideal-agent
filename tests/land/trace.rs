//! land never prints the GitHub token when traced (was lab-machine's tests/land-trace-guard.sh). A trace echoes
//! every expanded command; a session that once ran `sh -x land` put the token in its log. land is given a fake
//! token (in the token file, and again in GH_TOKEN); a traced run must stop with 2, say why, and print no token; an
//! untraced one still gets as far as the token read (it reaches "on main - nothing to land").
use crate::world::{git, World};

const TOKEN: &str = "ghp_FAKE_land_test_0123456789";

pub fn never_prints_the_token() {
    let world = World::new("refuse");
    let repo = world.at("repo");
    std::fs::create_dir_all(&repo).expect("repo");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "init"]);

    // 1. traced, the token read from the file
    let l = world.land_traced(&repo, &["-x"]).args(&["."]).go();
    assert!(
        !l.all().contains(TOKEN),
        "1: a traced run printed the token read from the file"
    );
    assert_eq!(l.rc, 2, "1: a traced run exited {}, not 2", l.rc);
    assert!(
        l.err.contains("trac"),
        "1: a traced run did not say why it stopped: {}",
        l.err
    );

    // 2. traced, the token already in the environment
    let l = world
        .land_traced(&repo, &["-x"])
        .env("GH_TOKEN", TOKEN)
        .args(&["."])
        .go();
    assert!(
        !l.all().contains(TOKEN),
        "2: a traced run printed the token given in GH_TOKEN"
    );

    // 3. tracing switched on by an option of the shell, and --help traced
    let l = world
        .land_traced(&repo, &["-o", "xtrace"])
        .args(&["."])
        .go();
    assert!(
        !l.all().contains(TOKEN),
        "3: a run with -o xtrace printed the token"
    );
    let l = world
        .land_traced(&repo, &["-x"])
        .env("GH_TOKEN", TOKEN)
        .args(&["--help"])
        .go();
    assert!(
        !l.all().contains(TOKEN),
        "3: a traced --help printed the token"
    );

    // 4. untraced, it reads the token and stops at main (exit 2, that message)
    let l = world.land_traced(&repo, &["+x"]).args(&["."]).go();
    assert!(
        l.err.contains("nothing to land"),
        "4: an untraced run did not reach the main check: {}",
        l.err
    );
}
