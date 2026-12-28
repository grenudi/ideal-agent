//! The grammar's tree walked: every place of it that runs something, down to the substitutions inside words.

use crate::{Line, Simple};
use brush_parser::ast::{
    self, CommandPrefixOrSuffixItem as Item, CompoundCommand as Compound, ExtendedTestExpr as Test,
    IoFileRedirectKind as Kind, IoFileRedirectTarget as Target, IoRedirect,
};
use brush_parser::{Parser, ParserOptions};

/// A text the grammar does not take.
pub(crate) struct Unreadable;

pub(crate) type Walked = Result<(), Unreadable>;

/// The reading of one line: what it found so far.
pub(crate) struct Walk {
    pub(crate) options: ParserOptions,
    pub(crate) line: Line,
    /// The subshell being walked, as `Simple::scope` says it.
    scope: usize,
}

impl Walk {
    pub(crate) fn new() -> Self {
        Walk {
            // as `bash -c` reads a line: no extended globs, so `!(cmd)` is a command and not a pattern
            options: ParserOptions {
                enable_extended_globbing: false,
                ..ParserOptions::default()
            },
            line: Line::default(),
            scope: 0,
        }
    }

    /// Walk what runs in a shell of its own: a subshell, a substitution.
    pub(crate) fn apart(&mut self, walk: impl FnOnce(&mut Self) -> Walked) -> Walked {
        let outer = self.scope;
        self.line.scopes.push(outer);
        self.scope = self.line.scopes.len();
        let walked = walk(self);
        self.scope = outer;
        walked
    }

    pub(crate) fn program(&mut self, text: &str) -> Walked {
        let program = Parser::new(text.as_bytes(), &self.options)
            .parse_program()
            .map_err(|_| Unreadable)?;
        program
            .complete_commands
            .iter()
            .try_for_each(|list| self.list(list))
    }

    fn list(&mut self, list: &ast::CompoundList) -> Walked {
        for ast::CompoundListItem(and_or, separator) in &list.0 {
            match separator {
                // `a && b &` runs as a whole in a subshell
                ast::SeparatorOperator::Async => self.apart(|w| w.and_or(and_or))?,
                ast::SeparatorOperator::Sequence => self.and_or(and_or)?,
            }
        }
        Ok(())
    }

    fn and_or(&mut self, list: &ast::AndOrList) -> Walked {
        self.pipeline(&list.first)?;
        for next in &list.additional {
            let (ast::AndOr::And(pipeline) | ast::AndOr::Or(pipeline)) = next;
            self.pipeline(pipeline)?;
        }
        Ok(())
    }

    fn pipeline(&mut self, pipeline: &ast::Pipeline) -> Walked {
        let Some((last, members)) = pipeline.seq.split_last() else {
            return Ok(());
        };
        // each member runs in a subshell, but the last, which zsh runs in the shell itself
        for member in members {
            self.apart(|w| w.command(member))?;
        }
        self.command(last)
    }

    fn command(&mut self, command: &ast::Command) -> Walked {
        match command {
            ast::Command::Simple(simple) => self.simple(simple),
            // a compound command's redirections are opened before anything in it runs
            ast::Command::Compound(compound, redirects) => {
                self.alone(redirects.as_ref())?;
                self.compound(compound)
            }
            ast::Command::Function(function) => {
                self.line.compounds.push("function");
                let ast::FunctionBody(body, redirects) = &function.body;
                self.alone(redirects.as_ref())?;
                self.compound(body)
            }
        }
    }

    fn simple(&mut self, command: &ast::SimpleCommand) -> Walked {
        let mut found = Simple::default();
        for item in command.prefix.iter().flat_map(|p| &p.0) {
            self.item(item, &mut found)?;
        }
        if let Some(name) = &command.word_or_name {
            let name = self.word(name)?;
            found.words.push(name);
        }
        for item in command.suffix.iter().flat_map(|s| &s.0) {
            self.item(item, &mut found)?;
        }
        self.found(found);
        Ok(())
    }

    fn found(&mut self, mut simple: Simple) {
        if !simple.words.is_empty() || !simple.redirections.is_empty() {
            simple.scope = self.scope;
            self.line.commands.push(simple);
        }
    }

    fn item(&mut self, item: &Item, found: &mut Simple) -> Walked {
        match item {
            Item::Word(word) | Item::AssignmentWord(_, word) => {
                let word = self.word(word)?;
                found.words.push(word);
            }
            Item::IoRedirect(redirect) => self.redirect(redirect, &mut found.redirections)?,
            Item::ProcessSubstitution(_, subshell) => self.apart(|w| w.list(&subshell.list))?,
        }
        Ok(())
    }

    /// Redirections that belong to no words.
    fn alone(&mut self, redirects: Option<&ast::RedirectList>) -> Walked {
        let mut found = Simple::default();
        for redirect in redirects.iter().flat_map(|r| &r.0) {
            self.redirect(redirect, &mut found.redirections)?;
        }
        self.found(found);
        Ok(())
    }

