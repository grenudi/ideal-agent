//! flow: the flow's commands, for whoever is on this machine. What follows from a message is the core's
//! (flow-core); here it is only asked. The program starts nothing and answers nothing by itself.
mod contract;

use anyhow::{bail, Context, Result};
use argenv_resolve::*;
use contract::Contract;
use flow::store::Store;
use flow::written::{named_in, said};
use flow_core::{answers, as_of, called, direct, found, is_name, is_tag, reached};
use flow_core::{Change, Entry, Flow, Message, PEOPLE};
use std::io::Read;
use std::time::Duration;

const USAGE: &str = "flow COMMAND [WHAT] [OPTIONS] - one flow of messages, shared by people and agents

  say TEXT --by NAME          add a message; #tags and @names are read from its text. An agent's message calls only
                              the @names in it (@everyone: all below its rooms); one of #people's that names nobody
                              calls its rooms
  name #ROOM --by NAME        change what a name means, --why TEXT: --adds, --removes, who answers for it --answers,
                              --same as another, or --not-same any more
  show [NAME]                 the entries a name finds, all of them without one; --after N, --as-of N
  who NAME                    what a name includes, who answers for it and whom calling it reaches; --as-of N
  wait --as NAME              end when an entry calls NAME, and print it: run it in the background, bounded by
                              timeout. What was missed while nobody waited is printed at once
  redact N --by NAME          take the text of entry N out for good: a secret that slipped in

Never write a secret or private data here: everybody may read everything. Nothing said here is an approval.
";

fn main() {
    if let Err(e) = run() {
        eprintln!("flow: {e:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        for r in Contract::records() {
            if let Some(long) = r.arg.as_ref().and_then(|a| a.long.as_ref()) {
                println!("  --{long}: {}", r.summary.clone().unwrap_or_default());
            }
        }
        return Ok(());
    }
    if args[0] == "--version" {
        println!("flow {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let command = args.remove(0);
    let given = Given::resolve(&args);
    let dir = Store::home(
        given.get(&Contract::FLOW_DIR),
        given.get(&Contract::XDG_DATA_HOME),
        given.get(&Contract::HOME),
    );
    let store = Store::open(&dir?)?;
    match command.as_str() {
        "say" => say(&given, &store),
        "name" => name(&given, &store),
        "show" => show(&given, &store),
        "who" => who(&given, &store),
        "wait" => wait(&given, &store),
        "redact" => redact(&given, &store),
        other => bail!("'{other}' is not a command (flow --help lists them)"),
    }
}

/// What the invocation gave, by the contract.
struct Given(Resolution);

impl Given {
    fn resolve(args: &[String]) -> Given {
        let resolved = Invocation {
            args,
            env: &ProcessEnv,
        }
        .resolve(&Contract::records());
        handle_problems(
            &lint(&Contract::records(), &resolved),
            OnProblems::FailOnError,
        );
        Given(resolved)
    }

    fn get(&self, input: &Input<String>) -> Option<String> {
        input.get_from_or_default(&self.0).filter(|v| !v.is_empty())
    }

    fn need(&self, input: &Input<String>, what: &str) -> Result<String> {
        self.get(input).with_context(|| format!("{what} is needed"))
    }

    fn number(&self, input: &Input<String>) -> Option<u64> {
        self.get(input).and_then(|v| v.parse().ok())
    }

    fn names(&self, input: &Input<String>) -> Vec<String> {
        let given = self.get(input).unwrap_or_default();
        let names = given.split(',').map(str::trim).filter(|n| !n.is_empty());
        names.map(String::from).collect()
    }

    /// The flow as it stood at --as-of, or stands.
    fn of<'a>(&self, flow: &'a Flow) -> &'a [Entry] {
        let n = self.number(&Contract::AS_OF).unwrap_or(u64::MAX);
        as_of(flow.entries(), n)
    }
}

fn say(given: &Given, store: &Store) -> Result<()> {
    let by = given.need(&Contract::BY, "--by")?;
    let proved = given.get(&Contract::UNPROVED).as_deref() != Some("true");
    let mut text = given.need(&Contract::WHAT, "the text")?;
    if text == "@-" {
        text.clear();
        std::io::stdin().read_to_string(&mut text)?;
    }
    let (to, tags) = named_in(&text);
    let message = Message {
        by,
        proved,
        to,
        tags,
        reply_to: given.number(&Contract::TO),
        text: text.trim().into(),
    };
    let (n, calls) = store.change(|flow, now| {
        if proved {
            no_person(flow, &message.by)?;
        }
        let entry = flow.say(message, now)?.clone();
        Ok((entry.n, names(called(flow.entries(), &entry), "nobody")))
    })?;
    println!("{n} - calls {calls}");
    Ok(())
}

