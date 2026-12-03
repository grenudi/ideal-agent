//! The composed Rust IDE's rename, asked as an agent asks it: through the language-server bridge the
//! composition declares (its `.mcp.json`, server `rust`), on a workspace holding two functions named `read`,
//! one of them called unqualified; then cargo checks what the rename left. The composition exists and passes it
//! (grenudi/rust-ide-one c0e9a08 plugin/, 5.11 s, 2026-12-03; its research rows rust-ide-agent-bridge-built and
//! rust-ide-plugin-env-checked). Ignored here because it needs that composition installed - `nix run .#install` in a
//! rust-ide-one checkout, which ideal-agent's CI has not (decision 2026-12-03-ide-rename-stays-ignored-here). Run it
//! against an installed checkout's plugin folder with `RUST_IDE=CHECKOUT/plugin cargo test --test ide_rename -- --ignored`.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

/// A workspace where a rename by text goes wrong: `plan::read` is also called as a bare `read`, and
/// `part::read` shares its name.
const FIXTURE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    ),
    (
        "src/lib.rs",
        "pub mod part;\npub mod plan;\n\npub fn both(text: &str) -> (usize, usize) {\n    use plan::read;\n    (read(text), part::read(text))\n}\n",
    ),
    ("src/plan.rs", "pub fn read(text: &str) -> usize {\n    text.len()\n}\n"),
    ("src/part.rs", "pub fn read(text: &str) -> usize {\n    text.lines().count()\n}\n"),
    (
        "tests/both.rs",
        "use fixture::plan;\n\n#[test]\nfn reads() {\n    assert_eq!(plan::read(\"ab\"), 2);\n    assert_eq!(fixture::part::read(\"a\\nb\"), 2);\n}\n",
    ),
];

fn workspace() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ide-rename-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in FIXTURE {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().expect("a fixture file has a folder"))
            .expect("fixture folder");
        std::fs::write(&file, text).expect("fixture file");
    }
    dir
}

/// The bridge an agent's session starts, as the composition declares it.
struct Bridge {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next: u64,
}

impl Bridge {
    fn start(composition: &Path, workspace: &Path) -> Bridge {
        let file = composition.join(".mcp.json");
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| {
            panic!(
                "{}: {e} - the composition declares its bridge there",
                file.display()
            )
        });
        let declared: Value = serde_json::from_str(&text).expect(".mcp.json is JSON");
        let server = &declared["mcpServers"]["rust"];
        let place = |v: &Value| {
            v.as_str()
                .expect("a declared argument is a string")
                .replace("${CLAUDE_PROJECT_DIR}", &workspace.to_string_lossy())
                .replace("${CLAUDE_PLUGIN_ROOT}", &composition.to_string_lossy())
        };
        let mut command = Command::new(place(&server["command"]));
        for arg in server["args"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
        {
            command.arg(place(arg));
        }
        for (name, value) in server["env"].as_object().into_iter().flatten() {
            command.env(name, place(value));
        }
        let mut child = command
            .current_dir(workspace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the declared bridge starts");
        let input = child.stdin.take().expect("its input");
        let output = BufReader::new(child.stdout.take().expect("its output"));
        let mut bridge = Bridge {
            child,
            input,
            output,
            next: 1,
        };
        bridge.ask(
            "initialize",
            json!({"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "ide_rename", "version": "0"}}),
        );
        writeln!(
            bridge.input,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .expect("told");
        bridge
    }

    fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        writeln!(
            self.input,
            "{}",
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
        )
        .expect("the bridge reads its input");
        let mut line = String::new();
        loop {
            line.clear();
            assert!(
                self.output
                    .read_line(&mut line)
                    .expect("the bridge answers")
                    > 0,
                "the bridge stopped"
            );
            let answer: Value = serde_json::from_str(&line).expect("an answer is JSON");
            if answer["id"] == id {
                return answer;
            }
        }
    }

    /// Renames the symbol at LINE and COLUMN (1-based), asking again while the language server is still
    /// indexing - the bridge gives no sign of readiness (grenudi/rust-ide-one item rust-ide-bridge-gaps).
    fn rename(&mut self, file: &Path, line: u32, column: u32, to: &str) -> String {
        let began = Instant::now();
        loop {
            let answer = self.ask(
                "tools/call",
                json!({"name": "rename_symbol", "arguments": {"filePath": file, "line": line, "column": column, "newName": to}}),
            );
            let said = answer["result"]["content"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let indexing =
                said.contains("No references found") || said.contains("content modified");
            if !indexing || began.elapsed() > Duration::from_secs(300) {
                return said;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
#[ignore = "needs the composed IDE installed (nix run .#install in a grenudi/rust-ide-one checkout, its plugin/ folder named by RUST_IDE), which this CI has not"]
fn a_rename_through_the_ide_renames_one_symbol_and_cargo_checks_it() {
    let composition = PathBuf::from(std::env::var("RUST_IDE").expect(
        "RUST_IDE names an installed grenudi/rust-ide-one checkout's plugin/ folder (nix run .#install there)",
    ));
    let ws = workspace();
    let said = Bridge::start(&composition, &ws).rename(&ws.join("src/plan.rs"), 1, 8, "read_plan");
    assert!(
        said.starts_with("Successfully renamed"),
        "the rename was refused: {said}"
    );

    let read = |path: &str| std::fs::read_to_string(ws.join(path)).expect("a fixture file");
    assert!(
        read("src/plan.rs").contains("pub fn read_plan("),
        "the definition is renamed"
    );
    let lib = read("src/lib.rs");
    assert!(
        lib.contains("use plan::read_plan;") && lib.contains("(read_plan(text), part::read(text))"),
        "{lib}"
    );
    assert!(
        read("src/part.rs").contains("pub fn read("),
        "the other read is left as it was"
    );
    assert!(
        read("tests/both.rs").contains("plan::read_plan(\"ab\")"),
        "the test's call is renamed"
    );

    let checked = Command::new("cargo")
        .args(["check", "--quiet", "--all-targets"])
        .current_dir(&ws)
        .env("CARGO_TARGET_DIR", ws.join("target"))
        .status()
        .expect("cargo runs");
    assert!(
        checked.success(),
        "cargo check refuses what the rename left"
    );
    let _ = std::fs::remove_dir_all(&ws);
}
