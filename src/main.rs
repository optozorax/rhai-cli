use clap::{Parser, Subcommand};
use std::process;

mod commands;
mod engine;

#[derive(Parser)]
#[command(
    name = "rhai-cli",
    about = "Rhai scripting language runner",
    version,
    after_help = "Active CLI defaults: compile expr depth = unlimited (0); function expr depth = unlimited (0); call depth = 64. Run defaults: max ops = unlimited (0), max duration = 30s. These defaults are identical in debug and release builds unless you override them."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a Rhai script file or inline code
    Run(commands::run::Args),
    /// Check syntax without executing
    Check(commands::check::Args),
    /// Evaluate an expression and print its result + type
    Eval(commands::eval::Args),
    /// List all registered functions
    List(commands::list::Args),
    /// Print the parsed AST
    Ast(commands::ast::Args),
    /// Show embedded Rhai language documentation
    Doc(commands::doc::Args),
}

fn main() {
    // Reset SIGPIPE to default so piping to head/grep etc. exits cleanly instead of panicking
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    let cli = Cli::parse();
    let exit_code = match cli.command {
        Command::Run(args) => commands::run::execute(args),
        Command::Check(args) => commands::check::execute(args),
        Command::Eval(args) => commands::eval::execute(args),
        Command::List(args) => commands::list::execute(args),
        Command::Ast(args) => commands::ast::execute(args),
        Command::Doc(args) => commands::doc::execute(args),
    };
    process::exit(exit_code);
}