    /// One redirection as (operator, target). A here-document is none: its body is data given to the command,
    /// whose substitutions run only when its delimiter is unquoted.
    fn redirect(&mut self, redirect: &IoRedirect, into: &mut Vec<(String, String)>) -> Walked {
        match redirect {
            IoRedirect::File(fd, kind, target) => {
                let target = match target {
                    Target::Filename(word) | Target::Duplicate(word) => self.word(word)?,
                    Target::Fd(n) => n.to_string(),
                    Target::ProcessSubstitution(_, subshell) => {
                        self.apart(|w| w.list(&subshell.list))?;
                        String::new()
                    }
                };
                let (fd, op) = match kind {
                    Kind::Read => (*fd, "<"),
                    Kind::Write => (*fd, ">"),
                    Kind::Append => (*fd, ">>"),
                    Kind::ReadAndWrite => (*fd, "<>"),
                    Kind::Clobber => (*fd, ">|"),
                    Kind::DuplicateInput => (*fd, "<&"),
                    // `>&FILE` writes the file: with no descriptor or 1 it is `&>FILE`; with another, zsh writes
                    // that one to the file (bash calls it ambiguous)
                    Kind::DuplicateOutput if names_a_file(&target) => match fd {
                        None | Some(1) => (None, "&>"),
                        Some(_) => (*fd, ">"),
                    },
                    Kind::DuplicateOutput => (*fd, ">&"),
                };
                let fd = fd.map(|n| n.to_string()).unwrap_or_default();
                into.push((format!("{fd}{op}"), target));
            }
            IoRedirect::HereDocument(_, document) => {
                if document.requires_expansion {
                    self.within(&document.doc.value)?;
                }
            }
            IoRedirect::HereString(_, word) => {
                let word = self.word(word)?;
                into.push(("<<<".to_string(), word));
            }
            IoRedirect::OutputAndError(word, append) => {
                let op = if *append { "&>>" } else { "&>" };
                let word = self.word(word)?;
                into.push((op.to_string(), word));
            }
        }
        Ok(())
    }

    fn compound(&mut self, compound: &Compound) -> Walked {
        match compound {
            Compound::BraceGroup(group) => self.list(&group.list),
            Compound::Subshell(subshell) => self.apart(|w| w.list(&subshell.list)),
            Compound::ExtendedTest(test) => self.test(&test.expr),
            Compound::Arithmetic(arithmetic) => {
                self.line.compounds.push("((");
                self.within(&arithmetic.expr.value)
            }
            Compound::ForClause(clause) => {
                self.line.compounds.push("for");
                for value in clause.values.iter().flatten() {
                    self.word(value)?;
                }
                self.list(&clause.body.list)
            }
            Compound::ArithmeticForClause(clause) => {
                self.line.compounds.push("for ((");
                for expr in [&clause.initializer, &clause.condition, &clause.updater]
                    .into_iter()
                    .flatten()
                {
                    self.within(&expr.value)?;
                }
                self.list(&clause.body.list)
            }
            Compound::CaseClause(clause) => {
                self.line.compounds.push("case");
                self.word(&clause.value)?;
                for case in &clause.cases {
                    for pattern in &case.patterns {
                        self.word(pattern)?;
                    }
                    case.cmd.iter().try_for_each(|list| self.list(list))?;
                }
                Ok(())
            }
            Compound::IfClause(clause) => {
                self.line.compounds.push("if");
                self.list(&clause.condition)?;
                self.list(&clause.then)?;
                for other in clause.elses.iter().flatten() {
                    other.condition.iter().try_for_each(|c| self.list(c))?;
                    self.list(&other.body)?;
                }
                Ok(())
            }
            Compound::WhileClause(clause) => self.looped("while", clause),
            Compound::UntilClause(clause) => self.looped("until", clause),
            Compound::Coprocess(coprocess) => {
                self.line.compounds.push("coproc");
                self.apart(|w| w.command(&coprocess.body))
            }
        }
    }

    fn looped(&mut self, keyword: &'static str, clause: &ast::WhileOrUntilClauseCommand) -> Walked {
        self.line.compounds.push(keyword);
        self.list(&clause.0)?;
        self.list(&clause.1.list)
    }

    /// `[[ ... ]]` runs only the substitutions in its words.
    fn test(&mut self, test: &Test) -> Walked {
        match test {
            Test::And(a, b) | Test::Or(a, b) => {
                self.test(a)?;
                self.test(b)
            }
            Test::Not(a) | Test::Parenthesized(a) => self.test(a),
            Test::UnaryTest(_, word) => self.word(word).map(drop),
            Test::BinaryTest(_, a, b) => {
                self.word(a)?;
                self.word(b).map(drop)
            }
        }
    }
}

/// Whether the word after `>&` is a file, not a descriptor (`1`, `-`, `1-`). One held in a variable is taken
/// for a file, as it may be a path.
fn names_a_file(target: &str) -> bool {
    !target
        .trim_end_matches('-')
        .chars()
        .all(|c| c.is_ascii_digit())
}
