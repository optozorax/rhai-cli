use crate::engine::{create_engine_with_limits, CompileLimitsArgs};

#[derive(clap::Args)]
#[command(
    after_help = "Active CLI defaults: compile expr depth = unlimited (0); function expr depth = unlimited (0); call depth = 64. These defaults are identical in debug and release builds unless you override them."
)]
pub struct Args {
    /// Path to .rhai file ('-' or omit for stdin)
    pub file: Option<String>,

    /// Parse inline code
    #[arg(short = 'e', long)]
    pub expr: Option<String>,

    #[command(flatten)]
    pub compile_limits: CompileLimitsArgs,
}

pub fn execute(args: Args) -> i32 {
    let code = match super::read_code(args.file.as_deref(), args.expr.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return 1;
        }
    };

    let engine = create_engine_with_limits(&args.compile_limits);
    match engine.compile(&code) {
        Ok(ast) => {
            println!("{ast:#?}");
            0
        }
        Err(e) => {
            let message = super::format_compile_error(&e, &args.compile_limits);
            eprintln!("compile error: {message}");
            1
        }
    }
}
