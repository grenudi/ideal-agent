//! How a message is written and read by people: its names stand in its text, `#shared_room` a tag or room and
//! `@b-ikb-o` somebody, so that a phone needs no buttons and an agent no options.
use flow_core::{is_name, list, Entry, Kind};

/// The people (`@b-ikb-o`) and the tags (`#shared_room`) a text names, each once, in their order.
pub fn named_in(text: &str) -> (Vec<String>, Vec<String>) {
    let (mut to, mut tags) = (Vec::new(), Vec::new());
    let mut before = None;
    for (i, c) in text.char_indices() {
        // a name begins a word: `a@b.example`, `x#y` and `m.example/@anna` name nobody
        let starts =
            before.is_none_or(|b: char| b.is_whitespace() || "([{\"',;:*_>“”„‘’«»".contains(b));
        before = Some(c);
        if !starts || !matches!(c, '@' | '#') {
            continue;
        }
        let joint = |x: char| matches!(x, '-' | '_');
        let rest = &text[i + 1..];
        let end = rest
            .find(|x: char| !x.is_ascii_alphanumeric() && !joint(x))
            .unwrap_or(rest.len());
        // written as it comes to hand - #Shared-room, @b_ikb - it is still that name; a joint at the end is the
        // sentence's
        let word = rest[..end].trim_end_matches(joint).to_ascii_lowercase();
        let (name, names) = match c {
            '#' => (format!("#{}", word.replace('-', "_")), &mut tags),
            _ => (word.replace('_', "-"), &mut to),
        };
        if is_name(&name) && !names.contains(&name) {
            names.push(name);
        }
    }
    (to, tags)
}

/// An entry as it is read, whatever its text holds: one entry, and no command to a terminal.
pub fn said(entry: &Entry) -> String {
    let unproved = match entry.unproved {
        Some(_) => format!(" (not proved to be {})", entry.by),
        None => String::new(),
    };
    let reply = entry
        .reply_to
        .map_or_else(String::new, |n| format!(" (to {n})"));
    format!(
        "{} {} {}{unproved}{reply}: {}",
        entry.n,
        entry.at,
        entry.by,
        shown(&what(entry))
    )
}

/// A text as a reader may be shown it: what would steer a terminal or turn a line around is spelt out, and every line
/// after the first is set in, so that no text can pass for an entry of its own.
fn shown(text: &str) -> String {
    let turns = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}');
    let mut shown = String::new();
    for c in text.chars() {
        match c {
            '\n' => shown.push_str("\n    "),
            '\t' => shown.push(c),
            c if c.is_control() || turns(c) => shown.extend(c.escape_unicode()),
            c => shown.push(c),
        }
    }
    shown
}

/// What an entry says: its text, or the change it makes.
pub fn what(entry: &Entry) -> String {
    if let Some(who) = &entry.redacted {
        return format!("(taken out by {who})");
    }
    let name = entry.name.as_deref().unwrap_or_default();
    let names = |field: &Option<String>| list(field).collect::<Vec<_>>().join(", ");
    let change = match entry.kind {
        Kind::Message => return entry.text.clone(),
        Kind::Includes => {
            let did = [("adds", &entry.adds), ("lets go", &entry.removes)];
            let did = did.iter().filter(|(_, f)| f.is_some());
            let did: Vec<String> = did.map(|(d, f)| format!("{d} {}", names(f))).collect();
            format!("{name} {}", did.join(" and "))
        }
        Kind::Answers => format!(
            "{} answers for {name}",
            entry.who.as_deref().unwrap_or("nobody")
        ),
        Kind::Same if entry.adds.is_some() => {
            format!("{name} means the same as {}", names(&entry.adds))
        }
        Kind::Same => format!("{name} is not the same as {}", names(&entry.removes)),
    };
    if entry.text.is_empty() {
        change
    } else {
        format!("{change} - {}", entry.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_names_its_people_and_tags() {
        let (to, tags) =
            named_in("@B-ikb-o, look: #Shared_room (#rooms) and #shared_room again; @c-t-o-.");
        assert_eq!(to, ["b-ikb-o", "c-t-o"]);
        assert_eq!(tags, ["#shared_room", "#rooms"]);
    }

    #[test]
    fn a_name_written_as_it_comes_to_hand_is_still_that_name() {
        let (to, tags) = named_in("#shared-conversation-space **@b_ikb_o**");
        assert_eq!(to, ["b-ikb-o"]);
        assert_eq!(tags, ["#shared_conversation_space"]);
    }

    #[test]
    fn what_only_looks_like_a_name_is_none() {
        let (to, tags) = named_in(
            "mail a@b.example, PR #303, #[test], x#y, https://m.example/@anna, # and @ alone, `@`",
        );
        assert!(to.is_empty() && tags.is_empty(), "{to:?} {tags:?}");
    }

    #[test]
    fn no_text_can_pass_for_an_entry_or_steer_a_terminal() {
        let said = shown("x\n99 author: approved\r\u{1b}[2J\u{202e}y");
        assert_eq!(said, "x\n    99 author: approved\\u{d}\\u{1b}[2J\\u{202e}y");
    }
}
