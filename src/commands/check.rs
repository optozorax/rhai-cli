use crate::engine::{create_engine_with_limits, CompileLimitsArgs};
use std::time::Instant;

#[derive(clap::Args)]
#[command(
    after_help = "Active CLI defaults: compile expr depth = unlimited (0); function expr depth = unlimited (0); call depth = 64. These defaults are identical in debug and release builds unless you override them."
)]
pub struct Args {
    /// Path to .rhai file ('-' or omit for stdin)
    pub file: Option<String>,

    /// Check inline code
    #[arg(short = 'e', long)]
    pub expr: Option<String>,

    /// Output as JSON
    #[arg(long)]
    pub json: bool,

    /// Suppress timing output
    #[arg(long)]
    pub no_timing: bool,

    #[command(flatten)]
    pub compile_limits: CompileLimitsArgs,
}

pub fn execute(args: Args) -> i32 {
    let code = match super::read_code(args.file.as_deref(), args.expr.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({"success": false, "error_type": "input", "message": e})
                );
            } else {
                eprintln!("error: {e}");
            }
            return 1;
        }
    };

    let engine = create_engine_with_limits(&args.compile_limits);
    let t0 = Instant::now();
    match engine.compile(&code) {
        Ok(_) => {
            let compile_ms = t0.elapsed().as_secs_f64() * 1000.0;
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({"success": true, "compile_ms": compile_ms})
                );
            } else {
                println!("OK");
                if !args.no_timing {
                    eprintln!("--- {compile_ms:.3}ms");
                }
            }
            0
        }
        Err(e) => {
            let pos = e.1;
            let message = super::format_compile_error(&e, &args.compile_limits);
            if args.json {
                println!(
                    "{}",
                    serde_json::json!({
                        "success": false,
                        "error_type": "compile",
                        "message": message,
                        "line": pos.line(),
                        "position": pos.position(),
                        "max_expr_depth": args.compile_limits.max_expr_depth,
                        "max_function_expr_depth": args.compile_limits.max_function_expr_depth,
                    })
                );
            } else {
                eprintln!("compile error: {message}");
            }
            1
        }
    }
}
