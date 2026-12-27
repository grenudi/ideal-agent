//! What the names of a flow mean, each question an ordinary function over its entries. A flow cut off at entry N is
//! the flow as it stood then: every question about the past is the same question of an earlier flow (`as_of`).
use crate::entry::{is_tag, list, Entry, Kind};
use std::collections::BTreeSet;

/// The name whose members' messages call the rooms they are written in. Anybody else's call only those they name, so
/// that agents answering each other do not wake each other without end.
pub const PEOPLE: &str = "#people";

/// Named in a message, it calls everybody below its rooms, not only the one who answers for them.
pub const EVERYONE: &str = "everyone";

/// The entries up to and with `n`.
pub fn as_of(entries: &[Entry], n: u64) -> &[Entry] {
    &entries[..entries.partition_point(|e| e.n <= n)]
}

/// The names `name` includes itself, in the order they came in.
pub fn direct<'a>(entries: &'a [Entry], name: &str) -> Vec<&'a str> {
    let mut held: Vec<&str> = Vec::new();
    let changes = entries.iter().filter(|e| e.kind == Kind::Includes);
    for change in changes.filter(|e| e.name.as_deref() == Some(name)) {
        held.retain(|h| !list(&change.removes).any(|r| r == *h));
        for added in list(&change.adds) {
            if !held.contains(&added) {
                held.push(added);
            }
        }
    }
    held
}

/// `name`, what means the same, and everything below them, each once, so that names including each other end.
pub fn below<'a>(entries: &'a [Entry], name: &'a str) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::from([name]);
    let mut next = vec![name];
    while let Some(n) = next.pop() {
        let found = direct(entries, n).into_iter().chain(same(entries, n));
        next.extend(found.filter(|m| seen.insert(m)));
    }
    seen
}

/// The names said to mean the same as `name`, said from either side and not taken back.
fn same<'a>(entries: &'a [Entry], name: &str) -> Vec<&'a str> {
    let mut held: Vec<&str> = Vec::new();
    for said in entries.iter().filter(|e| e.kind == Kind::Same) {
        let (one, other) = (said.name.as_deref(), said.adds.as_deref());
        let (one, other) = (one, other.or(said.removes.as_deref()));
        let twin = match (one, other) {
            (Some(one), Some(other)) if one == name => other,
            (Some(one), Some(other)) if other == name => one,
            _ => continue,
        };
        held.retain(|h| *h != twin);
        if said.adds.is_some() {
            held.push(twin);
        }
    }
    held
}

/// `name` and every name that means the same.
fn meaning<'a>(entries: &'a [Entry], name: &'a str) -> Vec<&'a str> {
    let mut all = vec![name];
    let mut at = 0;
    while let Some(one) = all.get(at).copied() {
        for twin in same(entries, one) {
            if !all.contains(&twin) {
                all.push(twin);
            }
        }
        at += 1;
    }
    all
}

/// Everybody the flow knows: whoever is in a name, answers for one, or has written.
pub fn known(entries: &[Entry]) -> BTreeSet<&str> {
    let named = entries.iter().flat_map(|e| {
        list(&e.adds)
            .chain(e.who.as_deref())
            .chain(std::iter::once(e.by.as_str()))
    });
    somebody(named).collect()
}

/// Who answers for a name, under whichever of the names that mean the same: the latest word on it.
pub fn answers<'a>(entries: &'a [Entry], name: &'a str) -> Option<&'a str> {
    let names = meaning(entries, name);
    let said = entries
        .iter()
        .rev()
        .find(|e| e.kind == Kind::Answers && e.name.as_deref().is_some_and(|n| names.contains(&n)));
    said.and_then(|e| e.who.as_deref())
}

/// Whom calling a name reaches: the one who answers for it, else those directly in it.
pub fn reached<'a>(entries: &'a [Entry], name: &'a str) -> Vec<&'a str> {
    match answers(entries, name) {
        Some(who) => vec![who],
        None => {
            let names = meaning(entries, name).into_iter();
            somebody(names.flat_map(|n| direct(entries, n))).collect()
        }
    }
}

/// Whom an entry calls, by the flow as it stood when it was written: those it names - somebody not known yet hears it
/// when they come; and, one of PEOPLE writing, those its rooms reach, unless it names somebody the flow knows: a word
/// that only looks like a name takes no call away. A change of a name calls nobody, and nobody is called by what they
/// wrote themselves.
pub fn called<'a>(entries: &'a [Entry], entry: &'a Entry) -> BTreeSet<&'a str> {
    let then = as_of(entries, entry.n);
    if entry.kind != Kind::Message {
        return BTreeSet::new();
    }
    let mut called: BTreeSet<&str> = list(&entry.to).collect();
    if called.remove(EVERYONE) {
        for tag in list(&entry.tags) {
            let under = below(then, tag);
            let answering: Vec<&str> = under.iter().filter_map(|n| answers(then, n)).collect();
            called.extend(somebody(under).chain(answering));
        }
    } else if direct(then, PEOPLE).contains(&entry.by.as_str()) {
        let names_somebody = !called.is_empty() && !known(then).is_disjoint(&called);
        if !names_somebody {
            called.extend(list(&entry.tags).flat_map(|t| reached(then, t)));
        }
    }
    called.remove(entry.by.as_str());
    called
}

/// The entries a name finds, by the names as they stand now: those tagged with it or with anything below it, and the
/// changes of these names; for somebody, what they wrote and what names them.
pub fn found<'a>(entries: &'a [Entry], name: &str) -> Vec<&'a Entry> {
    let below = below(entries, name);
    let finds = |e: &&Entry| {
        let theirs = !is_tag(name) && (e.by == name || list(&e.to).any(|t| t == name));
        let changed = e.name.as_deref().is_some_and(|n| below.contains(n));
        theirs || changed || list(&e.tags).any(|t| below.contains(t))
    };
    entries.iter().filter(finds).collect()
}

fn somebody<'a>(names: impl IntoIterator<Item = &'a str>) -> impl Iterator<Item = &'a str> {
    names.into_iter().filter(|n| !is_tag(n))
}
