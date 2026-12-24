//! What ideal-agent's Claude Code adapter must hold, from research use-claude-fully (2026-12-08): what a hook
//! says reaches the session whole, and a compaction keeps the task as well as the role. Both fail today and are
//! ignored until their backlog items land: `cargo test --test claude_adapter -- --ignored` shows where they stand.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Claude Code keeps a hook's output whole up to about 10,000 characters; above, the session gets a 2 KB
/// preview and a file path (measured 2026-12-08 in 14 days of transcripts: 9,889 B was the largest kept whole,
/// 10.6 KB the smallest cut; 258 role outputs cut). The budget leaves room below it.
const HOOK_OUTPUT_BUDGET: usize = ideal_agent::hook_output::BUDGET;

const ROLES: &[&str] = &[
    "coordinator",
    "lane-coordinator",
    "orchestrator",
    "keeper",
    "research-lead",
    "builder",
    "patrol",
    "steward",
];

fn state(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ia-adapter-{what}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// One hook run as Claude Code runs it: the event on standard input, the plugin's root and practices from this
/// checkout, its own state. Its exit and its standard output.
fn hook(command: &str, state: &PathBuf, event: &str) -> (bool, String) {
    let root = env!("CARGO_MANIFEST_DIR");
    let from = format!("{root}/data/practices.json");
    let reads_practices = ["start", "role"].contains(&command);
    let mut child = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .arg(command)
        .args(
            reads_practices
                .then_some(["--from", from.as_str()])
                .into_iter()
                .flatten(),
        )
        .env("CLAUDE_PLUGIN_ROOT", root)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env_remove("CLAUDE_ENV_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(event.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

fn first_prompt(state: &PathBuf, session: &str, prompt: &str) -> String {
    let start = format!(
        r#"{{"session_id":"{session}","source":"startup","hook_event_name":"SessionStart","cwd":"/tmp"}}"#
    );
    assert!(hook("start", state, &start).0);
    let event = serde_json::json!({
        "session_id": session, "hook_event_name": "UserPromptSubmit", "cwd": "/tmp", "prompt": prompt
    });
    let (ok, out) = hook("role", state, &event.to_string());
    assert!(ok);
    out
}

#[test]
fn every_roles_first_prompt_fits_under_the_cut() {
    let s = state("cut");
    let mut over = Vec::new();
    for role in ROLES {
        let out = first_prompt(
            &s,
            &format!("cut-{role}"),
            &format!("Role: {role}\nName: x"),
        );
        assert!(
            out.contains(&format!("## Your role: {role}")),
            "{role}: no card"
        );
        if out.len() > HOOK_OUTPUT_BUDGET {
            over.push(format!("{role} {} B", out.len()));
        }
    }
    // the largest role with a brief whose first paragraph is as long as a start keeps (1,500 B)
    let brief = s.join("brief.md");
    std::fs::write(
        &brief,
        format!(
            "# A brief\n\nRole: patrol\n\n{}\n",
            format!("{}\n", "word ".repeat(15)).repeat(20)
        ),
    )
    .unwrap();
    let out = first_prompt(
        &s,
        "cut-brief",
        &format!("Role: patrol\nName: x\nBrief: {}", brief.display()),
    );
    assert!(
        out.contains("## Your brief") && out.contains("Whole in ") && !out.contains("cut here"),
        "patrol with a brief: the brief, its pointer to its whole, nothing cut: {out}"
    );
    if out.len() > HOOK_OUTPUT_BUDGET {
        over.push(format!("patrol with a brief {} B", out.len()));
    }
    let none = first_prompt(&s, "cut-none", "no role named");
    if none.len() > HOOK_OUTPUT_BUDGET {
        over.push(format!("no role {} B", none.len()));
    }
    assert!(
        over.is_empty(),
        "over {HOOK_OUTPUT_BUDGET} B: {}",
        over.join(", ")
    );
}

/// A role subagent's hooks carry its parent's session_id, with agent_id and agent_type (Claude Code's hooks
/// reference). Seen 2026-12-23: the Top Coordinator's builder helper compacted (SessionStart:compact, agent_type
/// ideal-agent:builder) and its role was kept as the Top's, so the Top's own next compaction gave it a builder's
/// card. A role once kept is changed only by the session itself.
#[test]
fn a_subagents_role_never_changes_its_parents() {
    let s = state("subagent");
    let brief = s.join("top-brief.md");
    std::fs::write(
        &brief,
        "# The Top's brief\n\nRole: coordinator\n\nThe Top's own paragraph.\n",
    )
    .unwrap();
    first_prompt(
        &s,
        "top",
        &format!(
            "Role: coordinator\nName: c--top--owner\nBrief: {}",
            brief.display()
        ),
    );
    let sessions = s.join("ideal-agent/sessions");
    // whole-text files beside the state, seeded as a cut output would leave them
    for hook in ["start", "precompact", "role"] {
        std::fs::write(
            sessions.join(format!("top.{hook}.md")),
            "the parent's whole text",
        )
        .unwrap();
    }
    let compact = |extra: serde_json::Value| {
        let mut e = serde_json::json!({
            "session_id": "top", "hook_event_name": "SessionStart", "source": "compact", "cwd": "/tmp"
        });
        e.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let (ok, out) = hook("start", &s, &e.to_string());
        assert!(ok);
        out
    };
    // the parent's state and its whole-text files beside it (whole_file: top.start.md, top.role.md, ...)
    let parents = || {
        let mut f: Vec<(String, Vec<u8>)> = std::fs::read_dir(s.join("ideal-agent/sessions"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n == "top" || n.starts_with("top."))
            .map(|n| {
                (
                    n.clone(),
                    std::fs::read(s.join("ideal-agent/sessions").join(&n)).unwrap(),
                )
            })
            .collect();
        f.sort();
        f
    };
    let before = parents();
    assert!(
        before.iter().any(|(n, _)| n == "top"),
        "the parent's state is kept"
    );
    let pre = serde_json::json!({
        "session_id": "top", "hook_event_name": "PreCompact", "trigger": "auto", "custom_instructions": "",
        "agent_id": "a1", "agent_type": "ideal-agent:builder"
    });
    let (_, told) = hook("precompact", &s, &pre.to_string());
    assert!(
        told.contains("builder") && !told.contains("c--top--owner"),
        "the helper's summary keeps its own role, not its parent's: {told}"
    );
    let helper =
        compact(serde_json::json!({"agent_id": "a1", "agent_type": "ideal-agent:builder"}));
    assert!(
        helper.contains("## Your role: builder"),
        "the helper still reads its own card: {helper}"
    );
    // a subagent with no card (general-purpose, Explore): every practice, no role, nothing of the parent's
    let plain = compact(serde_json::json!({"agent_id": "a2", "agent_type": "general-purpose"}));
    assert!(
        !plain.contains("## Your role"),
        "a card-less helper is given no role: {plain}"
    );
    let mut pre2 = pre.clone();
    pre2["agent_id"] = "a2".into();
    pre2["agent_type"] = "general-purpose".into();
    let (_, told2) = hook("precompact", &s, &pre2.to_string());
    assert!(
        !told2.contains("general-purpose") && !told2.contains("coordinator"),
        "a card-less helper's summary keeps no role: {told2}"
    );
    // a subagent's prompt is never read as its parent's first prompt
    let prompt = serde_json::json!({
        "session_id": "top", "hook_event_name": "UserPromptSubmit", "cwd": "/tmp",
        "prompt": "Role: builder", "agent_id": "a1", "agent_type": "ideal-agent:builder"
    });
    assert!(hook("role", &s, &prompt.to_string()).0);
    assert_eq!(
        parents(),
        before,
        "a helper's precompact, start and prompt leave the parent's state, brief and whole-text files as they were"
    );
    let top = compact(serde_json::json!({}));
    assert!(
        top.contains("## Your role: coordinator"),
        "the parent keeps its role after a helper's compaction: {top}"
    );
    // a session started as a role (claude --agent) carries agent_type without agent_id: its card is kept
    let mut e = serde_json::json!({
        "session_id": "agent-run", "hook_event_name": "SessionStart", "source": "startup", "cwd": "/tmp",
        "agent_type": "ideal-agent:keeper"
    });
    assert!(hook("start", &s, &e.to_string()).0);
    e["source"] = "compact".into();
    e.as_object_mut().unwrap().remove("agent_type");
    let (_, kept) = hook("start", &s, &e.to_string());
    assert!(
        kept.contains("## Your role: keeper"),
        "a session started as a role keeps it: {kept}"
    );
    // a session given no role (`role -`) is not re-roled by a compaction whose event lacks agent_id
    first_prompt(&s, "none", "no role named");
    let e = serde_json::json!({
        "session_id": "none", "hook_event_name": "SessionStart", "source": "compact", "cwd": "/tmp",
        "agent_type": "ideal-agent:builder"
    });
    assert!(hook("start", &s, &e.to_string()).0);
    let state = std::fs::read_to_string(sessions.join("none")).unwrap();
    assert!(
        state.starts_with("role -\n"),
        "a kept 'every practice' stays: {state}"
    );
    // a session still waiting for its first prompt is not given a role by a subagent's prompt
    let fresh = serde_json::json!({
        "session_id": "fresh", "source": "startup", "hook_event_name": "SessionStart", "cwd": "/tmp"
    });
    assert!(hook("start", &s, &fresh.to_string()).0);
    let mut p = prompt.clone();
    p["session_id"] = "fresh".into();
    assert!(hook("role", &s, &p.to_string()).0);
    let state = std::fs::read_to_string(sessions.join("fresh")).unwrap();
    assert!(
        state.starts_with("role ?\n"),
        "still waiting for its own first prompt: {state}"
    );
}

/// The session's purpose, in its own words, comes back first after a compaction - before its card - and the summary
/// keeps its opening; a renewal under the same name gets it at its first prompt (decision
/// 2026-12-24-purpose-before-rules). Without one written, the start says where it goes.
#[test]
fn a_purpose_comes_back_first_after_a_compaction_and_at_a_hand_over() {
    let s = state("purpose");
    let first = first_prompt(&s, "p1", "Role: builder\nName: b--x--purpose");
    assert!(
        first.contains("purposes/b--x--purpose.md"),
        "the start does not say where the purpose goes: {first}"
    );
    let dir = s.join("ideal-agent/purposes");
    std::fs::create_dir_all(&dir).unwrap();
    let words = "For: the phone is used for the person who holds it; bring-up is not the goal.\nNo longer believe: that the same outcomes as the last run means good.";
    std::fs::write(dir.join("b--x--purpose.md"), words).unwrap();
    let compact = serde_json::json!({
        "session_id": "p1", "hook_event_name": "SessionStart", "source": "compact", "cwd": "/tmp"
    });
    let (ok, out) = hook("start", &s, &compact.to_string());
    assert!(ok);
    let purpose = out.find("the phone is used for the person who holds it");
    let card = out.find("## Your role: builder");
    assert!(
        purpose.is_some() && card.is_some() && purpose < card,
        "the purpose does not come first, before the card: {out}"
    );
    let pre = serde_json::json!({
        "session_id": "p1", "hook_event_name": "PreCompact", "trigger": "auto", "custom_instructions": ""
    });
    let (_, told) = hook("precompact", &s, &pre.to_string());
    assert!(
        told.contains("keep its opening as it is")
            && told.contains("the phone is used for the person"),
        "the summary is not told to keep the purpose's opening: {told}"
    );
    // a renewal under the same name: the predecessor's purpose is its first words
    let renewed = first_prompt(&s, "p2", "Role: builder\nName: b--x--purpose");
    assert!(
        renewed.starts_with("## Your purpose, in your own words"),
        "a hand-over does not start from the purpose: {renewed}"
    );
    // a long purpose, the largest card and a long brief: the purpose's room is kept inside the budget - nothing cut,
    // the brief's pointer to its whole still there
    std::fs::write(
        dir.join("p--x--long.md"),
        format!(
            "For: {}",
            "the phone is for the person who holds it. ".repeat(60)
        ),
    )
    .unwrap();
    let brief = s.join("long-brief.md");
    std::fs::write(
        &brief,
        format!(
            "# A brief\n\nRole: patrol\n\n{}\n",
            format!("{}\n", "word ".repeat(15)).repeat(20)
        ),
    )
    .unwrap();
    let long = first_prompt(
        &s,
        "p3",
        &format!("Role: patrol\nName: p--x--long\nBrief: {}", brief.display()),
    );
    assert!(
        long.starts_with("## Your purpose")
            && long.contains("Whole in ")
            && !long.contains("cut here"),
        "the purpose crowded out the brief or was cut: {long}"
    );
    assert!(
        long.len() <= HOOK_OUTPUT_BUDGET,
        "over the cut: {} B",
        long.len()
    );
}

/// A Role line in prose names no card (scheduled runs 2026-12-23: "Role: upstreams coordinator's daily lore watch
/// (ideal-agent), ..." kept as `role upstreams`): every practice, said, and kept as `role -` - never a role of that
/// word, which would sign the work with it.
#[test]
fn a_role_line_naming_no_card_is_every_practice() {
    let s = state("nocard");
    let out = first_prompt(
        &s,
        "lore",
        "Role: upstreams coordinator's daily lore watch (ideal-agent), for linux-phone-oco on the lab machine.",
    );
    assert!(
        out.contains("The Role line names no card ('upstreams')")
            && out.contains("## The practices (ideal-agent)"),
        "a cardless role was not said as every practice: {out}"
    );
    let kept = std::fs::read_to_string(s.join("ideal-agent/sessions/lore")).unwrap();
    assert!(
        kept.starts_with("role -\n"),
        "kept as a role of that word: {kept}"
    );
    // a typo of a role keeps the name the work is signed with
    first_prompt(&s, "typo", "Role: coordiantor\nName: c--x--typo");
    let kept = std::fs::read_to_string(s.join("ideal-agent/sessions/typo")).unwrap();
    assert!(
        kept.starts_with("role -\n") && kept.contains("name c--x--typo"),
        "the name was lost: {kept}"
    );
    // and through a compaction: its purpose found by its name, the summary told to keep the name
    let dir = s.join("ideal-agent/purposes");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("c--x--typo.md"), "For: the typo's own purpose.").unwrap();
    let compact = serde_json::json!({
        "session_id": "typo", "hook_event_name": "SessionStart", "source": "compact", "cwd": "/tmp"
    });
    let (_, out) = hook("start", &s, &compact.to_string());
    assert!(
        out.contains("the typo's own purpose"),
        "the purpose was not found by its name after a compaction: {out}"
    );
    let pre = serde_json::json!({
        "session_id": "typo", "hook_event_name": "PreCompact", "trigger": "auto", "custom_instructions": ""
    });
    let (_, told) = hook("precompact", &s, &pre.to_string());
    assert!(
        told.contains("- Name: c--x--typo"),
        "the summary is not told to keep the name: {told}"
    );
}

/// Before a session asks the author a question, a note on the way of a question - never a refusal; the Top and a
/// talk he leads (a session given no role) are left alone.
#[test]
fn a_question_to_the_author_gets_a_note_and_is_never_refused() {
    let s = state("ask");
    first_prompt(&s, "b", "Role: builder\nName: b--x--ask");
    first_prompt(&s, "top", "Role: coordinator\nName: c--top");
    first_prompt(&s, "talk", "can we talk about Racket?");
    let ask = |session: &str| {
        let e = serde_json::json!({
            "session_id": session, "hook_event_name": "PreToolUse", "tool_name": "AskUserQuestion",
            "tool_input": {"questions": []}, "cwd": "/tmp"
        });
        hook("guard", &s, &e.to_string())
    };
    let (ok, out) = ask("b");
    assert!(ok, "a question was refused");
    let v: serde_json::Value =
        serde_json::from_str(out.trim()).expect("the note is the hook's JSON");
    assert!(
        v["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .is_some_and(|n| n.contains("is it his?")),
        "no note on the way of a question: {out}"
    );
    for quiet in ["top", "talk"] {
        let (ok, out) = ask(quiet);
        assert!(
            ok && out.trim().is_empty(),
            "{quiet} was given a note: {out}"
        );
    }
}

#[test]
fn a_compaction_is_told_to_keep_the_role_and_the_task() {
    let s = state("precompact");
    first_prompt(
        &s,
        "pc",
        "Role: builder\nName: b--x--y\nBrief: /notes/b--x--y.md",
    );
    let event = serde_json::json!({
        "session_id": "pc", "hook_event_name": "PreCompact", "trigger": "auto", "custom_instructions": ""
    });
    let (ok, out) = hook("precompact", &s, &event.to_string());
    assert!(ok, "the precompact command ran");
    // a PreCompact hook's standard output becomes the summary's instructions (code.claude.com/docs/en/hooks)
    for kept in ["builder", "b--x--y", "/notes/b--x--y.md"] {
        assert!(out.contains(kept), "the summary is told to keep {kept}");
    }
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    assert!(
        hooks["hooks"]["PreCompact"].is_array(),
        "hooks.json declares PreCompact"
    );
}

/// A git repository with a commit on main as its origin/main, and a file written after it, not committed.
fn repo_with_a_change(s: &std::path::Path) -> PathBuf {
    let repo = s.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        assert!(Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap()
            .status
            .success());
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["commit", "-q", "--allow-empty", "-m", "first"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(repo.join("new.md"), "unlanded\n").unwrap();
    repo
}

#[test]
fn a_turn_ending_with_unlanded_work_is_kept_going_once() {
    let s = state("stop");
    let repo = repo_with_a_change(&s);
    let transcript = s.join("t.jsonl");
    let write = serde_json::json!({"type": "assistant", "message": {"content": [
        {"type": "tool_use", "name": "Write", "input": {"file_path": repo.join("new.md")}}
    ]}});
    std::fs::write(&transcript, format!("{write}\n")).unwrap();
    let event = |active: bool| {
        serde_json::json!({
            "session_id": "st", "hook_event_name": "Stop", "stop_hook_active": active,
            "transcript_path": transcript, "cwd": "/tmp"
        })
        .to_string()
    };
    let (ok, out) = hook("stop", &s, &event(false));
    assert!(ok);
    let said: serde_json::Value = serde_json::from_str(&out).expect("a decision block");
    assert_eq!(said["decision"], "block");
    let reason = said["reason"].as_str().unwrap();
    assert!(
        reason.contains(&repo.display().to_string()) && reason.contains("1 uncommitted"),
        "{reason}"
    );
    assert_eq!(
        hook("stop", &s, &event(false)).1,
        "",
        "the same state is named once"
    );
    assert_eq!(
        hook("stop", &s, &event(true)).1,
        "",
        "never while continuing"
    );
    // landed: forgotten; the same counts later are named again
    std::fs::remove_file(repo.join("new.md")).unwrap();
    assert_eq!(hook("stop", &s, &event(false)).1, "", "all landed");
    std::fs::write(repo.join("other.md"), "again\n").unwrap();
    assert!(
        hook("stop", &s, &event(false)).1.contains("1 uncommitted"),
        "the same counts after a landing are named again"
    );
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    assert!(
        hooks["hooks"]["Stop"].is_array(),
        "hooks.json declares Stop"
    );
}

/// `ideal-agent moment` run against a plugin root of the test's own, the event on standard input.
fn moment(root: &std::path::Path, state: &std::path::Path, event: &serde_json::Value) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ideal-agent"))
        .arg("moment")
        .env("CLAUDE_PLUGIN_ROOT", root)
        .env("XDG_RUNTIME_DIR", state)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(event.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_moment_row_added_to_the_data_reaches_its_event_without_a_code_change() {
    let s = state("moment");
    let root = s.join("plugin");
    std::fs::create_dir_all(root.join("data")).unwrap();
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/data/");
    std::fs::copy(
        format!("{base}practices.json"),
        root.join("data/practices.json"),
    )
    .unwrap();
    let mut rows = std::fs::read_to_string(format!("{base}moments.json")).unwrap();
    rows.push_str(
        &serde_json::json!({
            "id": "a-new-way", "event": "after-tool", "tools": "Bash", "command": "make release",
            "says": "A release is read back from main.", "practice": "25-evidence-before-the-word",
            "once": "session", "why": "a test"
        })
        .to_string(),
    );
    rows.push('\n');
    std::fs::write(root.join("data/moments.json"), rows).unwrap();
    let event = |command: &str| {
        serde_json::json!({
            "session_id": "m", "hook_event_name": "PostToolUse", "tool_name": "Bash",
            "tool_input": {"command": command}
        })
    };
    let out = moment(&root, &s, &event("cd /w && make release V=1"));
    let said: serde_json::Value = serde_json::from_str(&out).expect("added context");
    let context = said["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert_eq!(said["hookSpecificOutput"]["hookEventName"], "PostToolUse");
    assert!(
        context
            .contains("ideal-agent (a-new-way): A release is read back from main. (practice 25:"),
        "{context}"
    );
    assert_eq!(
        moment(&root, &s, &event("make release")),
        "",
        "once per session"
    );
    assert_eq!(moment(&root, &s, &event("make test")), "", "another act");
    let hooks: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/hooks/hooks.json")).unwrap(),
    )
    .unwrap();
    let after = hooks["hooks"]["PostToolUse"][0].clone();
    assert!(
        after["matcher"].is_null()
            && after["hooks"][0]["command"]
                .as_str()
                .unwrap()
                .ends_with(" moment"),
        "PostToolUse calls moment for every tool: {after}"
    );
}
