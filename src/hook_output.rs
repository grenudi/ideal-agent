//! What a hook says, fitted under the harness's cut (backlog item hook-output-under-cut, decision
//! 2026-12-08-ways-bound-to-moments). Claude Code keeps a hook's output whole up to about 10,000 characters;
//! above it the session gets a 2 KB preview and a file path (measured 2026-12-08 in 14 days of transcripts:
//! 9,889 B the largest kept whole, 10.6 KB the smallest cut; 258 role outputs cut). An output that would pass
//! the budget is written whole to a file, and its head said with a pointer to the rest.

use std::path::Path;

crate::realises!(
    crate::ideas::D_2026_12_08_WAYS_BOUND_TO_MOMENTS,
    "6714d77c8012b2ea"
);

/// The most a hook says, in bytes: below the cut, with room to spare (research use-claude-fully).
pub const BUDGET: usize = 9_500;

/// The output as it is when it fits; else its head, cut at a line, and where the whole is - written to `whole`
/// when that can be written, else said cut.
pub fn fit(out: String, whole: Option<&Path>) -> String {
    if out.len() <= BUDGET {
        return out;
    }
    let written = whole.filter(|f| {
        f.parent()
            .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
            && std::fs::write(f, &out).is_ok()
    });
    let tail = match written {
        Some(f) => format!(
            "\n[cut here to stay under the app's hook-output cut: the whole is in {} - read the rest from it now]\n",
            f.display()
        ),
        None => "\n[cut here to stay under the app's hook-output cut]\n".to_string(),
    };
    format!("{}{tail}", head(&out, BUDGET.saturating_sub(tail.len())))
}

/// The longest run of whole lines of `text` within `max` bytes.
pub fn head(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    match text[..end].rfind('\n') {
        Some(i) => &text[..=i],
        None => &text[..end],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_output_under_the_budget_is_kept_whole() {
        let out = "a line\n".repeat(10);
        assert_eq!(fit(out.clone(), None), out);
    }

    #[test]
    fn an_output_over_the_budget_is_cut_at_a_line_and_kept_whole_in_a_file() {
        let dir = std::env::temp_dir().join(format!("ia-fit-{}", std::process::id()));
        let file = dir.join("whole.md");
        let out = "é line of words\n".repeat(1000);
        let fitted = fit(out.clone(), Some(&file));
        assert!(fitted.len() <= BUDGET, "{} B", fitted.len());
        assert!(fitted.contains(&file.display().to_string()));
        let kept = fitted.split("\n[cut here").next().unwrap();
        assert!(kept.ends_with("é line of words\n"), "cut at a line");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), out);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_long_line_is_cut_at_a_character_and_said_cut_without_a_file() {
        let fitted = fit("é".repeat(BUDGET), None);
        assert!(fitted.len() <= BUDGET, "{} B", fitted.len());
        assert!(fitted.ends_with("hook-output cut]\n"));
    }

    #[test]
    fn a_head_keeps_whole_lines_and_whole_characters() {
        assert_eq!(head("ab\ncd\nef", 6), "ab\ncd\n");
        assert_eq!(head("éé", 3), "é");
        assert_eq!(head("abc", 0), "");
        assert_eq!(head("abc", 9), "abc");
    }
}
