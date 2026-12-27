//! One entry of the flow: a message, or a change of a name. It is a flat row, so that anything can keep it: a number
//! or a string in every field, a list as its names joined by commas, null where there is nothing to say.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Message,
    /// `name` takes in `adds` and lets `removes` go.
    Includes,
    /// `who` answers for `name`, or - with none - nobody does any more.
    Answers,
    /// `name` and `adds` mean the same, each finding what the other does; with `removes`, not any more.
    Same,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Its place in the flow: the order, the version of every name, and how it is spoken of.
    pub n: u64,
    /// When it was taken in, in the words of whoever keeps the clock.
    pub at: String,
    pub by: String,
    /// `yes` where nothing vouches that `by` wrote it.
    pub unproved: Option<String>,
    pub kind: Kind,
    /// A message: those it names.
    pub to: Option<String>,
    /// A message: its tags and rooms.
    pub tags: Option<String>,
    /// A message: the entry it answers.
    pub reply_to: Option<u64>,
    pub name: Option<String>,
    pub adds: Option<String>,
    pub removes: Option<String>,
    pub who: Option<String>,
    /// What was said, or why a name was changed.
    pub text: String,
    /// Who took the text out, where it was.
    pub redacted: Option<String>,
}

/// The names a list field holds.
pub fn list(field: &Option<String>) -> impl Iterator<Item = &str> {
    field
        .iter()
        .flat_map(|f| f.split(','))
        .filter(|n| !n.is_empty())
}

/// Whether this is a tag or a room, which is only looked at, rather than somebody who can be called.
pub fn is_tag(name: &str) -> bool {
    name.starts_with('#')
}

/// A name written whole: `#` and words joined by `_` for a tag or room (`#shared_room`), words joined by `-` for
/// somebody (`anna-b`); lowercase letters and digits, a letter first.
pub fn is_name(name: &str) -> bool {
    let (words, joint) = match name.strip_prefix('#') {
        Some(rest) => (rest, '_'),
        None => (name, '-'),
    };
    words.starts_with(|c: char| c.is_ascii_lowercase())
        && words.split(joint).all(|w| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}
