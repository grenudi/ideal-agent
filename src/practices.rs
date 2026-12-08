//! The practices - how an agent works in the open commons - read from this repository's database
//! (data/practices.json): live from its main, so that an improvement made once reaches every agent; else
//! the copy the plugin was installed with; else the copy built into this program.

use std::path::Path;
use std::process::Command;

pub const LIVE: &str =
    "https://raw.githubusercontent.com/grenudi/ideal-agent/main/data/practices.json";
pub const BUILT_IN: &str = include_str!("../data/practices.json");
const HOME: &str = "https://github.com/grenudi/ideal-agent (data/practices.json)";

/// The practices' text and where it came from: the file given; else live; else the plugin's copy; else
/// the built-in one.
pub fn read(from: Option<&Path>, plugin_root: Option<&Path>) -> (String, String) {
    if let Some(f) = from {
        if let Ok(t) = std::fs::read_to_string(f) {
            return (t, format!("from {}", f.display()));
        }
    }
    if let Some(t) = live() {
        return (t, "live from ideal-agent's main".into());
    }
    if let Some(t) =
        plugin_root.and_then(|r| std::fs::read_to_string(r.join("data/practices.json")).ok())
    {
        return (
            t,
            "the copy the plugin was installed with - its main could not be reached".into(),
        );
    }
    (
        BUILT_IN.to_string(),
        "the built-in copy - nothing newer could be reached".into(),
    )
}

/// The practices as the plugin was installed with them, else built in - never the network: for a hook that
/// answers a tool call at once.
pub fn installed(plugin_root: Option<&Path>) -> String {
    plugin_root
        .and_then(|r| std::fs::read_to_string(r.join("data/practices.json")).ok())
        .unwrap_or_else(|| BUILT_IN.to_string())
}

/// curl, where it is, with a short timeout: a session must not wait on the network to start.
fn live() -> Option<String> {
    let out = Command::new("curl")
        .args(["-fsSL", "--max-time", "8", LIVE])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    (out.status.success() && text.contains("\"practice\"")).then_some(text)
}

/// The practices in the order of their ids, each with the number its id begins with (01-record-in-tad is
/// 1), so that a practice is called by the same number wherever it stands in the file.
fn in_order(text: &str) -> Vec<(String, serde_json::Value)> {
    let mut all: Vec<(String, serde_json::Value)> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|v| v["practice"].is_string() && !v["retired"].is_string())
        .map(|v| (v["id"].as_str().unwrap_or("").to_string(), v))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all.into_iter()
        .enumerate()
        .map(|(i, (id, v))| {
            let n = id
                .split('-')
                .next()
                .and_then(|d| d.parse::<u32>().ok())
                .map_or((i + 1).to_string(), |n| n.to_string());
            (n, v)
        })
        .collect()
}

/// A practice's first sentence: its words up to the first full stop that ends a sentence.
pub fn first_sentence(practice: &str) -> &str {
    match practice.find(". ") {
        Some(i) => &practice[..=i],
        None => practice,
    }
}

crate::realises!(crate::ideas::P_45_KEEP_THE_START_LIGHT, "4e8c6c595e8493ae");
/// The practices as a session start reads them: numbered, each its first sentence alone - the rest of its
/// words, its reason and whom it is for are one command away (`ideal-agent practices`), so the start stays
/// light (practice 45-keep-the-start-light; the author chose first sentences on 2026-11-17).
pub fn render_short(text: &str, source: &str, only: Option<&[String]>) -> String {
    render_within(text, source, only, usize::MAX)
}

/// The practices when there is no room even for their numbers.
const BARE: &str =
    "Your practices: read them now, each whole - the plugin's `scripts/ideal-agent practices`.\n";
/// The least room the practices take: their bare pointer.
pub const LEAST: usize = BARE.len();

