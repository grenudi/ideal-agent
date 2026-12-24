//! The `land` binary's own surface: it says its version and its help, landing nothing. What a landing does is
//! tested where its cases are (the program's tests/land/, through `ideal-agent land`).
use std::process::Command;

/// `land ARGS` with an empty environment: whether it passed, and what it printed.
fn land(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_land"))
        .args(args)
        .env_clear()
        .output()
        .expect("land runs");
    let mut said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), said)
}

#[test]
fn it_says_the_version_the_repository_tags() {
    let (ok, said) = land(&["--version"]);
    assert!(ok, "{said}");
    assert_eq!(said, format!("land {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn its_help_names_its_inputs() {
    for flag in ["--help", "-h"] {
        let (ok, said) = land(&[flag]);
        assert!(
            ok && said.starts_with("land [OPTIONS] [REPO_DIR]\n\n"),
            "{flag}: {said}"
        );
        for input in [
            "REPO_DIR",
            "--release",
            "--version",
            "$GH_TOKEN",
            "$LAND_CACHE_DAYS",
        ] {
            assert!(said.contains(&format!("\n  {input}\n")), "{input}:\n{said}");
        }
    }
}