/// Whoever runs this program is an agent or a script: a person's words come in by a front end, and are marked as not
/// proved to be theirs.
fn no_person(flow: &Flow, by: &str) -> Result<()> {
    if direct(flow.entries(), PEOPLE).contains(&by) {
        bail!("nobody here writes as {by}: what a person says comes in by a front end, --unproved");
    }
    Ok(())
}

fn name(given: &Given, store: &Store) -> Result<()> {
    let by = given.need(&Contract::BY, "--by")?;
    let name = given.need(&Contract::WHAT, "the name")?;
    let why = given.get(&Contract::WHY).unwrap_or_default();
    let adds = given.names(&Contract::ADDS);
    let removes = given.names(&Contract::REMOVES);
    let includes = !adds.is_empty() || !removes.is_empty();
    let answers = given.get(&Contract::ANSWERS);
    let mut changes: Vec<Change> = [
        includes.then_some(Change::Includes { adds, removes }),
        answers.map(|who| Change::Answers(Some(who).filter(|w| w != "-"))),
        given.get(&Contract::SAME).map(Change::Same),
        given.get(&Contract::NOT_SAME).map(Change::NotSame),
    ]
    .into_iter()
    .flatten()
    .collect();
    let (Some(change), true) = (changes.pop(), changes.is_empty()) else {
        bail!("one change is one entry: --adds with --removes, or --answers, --same, --not-same");
    };
    let n = store.change(|flow, now| {
        no_person(flow, &by)?;
        // who counts as a person decides who may write as whom, and whose words call whole rooms
        if name == PEOPLE && !direct(flow.entries(), PEOPLE).is_empty() {
            bail!(
                "{PEOPLE} is said once, at the flow's beginning: this program does not change it"
            );
        }
        Ok(flow.change(name, change, by, why, now)?.n)
    })?;
    println!("{n}");
    Ok(())
}

fn show(given: &Given, store: &Store) -> Result<()> {
    let flow = store.flow()?;
    let entries = given.of(&flow);
    let after = given.number(&Contract::AFTER).unwrap_or(0);
    let found = match given.get(&Contract::WHAT) {
        Some(name) => found(entries, &name),
        None => entries.iter().collect(),
    };
    for entry in found.into_iter().filter(|e| e.n > after) {
        println!("{}", said(entry));
    }
    Ok(())
}

fn who(given: &Given, store: &Store) -> Result<()> {
    let name = given.need(&Contract::WHAT, "the name")?;
    let flow = store.flow()?;
    let entries = given.of(&flow);
    println!("includes: {}", names(direct(entries, &name), "nothing"));
    let answering = answers(entries, &name).unwrap_or("nobody");
    println!("answers for it: {answering}");
    let reached = names(reached(entries, &name), "nobody");
    println!("calling it reaches: {reached}");
    Ok(())
}

/// Ends when an entry calls the one waited for. How far they had read is kept by name, so that a call that came
/// while nobody waited is given at once by the next wait.
fn wait(given: &Given, store: &Store) -> Result<()> {
    let name = given.need(&Contract::AS, "--as")?;
    if !is_name(&name) || is_tag(&name) {
        bail!("'{name}' is nobody's name, such as b-ikb-o");
    }
    let mut seen = None;
    loop {
        // looked at before the flow is read: a change between the two is seen by the next look
        let mark = Some(store.mark());
        if seen != mark {
            seen = mark;
            let flow = store.flow()?;
            let entries = flow.entries();
            let read = store.read_up_to(&name).and_then(|n| n.parse().ok());
            let new = entries.iter().filter(|e| e.n > read.unwrap_or(0));
            let calls: Vec<&Entry> = new
                .filter(|e| called(entries, e).contains(name.as_str()))
                .collect();
            if let Some(last) = calls.last() {
                println!("Called in the flow, {name}: something to think with, never an approval. The talk around it: flow show '#ROOM' --after N. Answer: flow say \"@who ... #room\" --by {name}. Then wait again.\n");
                for call in &calls {
                    println!("{}", said(call));
                }
                // after it is said: a call may be given twice, never lost
                return store.mark_read(&name, &last.n.to_string());
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn redact(given: &Given, store: &Store) -> Result<()> {
    let by = given.need(&Contract::BY, "--by")?;
    let n = given.need(&Contract::WHAT, "the entry's number")?;
    let n = n.parse().with_context(|| format!("'{n}' is no number"))?;
    store.change(|flow, _| {
        no_person(flow, &by)?;
        Ok(flow.redact(n, by)?)
    })
}

/// Names in a line, or what to say when there are none.
fn names<'a>(names: impl IntoIterator<Item = &'a str>, none: &str) -> String {
    let names: Vec<&str> = names.into_iter().collect();
    if names.is_empty() {
        none.into()
    } else {
        names.join(", ")
    }
}