/// The practices as `render_short` gives them, within `room` bytes: when the first sentences do not fit, each is
/// cut at a word to the same length, so that every practice is still named at the start and the whole is one
/// command away (backlog item hook-output-under-cut).
pub fn render_within(text: &str, source: &str, only: Option<&[String]>, room: usize) -> String {
    let chosen: Vec<(String, String)> = in_order(text)
        .into_iter()
        .filter(|(_, v)| {
            let id = v["id"].as_str().unwrap_or("");
            only.is_none_or(|keep| keep.iter().any(|k| id.starts_with(k.as_str())))
        })
        .map(|(n, v)| {
            let first = first_sentence(v["practice"].as_str().unwrap_or("")).to_string();
            (n, first)
        })
        .collect();
    let longest = chosen.iter().map(|(_, s)| s.len()).max().unwrap_or(0);
    let mut out = listed(&chosen, source, longest);
    // the longest kept shrinks until the list fits; never below its first few words
    let mut most = longest;
    while out.len() > room && most > 24 {
        most = most * 9 / 10;
        out = listed(&chosen, source, most);
    }
    if out.len() > room {
        // no room for words: the numbers, and where each is whole
        let numbers: Vec<&str> = chosen.iter().map(|(n, _)| n.as_str()).collect();
        out = format!(
            "Practices {} ({source}): no room to say them here under the app's cut - read them now, each whole: the plugin's `scripts/ideal-agent practices`.\n",
            numbers.join(", ")
        );
    }
    if out.len() > room {
        out = BARE.to_string();
    }
    out
}

/// The listed practices, each its first sentence cut at a word to at most `most` bytes.
fn listed(chosen: &[(String, String)], source: &str, most: usize) -> String {
    let mut out = format!("How to work in the open-commons ecosystem ({source})\n\n");
    let mut cut = false;
    for (n, sentence) in chosen {
        let s = shortened(sentence, most);
        cut |= s.len() < sentence.len();
        out.push_str(&format!("{n}. {s}\n"));
    }
    out.push_str(if cut {
        "\nShortened to fit the hook's output under the app's cut (... marks a cut): each practice whole, with why it holds and for whom - the plugin's `scripts/ideal-agent practices`.\n"
    } else {
        "\nEach practice whole, with why it holds and for whom: the plugin's `scripts/ideal-agent practices`.\n"
    });
    out
}

/// A sentence whole when it is at most `most` bytes; else its words that fit, and `...`.
fn shortened(sentence: &str, most: usize) -> String {
    if sentence.len() <= most {
        return sentence.to_string();
    }
    let mut end = most.saturating_sub(4).min(sentence.len());
    while !sentence.is_char_boundary(end) {
        end -= 1;
    }
    // back to the last whole word, unless the cut already falls between words
    let ends_a_word = sentence[end..].starts_with(char::is_whitespace);
    let head = &sentence[..end];
    let head = if ends_a_word {
        head
    } else {
        head.rsplit_once(char::is_whitespace)
            .map_or(head, |(h, _)| h)
    };
    format!("{} ...", head.trim_end_matches([',', ';', ':', ' ', '\n']))
}

