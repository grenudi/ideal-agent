//! A word as the shell would leave it - quotes removed, the literal text otherwise, an expansion as written -
//! and the commands its substitutions run.

use crate::walk::{Unreadable, Walk, Walked};
use brush_parser::ast;
use brush_parser::word::{self, ParameterExpr, WordPiece, WordPieceWithSource};
use brush_parser::Parser;

/// Where a text stands, which says what its quotes are and what runs in it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A word, or a pattern: quotes quote, and `<(...)` runs.
    Word,
    /// Between double quotes: `'` is plain text.
    DoubleQuotes,
    /// A here-document's body, an arithmetic expression: every quote is plain text.
    Text,
}

impl Walk {
    pub(crate) fn word(&mut self, word: &ast::Word) -> Result<String, Unreadable> {
        self.unquoted(&word.value)
    }

    fn unquoted(&mut self, raw: &str) -> Result<String, Unreadable> {
        let pieces = word::parse(raw, &self.options).map_err(|_| Unreadable)?;
        let mut out = String::new();
        self.pieces(raw, &pieces, Place::Word, &mut out)?;
        Ok(out)
    }

    /// The substitutions of a text where quotes are only text: a here-document's body, an arithmetic expression.
    pub(crate) fn within(&mut self, text: &str) -> Walked {
        self.plain(text, Place::Text)
    }

    fn plain(&mut self, text: &str, place: Place) -> Walked {
        if !substitutes(text) {
            return Ok(());
        }
        let pieces = word::parse_heredoc(text, &self.options).map_err(|_| Unreadable)?;
        self.pieces(text, &pieces, place, &mut String::new())
    }

    fn pieces(
        &mut self,
        raw: &str,
        pieces: &[WordPieceWithSource],
        place: Place,
        out: &mut String,
    ) -> Walked {
        for piece in pieces {
            let written = raw
                .get(piece.start_index..piece.end_index)
                .ok_or(Unreadable)?;
            match &piece.piece {
                WordPiece::Text(text) => {
                    // unquoted, a `<(` or `>(` in a word is a process substitution
                    if place == Place::Word {
                        for (at, _) in written
                            .match_indices("<(")
                            .chain(written.match_indices(">("))
                        {
                            self.process(&raw[piece.start_index + at..])?;
                        }
                    }
                    out.push_str(text);
                }
                WordPiece::SingleQuotedText(text) => out.push_str(text),
                WordPiece::AnsiCQuotedText(text) => ansi_c(text, out),
                WordPiece::DoubleQuotedSequence(inner)
                | WordPiece::GettextDoubleQuotedSequence(inner) => {
                    self.pieces(raw, inner, Place::DoubleQuotes, out)?
                }
                WordPiece::EscapeSequence(escape) => {
                    if escape != "\\\n" {
                        out.push_str(escape.strip_prefix('\\').unwrap_or(escape));
                    }
                }
                WordPiece::CommandSubstitution(command) => {
                    self.apart(|w| w.program(command))?;
                    out.push_str(written);
                }
                WordPiece::BackquotedCommandSubstitution(command) => {
                    // between backquotes that stand inside double quotes, `\"` is a plain quote
                    let command = if place == Place::DoubleQuotes {
                        command.replace("\\\"", "\"")
                    } else {
                        command.clone()
                    };
                    self.apart(|w| w.program(&command))?;
                    out.push_str(written);
                }
                WordPiece::ParameterExpansion(expression) => {
                    self.braced(written, expression, place)?;
                    out.push_str(written);
                }
                WordPiece::ArithmeticExpression(expression) => {
                    self.within(&expression.value)?;
                    out.push_str(written);
                }
                WordPiece::TildeExpansion(_) => out.push_str(written),
            }
        }
        Ok(())
    }

    /// `${X:-$(cmd)}`: what stands inside the braces is read by itself. In double quotes or a here-document the
    /// shell takes a `'` there as plain text - but in a pattern to strip, which it quotes as anywhere.
    fn braced(&mut self, written: &str, expression: &ParameterExpr, place: Place) -> Walked {
        let Some(inner) = written
            .strip_prefix("${")
            .and_then(|w| w.strip_suffix('}'))
            .filter(|w| substitutes(w))
        else {
            return Ok(());
        };
        let pattern = matches!(
            expression,
            ParameterExpr::RemoveSmallestPrefixPattern { .. }
                | ParameterExpr::RemoveLargestPrefixPattern { .. }
                | ParameterExpr::RemoveSmallestSuffixPattern { .. }
                | ParameterExpr::RemoveLargestSuffixPattern { .. }
        );
        if place == Place::Word || pattern {
            self.unquoted(inner).map(drop)
        } else {
            self.plain(inner, place)
        }
    }

    /// The process substitution a text begins with: up to the first `)` that makes it one.
    fn process(&mut self, text: &str) -> Walked {
        let command = text
            .match_indices(')')
            .filter_map(|(end, _)| text.get(2..end))
            .find(|command| {
                Parser::new(command.as_bytes(), &self.options)
                    .parse_program()
                    .is_ok()
            })
            .ok_or(Unreadable)?;
        self.apart(|w| w.program(command))
    }
}

fn substitutes(text: &str) -> bool {
    ["$(", "`", "<(", ">("]
        .iter()
        .any(|mark| text.contains(mark))
}

/// The inside of `$'...'` with its common escapes read; any other is left as written.
fn ansi_c(text: &str, out: &mut String) {
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(quoted @ ('\\' | '\'' | '"')) => out.push(quoted),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
}
