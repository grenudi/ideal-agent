//! fish's own text read statement by statement: fish is not bash, and bash's grammar does not take its blocks or
//! its `(...)`. Only what a rule needs - each statement's first word and arguments, its redirections, and the
//! statements of its command substitutions. It refuses nothing and never fails: what is left open is read as far
//! as it goes.

use crate::Simple;

/// The simple commands of a line of fish.
pub fn fish(text: &str) -> Vec<Simple> {
    let mut reader = Fish::default();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied();
        match (reader.now.quote, c) {
            (Some(quote), c) if c == quote => reader.now.quote = None,
            (Some('"'), '$') if next == Some('(') => {
                chars.next();
                reader.open();
            }
            (Some(quote), '\\') => match next {
                Some(escaped) if escaped == quote || "\\$".contains(escaped) => {
                    chars.next();
                    reader.push(escaped);
                }
                _ => reader.push('\\'),
            },
            (Some(_), c) => reader.push(c),
            (None, '\'' | '"') => {
                reader.now.quote = Some(c);
                reader.now.word.get_or_insert_default();
            }
            (None, '\\') => match chars.next() {
                Some('\n') | None => {}
                Some(escaped) => reader.push(escaped),
            },
            (None, '#') if reader.now.word.is_none() => {
                while chars.next_if(|c| *c != '\n').is_some() {}
            }
            (None, ' ' | '\t') => reader.end_word(),
            // where a command would begin, `{` opens a block, against its first word or apart from it; elsewhere
            // it is a brace expansion, part of its word
            (None, '{') if reader.begins_a_command() => {
                reader.end_statement();
                reader.blocks += 1;
            }
            (None, '{') => {
                reader.now.braces += 1;
                reader.push('{');
            }
            (None, '}') if reader.now.braces > 0 => {
                reader.now.braces -= 1;
                reader.push('}');
            }
            (None, '}') if reader.blocks > 0 => {
                reader.end_statement();
                reader.blocks -= 1;
            }
            (None, '(') => {
                if let Some(word) = &mut reader.now.word {
                    if word.ends_with('$') {
                        word.pop();
                    }
                }
                reader.open();
            }
            (None, ')') => reader.close(),
            (None, '&') if next == Some('>') => {
                reader.end_word();
                reader.push('&');
            }
            (None, ';' | '\n' | '&' | '|') => reader.end_statement(),
            (None, '>' | '<') => {
                // the digits or `&` right before it belong to the operator
                let mut op = match reader.now.word.take() {
                    Some(fd)
                        if !fd.is_empty() && fd.chars().all(|d| d.is_ascii_digit() || d == '&') =>
                    {
                        fd
                    }
                    Some(word) => {
                        reader.now.word = Some(word);
                        reader.end_word();
                        String::new()
                    }
                    None => String::new(),
                };
                op.push(c);
                while let Some(more) = chars.next_if(|c| matches!(c, '>' | '&' | '?')) {
                    op.push(more);
                }
                reader.now.op = Some(op);
            }
            (None, c) => reader.push(c),
        }
    }
    while !reader.outer.is_empty() {
        reader.close();
    }
    reader.end_statement();
    reader.found
}

/// The statement being read: its words so far, the word and the redirection operator not yet ended, the quote
/// it stands in and the braces of expansions open in it.
#[derive(Default)]
struct Statement {
    simple: Simple,
    word: Option<String>,
    op: Option<String>,
    quote: Option<char>,
    braces: usize,
}

#[derive(Default)]
struct Fish {
    now: Statement,
    /// The statements a `(` interrupted.
    outer: Vec<Statement>,
    /// The `{ ... }` blocks open.
    blocks: usize,
    found: Vec<Simple>,
}

/// Words that stand before a command in fish's blocks and lists.
const BEFORE_A_COMMAND: [&str; 8] = ["and", "or", "not", "!", "begin", "if", "while", "else"];

impl Fish {
    /// Whether what comes next is a command's beginning: nothing but what stands before one has been read.
    fn begins_a_command(&self) -> bool {
        self.now.word.is_none()
            && self.now.op.is_none()
            && self.now.simple.words.iter().all(|w| {
                BEFORE_A_COMMAND.contains(&w.as_str()) || w == "time" || crate::is_assignment(w)
            })
    }

    fn push(&mut self, c: char) {
        self.now.word.get_or_insert_default().push(c);
    }

    fn end_word(&mut self) {
        let Some(word) = self.now.word.take() else {
            return;
        };
        match self.now.op.take() {
            Some(op) => self.now.simple.redirections.push((op, word)),
            None => self.now.simple.words.push(word),
        }
    }

    fn end_statement(&mut self) {
        self.end_word();
        let mut simple = std::mem::take(&mut self.now.simple);
        self.now.op = None;
        self.now.braces = 0;
        // what stands before a command is none; a `for`, `switch`, `case` or `function` line is data, its
        // substitutions read by themselves
        while let Some(first) = simple.words.first() {
            match first.as_str() {
                "for" | "switch" | "case" | "function" => simple.words.clear(),
                first if first == "end" || BEFORE_A_COMMAND.contains(&first) => {
                    simple.words.remove(0);
                }
                _ => break,
            }
        }
        if !simple.words.is_empty() || !simple.redirections.is_empty() {
            self.found.push(simple);
        }
    }

    /// A command substitution begins.
    fn open(&mut self) {
        self.outer.push(std::mem::take(&mut self.now));
    }

    /// It ends: the statement it stands in goes on, its word holding what the substitution gave, not known here.
    fn close(&mut self) {
        self.end_statement();
        if let Some(outer) = self.outer.pop() {
            self.now = outer;
            self.now.word.get_or_insert_default().push_str("$()");
        }
    }
}
