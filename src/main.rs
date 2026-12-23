//! ideal-agent - what the plugin's hooks call. Its whole invocation surface is declared in contract.rs; how each
//! command does its work is in cli.rs. Read top to bottom, this is the whole procedure.
use anyhow::Result;

mod cli;
mod contract;
use contract::Command;

fn main() {
    if let Err(e) = run() {
        eprintln!("ideal-agent: {e:#}");
        std::process::exit(1);
    }
}

/// One run: which command was asked, what it was given, then that command.
fn run() -> Result<()> {
    let Some(command) = cli::command_asked() else {
        return Ok(());
    };
    if command == Command::Land {
        // land resolves its own inputs, after its --help
        return cli::land();
    }
    let given = cli::Given::resolve();
    match command {
        Command::Guard => cli::guard(),
        Command::Practices => cli::practices(&given),
        Command::Start => cli::start(&given),
        Command::Role => cli::role(&given),
        Command::Prune => cli::prune(&given),
        Command::LayoutCheck => cli::layout_check(),
        Command::ShellLogic => cli::shell_logic(&given),
        Command::IdeUse => cli::ide_use(&given),
        Command::IdeHint => cli::ide_hint(&given),
        Command::Precompact => cli::precompact(&given),
        Command::Stop => cli::stop(&given),
        Command::Moment => cli::moment(&given),
        Command::Ideas => cli::ideas(&given),
        Command::Adapter => cli::adapter(&given),
        Command::Schemas => cli::schemas(&given),
        Command::ChecksDeclared => cli::checks_declared(&given),
        Command::Completions => cli::completions(&given),
        Command::Land => cli::land(),
        Command::Man => cli::man(&given),
    }
}

#[cfg(test)]
mod tests {
    use crate::contract::Contract;

    #[test]
    fn the_declaration_holds() {
        assert!(
            Contract::problems().is_empty(),
            "{:#?}",
            Contract::problems()
        );
    }

    #[test]
    fn every_hook_calls_a_command() {
        for hook in ideal_agent::adapter::HOOKS {
            assert!(
                crate::contract::Command::parse(hook.subcommand).is_some(),
                "{} calls `{}`, which is no command",
                hook.event,
                hook.subcommand
            );
        }
    }
}
