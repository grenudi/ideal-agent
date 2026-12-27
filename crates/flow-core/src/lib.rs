//! The core of the flow: it takes in a message or a change of a name, and gives back what follows - its number, and
//! whom it concerns. Where the flow is kept, how a message comes in and how somebody is told are for others: it reads
//! no file and no clock, and knows of no program, person or place.
mod entry;
mod names;

pub use entry::{is_name, is_tag, list, Entry, Kind};
pub use names::{answers, as_of, below, called, direct, found, known, reached, EVERYONE, PEOPLE};

use std::fmt;

/// What is brought to the flow, before it has a number.
#[derive(Clone, Debug, Default)]
pub struct Message {
    pub by: String,
    /// Whether something vouches that `by` wrote it.
    pub proved: bool,
    pub to: Vec<String>,
    pub tags: Vec<String>,
    pub reply_to: Option<u64>,
    pub text: String,
}

/// A change of what a name means.
#[derive(Clone, Debug)]
pub enum Change {
    Includes {
        adds: Vec<String>,
        removes: Vec<String>,
    },
    /// Who answers for the name from now on, or nobody.
    Answers(Option<String>),
    /// Another name that means the same.
    Same(String),
    /// It does not mean the same any more.
    NotSame(String),
}

/// Why the flow does not take something in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a name, or not of the kind needed here.
    NoName(String),
    /// A message that names nobody and no tag: it could never be found.
    NamesNothing,
    Empty,
    NoSuchEntry(u64),
    /// Entries that are not numbered 1, 2, 3: the second number stands where the first belongs.
    OutOfOrder(u64, u64),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Refused::NoName(name) => write!(
                f,
                "'{name}' is no name for this: # and words joined by _ is a tag or room, words joined by - is somebody"
            ),
            Refused::NamesNothing => {
                write!(
                    f,
                    "a message names at least one tag, room or person, so that it can be found"
                )
            }
            Refused::Empty => write!(f, "there is nothing in it"),
            Refused::NoSuchEntry(n) => write!(f, "there is no entry {n}"),
            Refused::OutOfOrder(want, got) => {
                write!(f, "entry {got} stands where {want} belongs")
            }
        }
    }
}

impl std::error::Error for Refused {}

/// The flow: its entries, in their order.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    entries: Vec<Entry>,
}

impl Flow {
    /// A flow of entries kept somewhere: numbered 1, 2, 3, or it is not taken.
    pub fn of(entries: Vec<Entry>) -> Result<Flow, Refused> {
        for (want, entry) in (1..).zip(&entries) {
            if entry.n != want {
                return Err(Refused::OutOfOrder(want, entry.n));
            }
        }
        Ok(Flow { entries })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Takes in a message at the moment `at`: the entry it became. Whom it calls is `called`.
    pub fn say(&mut self, message: Message, at: String) -> Result<&Entry, Refused> {
        let Message {
            by,
            proved,
            to,
            tags,
            reply_to,
            text,
        } = message;
        for name in std::iter::once(&by).chain(&to) {
            somebody(name)?;
        }
        tags.iter().try_for_each(|t| tag(t))?;
        if text.trim().is_empty() {
            return Err(Refused::Empty);
        }
        if to.is_empty() && tags.is_empty() {
            return Err(Refused::NamesNothing);
        }
        if let Some(n) = reply_to.filter(|n| !(1..=self.entries.len() as u64).contains(n)) {
            return Err(Refused::NoSuchEntry(n));
        }
        Ok(self.push(Entry {
            unproved: (!proved).then(|| "yes".into()),
            to: joined(&to),
            tags: joined(&tags),
            reply_to,
            ..blank(Kind::Message, by, text, at)
        }))
    }

    /// Takes in a change of what `name` means, by `by`, for the reason `why`.
    pub fn change(
        &mut self,
        name: String,
        change: Change,
        by: String,
        why: String,
        at: String,
    ) -> Result<&Entry, Refused> {
        tag(&name)?;
        somebody(&by)?;
        let entry = match change {
            Change::Includes { adds, removes } => {
                if adds.is_empty() && removes.is_empty() {
                    return Err(Refused::Empty);
                }
                // PEOPLE are named one by one: who counts as a person is never changed by another name
                if let Some(bad) = adds
                    .iter()
                    .chain(&removes)
                    .find(|n| !is_name(n) || (name == PEOPLE && is_tag(n)))
                {
                    return Err(Refused::NoName(bad.clone()));
                }
                Entry {
                    adds: joined(&adds),
                    removes: joined(&removes),
                    ..blank(Kind::Includes, by, why, at)
                }
            }
            Change::Answers(who) => {
                who.iter().try_for_each(|w| somebody(w))?;
                Entry {
                    who,
                    ..blank(Kind::Answers, by, why, at)
                }
            }
            Change::Same(ref other) | Change::NotSame(ref other) => {
                tag(other)?;
                if name == PEOPLE || other == PEOPLE || *other == name {
                    return Err(Refused::NoName(other.clone()));
                }
                let other = Some(other.clone());
                let (adds, removes) = match change {
                    Change::Same(_) => (other, None),
                    _ => (None, other),
                };
                Entry {
                    adds,
                    removes,
                    ..blank(Kind::Same, by, why, at)
                }
            }
        };
        Ok(self.push(Entry {
            name: Some(name),
            ..entry
        }))
    }

    /// Takes the text of entry `n` out, and the names read from it: a secret that slipped in. Its number stays, and
    /// who wrote it. It is the one change of what was written, and whoever keeps the flow must keep no older copy of it.
    pub fn redact(&mut self, n: u64, by: String) -> Result<(), Refused> {
        somebody(&by)?;
        let entry = self
            .entries
            .iter_mut()
            .find(|e| e.n == n)
            .ok_or(Refused::NoSuchEntry(n))?;
        entry.text = String::new();
        (entry.to, entry.tags) = (None, None);
        entry.redacted = Some(by);
        Ok(())
    }

    fn push(&mut self, entry: Entry) -> &Entry {
        let n = self.entries.len() as u64 + 1;
        self.entries.push(Entry { n, ..entry });
        &self.entries[self.entries.len() - 1]
    }
}

fn somebody(name: &str) -> Result<(), Refused> {
    if is_name(name) && !is_tag(name) {
        Ok(())
    } else {
        Err(Refused::NoName(name.into()))
    }
}

fn tag(name: &str) -> Result<(), Refused> {
    if is_name(name) && is_tag(name) {
        Ok(())
    } else {
        Err(Refused::NoName(name.into()))
    }
}

/// A list field of these names; none, null.
fn joined(names: &[String]) -> Option<String> {
    (!names.is_empty()).then(|| names.join(","))
}

fn blank(kind: Kind, by: String, text: String, at: String) -> Entry {
    Entry {
        n: 0,
        at,
        by,
        unproved: None,
        kind,
        to: None,
        tags: None,
        reply_to: None,
        name: None,
        adds: None,
        removes: None,
        who: None,
        text,
        redacted: None,
    }
}

#[cfg(test)]
mod tests;