/// The practices, numbered, each whole with why and for whom; lines that are not practices are skipped.
pub fn render(text: &str, source: &str) -> String {
    let mut out = format!("How to work in the open-commons ecosystem ({source})\n\n");
    for (n, v) in in_order(text) {
        out.push_str(&format!(
            "{n}. {}\n   why: {}\n   for: {}\n\n",
            v["practice"].as_str().unwrap_or(""),
            v["why"].as_str().unwrap_or(""),
            v["for"].as_str().unwrap_or("")
        ));
    }
    out.push_str(&format!(
        "Keep your memory and preferences in line with these. When you find a better way, carry it back:\n{HOME}\n"
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortened_sentence_ends_at_a_whole_word() {
        assert_eq!(shortened("one two three", 20), "one two three");
        assert_eq!(shortened("one two three four", 12), "one two ...");
        assert_eq!(shortened("one two\nthree four", 11), "one two ...");
        assert_eq!(shortened("éé éé éé", 9), "éé ...");
    }

    #[test]
    fn without_room_for_words_the_numbers_then_the_bare_pointer() {
        let t = "{\"id\":\"01-a\",\"practice\":\"One two three four five six seven eight nine ten eleven twelve thirteen.\",\"why\":\"w\",\"for\":\"f\"}\n\
                 {\"id\":\"02-b\",\"practice\":\"One two three four five six seven eight nine ten eleven twelve thirteen.\",\"why\":\"w\",\"for\":\"f\"}\n";
        let numbers = render_within(t, "s", None, 200);
        assert!(
            numbers.starts_with("Practices 1, 2 (s)") && numbers.len() <= 200,
            "{numbers}"
        );
        assert_eq!(render_within(t, "s", None, 50), BARE);
    }

    #[test]
    fn practices_within_a_room_are_all_named_and_fit() {
        let line = |id: &str| {
            format!(
                "{{\"id\":\"{id}\",\"practice\":\"{}. More.\",\"why\":\"w\",\"for\":\"f\"}}\n",
                "word ".repeat(40).trim()
            )
        };
        let t = format!("{}{}{}", line("01-a"), line("02-b"), line("03-c"));
        let out = render_within(&t, "test", None, 600);
        assert!(out.len() <= 600, "{} B", out.len());
        for n in ["1. ", "2. ", "3. "] {
            assert!(out.contains(n), "{n} in\n{out}");
        }
        assert!(out.contains("Shortened"));
        assert!(!render_short(&t, "test", None).contains("Shortened"));
    }

    #[test]
    fn practices_are_numbered_with_their_reasons() {
        let t = "{\"id\":\"a\",\"practice\":\"Record it.\",\"why\":\"Memory fails.\",\"for\":\"agents\"}\nnot json\n{\"id\":\"b\",\"practice\":\"Land it.\",\"why\":\"Checks.\",\"for\":\"people\"}\n";
        let r = render(t, "test");
        assert!(r.starts_with("How to work in the open-commons ecosystem (test)"));
        assert!(r.contains("1. Record it.\n   why: Memory fails.\n   for: agents"));
        assert!(
            r.contains("2. Land it."),
            "the bad line is skipped, the numbering goes on"
        );
    }

    #[test]
    fn the_start_reads_the_practices_without_their_reasons() {
        let t = "{\"id\":\"a\",\"practice\":\"Record it.\",\"why\":\"Memory fails.\",\"for\":\"agents\"}\n";
        let r = render_short(t, "test", None);
        assert!(r.contains("1. Record it.\n"));
        assert!(
            !r.contains("Memory fails."),
            "the reason is one command away"
        );
        assert!(r.contains("ideal-agent practices"));
    }

    #[test]
    fn the_start_reads_first_sentences_in_the_order_of_the_ids() {
        let t = "{\"id\":\"22-look\",\"practice\":\"Look first. Then say what is.\",\"why\":\"w\",\"for\":\"agents\"}\n{\"id\":\"03-memory\",\"practice\":\"Adjust your memory.\",\"why\":\"w\",\"for\":\"agents\"}\n";
        let r = render_short(t, "test", None);
        let three = r
            .find("3. Adjust your memory.\n")
            .expect("numbered by its id");
        let twenty_two = r
            .find("22. Look first.\n")
            .expect("its first sentence alone");
        assert!(
            three < twenty_two,
            "in the order of the ids, not of the file"
        );
        assert!(!r.contains("Then say what is."));
        assert!(
            render(t, "test").contains("22. Look first. Then say what is.\n"),
            "the whole is one command away"
        );
    }

    #[test]
    fn a_retired_practice_is_not_read() {
        let t = "{\"id\":\"01-a\",\"practice\":\"Keep.\",\"why\":\"w\",\"for\":\"agents\"}\n{\"id\":\"02-b\",\"practice\":\"Gone.\",\"why\":\"w\",\"for\":\"agents\",\"retired\":\"2026-11-17: no longer\"}\n";
        assert!(render_short(t, "t", None).contains("1. Keep."));
        assert!(!render_short(t, "t", None).contains("Gone."));
        assert!(!render(t, "t").contains("Gone."));
    }

    #[test]
    fn the_built_in_copy_holds_practices() {
        assert!(render(BUILT_IN, "built-in").contains("1. "));
    }
}
